//! Shared, type-nameable halves of the publisher: the wire contract and the
//! ack-classification logic.
//!
//! This is a library as well as a binary so `battle_server`'s tests can depend on
//! it and assert that the publisher's checksum recipe and the server's are still the
//! same function. That agreement is the whole protocol: if the two drift apart, each
//! binary rejects every element from the other and every publish times out, which is
//! a silent failure in the field and a one-line failure in a test.
//!
//! The bidirectional call itself stays in `main.rs`, because the stream types the
//! generated builder resolves to are generic over the channel's opaque send/recv
//! stream types and cannot be named here.

use std::sync::Arc;
use std::time::Duration;

use grpc::client::Channel;
use grpc::credentials::ChannelCredentials;
use grpc_rustls::RootCertificates;
use grpc_rustls::StaticProvider;
use grpc_rustls::client::ClientTlsConfig;
use grpc_rustls::client::RustlsChannelCredentials;
use tokio::sync::mpsc;

// The committed stubs are included rather than regenerated at build time, so no protoc
// is needed to compile this crate. The path resolves against this crate's manifest
// directory, which is why it reaches up one level.
//
// The inner allow is here because the gencode trips clippy lints that must not be fixed
// by editing: the stubs have to stay byte-identical to what the pinned generator emits.
//
// Do not add rustfmt attributes, and do not run bare `rustfmt` on generated/battle.
// `cargo fmt` cannot see through `include!`, so it leaves the stubs alone; rustfmt
// invoked on the files directly rewrites hundreds of lines, because it wraps at 100
// columns and the generator does not.
pub mod pb {
    #![allow(clippy::all)]

    grpc::include_generated_proto!("../generated/battle", "battle");
}

use pb::BattleElement;
use pb::BattleElementAck;

// Identity constants (must match the server).
pub const UAP: u8 = 0;
pub const FRIEND_SOLDIER: u8 = 1;
pub const FOE_SOLDIER: u8 = 2;
pub const FRIEND_ARTILLERY: u8 = 3;
pub const FOE_ARTILLERY: u8 = 4;
pub const FRIEND_DRONE: u8 = 5;
pub const FOE_DRONE: u8 = 6;

/// Default host the publisher dials, which is also the name its TLS certificate has
/// to carry, since the channel target supplies the verification name.
pub const BATTLE_HOST_DEFAULT: &str = "127.0.0.1";

#[derive(Debug, Clone)]
pub struct BattleElementData {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub identity: u8,
}

impl BattleElementData {
    /// BLAKE3 over the three coordinates as little-endian f32 followed by the
    /// identity as one byte. This is the peer of the server's `expected_b3sum` and
    /// has to stay identical to it; the one-byte identity encoding, not the uint32
    /// wire width, is what both sides agree on.
    pub fn compute_b3sum(&self) -> [u8; 32] {
        let mut hasher = blake3::Hasher::new();
        hasher.update(&self.x.to_le_bytes());
        hasher.update(&self.y.to_le_bytes());
        hasher.update(&self.z.to_le_bytes());
        hasher.update(&[self.identity]);
        *hasher.finalize().as_bytes()
    }

    /// Builds the wire message. There are no public struct fields on the generated
    /// type, so construction goes through `new` and setters, and `identity` widens
    /// from the u8 domain to the uint32 field.
    pub fn to_proto(&self) -> BattleElement {
        let mut element = BattleElement::new();
        element.set_x(self.x);
        element.set_y(self.y);
        element.set_z(self.z);
        element.set_identity(u32::from(self.identity));
        // set_b3sum takes impl IntoProxied<ProtoBytes>, which is implemented for
        // &[u8; N] and Vec<u8> but not for an array by value, so the checksum is
        // borrowed from a local.
        let b3sum = self.compute_b3sum();
        element.set_b3sum(&b3sum);
        element
    }
}

/// What came back for one published element.
#[derive(Debug, PartialEq, Eq)]
pub enum AckOutcome {
    Matched,
    Mismatch,
    StreamClosed,
    Timeout,
}

/// Waits for one ack whose checksum is `expected`, giving up after `timeout`.
///
/// Reads from a local queue rather than the call itself, which is what makes the
/// deadline work: `GrpcStreamingResponse::recv` is documented as not cancellation
/// safe, so racing it against a timer could discard a message. A channel `recv` is
/// cancellation safe, so the timeout is applied there instead and an abandoned wait
/// loses nothing.
pub async fn wait_for_ack(
    acks: &mut mpsc::Receiver<BattleElementAck>,
    expected: &[u8; 32],
    timeout: Duration,
) -> AckOutcome {
    match tokio::time::timeout(timeout, acks.recv()).await {
        Ok(Some(ack)) => {
            // The server echoes the checksum it received rather than the one it
            // computed, so this comparison is what proves the round trip carried the
            // value intact. A third-party server could echo anything.
            if ack.b3sum() == expected.as_slice() {
                AckOutcome::Matched
            } else {
                AckOutcome::Mismatch
            }
        }
        // The drain task only ends after the call's final status, so `None` means the
        // server ended the response stream.
        Ok(None) => AckOutcome::StreamClosed,
        Err(_) => AckOutcome::Timeout,
    }
}

/// Formats a call status for the log line.
pub fn render_status(status: &grpc_protobuf::Status) -> String {
    match status {
        Ok(()) => "Ok".to_string(),
        Err(e) => format!("{:?}: {}", e.code(), e.message()),
    }
}

/// Installs the rustls crypto provider, same reasoning as in the server binary:
/// `grpc-rustls` reads the process default and fails when nothing is installed, and
/// `ring` is the provider that builds on riscv64.
#[allow(deprecated)]
pub fn install_crypto_provider() {
    let _ = rustls::crypto::ring::default_provider().install_default();
}

/// Builds client credentials that trust only the certificates in `ca_pem`.
///
/// Takes bytes rather than a path so a test can mint a throwaway chain instead of
/// reading a file the repository does not carry.
pub fn channel_credentials_from_pem(
    ca_pem: Vec<u8>,
) -> Result<Arc<dyn ChannelCredentials>, String> {
    RustlsChannelCredentials::new(
        ClientTlsConfig::new().with_root_certificates_provider(StaticProvider::new(
            RootCertificates::from_pem(ca_pem),
        )),
    )
    .map(|c| Arc::new(c) as Arc<dyn ChannelCredentials>)
}

/// Builds client credentials that trust only the PEM file at `cert_path`.
pub fn channel_credentials(cert_path: &str) -> Result<Arc<dyn ChannelCredentials>, String> {
    let ca_pem = std::fs::read(cert_path).map_err(|e| format!("{cert_path}: {e}"))?;
    channel_credentials_from_pem(ca_pem)
}

/// Opens a lazy TLS channel to `host:port`.
///
/// `Channel::builder` does not connect; the channel dials on the first call, so a
/// failed dial surfaces at the first RPC rather than here.
///
/// The target carries a `dns:///` scheme because the resolver registry is keyed by
/// scheme and a bare `host:port` has none. There is no `domain_name` setter at this
/// rev: SNI and the name the certificate is verified against both come from the
/// channel authority, which defaults to the target's authority, so putting `host` in
/// the target is what makes `BATTLE_HOST` the verified name.
/// `ChannelBuilder::authority` is the override for when the reachable host and the
/// certificate name differ.
pub fn build_channel(host: &str, port: &str, credentials: Arc<dyn ChannelCredentials>) -> Channel {
    Channel::builder(
        format!("dns:///{host}:{port}"),
        credentials,
        grpc_tokio::runtime(),
    )
    .build()
}
