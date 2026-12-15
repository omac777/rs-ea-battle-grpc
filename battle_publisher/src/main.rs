mod battle {
    include!(concat!(env!("OUT_DIR"), "/battle.rs"));
}

use battle::BattleElement;
use battle::battle_stream_client::BattleStreamClient as Client;

use blake3::Hasher;
use std::time::Duration;
use tokio::time;

use tonic::Request;
use tonic::transport::Channel;
use tonic::transport::Certificate;
use tonic::transport::ClientTlsConfig;

use tokio::sync::mpsc;
use tokio_stream::wrappers::ReceiverStream;

// Identity constants (must match server)
const UAP: u8 = 0;
const FRIEND_SOLDIER: u8 = 1;
const FOE_SOLDIER: u8 = 2;
const FRIEND_ARTILLERY: u8 = 3;
const FOE_ARTILLERY: u8 = 4;
const FRIEND_DRONE: u8 = 5;
const FOE_DRONE: u8 = 6;

#[derive(Debug, Clone)]
struct BattleElementData {
    x: f32,
    y: f32,
    z: f32,
    identity: u8,
}

impl BattleElementData {
    fn compute_b3sum(&self) -> Vec<u8> {
        let mut hasher = Hasher::new();
        hasher.update(&self.x.to_le_bytes());
        hasher.update(&self.y.to_le_bytes());
        hasher.update(&self.z.to_le_bytes());
        hasher.update(&[self.identity]);
        hasher.finalize().as_bytes().to_vec()
    }

    fn to_proto(&self) -> BattleElement {
        BattleElement {
            x: self.x,
            y: self.y,
            z: self.z,
            identity: self.identity as u32,
            b3sum: self.compute_b3sum(),
        }
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Server endpoint and CA bundle come from the environment, so the binary carries
    // no deployment-specific host or path.
    let host = std::env::var("BATTLE_HOST").unwrap_or_else(|_| "127.0.0.1".to_string());
    let port = std::env::var("BATTLE_PORT").unwrap_or_else(|_| "3777".to_string());
    let cert_path =
        std::env::var("BATTLE_TLS_CERT").unwrap_or_else(|_| "fullchain.pem".to_string());

    let pem = std::fs::read_to_string(&cert_path)?;
    let ca = Certificate::from_pem(pem);
    // Verify against the host we actually connect to, which is what the
    // certificate's SAN has to match.
    let tls = ClientTlsConfig::new().ca_certificate(ca).domain_name(&host);

    println!("Connecting to gRPC server...");
    // from_shared rather than from_static, because the endpoint is built at runtime
    // from the environment.
    let channel = Channel::from_shared(format!("https://{host}:{port}"))?
        .tls_config(tls)?
        .connect()
        .await?;
    println!("✅ Connected successfully!");
    
    let mut client = Client::new(channel);

    // Open bidirectional stream
    // let (mut tx, mut rx) = client.stream_elements().await?.into_inner();

    // Create a channel to send BattleElement messages
    let (tx, rx) = mpsc::channel(10);
    let stream = ReceiverStream::new(rx);
    let mut ack_stream = client.stream_elements(Request::new(stream))
	.await?
	.into_inner();

    // Example battle elements (you can extend this list)
    let elements = vec![
        BattleElementData { x: 100.0, y: 10.0, z: -200.0, identity: FRIEND_SOLDIER },
        BattleElementData { x: -500.5, y: 5.2, z: 800.3, identity: FOE_DRONE },
        BattleElementData { x: 0.0, y: 150.0, z: 0.0, identity: FRIEND_ARTILLERY },
        BattleElementData { x: 1050.0, y: 20.0, z: -1050.0, identity: UAP },
    ];

    const MAX_RETRIES: u32 = 3;
    const RETRY_DELAY_MS: u64 = 500;

    for element in elements {
        let mut success = false;
        let mut attempts = 0;

        while attempts < MAX_RETRIES && !success {
            attempts += 1;
            let proto_element = element.to_proto();
            let expected_b3sum = proto_element.b3sum.clone();

            println!(
                "Sending element: x={:.1}, y={:.1}, z={:.1}, id={}, attempt {}/{}",
                element.x, element.y, element.z, element.identity, attempts, MAX_RETRIES
            );

            // Send the battle element
            tx.send(proto_element.clone()).await?;

            // Wait for ack
	    match time::timeout(Duration::from_secs(5), ack_stream.message()).await {
                Ok(Ok(Some(ack))) => {
                    if ack.b3sum == expected_b3sum {
                        println!("✅ Ack received and b3sum matches!");
                        success = true;
                    } else {
                        println!("❌ b3sum mismatch in ack!");
                    }
                }
                Ok(Ok(None)) => {
                    println!("⚠️ Stream closed by server");
                    break;
                }
                Ok(Err(e)) => {
                    println!("❌ gRPC error: {}", e);
                }
                Err(_) => {
                    println!("⏰ Timeout waiting for ack");
                }
            }

            if !success && attempts < MAX_RETRIES {
                println!("⏳ Retrying in {}ms...", RETRY_DELAY_MS);
                time::sleep(Duration::from_millis(RETRY_DELAY_MS)).await;
            }
        }

        if !success {
            println!("⏭️ Skipping element after {} failed attempts", MAX_RETRIES);
        }
    }

    println!("battle-publisher finished.");

    Ok(())
}
