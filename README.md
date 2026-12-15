# ea_battle_tonic

A gRPC demonstration of a streaming game-state feed over TLS. A server accepts a bidirectional
stream of battle elements, verifies each one's BLAKE3 checksum against its coordinates and
identity, and echoes it back as an acknowledgement. A publisher generates elements and streams
them.

The protocol is defined in `proto/battle/battle.proto`:

```proto
service BattleStream {
  rpc StreamElements(stream BattleElement) returns (stream BattleElementAck);
}
```

`BattleElement` carries `x`, `y`, `z`, an `identity`, and `b3sum`. The checksum is computed over
the coordinate and identity fields, so the server can reject a tampered or corrupt update.

## Build

Requires a protocol compiler for code generation.

```sh
# Fedora
sudo dnf5 install protobuf-compiler

cargo build --release
```

This produces `target/release/battle_server` and `target/release/battle_publisher`.

## Running

Both programs read their TLS material and endpoints from the environment, so nothing about a
particular deployment is compiled in.

Server:

| Variable | Default | Meaning |
|---|---|---|
| `BATTLE_TLS_CERT` | `fullchain.pem` | PEM certificate chain, possibly a CA bundle |
| `BATTLE_TLS_KEY` | `private.key` | PEM private key |
| `BATTLE_LISTEN` | `0.0.0.0:3777` | Bind address |
| `BATTLE_PUBLIC_HOST` | bind address | Hostname used only in the startup message |

Publisher:

| Variable | Default | Meaning |
|---|---|---|
| `BATTLE_HOST` | `127.0.0.1` | Server host; also the TLS SNI and verification name |
| `BATTLE_PORT` | `3777` | Server port |
| `BATTLE_TLS_CERT` | `fullchain.pem` | CA certificate trusted for the server |

A self-signed loopback pair is enough to see it work:

```sh
openssl req -x509 -newkey rsa:2048 -nodes -days 1 \
  -keyout private.key -out fullchain.pem -subj "/CN=127.0.0.1" \
  -addext "subjectAltName=IP:127.0.0.1"

./target/release/battle_server &
./target/release/battle_publisher
```

Connecting by IP means the certificate needs an IP subject alternative name, because the
publisher verifies against `BATTLE_HOST`.

## Structure

| Path | Role |
|---|---|
| `proto/battle/battle.proto` | Service and message definitions |
| `battle_server/` | Hyper and tonic server, checksum verification, per-connection certificate capture |
| `battle_publisher/` | Client that generates elements and streams them |
| `*/build.rs` | Invokes `tonic-prost-build` on the shared proto |

The server does not use tonic's own `Server`. It builds the route set with `Routes::prepare()`,
then drives hyper's HTTP/2 builder directly, wrapping each accepted connection in a
`TlsAcceptor`. The reason is visible in `ConnInfo`: `accept_with` captures the peer
certificates, which tonic's transport does not expose, so the implementation keeps the raw
hyper path to reach them.

## Modernisation notes

- The original workspace pointed `tonic`, `tonic-prost`, `tonic-web`, `tonic-health`,
  `tonic-reflection`, `tonic-types`, and `tonic-prost-build` at local paths under a checkout
  that no longer exists. Those are now crates.io versions 0.14, which matches the existing
  `prost` 0.14 requirement.
- `ServerConfig::builder()` is deprecated in rustls 0.23.49. The server now calls
  `builder_with_provider` with the ring provider and `with_safe_default_protocol_versions`,
  which is what the deprecated entry point did internally. The ring provider function is itself
  deprecated in 0.23.49, because ring lacks post-quantum key exchange, so that one call is
  allowed locally with a comment. Switching to the aws-lc-rs provider would clear it but would
  also replace the `tls-ring` choice the manifests make explicitly.
- TLS certificate paths and the server hostname were environment-driven rather than hardcoded.
- Removed imports that were no longer used: `tonic::transport::Server` and `blake3::Hasher` on
  the server (the latter is referenced by full path at its use site), and
  `battle_stream_client::BattleStreamClient`, `tokio_stream::StreamExt`,
  `tonic::IntoStreamingRequest`, `Uri`, and `Endpoint` on the publisher.
- The publisher builds its endpoint at runtime, so it uses `Channel::from_shared` instead of
  `Channel::from_static`, which requires a `&'static str`.

## Implementation state

- The manifests carry tonic's example feature scaffold: a `full` feature that enables roughly
  23 optional dependencies, and `default = ["full"]`. Most of those are not reachable from
  this trimmed source, which is why the build reports many unused dependency warnings. The
  feature machinery is left in place rather than pruned, since the intent was to keep optional
  server capabilities available.
- Identity constants `UAP`, `FRIEND_SOLDIER`, `FOE_SOLDIER`, `FRIEND_ARTILLERY`,
  `FOE_ARTILLERY`, and `FRIEND_DRONE` are defined but unused. The publisher sets identity from
  its own generator instead of referencing them.
- `ConnInfo` is attached as a hyper extension but its `addr` and `certificates` fields are
  never read, so the peer certificate capture has no consumer yet.
- The server's accept path calls `unwrap()` on the TLS handshake, so a failed handshake
  panics inside its task rather than being logged.
- Not tested beyond compiling. No test suite is included.
