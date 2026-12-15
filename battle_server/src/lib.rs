//! Shared halves of the battle server: the generated stubs, the service, and the
//! TLS setup.
//!
//! This is a library as well as a binary so an integration test can start a real
//! server on a loopback port and drive it with a real client. `main.rs` is only
//! argument reading and startup.

use std::sync::Arc;

use grpc::credentials::ServerCredentials;
use grpc_rustls::Identity;
use grpc_rustls::StaticProvider;
use grpc_rustls::server::RustlsServerCredentials;
use grpc_rustls::server::ServerTlsConfig;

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
use pb::battle_stream_server::BattleStream;
use pb::battle_stream_server::BattleStreamServer;

// Identity constants. The wire field is uint32; the valid domain is the u8 range
// named here, and the server rejects anything outside it.
const UAP: u8 = 0;
const FRIEND_SOLDIER: u8 = 1;
const FOE_SOLDIER: u8 = 2;
const FRIEND_ARTILLERY: u8 = 3;
const FOE_ARTILLERY: u8 = 4;
const FRIEND_DRONE: u8 = 5;
const FOE_DRONE: u8 = 6;

/// True for every identity this deployment recognises. Equivalent to `id <=
/// FOE_DRONE`, and written as a range so that a new identity has to be added
/// deliberately rather than silently falling inside a list of names.
pub fn is_valid_identity(id: u8) -> bool {
    id <= FOE_DRONE
}

// The intermediate constants document the wire domain without being read at
// runtime; the bounds above are what the filter actually uses.
const _: u8 = UAP;
const _: u8 = FRIEND_SOLDIER;
const _: u8 = FOE_SOLDIER;
const _: u8 = FRIEND_ARTILLERY;
const _: u8 = FOE_ARTILLERY;
const _: u8 = FRIEND_DRONE;

/// Recomputes the checksum an element should carry: BLAKE3 over the three
/// coordinates as little-endian f32 followed by the identity as a single byte.
///
/// The publisher uses the same recipe, and the one-byte identity encoding is part
/// of the contract: it hashes the narrowed `u8`, not the `uint32` wire value, so
/// changing it here breaks every client already in the field. `tests/checksum.rs`
/// pins a known-answer vector so a change fails loudly instead of silently
/// splitting the two binaries.
pub fn expected_b3sum(x: f32, y: f32, z: f32, identity: u8) -> [u8; 32] {
    let mut hasher = blake3::Hasher::new();
    hasher.update(&x.to_le_bytes());
    hasher.update(&y.to_le_bytes());
    hasher.update(&z.to_le_bytes());
    hasher.update(&[identity]);
    *hasher.finalize().as_bytes()
}

/// True when `claimed` is the digest the recipe produces for these fields.
///
/// Split out from the handler so the comparison is observable in a unit test: the
/// handler always acks and only prints on validity, so a comparison that silently
/// always returned the same answer would not show up in a round trip test.
pub fn element_is_valid(x: f32, y: f32, z: f32, identity: u8, claimed: &[u8]) -> bool {
    expected_b3sum(x, y, z, identity).as_slice() == claimed
}

// ===== gRPC Service =====
#[derive(Debug, Default)]
pub struct BattleService;

#[grpc::async_trait]
impl BattleStream for BattleService {
    /// Bidi handler. `recv` yields owned messages; `send` borrows one and copies it
    /// into the wire buffer.
    ///
    /// Both stream methods are documented as not cancellation safe, so this handler
    /// awaits every call to completion and never races one against a future that
    /// could abandon it mid-poll. Abandoning a `recv` or `send` is not merely
    /// inefficient, it can drop a message from the stream. The connection driver
    /// polls this future to completion, so the only way an in-flight await ends
    /// early is the connection itself going away, which ends the call regardless.
    async fn stream_elements(
        &self,
        mut requests: grpc_protobuf::server::GrpcStreamingRequest<BattleElement>,
        mut responses: grpc_protobuf::server::GrpcStreamingResponse<'_, BattleElementAck>,
    ) -> grpc_protobuf::ServerStatus {
        // A `None` ends the request stream and the handler; an `Err` is a stream
        // level failure, which ends the call the same way. There is no
        // `From<StreamError> for ServerStatusError` at this rev, so the error cannot
        // be propagated with `?` and has to be turned into a stop here.
        while let Some(element) = requests.recv().await {
            let Ok(element) = element else {
                break;
            };

            // The wire field is uint32, but identities are u8. Anything that does not
            // narrow, or that narrows to an unrecognised value, is skipped without an
            // ack, which is what makes the publisher time out on it.
            let Ok(identity) = u8::try_from(element.identity()) else {
                continue;
            };
            if !is_valid_identity(identity) {
                continue;
            }

            let valid = element_is_valid(
                element.x(),
                element.y(),
                element.z(),
                identity,
                element.b3sum(),
            );
            if valid {
                println!("BattleElement is valid. We should broadcast it to web ui.");
            }

            // Echo the element's own fields and the checksum the client sent, valid or
            // not. The client is the one that decides whether the round trip is good,
            // so a corrected checksum here would defeat that.
            let mut ack = BattleElementAck::new();
            ack.set_x(element.x());
            ack.set_y(element.y());
            ack.set_z(element.z());
            ack.set_identity(element.identity());
            ack.set_b3sum(element.b3sum().to_vec());
            responses.send(&ack).await.map_err(|_| {
                grpc_protobuf::ServerStatusError::new(
                    grpc_protobuf::StatusCodeError::Internal,
                    "send failed",
                )
            })?;
        }
        Ok(())
    }
}

/// Wraps a bound std listener in the service and returns the server plus the
/// listener, ready to be driven by `Server::serve`.
///
/// Split out from `main` so a test can bind port 0 and learn the ephemeral port
/// before serving.
pub fn build_server(
    socket: std::net::TcpListener,
    credentials: Arc<dyn ServerCredentials>,
) -> Result<(grpc::server::Server, grpc::server::Http2Listener), Box<dyn std::error::Error>> {
    let listener =
        grpc::server::Http2Listener::tcp(socket, credentials, grpc_tokio::runtime())?.build();
    let server = grpc::server::Server::builder()
        .add_service(BattleStreamServer::new(BattleService))
        .build();
    Ok((server, listener))
}

/// Installs the rustls crypto provider.
///
/// `grpc-rustls` reads `CryptoProvider::get_default()` from its credential
/// constructors and fails when nothing is installed, and the workspace resolves
/// rustls without default features, so no provider arrives on its own. `ring` is
/// chosen over `aws-lc-rs` because the latter needs precompiled platform assembly
/// and has no riscv64 backend. The deprecation attribute is required because rustls
/// 0.23 deprecated `default_provider` for ring's lack of post-quantum key exchange,
/// which is not a constraint on this board.
///
/// Idempotent, which matters for tests: `install_default` only fails when a provider
/// is already set, and that failure is deliberately ignored rather than treated as
/// fatal, since an already-installed provider is the desired end state.
#[allow(deprecated)]
pub fn install_crypto_provider() {
    let _ = rustls::crypto::ring::default_provider().install_default();
}

/// Builds server credentials from a PEM chain and key.
///
/// Application code never constructs a `rustls::ServerConfig`; handing over the PEM
/// bytes is the whole interface, and ALPN `h2` is set inside the library.
pub fn server_credentials(
    cert_pem: Vec<u8>,
    key_pem: Vec<u8>,
) -> Result<Arc<dyn ServerCredentials>, String> {
    let identity = Identity::from_pem(cert_pem, key_pem);
    // An empty identity list is rejected with "need at least one server identity",
    // so an unreadable certificate surfaces here with a message rather than as a
    // handshake failure on the first client.
    let config = ServerTlsConfig::new(StaticProvider::new(vec![identity]));
    RustlsServerCredentials::new(config).map(|c| Arc::new(c) as Arc<dyn ServerCredentials>)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The validity check has to be a real comparison: an always-true or always-false
    /// version would leave the round trip test above still passing, because the server
    /// acks either way and only prints on validity.
    #[test]
    fn validity_accepts_only_the_exact_digest() {
        let digest = expected_b3sum(100.0, 10.0, -200.0, 1);
        assert!(element_is_valid(100.0, 10.0, -200.0, 1, &digest));

        // One bit flipped.
        let mut flipped = digest;
        flipped[7] ^= 0x01;
        assert!(!element_is_valid(100.0, 10.0, -200.0, 1, &flipped));

        // Right digest, wrong identity, so the identity byte really is part of the input.
        assert!(!element_is_valid(100.0, 10.0, -200.0, 2, &digest));

        // Right digest, wrong coordinate, which catches a recipe that ignored a field.
        assert!(!element_is_valid(100.5, 10.0, -200.0, 1, &digest));

        // Empty and short checksums are not accidentally equal to a 32-byte digest.
        assert!(!element_is_valid(100.0, 10.0, -200.0, 1, &[]));
        assert!(!element_is_valid(100.0, 10.0, -200.0, 1, &digest[..31]));

        // Coordinates are hashed as f32, so an f64-precision difference in the input
        // does not matter but a distinct f32 does. -0.0 and 0.0 have different bit
        // patterns and therefore different digests; the recipe is over bytes, not
        // mathematical values, and that is what a peer implementing this contract sees.
        assert_ne!(
            expected_b3sum(0.0, 1.0, 2.0, 0),
            expected_b3sum(-0.0, 1.0, 2.0, 0)
        );
    }

    /// The digest is 32 bytes, matching the `bytes` field the wire contract uses, and
    /// it is stable across calls so a repeated publish is comparable.
    #[test]
    fn digest_is_32_bytes_and_deterministic() {
        let a = expected_b3sum(1.5, -2.25, 3.0, 6);
        let b = expected_b3sum(1.5, -2.25, 3.0, 6);
        assert_eq!(a, b);
        assert_eq!(a.len(), 32);
    }
}
