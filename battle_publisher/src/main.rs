//! Battle element publisher over the official grpc-rust stack.
//!
//! Opens one bidirectional `StreamElements` call, sends a fixed list of elements,
//! and for each one waits for an ack whose checksum matches what it sent. Transport
//! is TLS with the server's certificate chain pinned as the trust anchor.
//!
//! The reusable parts live in `lib.rs`, which `battle_server`'s tests depend on to
//! prove the two checksum implementations still agree.

use std::time::Duration;

use battle_publisher::pb::BattleElementAck;
use battle_publisher::pb::battle_stream_client::BattleStreamClient;
use battle_publisher::{
    AckOutcome, BATTLE_HOST_DEFAULT, BattleElementData, build_channel, channel_credentials,
    install_crypto_provider, render_status, wait_for_ack,
};
use tokio::sync::mpsc;

/// How long to wait for one ack before treating the round trip as failed.
const ACK_TIMEOUT: Duration = Duration::from_secs(5);
const MAX_RETRIES: u32 = 3;
const RETRY_DELAY: Duration = Duration::from_millis(500);

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Endpoint and trust anchor come from the environment, so the binary carries no
    // deployment-specific host or path.
    let host = std::env::var("BATTLE_HOST").unwrap_or_else(|_| BATTLE_HOST_DEFAULT.to_string());
    let port = std::env::var("BATTLE_PORT").unwrap_or_else(|_| "3777".to_string());
    let cert_path =
        std::env::var("BATTLE_TLS_CERT").unwrap_or_else(|_| "fullchain.pem".to_string());

    install_crypto_provider();

    println!("Connecting to gRPC server...");
    let channel = build_channel(&host, &port, channel_credentials(&cert_path)?);
    println!("Connected to https://{host}:{port}");

    let client = BattleStreamClient::new(channel);

    // Open the bidirectional call once and keep it open across all elements, as the
    // tonic version did. A failed dial surfaces here rather than at connect time,
    // because the channel is lazy. `stream_elements` returns a builder that awaits
    // into a sender/receiver pair.
    let (mut tx, mut rx) = client.stream_elements().await;

    // Drain the response stream on a task so the retry loop can put a deadline on
    // waiting for an ack without abandoning a `recv` mid-poll. Buffering one message
    // is enough for this protocol, since the server answers every element in order,
    // and it keeps the task from holding the stream open after the call is over.
    let (ack_tx, mut ack_rx) = mpsc::channel::<BattleElementAck>(1);
    let pump = tokio::spawn(async move {
        // Client-side `recv` yields the message directly, or `None` once the stream
        // has ended for any reason.
        while let Some(ack) = rx.recv().await {
            // A closed consumer means this process is done with the call.
            if ack_tx.send(ack).await.is_err() {
                break;
            }
        }
        // Report why the stream ended. A transport failure shows up as a non-Ok
        // status rather than as an error from `recv`, which only returns `None`.
        // `status` consumes the receiver, so it runs last.
        let status = rx.status().await;
        if !matches!(status, Ok(())) {
            eprintln!("stream ended: {}", render_status(&status));
        }
    });

    // Example battle elements (extend this list to drive more traffic).
    let elements = [
        BattleElementData {
            x: 100.0,
            y: 10.0,
            z: -200.0,
            identity: battle_publisher::FRIEND_SOLDIER,
        },
        BattleElementData {
            x: -500.5,
            y: 5.2,
            z: 800.3,
            identity: battle_publisher::FOE_DRONE,
        },
        BattleElementData {
            x: 0.0,
            y: 150.0,
            z: 0.0,
            identity: battle_publisher::FRIEND_ARTILLERY,
        },
        BattleElementData {
            x: 1050.0,
            y: 20.0,
            z: -1050.0,
            identity: battle_publisher::UAP,
        },
    ];

    for element in &elements {
        let mut success = false;
        let mut attempts = 0;

        while attempts < MAX_RETRIES && !success {
            attempts += 1;
            let proto_element = element.to_proto();
            let expected = element.compute_b3sum();

            println!(
                "Sending element: x={:.1}, y={:.1}, z={:.1}, id={}, attempt {}/{}",
                element.x, element.y, element.z, element.identity, attempts, MAX_RETRIES
            );

            // Send runs to completion, so this await is never abandoned and the
            // stream stays in a defined state.
            if tx.send(&proto_element).await.is_err() {
                println!("Stream ended by server");
                break;
            }

            match wait_for_ack(&mut ack_rx, &expected, ACK_TIMEOUT).await {
                AckOutcome::Matched => {
                    println!("Ack received and b3sum matches");
                    success = true;
                }
                AckOutcome::Mismatch => {
                    println!("b3sum mismatch in ack");
                }
                AckOutcome::StreamClosed => {
                    println!("Stream closed by server");
                    break;
                }
                AckOutcome::Timeout => {
                    println!("Timeout waiting for ack");
                }
            }

            if !success && attempts < MAX_RETRIES {
                println!("Retrying in {RETRY_DELAY:?}");
                tokio::time::sleep(RETRY_DELAY).await;
            }
        }

        if !success {
            println!("Skipping element after {MAX_RETRIES} failed attempts");
        }
    }

    // Half-close the request stream so the server can finish and the call can end.
    // `close` consumes the sender, so this is also what ends the send half.
    tx.close();
    // Bounded so a server that never sends trailers cannot hang this process; on
    // timeout the task is aborted, which drops its receiver and cancels the call.
    if tokio::time::timeout(ACK_TIMEOUT, pump).await.is_err() {
        println!("Call still unfinished, cancelling");
    }

    println!("battle-publisher finished.");
    Ok(())
}
