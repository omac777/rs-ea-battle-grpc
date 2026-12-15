# Migrating ea_battle from tonic to the official grpc/grpc-rust stack

This document records why the project moved, what it pins, how the pin gets you a working server,
and how code generation is invoked. The tonic-based baseline is preserved as commit `9c74609`
("Baseline: tonic 0.14 implementation before the grpc-rust port"), so any step here can be
compared against or reverted to that state.

## Why the published crates are not enough

The blocker is one line in the published `grpc` crate.

`grpc` 0.9.0, which is the newest published version on crates.io, declares its server module as
crate-private in `grpc/src/lib.rs`:

```rust
pub mod attributes;
pub mod client;
pub mod core;
pub mod credentials;
pub mod metadata;
pub(crate) mod inmemory;
pub(crate) mod server;   // <-- not reachable from outside the crate
mod macros;
mod rt;                  // <-- also private, so the runtime types cannot be named
```

At the pinned git revision the same lines are public:

```rust
pub mod attributes;
pub mod client;
pub mod core;
pub mod credentials;
pub mod metadata;
pub mod rt;
pub mod server;
```

A server cannot be built against the published `grpc` at all: `grpc::server::Server`,
`Server::builder`, `add_service`, `serve`, and the `Http2Listener` used by the TCP transport are
all behind that `pub(crate)`. This is not a missing feature flag and not a misconfigured path, it
is module visibility in the released source. The same holds for the protobuf layer: published
`grpc-protobuf` 0.9.0 has only `mod client;` in its `lib.rs`, with no server module, so
`BidiStreamingMethod`, `GrpcStreamingRequest`, `GrpcStreamingResponse`, `ServerStatus`, and
`ServerStatusError` do not exist there either.

Two further gaps make the published set unusable rather than merely incomplete:

- **The published codegen plugin emits tonic for servers.** In
  `protoc-gen-rust-grpc` 0.9.0, the generator's `GenerateServer` path expands a template that
  begins `use tonic::codegen::*;` and builds a `*Server<T>` out of tonic types. Only the client
  half of 0.9 targets the official runtime. Generating stubs with the published plugin therefore
  buys you an official-API client and a tonic-API server that needs tonic and prost installed and
  cannot use the `grpc` crate at all.
- **The support crates this project needs were never published.** At the time of writing,
  crates.io has `grpc`, `grpc-protobuf`, `grpc-protobuf-build`, and `protoc-gen-rust-grpc` at
  0.9.0 (plus 0.9.0 alpha tags), and nothing newer. `grpc-tokio`, which supplies the
  `grpc::rt::GrpcRuntime` every channel and every listener requires, has no crates.io entry. The
  same is true of `grpc-rustls`, which is where the rustls credential types live, and of the
  0.10-generation `protoc-gen-grpc-rust` plugin. A server that talks TLS over a Tokio runtime
  needs all four, so git dependencies are unavoidable.

A client-only port could have stayed on published 0.9. This project is a server plus a client, so
it cannot.

## The pin

Everything comes from one commit of `grpc/grpc-rust`, pinned by full SHA so a rebuild years from
now resolves the same tree:

```
rev = 3d2e6089164e9e0e198107b40d4ccf77c2b84cb1
```

That commit is on `master` and is titled "grpc/client: Add channel idleness functionality (#3084)".
Every crate in that workspace reports version `0.10.0`. `master` moves and the API is explicitly
unstable (there is a `// TODO: Revisit the serve and accept error API ... before GA.` on
`Server::serve` in the tree), which is why the pin is a rev and not a branch.

| Crate | Source at this pin | Role |
|---|---|---|
| `grpc` | git rev, 0.10.0 | Core client and server runtime, `Server::builder`, `Http2Listener`, credentials traits. |
| `grpc-protobuf` | git rev, 0.10.0 | Protobuf-over-gRPC layer: the generated service traits, `GrpcStreamingRequest` / `GrpcStreamingResponse`, `ServerStatus`. |
| `grpc-tokio` | git rev, 0.10.0, `publish = false` | Supplies `grpc_tokio::runtime()`, the `GrpcRuntime` required by channels and listeners. |
| `grpc-rustls` | git rev, 0.10.0, `publish = false` | rustls-backed `RustlsServerCredentials` and `RustlsChannelCredentials`, plus `Identity` and `RootCertificates`. |
| `grpc-protobuf-build` | git rev, 0.10.0 | `CodeGen`, used by `tools/codegen/build.rs` to regenerate the stubs. |
| `protoc-gen-grpc-rust` | git rev, 0.10.0, `publish = false` | The C++ protoc plugin that writes the `_grpc.pb.rs` service file. Pulled in as a build dependency of `grpc-protobuf-build` unless default features are off. |
| `protobuf` | crates.io, `4.36.2-release` | Message runtime. The pinned workspace's own `[workspace.dependencies]` pins exactly this. |

The `protobuf` pin needs care. The published versions carry a `-release` suffix, which Cargo treats
as a SemVer pre-release, so a caret range like `protobuf = "4"` matches nothing. It has to be an
exact pin, and it has to match what `grpc-protobuf` at this rev expects, which is 4.36.x. A
mismatch produces either a resolution failure that reads like "this version does not exist" or two
copies of the protobuf runtime in one binary.

Also expected rather than alarming: `tonic` still appears in the lockfile. The pinned `grpc` crate
depends on `tonic` with the `codegen` and `h2` features for part of its own client transport. That
is upstream's internal choice, not a leftover of the old implementation.

### Crypto provider

`grpc-rustls` builds rustls without default features, and rustls has no crypto provider unless one
is selected. Both `RustlsServerCredentials::new` and `RustlsChannelCredentials::new` read
`CryptoProvider::get_default()` and fail with

```
No crypto provider installed. Enable `tls-aws-lc` feature in rustls or install one manually.
```

if nothing is installed. Upstream's own examples use `aws_lc_rs`; this project uses `ring` because
aws-lc-rs wants precompiled platform assembly and the target is riscv64. So the binary must enable
a provider feature and install it before building credentials, in each process:

```rust
let _ = rustls::crypto::ring::default_provider().install_default();
```

`install_default` only succeeds once per process, which is why the result is discarded.

### rustls API names worth knowing before you grep

- The server credential type is `RustlsServerCredentials` and the client one is
  `RustlsChannelCredentials`. Neither is named `...ClientCredentials`, and the "Credentials"
  spelling is correct at this pin. The misspelled variants (`RustlsChannelCredendials`, and a
  `credentials::rustls` module) exist in the published 0.9 sources only, so grepping for them in
  the pinned tree finds nothing.
- `Identity` and `RootCertificates` are at the `grpc_rustls` crate root, not under `client` or
  `server`. The config structs, `ServerTlsConfig` and `ClientTlsConfig`, are under those modules.
- `Provider` is a sealed trait. Use the provided aliases `StaticProvider`, `StaticIdentityProvider`,
  and `StaticRootCertificatesProvider`; you cannot implement it yourself.
- `grpc::credentials::ServerCredentials::accept` takes a private token, so a custom credentials
  type is not implementable downstream. Use the ones `grpc-rustls` provides.

## How codegen is invoked

The toolchain is a matched pair: `protoc` 36.2 and `protoc-gen-grpc-rust` 0.10.0. The plugin builds
protoc and itself from C++ during a Cargo build, which needs CMake 3.14 or newer and a C++17
compiler, and fetches abseil-cpp and protobuf sources from GitHub as part of that build. On this
RISC-V board that is a multi-minute compile, so the tree avoids it rather than repeating it.

Two paths exist in this repo, both targeting the same output directory, `generated/battle/`.

### Path A, the build-only crate (preferred)

`tools/codegen` is a separate package with an empty `[workspace]` table in its own manifest, which
detaches it from the root workspace. Its build script calls the same entry point upstream examples
use:

```rust
grpc_protobuf_build::CodeGen::new()
    .output_dir(root.join("generated/battle"))
    .input("battle.proto")
    .include(proto_dir)
    .should_format_code(true)
    .compile()
    .unwrap();
```

```sh
cargo build --manifest-path tools/codegen/Cargo.toml
```

`CodeGen` locates its binaries in this order: `CodeGen::prebuilt_binaries()` if the caller set it,
then `$GRPC_RUST_PROTOC_DIR`, then `PATH`. The manifest declares
`grpc-protobuf-build` with `default-features = false`, and since that crate's default feature is
`build-plugin`, turning defaults off drops the `protoc-gen-grpc-rust` dependency entirely. No C++
is compiled. Detaching from the root workspace matters for the same reason: without it, a plain
`cargo build` of the two binaries would resolve `protoc-gen-grpc-rust` as a workspace build
dependency and start a C++ compile on every clean checkout.

`CodeGen` runs the pure-Rust `protobuf-codegen` plugin for messages and the C++ plugin for the
service, then formats both with prettyplease. That last step is why the committed files are
byte-reproducible: re-running codegen on an unchanged proto produces no diff.

### Path B, protoc directly

`scripts/regenerate-grpc-stubs.sh` invokes the pair by hand, which is what upstream's plugin README
documents:

```sh
protoc \
  --plugin=protoc-gen-grpc-rust="$PLUGIN" \
  -I proto/battle \
  --rust_out="$OUT" \
  --rust_opt=experimental-codegen=enabled,kernel=upb \
  --rust_opt=crate_mapping="$OUT/crate_mapping.txt" \
  --grpc-rust_out="$OUT" \
  --grpc-rust_opt=crate_mapping="$OUT/crate_mapping.txt" \
  battle.proto
```

Two details that cost time if guessed:

- The generator flag is `--grpc-rust_out`, matching the binary name `protoc-gen-grpc-rust`. It is
  not `--rust-grpc_out`.
- `kernel=upb` in `--rust_opt` is required by the protobuf 4.36 message codegen.

The script resolves `$PLUGIN` and `$PROTOC` from `$GRPC_RUST_PROTOC_DIR`, defaulting to
`~/.local/lib/grpc-rust-protoc-sam/bin`, and fails early with the missing path if either is not
executable. To build that pair yourself:

```sh
git clone https://github.com/grpc/grpc-rust "$SCRATCH/repo"
cd "$SCRATCH/repo"
cargo build -p protoc-gen-grpc-rust --release
# binaries land under target/release/build/protoc-gen-grpc-rust/*/out/install/bin
```

Setting `PROTOC_GEN_GRPC_RUST_NO_BUILD=1` skips that C++ build when you only want the plugin
binary path resolved some other way. Note the name: the pinned tree uses
`PROTOC_GEN_GRPC_RUST_NO_BUILD`, while published 0.9 reads `PROTOC_GEN_RUST_GRPC_NO_BUILD`. The
variables are not interchangeable, and exporting the wrong one is silent.

### Committed output

`generated/battle/` holds three files, which are checked in rather than generated per build:

| File | Contents |
|---|---|
| `battle.u.pb.rs` | Message types with the protobuf proxy API: `BattleElement`, `BattleElementView<'msg>`, `BattleElementMut<'msg>`, and the same trio for `BattleElementAck`. |
| `battle_grpc.pb.rs` | `battle_stream_client::BattleStreamClient` and `battle_stream_server::{BattleStream, BattleStreamServer}`. |
| `generated.rs` | Ties the message file to a module, re-exports it, and embeds the file descriptor for reflection-style runtime use. |

That is the upstream idiom: the grpc-rust examples tree commits `examples/generated/` and only
regenerates it when `GRPC_RUST_REGENERATE_PROTO` is set. A routine `cargo build` here needs no
protoc at all.

One naming trap: crates.io's 0.9 plugin is published as `protoc-gen-rust-grpc`, with the words
swapped relative to the repository directory and the binary name `protoc-gen-grpc-rust`. If a
dependency line or a PATH lookup mixes them up, the failure looks like a missing feature rather
than a typo.

## What changes in the code

The proto file is untouched. The generated module names survive: `battle_stream_client`,
`battle_stream_server`, `BattleStreamClient`, `BattleStream`, `BattleStreamServer`. The shapes
underneath do not survive.

### Server

Before (tonic): hand-rolled transport. `Routes::new(BattleStreamServer::new(server)).prepare()`,
a `hyper::server::conn::http2::Builder`, a `TcpListener` accept loop, a `tokio_rustls::TlsAcceptor`
per connection, and a tower `ServiceBuilder` that attaches a `ConnInfo` extension.

After (grpc-rust): the crate owns the transport.

```rust
grpc::server::Server::builder()
    .add_service(BattleStreamServer::new(service))
    .build()
    .serve(listener)
    .await
```

with the listener built from the credential Arc and the Tokio runtime:

```rust
let listener = grpc::server::Http2Listener::tcp(
    std_net_listener,
    Arc::new(RustlsServerCredentials::new(server_tls_config)?),
    grpc_tokio::runtime(),
)?.build();
```

`Http2Listener::tcp` takes `std::net::TcpListener` (not a `tokio::net::TcpListener`) and returns a
builder, so the accept loop, the HTTP/2 framing, and the TLS wrapping all disappear from
`main.rs`. `serve` returns once the listener fails to accept, and the server sends GOAWAY and
drains in-flight RPCs before returning.

The service method changes from

```rust
async fn stream_elements(
    &self,
    request: Request<Streaming<BattleElement>>,
) -> Result<Response<Self::StreamElementsStream>, Status>
```

to

```rust
async fn stream_elements(
    &self,
    request: grpc_protobuf::server::GrpcStreamingRequest<BattleElement>,
    responses: grpc_protobuf::server::GrpcStreamingResponse<'_, BattleElementAck>,
) -> grpc_protobuf::ServerStatus
```

There is no associated stream type to name, no channel-plus-`ReceiverStream` to build, and no
`Response` to wrap. Reading and writing happen on the two arguments:

| tonic | grpc-rust at this pin |
|---|---|
| `in_stream.message().await` -> `Result<Option<T>, Status>` | `request.recv().await` -> `Option<Result<T, StreamError>>` |
| `tx.send(Ok(ack)).await` | `responses.send(view).await` -> `Result<(), StreamEnded>` |
| `Ok(Response::new(stream))` | `Ok(())` |
| `Err(Status::new(Code::Unimplemented, "..."))` | `Err(ServerStatusError::new(StatusCodeError::Unimplemented, "..."))` |

`ServerStatus` is an alias for `Result<(), ServerStatusError>`. Messages are read through view
accessors (`request.x()`, `request.identity()`, `request.b3sum()`) and built either with the
`proto!` macro or with setters (`set_x`, `set_identity`, `set_b3sum`) on the owned type, because
`protobuf` uses proxy types rather than plain public fields.

### Publisher

`Channel::from_shared(...).tls_config(...).connect()` becomes a builder that takes the target, the
credentials, and the runtime together:

```rust
let channel = Channel::builder(
    format!("dns:///{host}:{port}"),
    Arc::new(RustlsChannelCredentials::new(client_tls_config)?),
    grpc_tokio::runtime(),
).build();
let mut client = BattleStreamClient::new(channel);
let (mut tx, mut rx) = client.stream_elements().await;
```

The call returns a send half and a receive half as a tuple rather than a single response object.
`tx.send(view).await` pushes a request, dropping `tx` performs the half-close, and
`rx.recv().await` yields `Option<BattleElementAck>` with `rx.status().await` for the final status.

The old `ClientTlsConfig::domain_name(&host)` has no direct replacement. TLS server-name
verification is driven by the channel's authority, which defaults to the target string. If a
deployment connects to an IP or a host that differs from the certificate's subject alternative
name, the authority has to be set deliberately with `ChannelBuilder::authority(..)`.

### Behaviour that moves into the library

- **ALPN.** The tonic server set `tls_server_config.alpn_protocols = vec![b"h2"]` by hand.
  `grpc-rustls` does this internally: the server config sets `h2` and the client rejects a
  connection that did not negotiate it ("Server did not negotiate ALPN (h2 required)"). No
  application-side ALPN code remains.
- **Protocol versions.** `grpc-rustls` pins itself to TLS 1.3 and TLS 1.2 and filters the provider
  down to TLS 1.3 suites plus the five ECDHE AEAD suites for 1.2, returning an error if nothing
  survives. The old explicit `tls12` feature selection is now enforced by the library instead of
  requested by the binary.
- **Peer certificate capture.** The tonic code used `accept_with` to collect the peer certificates
  into `ConnInfo`. At this pin there is no public way to reach them: `grpc` has no request
  extensions concept and no peer-certificate accessor on the server path. The `ConnInfo` struct and
  its tower extension should go away rather than be ported. It had no reader in the tonic version
  either, so nothing is lost that was ever used. Reinstating it means an upstream change.
- **Connection errors.** The accept loop's `unwrap()` on the handshake and on
  `serve_connection` disappears with the loop. `Http2Listener::tcp`, the credential constructors,
  and `Server::serve` all return `Result`, and this project's port propagates them instead of
  panicking per connection.

## Still being migrated

Stated plainly so a reader does not assume more than has landed:

- The ported `battle_server/src/main.rs` and `battle_publisher/src/main.rs` are owned by the code
  lanes. Signatures in this document come from the committed stubs and the pinned tree, not from a
  ported main that has been run.
- The final manifest shape is open: which crates are git dependencies versus path or patched
  entries, how the `full` feature scaffold inherited from the upstream examples is pruned, and
  where the rustls provider feature is enabled.
- How `main.rs` includes `generated/battle/generated.rs` alongside the service file is being
  finalised. The grpc-rust idiom is `grpc::include_generated_proto!("generated/battle", "battle")`,
  but that macro resolves paths against `CARGO_MANIFEST_DIR`, so a shared top-level `generated/`
  used by two crates in one workspace may need explicit `include!` paths instead.
- Whether server-streaming, unary, or additional methods get added later would need a proto change
  and a regeneration; today there is exactly one method and it is bidirectional streaming.
- No runtime end-to-end verification has been completed on the ported binaries at the time of
  writing. The README's expected-output section describes the tonic baseline.

## Verifying the port

On a pinned or nightly toolchain at or above 1.88:

```sh
cargo check --workspace
cargo clippy --workspace --all-targets
cargo test --workspace
```

plus the manual end-to-end pass in TLS.md, and a regeneration check (`scripts/regenerate-grpc-stubs.sh`
followed by `git status --short generated/`, which should be empty) to prove the committed stubs
match the proto.

## Reverting

`git revert` the migration commits, or check out `9c74609` for the tonic baseline. The proto file,
the `.gitignore` TLS exclusions, and the environment variable contract are the same in both
revisions, so a rollback needs no external configuration change.
