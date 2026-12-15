//! End-to-end TLS round trip: a real `battle_server`, started in-process on an
//! ephemeral loopback port, driven by a real `battle_publisher` TLS channel.
//!
//! This is the test that the port either passes or does not. It exercises the whole
//! stack the two binaries use: the rustls handshake with ALPN h2, HTTP/2, protobuf
//! encode/decode through the committed grpc-rust stubs, the bidirectional call, and
//! the checksum contract between the two crates. Everything it needs comes from the
//! two libraries, so it drives the shipped code path rather than a reconstruction.

use std::time::Duration;

use battle_publisher::pb::BattleElement;
use battle_publisher::pb::BattleElementAck;
use battle_publisher::pb::battle_stream_client::BattleStreamClient;
use battle_publisher::{
    AckOutcome, BattleElementData, build_channel, channel_credentials_from_pem,
    install_crypto_provider, wait_for_ack,
};
use battle_server::{build_server, expected_b3sum, server_credentials};
use rcgen::{
    BasicConstraints, CertificateParams, CertifiedIssuer, DistinguishedName, DnType,
    ExtendedKeyUsagePurpose, IsCa, KeyPair, KeyUsagePurpose,
};
use tokio::sync::mpsc;

/// The name both sides use. It is the leaf's SAN and it is the channel target, so
/// rustls has a verification name that matches. There is no separate domain-name
/// setter at this rev: the target is what supplies it, and that is part of what the
/// round trip below proves.
const HOST: &str = "localhost";

/// A minted CA plus a server leaf signed by it.
struct Chain {
    ca_cert_pem: String,
    leaf_cert_pem: String,
    leaf_key_pem: String,
}

/// Mints a throwaway chain rather than reading committed files, because the real
/// deployment bundle is gitignored. The CA genuinely has to be a CA: webpki will not
/// take a non-CA certificate as a trust anchor, so a leaf-signed-by-itself fixture
/// fails verification for reasons that have nothing to do with this project.
fn mint_chain() -> Chain {
    let mut ca_params =
        CertificateParams::new(vec!["battle-test-ca".to_string()]).expect("ca params");
    ca_params.distinguished_name = DistinguishedName::new();
    ca_params
        .distinguished_name
        .push(DnType::CommonName, "battle test ca");
    ca_params.is_ca = IsCa::Ca(BasicConstraints::Unconstrained);
    ca_params.key_usages = vec![KeyUsagePurpose::KeyCertSign, KeyUsagePurpose::CrlSign];
    let ca_key = KeyPair::generate().expect("ca key");
    let ca = CertifiedIssuer::self_signed(ca_params, ca_key).expect("ca self-signed");

    let mut leaf_params = CertificateParams::new(vec![HOST.to_string()]).expect("leaf params");
    leaf_params.distinguished_name = DistinguishedName::new();
    leaf_params
        .distinguished_name
        .push(DnType::CommonName, HOST);
    // Explicitly not a CA, and server-auth only, so the fixture resembles a deployed
    // certificate rather than an anything-goes test cert.
    leaf_params.is_ca = IsCa::ExplicitNoCa;
    leaf_params.key_usages = vec![KeyUsagePurpose::DigitalSignature];
    leaf_params.extended_key_usages = vec![ExtendedKeyUsagePurpose::ServerAuth];
    let leaf_key = KeyPair::generate().expect("leaf key");
    let leaf_cert = leaf_params
        .signed_by(&leaf_key, &ca)
        .expect("leaf signed by ca");

    Chain {
        ca_cert_pem: ca.pem(),
        leaf_cert_pem: leaf_cert.pem(),
        leaf_key_pem: leaf_key.serialize_pem(),
    }
}

/// Starts the real server on an ephemeral port with the minted leaf, and returns the
/// port.
///
/// Port 0 plus `local_addr()` is how the test learns the address, because
/// `build_server` takes an already-bound std listener. The serve future runs on a
/// spawned task and is dropped when the test's runtime shuts down.
fn start_server(chain: &Chain) -> u16 {
    let credentials = server_credentials(
        chain.leaf_cert_pem.clone().into_bytes(),
        chain.leaf_key_pem.clone().into_bytes(),
    )
    .expect("server credentials");

    let socket = std::net::TcpListener::bind("127.0.0.1:0").expect("bind");
    let port = socket.local_addr().expect("local addr").port();
    let (server, listener) = build_server(socket, credentials).expect("build server");

    tokio::spawn(async move {
        // serve runs until it is dropped along with this task.
        let _ = server.serve(listener).await;
    });
    port
}

/// Proves the transport carries a byte string intact through TLS, HTTP/2, and protobuf
/// encode/decode in both directions.
///
/// Scope worth stating plainly: this does not prove the server's checksum recipe is
/// correct, because the handler echoes the checksum the client sent rather than one it
/// computed. Changing the server's recipe leaves this test green, which a mutation of
/// the recipe confirmed. `checksum_recipe_known_answers` and
/// `publisher_and_server_checksum_agree` are what cover the recipe. The division is
/// deliberate: the server decides validity internally and only prints on it, so a round
/// trip cannot observe that decision, while a digest compared against an independent
/// literal can.
#[tokio::test(flavor = "multi_thread")]
async fn tls_bidi_roundtrip_matches_b3sum() {
    install_crypto_provider();
    let chain = mint_chain();
    let port = start_server(&chain);

    let creds = channel_credentials_from_pem(chain.ca_cert_pem.clone().into_bytes())
        .expect("channel creds");
    let channel = build_channel(HOST, &port.to_string(), creds);
    let client = BattleStreamClient::new(channel);

    // One call, several elements, mirroring what the publisher binary does.
    let (mut tx, mut rx) = client.stream_elements().await;

    // Same shape as the binary: a drain task feeds a bounded channel so the ack
    // deadline lands on a cancellation-safe local recv rather than on the call.
    let (ack_tx, mut ack_rx) = mpsc::channel::<BattleElementAck>(1);
    let pump = tokio::spawn(async move {
        while let Some(ack) = rx.recv().await {
            if ack_tx.send(ack).await.is_err() {
                break;
            }
        }
    });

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
            identity: battle_publisher::UAP,
        },
    ];

    for element in &elements {
        let expected = element.compute_b3sum();
        tx.send(&element.to_proto())
            .await
            .expect("send on live stream");

        let outcome = wait_for_ack(&mut ack_rx, &expected, Duration::from_secs(10)).await;
        assert_eq!(
            outcome,
            AckOutcome::Matched,
            "round trip for x={} y={} z={} id={} did not echo the checksum we sent",
            element.x,
            element.y,
            element.z,
            element.identity
        );
    }

    tx.close();
    // Two layers of Result: the timeout, then the join. Both must be checked, or a
    // panicking pump task reads as a passing test.
    tokio::time::timeout(Duration::from_secs(10), pump)
        .await
        .expect("ack drain task finishes after half-close")
        .expect("ack drain task does not panic");
}

/// A client that trusts a different CA must not get a matched ack, which is the
/// negative half of proving TLS is actually doing something.
#[tokio::test(flavor = "multi_thread")]
async fn untrusted_ca_produces_no_matched_ack() {
    install_crypto_provider();
    let server_chain = mint_chain();
    let wrong_chain = mint_chain();
    let port = start_server(&server_chain);

    let creds = channel_credentials_from_pem(wrong_chain.ca_cert_pem.clone().into_bytes())
        .expect("channel creds");
    let channel = build_channel(HOST, &port.to_string(), creds);
    let client = BattleStreamClient::new(channel);

    let (mut tx, mut rx) = client.stream_elements().await;
    let (ack_tx, mut ack_rx) = mpsc::channel::<BattleElementAck>(1);
    let pump = tokio::spawn(async move {
        while let Some(ack) = rx.recv().await {
            if ack_tx.send(ack).await.is_err() {
                break;
            }
        }
    });

    let element = BattleElementData {
        x: 1.0,
        y: 2.0,
        z: 3.0,
        identity: battle_publisher::FRIEND_ARTILLERY,
    };
    let expected = element.compute_b3sum();
    // The call is established lazily, so a send can succeed locally while the
    // handshake never completes. The claim under test is about the ack, not the send.
    let _ = tx.send(&element.to_proto()).await;

    // Bounded, so a regression that silently accepted the chain cannot hang the suite.
    let outcome = wait_for_ack(&mut ack_rx, &expected, Duration::from_secs(3)).await;
    assert_ne!(
        outcome,
        AckOutcome::Matched,
        "an untrusted server certificate must not produce a matched ack"
    );

    tx.close();
    let _ = tokio::time::timeout(Duration::from_secs(5), pump).await;
}

/// A wide identity does not fit in a u8, and the server must skip it rather than
/// truncate it into a valid one. The publisher widens with `u32::from(identity)`, so
/// the only way a wide value arrives is from a third-party client.
#[tokio::test(flavor = "multi_thread")]
async fn wide_identity_is_not_truncated_into_an_ack() {
    install_crypto_provider();
    let chain = mint_chain();
    let port = start_server(&chain);

    let creds = channel_credentials_from_pem(chain.ca_cert_pem.clone().into_bytes())
        .expect("channel creds");
    let channel = build_channel(HOST, &port.to_string(), creds);
    let client = BattleStreamClient::new(channel);
    let (mut tx, mut rx) = client.stream_elements().await;

    let mut msg = BattleElement::new();
    msg.set_x(1.0);
    msg.set_y(2.0);
    msg.set_z(3.0);
    msg.set_identity(256u32);
    // The checksum over identity 0, which is what a truncating cast would produce, so
    // a server that truncated would ack a value that looks valid.
    let b3sum = expected_b3sum(1.0, 2.0, 3.0, 0);
    msg.set_b3sum(&b3sum);
    tx.send(&msg).await.expect("send");

    // The handler continues without acking, so the only correct observation is that no
    // ack arrives.
    let ack = tokio::time::timeout(Duration::from_secs(3), rx.recv()).await;
    assert!(
        ack.is_err(),
        "identity 256 must be skipped, but the server acked it"
    );

    tx.close();
}

/// The two checksum implementations must still agree, element for element.
///
/// The cheapest test here and the one most likely to catch a real regression: each
/// crate carries its own copy of the recipe, and if either drifts, every element in
/// the field starts timing out with no error message that points at the cause.
#[tokio::test(flavor = "multi_thread")]
async fn publisher_and_server_checksum_agree() {
    let cases = [
        (100.0f32, 10.0f32, -200.0f32, 0u8),
        (100.0, 10.0, -200.0, 1),
        (-500.5, 5.2, 800.3, 2),
        (0.0, 150.0, 0.0, 3),
        (1050.0, 20.0, -1050.0, 4),
        (-0.0, 0.0, 0.0, 5),
        (f32::MIN, f32::MAX, 0.5, 6),
        // NaN is a legal f32 on the wire and to_le_bytes is defined for it, so the
        // recipe has to agree on it too.
        (f32::NAN, 1.0, 2.0, 6),
    ];
    for (x, y, z, identity) in cases {
        let element = BattleElementData { x, y, z, identity };
        assert_eq!(
            element.compute_b3sum().to_vec(),
            expected_b3sum(x, y, z, identity).to_vec(),
            "checksum recipes disagree for x={x} y={y} z={z} id={identity}"
        );
    }
}

/// The server's identity filter accepts exactly the u8 values 0..=6 and nothing else,
/// because the publisher can only produce values in that domain while the wire field
/// is a uint32 that can carry far more.
#[tokio::test(flavor = "multi_thread")]
async fn identity_filter_bounds() {
    assert!(battle_server::is_valid_identity(0));
    assert!(battle_server::is_valid_identity(6));
    assert!(!battle_server::is_valid_identity(7));
    assert!(!battle_server::is_valid_identity(u8::MAX));
}

fn hex(bytes: &[u8; 32]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// Pins exact digests, so a change to the recipe is caught even if both crates change
/// together and stay mutually consistent.
///
/// Wire compatibility with clients already in the field is a byte-level claim, and a
/// cross-crate equality test cannot make it: that test passes when both sides are
/// changed in the same way. These values were produced by an independent BLAKE3
/// implementation over the input bytes, not by this codebase, and they cover the four
/// elements the publisher binary sends. If the field order, the float encoding, or the
/// identity width changes, a digest moves and this fails.
#[tokio::test(flavor = "multi_thread")]
async fn checksum_recipe_known_answers() {
    let cases = [
        (
            100.0f32,
            10.0f32,
            -200.0f32,
            battle_publisher::FRIEND_SOLDIER,
            "21d393f835438a3df85ea50c1082a54d3ba44bd4d0a1ae478e42c04028649802",
        ),
        (
            -500.5,
            5.2,
            800.3,
            battle_publisher::FOE_DRONE,
            "83f542bc3042da084c0be32292edcb0d083e12508ddce0f2aee85738bb381eb0",
        ),
        (
            0.0,
            150.0,
            0.0,
            battle_publisher::FRIEND_ARTILLERY,
            "9ccb935213778e9131bce394085e8f8c650d5ede2a3446b648c913dc82fd13e6",
        ),
        (
            1050.0,
            20.0,
            -1050.0,
            battle_publisher::UAP,
            "71fc46cafb5947499ce71230731ded070d9dafa02ab6ccf24aa82d6deba18a80",
        ),
    ];
    for (x, y, z, identity, want) in cases {
        let element = BattleElementData { x, y, z, identity };
        assert_eq!(
            hex(&element.compute_b3sum()),
            want,
            "publisher digest moved for x={x} y={y} z={z} id={identity}"
        );
        // The server's copy has to produce the same byte string, since it is the one
        // that decides whether an incoming element is valid.
        assert_eq!(
            hex(&expected_b3sum(x, y, z, identity)),
            want,
            "server digest moved for x={x} y={y} z={z} id={identity}"
        );
    }
}

/// The digest really is over the coordinates as little-endian f32 plus one identity
/// byte, in that order. The first case above has these input bytes.
#[tokio::test(flavor = "multi_thread")]
async fn checksum_input_encoding_is_documented() {
    // x=100.0, y=10.0, z=-200.0 as LE f32, then identity 1.
    let input: [u8; 13] = [
        0x00, 0x00, 0xc8, 0x42, // 100.0
        0x00, 0x00, 0x20, 0x41, // 10.0
        0x00, 0x00, 0x48, 0xc3, // -200.0
        0x01, // FRIEND_SOLDIER
    ];
    let mut hasher = blake3::Hasher::new();
    hasher.update(&input);
    assert_eq!(
        hex(&element_for(input).compute_b3sum()),
        hasher.finalize().to_hex().to_string()
    );
}

/// Rebuilds the element whose coordinate bytes are `input`, so the assertion above
/// compares the recipe against a literal byte string rather than against itself.
fn element_for(input: [u8; 13]) -> BattleElementData {
    BattleElementData {
        x: f32::from_le_bytes(input[0..4].try_into().unwrap()),
        y: f32::from_le_bytes(input[4..8].try_into().unwrap()),
        z: f32::from_le_bytes(input[8..12].try_into().unwrap()),
        identity: input[12],
    }
}

/// A wrong checksum must classify as `Mismatch`, not `Matched`.
///
/// This is the negative control for the suite. `b3sum()` returns a protobuf `View`, and
/// if comparing a `View` to a byte slice ever held trivially, every `Matched` assertion
/// above would pass for free and the round trip test would prove nothing. Classification
/// is pure logic with no network involved, so a failure points straight at the
/// comparison rather than at a transport timing quirk.
#[tokio::test]
async fn ack_classification_discriminates_wrong_checksum() {
    let element = BattleElementData {
        x: 100.0,
        y: 10.0,
        z: -200.0,
        identity: battle_publisher::FRIEND_SOLDIER,
    };
    let good = element.compute_b3sum();

    // Same length, one bit flipped: a truncation or width bug would still look equal.
    let mut flipped = good;
    flipped[0] ^= 0xff;

    let outcome = classify(&flipped, &good).await;
    assert_eq!(
        outcome,
        AckOutcome::Mismatch,
        "a checksum that differs in one byte must not be reported as matched"
    );

    // The identical value does match, so the case above is not passing merely because
    // the comparison is always false.
    assert_eq!(classify(&good, &good).await, AckOutcome::Matched);

    // A prefix of the right length but zero-filled is also a mismatch, which catches a
    // comparison that only looked at length.
    let zeros = [0u8; 32];
    assert_eq!(classify(&zeros, &good).await, AckOutcome::Mismatch);

    // The default message carries an empty checksum. Comparing it against a real digest
    // has to be a mismatch and not a panic or a false match.
    let empty = BattleElementAck::new();
    let mut rx = queue(empty);
    assert_eq!(
        wait_for_ack(&mut rx, &good, Duration::from_secs(1)).await,
        AckOutcome::Mismatch
    );

    // A queue whose sender was dropped with nothing in it ends the stream. The retry
    // loop treats this as fatal rather than retryable, so it has to be distinguishable
    // from a timeout.
    let (_closed_tx, closed_rx) = mpsc::channel::<BattleElementAck>(1);
    drop(_closed_tx);
    let mut closed_rx = closed_rx;
    assert_eq!(
        wait_for_ack(&mut closed_rx, &good, Duration::from_secs(1)).await,
        AckOutcome::StreamClosed
    );

    // A sender that is still alive but silent is a Timeout, which the retry loop treats
    // as retryable. Holding the sender is the only way to get this state.
    let (live_tx, mut live_rx) = mpsc::channel::<BattleElementAck>(1);
    assert_eq!(
        wait_for_ack(&mut live_rx, &good, Duration::from_millis(200)).await,
        AckOutcome::Timeout
    );
    drop(live_tx);
}

/// Puts one ack in a queue whose sender is dropped, so a read observes the message and
/// then the end of the stream.
fn queue(ack: BattleElementAck) -> mpsc::Receiver<BattleElementAck> {
    // try_send takes &self, so the sender needs no binding as mutable.
    let (tx, rx) = mpsc::channel::<BattleElementAck>(1);
    tx.try_send(ack).expect("queue one ack");
    drop(tx);
    rx
}

/// Classifies an ack carrying `ack_b3sum` against the digest `expected`.
async fn classify(ack_b3sum: &[u8; 32], expected: &[u8; 32]) -> AckOutcome {
    let mut ack = BattleElementAck::new();
    ack.set_b3sum(ack_b3sum);
    let mut rx = queue(ack);
    wait_for_ack(&mut rx, expected, Duration::from_secs(1)).await
}
