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
| `grpc-rustls` | git rev, 0.10.0, `publish = false` | rustls-backed `server::RustlsServerCredentials` and `client::RustlsChannelCredentials`, plus crate-root `Identity` and `RootCertificates`. |
| `grpc-protobuf-build` | git rev, 0.10.0 | `CodeGen`, used by `tools/codegen/build.rs` to regenerate the stubs. |
| `protoc-gen-grpc-rust` | git rev, 0.10.0, `publish = false` | The C++ protoc plugin that writes the `_grpc.pb.rs` service file. Pulled in as a build dependency of `grpc-protobuf-build` unless default features are off. |
| `protobuf` | crates.io, `4.36.2-release` | Message runtime. The pinned workspace's own `[workspace.dependencies]` pins exactly this. |

The `protobuf` pin needs care. The published versions carry a `-release` suffix, which Cargo treats
as a SemVer pre-release, so a caret range like `protobuf = "4"` matches nothing. It has to be an
exact pin, and it has to match what `grpc-protobuf` at this rev expects, which is 4.36.x. A
mismatch produces either a resolution failure that reads like "this version does not exist" or two
copies of the protobuf runtime in one binary.

The two names on crates.io are a trap of their own. The workspace depends on `protobuf`
version `4.36.2-release`, whose crate root is a single line, `pub use google_protobuf::*;`. The real
implementation is `google-protobuf` version `0.36.2-release`, which carries a different major number.
So `protobuf` 4.x and `google-protobuf` 0.x are the same release published under two names at two
versions, and a lookup in the registry source can land you in the wrong one. `ProtoBytes`, `View`,
`Proxied`, and `IntoProxied` are defined in `google-protobuf` and reach the generated code as
`::protobuf::*`, which is the path `battle.u.pb.rs` uses throughout. Read signatures through that
path, and confirm the dependency chain with `cargo tree -i protobuf` rather than by crate name alone.

Also expected rather than alarming: `tonic` still appears in the lockfile. It is not crates.io `tonic`
and not a leftover of the old implementation. The pinned `grpc` crate declares
`tonic = { workspace = true, features = ["codegen", "h2"] }`, and the grpc-rust repository vendors its
own `tonic` tree at `version = "0.14.10"`, so `cargo tree -i tonic` resolves to
`tonic v0.14.10 (https://github.com/grpc/grpc-rust?rev=3d2e608...)` rather than an independent
published crate. Because it comes from the same revision as the `grpc` crates that depend on it, it
moves with the pin and cannot drift from it. Upstream's internal choice, not a migration defect.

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

- The credential type for a client is `RustlsChannelCredentials`, not `RustlsClientCredentials`.
  The "Credentials" spelling is correct at this pin. The misspelled variants
  (`RustlsChannelCredendials`, and a `credentials::rustls` module path) exist in the published 0.9
  sources only, so grepping for them in the pinned tree finds nothing.
- Module layout matters for imports: `RustlsServerCredentials` and `ServerTlsConfig` are in
  `grpc_rustls::server`, `RustlsChannelCredentials` and `ClientTlsConfig` are in `grpc_rustls::client`,
  and `Identity`, `RootCertificates`, `StaticProvider`, plus the `Provider` trait are at the crate
  root. The interop binary in the pinned tree is the reference for a working import set.
- `Provider` is a sealed trait. Use the provided aliases `StaticProvider`, `StaticIdentityProvider`,
  and `StaticRootCertificatesProvider`; you cannot implement it yourself.
- `grpc::credentials::ServerCredentials::accept` takes a private token, so a custom credentials
  type is not implementable downstream. Use the ones `grpc-rustls` provides.

## How code generation is invoked

The decision, landed in commits `c216a0c`, `1c526dd`, and `f3f3565`: generated output is committed,
and regeneration is opt-in. `generated/battle/` is the source of truth for normal builds, and
`tools/codegen/build.rs` returns before resolving any binary unless `GRPC_RUST_REGENERATE_PROTO` is
set. That mirrors upstream `examples/build.rs`, which regenerates `examples/generated/` only when the
same variable is present. A routine `cargo check`, `clippy`, or `test` therefore needs no `protoc`.

The toolchain pair is `protoc` 36.2 and `protoc-gen-grpc-rust` 0.10.0. The plugin's default feature is
`build-plugin`, which builds protoc and itself from C++, needing CMake 3.14 or newer and a C++17
compiler, and fetching abseil-cpp and protobuf sources from GitHub as part of that build. On this
RISC-V board that is a multi-minute compile, so nothing in the normal loop triggers it. Note also that
message codegen rejects a protoc whose version is not exactly 36.2, so a distribution
`protobuf-compiler` cannot be substituted.

### The regeneration path

`./scripts/regenerate-grpc-stubs.sh` is the entry point. It locates both binaries in
`$GRPC_RUST_PROTOC_DIR` (default `~/.local/lib/grpc-rust-protoc-sam/bin`) or on `PATH`, exports the
first, touches `tools/codegen/build.rs`, builds with `GRPC_RUST_REGENERATE_PROTO=1`, and then runs
`tools/codegen/target/debug/battle-codegen`, which checks the three expected files exist and exits 1
if any is missing. If neither location has both binaries, it prints the build instructions and exits 1
rather than starting a C++ compile.

`tools/codegen/build.rs` is where the work happens:

```rust
grpc_protobuf_build::CodeGen::new()
    .output_dir(root.join("generated/battle"))
    .input("battle.proto")
    .include(proto_dir)
    .should_format_code(true)
    .compile()
    .unwrap();
```

Two things keep that cheap. `CodeGen` locates binaries in the order `CodeGen::prebuilt_binaries()` if
the caller set it, then `$GRPC_RUST_PROTOC_DIR`, then `PATH`. And the manifest declares
`grpc-protobuf-build` with `default-features = false`, which turns off that crate's `build-plugin`
feature and so drops the `protoc-gen-grpc-rust` dependency entirely. `tools/codegen` also carries its
own empty `[workspace]` table, which detaches it from the root workspace: without that, a plain
`cargo build` of the two binaries would resolve the plugin as a workspace build dependency and start
a C++ compile on every clean checkout.

`CodeGen` runs protoc's built-in `--rust_out` codegen for messages, the C++ plugin for the service,
and prettyplease over all three outputs. That last step is why the committed files are
byte-reproducible: regenerating an unchanged proto produces no diff, which is the check to run after
any regeneration. `CodeGen::format_code` is called only when `should_format_code` is set, and it
applies to `generated.rs`, `<stem>_grpc.pb.rs`, and `<stem>.u.pb.rs`. `tools/codegen/build.rs` sets
`should_format_code(true)` explicitly. There is no `rustfmt` step in `scripts/regenerate-grpc-stubs.sh`
or in `CodeGen`, so `rustfmt --edition 2024` over the committed stubs does rewrite them; the
reproducibility claim is about regeneration, not about `rustfmt` idempotence.

### What CodeGen runs under the hood

For reference, the equivalent direct invocation:

```sh
protoc \
  --plugin=protoc-gen-grpc-rust="$PLUGIN" \
  --proto_path=proto/battle \
  --rust_out="$OUT" \
  --rust_opt=experimental-codegen=enabled,kernel=upb \
  --grpc-rust_out="$OUT" \
  battle.proto
```

Details that cost time if guessed:

- The service flag is `--grpc-rust_out`, matching the binary name `protoc-gen-grpc-rust`. There is no
  `--grpc_out` and no `--rust-grpc_out`. Options go on a separate `--grpc-rust_opt`, which is where
  `crate_mapping` and `message_module_path` live.
- Message code needs no plugin binary. `--rust_out` is built into protoc 36.2 itself and appears in
  `protoc --help` as `Generate Rust sources`. Only the service half needs an external plugin, passed
  as `--plugin=protoc-gen-grpc-rust=PATH` or found on `PATH`.
- `--rust_opt=experimental-codegen=enabled,kernel=upb` is mandatory. Without `experimental-codegen=enabled`
  protoc refuses and says the Rust codegen is highly experimental. `protobuf_codegen::CodeGen` passes
  that pair plus `--rust_opt=crate_mapping=..`, which is what makes the generated message code refer to
  the right crate paths.
- `CodeGen::compile()` runs the two halves in sequence: `protobuf_codegen::CodeGen` for the messages,
  then protoc with `--grpc-rust_out` for the service, then prettyplease over `generated.rs`,
  `battle_grpc.pb.rs`, and `battle.u.pb.rs`.

The version gate is a panic, not a warning. `protobuf-codegen` runs `protoc --version`, derives the
expected value from its own crate version (`4.36.2-release` gives `36.2`), and aborts with
`Expected protoc version 36.2 but found <x>` on any mismatch. That is why the pair is built together
rather than mixed with a distribution protoc. It is also why the install tree ships exactly two
binaries, `protoc` and `protoc-gen-grpc-rust`, and no `protoc-gen-rust`.

To build the pair yourself, see [BUILDING-riscv64.md](BUILDING-riscv64.md) for the native
prerequisites on this board. In short:

```sh
git clone https://github.com/grpc/grpc-rust "$SCRATCH/grpc-rust"
cd "$SCRATCH/grpc-rust"
cargo build -p protoc-gen-grpc-rust
# binaries land under $SCRATCH/grpc-rust/target/debug/build/protoc-gen-grpc-rust/*/out/install/bin
```

Setting `PROTOC_GEN_GRPC_RUST_NO_BUILD=1` skips that C++ build, which makes
`grpc-protobuf-build` fall back to `GRPC_RUST_PROTOC_DIR` and then `PATH`. Note the name: the pinned
tree reads `PROTOC_GEN_GRPC_RUST_NO_BUILD`, while published 0.9 reads
`PROTOC_GEN_RUST_GRPC_NO_BUILD`. The variables are not interchangeable, and exporting the wrong one is
silent.

### Committed output

`generated/battle/` holds three files:

| File | Contents |
|---|---|
| `battle.u.pb.rs` | Message code from protoc's built-in `--rust_out` codegen, three types per message: owned `BattleElement`, `BattleElementView<'msg>`, `BattleElementMut<'msg>`, and the same trio for `BattleElementAck`. |
| `battle_grpc.pb.rs` | Service code: `battle_stream_client::BattleStreamClient` and `battle_stream_server::{BattleStream, BattleStreamServer}`. |
| `generated.rs` | Glue: a `#[path]` module for the messages, re-exports, and the `__unstable::BATTLE_DESCRIPTOR_INFO` static carrying the file descriptor. |

`generated/README.md` documents the full symbol surface, the verified handler and client shapes, and
the include form. It is the authoritative reference for these files; this document explains why they
exist rather than repeating what is in them.

One naming trap: crates.io's 0.9 plugin is published as `protoc-gen-rust-grpc`, with the words
swapped relative to the repository directory and the binary name `protoc-gen-grpc-rust`. If a
dependency line or a PATH lookup mixes them up, the failure looks like a missing feature rather
than a typo.

## What changes in the code

The proto file is untouched. The generated module names survive: `battle_stream_client`,
`battle_stream_client::BattleStreamClient`, `battle_stream_server::BattleStream`, and
`battle_stream_server::BattleStreamServer`. The shapes underneath do not survive, and neither tonic
nor prost conventions carry over.

### Messages are not prost messages

This is the change that breaks muscle memory first. At the tonic baseline each subcrate had a
three-line `build.rs` calling `tonic_prost_build::compile_protos("../proto/battle/battle.proto")`,
which emits prost-style messages: public struct fields, `Vec<u8>` for `bytes`, one type per message.
Those two files are gone in the ported tree, and neither binary crate has a build script. Generation
moved out of the per-crate build step into `tools/codegen`, and the output is committed, so nothing is
compiled from proto during a build of `battle_server` or `battle_publisher`. The official stack emits
`protobuf`-style messages instead. For `BattleElement` you get three types:

| Type | Role |
|---|---|
| `BattleElement` | Owned message. `new()` / `default()`, `clone()`, `as_view()`, `as_mut()`. |
| `BattleElementView<'msg>` | Read proxy. `x()`, `y()`, `z()` give `f32`; `identity()` gives `u32`; `b3sum()` gives `protobuf::View<'msg, ProtoBytes>`, which resolves to `&'msg [u8]`. |
| `BattleElementMut<'msg>` | Write proxy. `set_x(f32)`, `set_identity(u32)`, `set_b3sum(impl IntoProxied<ProtoBytes>)`. |

Consequences that bite in practice:

- There are no public fields. `element.x` does not compile; call `element.x()` on a view or the owned
  type, and `set_x(..)` to write.
- `bytes` is not `Vec<u8>`, but it is also not an opaque handle. `ProtoBytes: Proxied` defines
  `View<'msg> = &'msg [u8]`, and `View<'msg, T>` is an alias for that associated type, so
  `elem.b3sum()` is an ordinary `&[u8]` borrowed from the message. Comparing it against a computed
  checksum is a direct slice comparison; `set_b3sum(..)` accepts `Vec<u8>`, `&[u8]`, `&[u8; N]`,
  `Box<[u8]>`, `Cow<[u8]>`, `Rc<[u8]>`, and `Arc<[u8]>`, because those each have an
  `IntoProxied<ProtoBytes>` impl.
- The one place the distinction bites is ownership rather than conversion. `ProtoBytes` itself has
  `From<&[u8]>` and `From<&[u8; N]>` but no `From<Vec<u8>>`, so naming a `ProtoBytes` value directly
  goes through a slice, even though passing a `Vec<u8>` to a setter works.
- The view and the mutable proxy both borrow the owned message and are mutually exclusive, so a
  borrow-check error here usually means a view outlived a `set_` call.
- Construction goes through `new()` plus setters, or `Default`, since there are no public fields to
  initialise. The compile-proven shape in `generated/README.md` uses `pb::BattleElementAck::new()`
  followed by `set_x`, `set_identity`, and `set_b3sum`, then `ack.as_view()` for sending.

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
    std::net::TcpListener::bind(addr)?,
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
`Response` to wrap. The generated trait method returns `grpc_protobuf::ServerStatus` directly, and the
trait itself carries `#[grpc::async_trait]` rather than tonic's. `grpc::async_trait` is a re-export
from the pinned tree, so an implementation writes it that way. Reading and writing happen on the two
arguments:

| tonic | grpc-rust at this pin |
|---|---|
| `in_stream.message().await` -> `Result<Option<T>, Status>` | `request.recv().await` -> `Option<Result<T, StreamError>>` |
| `tx.send(Ok(ack)).await` | `responses.send(view).await` -> `Result<(), StreamEnded>` |
| `Ok(Response::new(stream))` | `Ok(())` |
| `Err(Status::new(Code::Unimplemented, "..."))` | `Err(ServerStatusError::new(StatusCodeError::Unimplemented, "..."))` |

`ServerStatus` is an alias for `Result<(), ServerStatusError>`, and `ServerStatusError::new` takes a
`StatusCodeError` plus a message. `StreamError` and `StreamEnded` are unit structs in `grpc::core`
with no payload, so a failed message carries no detail beyond the fact that it failed, and the crate
deliberately does not implement `From<StreamError> for ServerStatusError`. That means `?` on a stream
error inside a handler does not compile; map it explicitly. A working handler is recorded in
`generated/README.md`.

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
- **Protocol versions and suites.** `grpc-rustls` filters the installed crypto provider down to every
  TLS 1.3 suite plus exactly six TLS 1.2 suites, all ECDHE with AEAD, and errors if none remain. rustls
  has no TLS 1.0 or 1.1 support at all. The old explicit `tls12` feature selection is now a library-side
  suite filter rather than a binary-level feature.
- **Peer certificate capture.** The tonic code used `accept_with` to collect the peer certificates
  into `ConnInfo`. At this pin there is no public way to reach them: `grpc` has no request
  extensions concept and no peer-certificate accessor on the server path. The `ConnInfo` struct and
  its tower extension should go away rather than be ported. It had no reader in the tonic version
  either, so nothing is lost that was ever used. Reinstating it means an upstream change. Note that
  `grpc-rustls` does verify client certificates when mTLS is configured through
  `TlsClientCertificateRequestType`, it just does not hand the parsed chain to application code.
- **Connection errors.** The accept loop's `unwrap()` on the handshake and on
  `serve_connection` disappears with the loop. `Http2Listener::tcp`, the credential constructors, and
  `Server::serve` all return `Result` (`Server::serve` gives `Result<(), String>`), so the ported
  server can propagate them instead of panicking per connection. The tonic baseline panics on a failed
  handshake inside the task spawned for that connection.

## What is migrated and what is not

Stated plainly so a reader does not assume more than has landed:

- `battle_server` and `battle_publisher` are both ported, in the working tree. Each is a library plus a
  thin `main.rs`: the reusable halves (stub inclusion, service impl, TLS construction, provider install)
  are exported from the library so `battle_publisher/tests/tls_loopback.rs` drives the shipped code
  rather than a copy. The two per-crate `build.rs` files are deleted. Signatures in this section were
  read from that ported source, not inferred from the tonic baseline. Owned by the code lanes, not yet
  committed.
- The manifests are switched in the working tree and not yet committed: four git-pinned `grpc-rust`
  crates as workspace dependencies at rev `3d2e608`, `protobuf = "=4.36.2-release"`, and `rcgen` as a
  publisher dev-dependency for the test's throwaway chain. `HEAD` still resolves the tonic set, so the
  pins are described here as they exist in this tree. The codegen side is finished and committed.
- How the two crates include the committed stubs is settled and recorded in `generated/README.md`:
  `generated.rs` uses a relative `#[path]`, so
  `grpc::include_generated_proto!("../generated/battle", "battle")` inside a module reaches both the
  glue file and the service file from either subcrate. A bare `include!` of `OUT_DIR` would need
  CodeGen to target `OUT_DIR` directly rather than a subdirectory of it, because the sibling message
  file has to stay reachable.
- Whether server-streaming, unary, or additional methods get added later would need a proto change
  and a regeneration; today there is exactly one method and it is bidirectional streaming.
- What this lane did not cover, added later and now verified: the loopback suite runs green. All ten
  cases pass (eight in `battle_publisher/tests/tls_loopback.rs`, two server-side unit tests in
  `battle_server/src/lib.rs`), on riscv64, single-threaded. Claims in this document about runtime
  behaviour are read from the ported source and the pinned tree, then confirmed by that suite and by a
  two-process run of the release binaries.

## Verifying the port

On a pinned or nightly toolchain at or above 1.88. Neither needs `protoc`, because regeneration is
gated off by default:

```sh
cargo check --workspace
cargo clippy --workspace --all-targets
cargo test --workspace
```

`check` and `clippy` were run against this revision. `check` is clean. `clippy --all-targets` is not
warning-free and the bulk of it is not this project's code: 128 diagnostics come from
`generated/battle/battle.u.pb.rs`, which is 64 distinct sites reported once per crate that includes the
file. The emitted gencode performs conversions the linter calls
redundant, mostly `useless_conversion` on `f32` and `default_constructed_unit_structs`. Only
three are in hand-written source: `battle_server/src/lib.rs:111` and `battle_publisher/src/lib.rs:114`
for `b3sum().as_ref()` where `b3sum()` already yields a slice, plus `battle_server/src/lib.rs:148` for
the unit-struct `default()`. The first two are the reason the `View<'msg, ProtoBytes>` = `&'msg [u8]`
finding above matters; both are lints, not errors. A fourth, `unused workspace dependency rcgen`,
appears at the workspace `Cargo.toml` line because `rcgen` is declared under
`[workspace.dependencies]` and consumed only by a dev-dependency.

`cargo test --workspace` needs the `rcgen` dev-dependency and nothing else beyond the workspace
dependencies; the suite is green as committed. README's Testing section lists every case and what it pins.

To prove the committed stubs still match the proto, run `./scripts/regenerate-grpc-stubs.sh` and then
`git status --short generated/`, which should be empty.

## Reverting

`git revert` the migration commits, or check out `9c74609` for the tonic baseline. The proto file,
the `.gitignore` TLS exclusions, and the environment variable contract are the same in both
revisions, so a rollback needs no external configuration change.
