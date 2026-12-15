# ea_battle

A gRPC demonstration of a streaming game-state feed over TLS, built on the official
[grpc/grpc-rust](https://github.com/grpc/grpc-rust) implementation (the `grpc`, `grpc_protobuf`,
and `grpc_rustls` crates, not a third-party reimplementation).

A server accepts a bidirectional stream of battle elements, verifies each one's BLAKE3 checksum
against its coordinates and identity, and echoes it back as an acknowledgement. A publisher
generates elements and streams them, then checks that the acked checksum matches what it sent.

## Status of this tree

The migration to the official grpc-rust stack is complete and verified. Both binaries are libraries
with a thin `main.rs`, built on `grpc`/`grpc-protobuf`/`grpc-rustls` from the pinned rev, and the
per-crate tonic `build.rs` files are gone. The suite passes, and the two release binaries complete a
TLS round trip as separate processes. See [MIGRATION.md](MIGRATION.md) for the rationale and the pin,
and [TLS.md](TLS.md) for certificate setup.

| Area | State |
|---|---|
| `proto/battle/battle.proto` | Stable. Unchanged by the migration. |
| `generated/battle/` | Committed grpc-rust stubs, and the source of truth for normal builds. |
| `tools/codegen/`, `scripts/regenerate-grpc-stubs.sh` | In place, and wired up. |
| `battle_server/`, `battle_publisher/` | Ported: each is a library plus a thin `main.rs` on the pinned grpc-rust crates. The old tonic `build.rs` is deleted from both, since the committed stubs are included at compile time and no protoc is needed to build. |
| `battle_publisher/tests/tls_loopback.rs` | End-to-end TLS loopback suite. 8 cases, all passing. See Testing. |
| Dependency pins in the manifests | Four git-pinned `grpc-rust` crates at rev `3d2e608` as workspace dependencies, plus `protobuf = "=4.36.2-release"`. See MIGRATION.md. |

Nothing below invents an API. Where a signature is named, it comes from the committed stubs or
from the pinned grpc-rust tree at rev `3d2e608`.

## Workspace layout

| Path | Role |
|---|---|
| `Cargo.toml` | Virtual workspace over `battle_server` and `battle_publisher`, plus shared dependency definitions. |
| `proto/battle/battle.proto` | Single source of truth for the service and messages. |
| `generated/battle/` | Committed grpc-rust stubs: `generated.rs`, `battle.u.pb.rs` (messages), `battle_grpc.pb.rs` (service). |
| `battle_server/` | The server binary, over `battle_server` lib for tests. |
| `battle_publisher/` | The client binary that generates and streams elements, over `battle_publisher` lib for tests. |
| `battle_publisher/tests/` | Integration test `tls_loopback.rs`: real server, real TLS channel. |
| `tools/codegen/` | Detached build-only crate that regenerates `generated/battle` through `grpc_protobuf_build::CodeGen`, gated on `GRPC_RUST_REGENERATE_PROTO`. |
| `generated/README.md` | Symbol surface of the committed stubs, verified handler and client shapes, include guidance. |
| `scripts/regenerate-grpc-stubs.sh` | Wrapper that sets the gate and the binary directory, then runs the tool. |
| `MIGRATION.md` | Why the stack is pinned to a git rev, and what changed. |
| `TLS.md` | Certificate and key handling, plus throwaway local testing. |
| `BUILDING-riscv64.md` | Native riscv64 toolchain notes, including building the protoc/plugin pair. |
| `.gitignore` | Excludes `*.pem`, `*.key`, `*.crt`, and `target`. TLS material is never committed. |

The two binaries are `battle_server` and `battle_publisher`. After a release build they land at
`target/release/battle_server` and `target/release/battle_publisher`.

## The proto contract

`proto/battle/battle.proto`, `syntax = "proto3"`, `package battle`:

```proto
service BattleStream {
  rpc StreamElements(stream BattleElement) returns (stream BattleElementAck);
}

message BattleElement {
  float x = 1;
  float y = 2;
  float z = 3;
  uint32 identity = 4;
  bytes b3sum = 5;
}

message BattleElementAck {
  float x = 1;
  float y = 2;
  float z = 3;
  uint32 identity = 4;
  bytes b3sum = 5;
}
```

There is one service, `BattleStream`, and one method, `StreamElements`, which is bidirectional
streaming. There is no server-streaming method. `BattleService` is the Rust struct in
`battle_server/src/main.rs` that implements the generated `BattleStream` trait; it is not a
proto-level name.

The full method route on the wire is `/battle.BattleStream/StreamElements`.

### identity

`identity` is a `uint32` in proto, but the domain is a closed set of seven values defined as
`u8` constants in both mains:

| Constant | Value |
|---|---|
| `UAP` | 0 |
| `FRIEND_SOLDIER` | 1 |
| `FOE_SOLDIER` | 2 |
| `FRIEND_ARTILLERY` | 3 |
| `FOE_ARTILLERY` | 4 |
| `FRIEND_DRONE` | 5 |
| `FOE_DRONE` | 6 |

The server rejects anything outside `0..=6`.

### checksum

`b3sum` is BLAKE3 over the little-endian bytes of `x`, then `y`, then `z`, then the single byte
`identity`. Both sides compute it the same way:

```rust
let mut hasher = blake3::Hasher::new();
hasher.update(&x.to_le_bytes());
hasher.update(&y.to_le_bytes());
hasher.update(&z.to_le_bytes());
hasher.update(&[identity]);
```

The server's behaviour, as visible in the committed source, is:

1. Read the next element. If the stream errors or ends, stop.
2. If `identity` does not fit in a `u8`, or is outside `0..=6`, skip the element silently. No
   ack is sent for a skipped element.
3. Recompute the checksum over `(x, y, z, identity)`.
4. If the recomputed value equals the incoming `b3sum`, print that the element is valid.
5. Always echo an ack carrying the element's own fields and the client's own `b3sum`, valid or
   not. The client, not the server, is the one that decides whether the round trip is good.

The publisher sends a fixed list of four elements and, for each one, waits up to 5 seconds for an
ack whose `b3sum` matches. It retries up to 3 times with a 500 ms delay, then moves on.

## Codegen

Stubs are committed under `generated/battle/` and are the source of truth for normal builds. Neither
binary crate needs `protoc` installed to compile, because generation is opt-in: `tools/codegen`
returns early from its build script unless `GRPC_RUST_REGENERATE_PROTO` is set, mirroring upstream
`examples/build.rs`.

Regenerate only after editing `proto/battle/battle.proto`:

```sh
./scripts/regenerate-grpc-stubs.sh
```

The wrapper resolves `GRPC_RUST_PROTOC_DIR` (default `~/.local/lib/grpc-rust-protoc-sam/bin`) if it
finds `protoc` and `protoc-gen-grpc-rust` there, otherwise it uses both from `PATH`. It then runs
`cargo build --manifest-path tools/codegen/Cargo.toml` with `GRPC_RUST_REGENERATE_PROTO=1` and runs
`battle-codegen`, which verifies all three files exist and exits 1 if any is missing. If neither
location has both binaries it prints how to build them and exits 1. Message codegen rejects any protoc
that is not version 36.2, and the plugin has to come from the same rev as the crates, 0.10.0.

`tools/codegen` sits outside the root workspace via its own `[workspace]` table, and declares
`grpc-protobuf-build` with `default-features = false` so the optional C++ plugin dependency is not
resolved by an ordinary build.

### Why the toolchain is built rather than installed

Everything here was compiled and tested natively on a Milk-V Titan running Fedora 45 for RISC-V. Fedora's
RISC-V port is an alternative architecture maintained by the Fedora RISC-V SIG and its package set is
still a work in progress, which shows up concretely in this project: Fedora ships protobuf 33.5 where the
plugin needs 36.2, has no package named `ninja` (it is `ninja-build`), and provides no BLAKE3 Python
module at all. So building `protoc` and the plugin from source is the normal route on this platform, not
a workaround, and it has the side benefit that every artifact in the chain is reproducible from source on
the architecture the shipped binary runs on. No x86_64 binary and no emulation is involved anywhere. See
[BUILDING-riscv64.md](BUILDING-riscv64.md).

`generated/README.md` is the reference for the exact symbol surface of the committed stubs, including
the verified handler and client shapes, and the include form that works from either subcrate:

```rust
mod pb {
    grpc::include_generated_proto!("../generated/battle", "battle");
}
```

The generated service code follows the grpc-rust stream traits. For the one bidi method:

```rust
async fn stream_elements(
    &self,
    request: grpc_protobuf::server::GrpcStreamingRequest<BattleElement>,
    responses: grpc_protobuf::server::GrpcStreamingResponse<'_, BattleElementAck>,
) -> grpc_protobuf::ServerStatus
```

`request.recv().await` yields `Option<Result<BattleElement, StreamError>>`.
`responses.send(view).await` yields `Result<(), StreamEnded>`. Returning `Ok(())` ends the call
with `OK`; returning `Err(ServerStatusError::new(StatusCodeError::Unimplemented, "..."))` ends it
with that status. There is no `Request`/`Response` wrapper, no `Streaming<T>`, and no associated
`type StreamElementsStream`.

Messages are not prost-style either: the generated types expose accessors rather than public fields,
and `bytes` arrives as a `protobuf::View<ProtoBytes>`, not a `Vec<u8>`. See `generated/README.md` and
[MIGRATION.md](MIGRATION.md).

## Build

Requirements:

- A Rust toolchain at or above grpc-rust's stated MSRV of 1.88. This machine builds with a
  nightly (`rustc 1.102.0-nightly`), which is comfortably past that.
- Network access on a clean cache, because `grpc`, `grpc-protobuf`, `grpc-tokio`, and `grpc-rustls`
  resolve from git rather than crates.io. See MIGRATION.md.
- TLS certificate and key files. See [TLS.md](TLS.md).
- A C++ toolchain (CMake 3.14 or newer plus a C++17 compiler) only if you build the protoc and
  `protoc-gen-grpc-rust` pair for regeneration. See [BUILDING-riscv64.md](BUILDING-riscv64.md).

```sh
cargo build --release
```

A first build clones and compiles the grpc-rust git dependency tree, so cargo needs network access to
`github.com` on a clean cache. Building needs no `protoc` at all, because the stubs are committed.
For the riscv64 toolchain specifics, including building the protoc 36.2 and `protoc-gen-grpc-rust`
0.10.0 pair natively, see [BUILDING-riscv64.md](BUILDING-riscv64.md).

## Running

Both binaries take their endpoints and TLS material from the environment, so nothing about a
deployment is compiled in. The environment contract below is the stable public interface of this
project; it survives the migration even though the TLS construction underneath changes.

Run the server in one shell, then the publisher in another:

```sh
./target/release/battle_server
./target/release/battle_publisher
```

Or point them at non-default locations:

```sh
BATTLE_LISTEN=0.0.0.0:4433 \
BATTLE_TLS_CERT=/etc/battle/fullchain.pem \
BATTLE_TLS_KEY=/etc/battle/private.key \
./target/release/battle_server

BATTLE_HOST=titan.example.net BATTLE_PORT=4433 \
BATTLE_TLS_CERT=/etc/battle/ca.pem \
./target/release/battle_publisher
```

### Environment variables read by `battle_server`

| Variable | Default | Meaning |
|---|---|---|
| `BATTLE_TLS_CERT` | `fullchain.pem` | PEM certificate chain for the server identity. May hold the leaf followed by intermediates or a bundle. |
| `BATTLE_TLS_KEY` | `private.key` | PEM private key matching `BATTLE_TLS_CERT`. |
| `BATTLE_LISTEN` | `0.0.0.0:3777` | Bind address as `host:port`. |
| `BATTLE_PUBLIC_HOST` | value of `BATTLE_LISTEN` | Hostname used only in the startup message. Supply it without a port; the startup line appends the port from `BATTLE_LISTEN`. |

### Environment variables read by `battle_publisher`

| Variable | Default | Meaning |
|---|---|---|
| `BATTLE_HOST` | `127.0.0.1` | Server host. It is also the TLS SNI value and the name the certificate is verified against. |
| `BATTLE_PORT` | `3777` | Server port. |
| `BATTLE_TLS_CERT` | `fullchain.pem` | PEM of the CA or leaf certificate to trust for the server. |

Note the asymmetry: `BATTLE_TLS_CERT` means *my identity chain* to the server and *the certificate
I trust* to the publisher. The same variable name carries a different role per binary.

The server has no per-connection task of its own in the ported source, so a failed handshake is not a
per-connection panic. `Http2Listener::tcp`, both credential constructors, and `Server::serve` all
return `Result`, and `main.rs` propagates each one with `?`, so a bind or transport failure ends the
process with a message. The tonic baseline did panic on a failed handshake inside the task it spawned
per connection. See MIGRATION.md for the corresponding ported-runtime section.

Shutdown is a `tokio::select!` over `server.serve(listener)` and a ctrl-c signal. Ctrl-C prints
`shutting down` and drops the serve future, which closes the listening socket and every open
connection without draining in-flight RPCs. `Server::serve_with_shutdown` would do a GOAWAY-then-drain
sequence but is `pub(crate)` at this rev.

## Verifying a run

Both programs report progress on standard output. For one element, a good round trip is this
interleaving of the two processes, using the message text in the ported sources:

```
server:  gRPC battle_server running on https://0.0.0.0:3777  (accessible via https://<BATTLE_PUBLIC_HOST>:3777)
publisher: Connecting to gRPC server...
publisher: Connected to https://127.0.0.1:3777
publisher: Sending element: x=100.0, y=10.0, z=-200.0, id=1, attempt 1/3
server:  BattleElement is valid. We should broadcast it to web ui.
publisher: Ack received and b3sum matches
```

The shapes of these lines are what matter: the server reports a checksum match on its own side, and
the publisher reports a match between the acked checksum and the one it computed. The publisher
formats coordinates with `{:.1}`, so a whole-number float prints as `100.0`.

The server prints its validity line only when its recomputed checksum equals the incoming
`b3sum`. A mismatch means the client sent a checksum that does not match its own coordinates,
which cannot happen from this publisher but can happen from a third-party client.

A rejected identity (`> 6`) produces no server output and no ack, so the publisher times out
after 5 seconds, retries, and then skips the element. That is the observable signature of the
identity filter.

## Testing

`battle_publisher/tests/tls_loopback.rs` is the suite. It starts the real `battle_server` in-process on
an ephemeral loopback port and drives it with a real `battle_publisher` TLS channel, so the handshake,
ALPN, HTTP/2, protobuf encode/decode, the bidirectional call, and the checksum contract are all on the
shipped code path rather than a reconstruction. It mints a throwaway CA and leaf with `rcgen`, a
dev-dependency, because the deployment bundle is gitignored. `battle_server/src/lib.rs` also carries two
unit tests for the validity comparison itself.

The ten cases, all passing:

| Case | What it pins |
|---|---|
| `tls_bidi_roundtrip_matches_b3sum` | A checksum survives TLS, HTTP/2, and protobuf in both directions. |
| `untrusted_ca_produces_no_matched_ack` | A client trusting a different CA gets no ack, so TLS is enforced rather than decorative. |
| `wide_identity_is_not_truncated_into_an_ack` | Identity 256 is skipped, not cast down into the valid range. |
| `publisher_and_server_checksum_agree` | The two copies of the recipe still produce the same digest. |
| `checksum_recipe_known_answers` | Exact digests, produced by an independent BLAKE3 implementation, for both crates. |
| `checksum_input_encoding_is_documented` | The hash input really is three little-endian f32 then one identity byte. |
| `identity_filter_bounds` | The filter accepts `0..=6` and rejects 7 and 255. |
| `ack_classification_discriminates_wrong_checksum` | A wrong digest is `Mismatch`, never `Matched`; closed stream and silence are distinct outcomes. |
| `tests::validity_accepts_only_the_exact_digest` | The server's validity check is a real comparison, not a constant. |
| `tests::digest_is_32_bytes_and_deterministic` | The digest is 32 bytes and stable. |

Two limits worth knowing, both confirmed by deliberately breaking the code and seeing what failed:

- The round trip test does not guard the checksum recipe. The handler echoes the checksum the client
  sent rather than one it computed, so removing a step from the server's recipe left
  `tls_bidi_roundtrip_matches_b3sum` green while `checksum_recipe_known_answers` and
  `publisher_and_server_checksum_agree` both failed. The recipe is covered by those two, and the
  transport is covered by the round trip.
- `AckOutcome::Matched` would be vacuous if comparing a `protobuf::View` against a byte slice ever
  held trivially. `ack_classification_discriminates_wrong_checksum` is the negative control for the
  whole suite: it asserts a one-bit-flipped digest, a zero-filled digest, and an empty checksum are all
  `Mismatch`, and that an identical digest is `Matched`.

### Two-process check

The suite runs the server in-process. As a further check, the two release binaries were run as separate
processes against an OpenSSL-minted CA and leaf: the publisher reported all four elements matched, the
server independently logged all four as valid, and `SIGINT` shut it down cleanly. The same pair with a
client trusting an unrelated CA failed with `Unavailable: invalid peer certificate: BadSignature` and
the server validated nothing, which shows the TLS assertion is real rather than a loopback artefact.

```sh
openssl req -x509 -newkey rsa:2048 -nodes -keyout ca.key -out ca.pem -days 2 \
  -config ca.cnf -extensions v3_ca
# then a leaf signed by that CA, with CN=localhost and SAN DNS:localhost,IP:127.0.0.1
BATTLE_LISTEN=127.0.0.1:3777 BATTLE_TLS_CERT=leaf.pem BATTLE_TLS_KEY=leaf.key ./target/release/battle_server
BATTLE_HOST=localhost BATTLE_PORT=3777 BATTLE_TLS_CERT=ca.pem ./target/release/battle_publisher
```

## Toolchain versions

Every version below is what actually produced the passing build and test run. Nothing here needs an
x86_64 binary; the whole thing runs natively on `riscv64`.

### Host

Built and tested on a Milk-V Titan board, assembled and brought up in September 2026, so this is a young
machine on a young port rather than a long-established build host. Everything in the table below was read
from the running machine, not taken from a datasheet; the device tree identifies the board and SoC directly.

| Component | Measured value | Where it came from |
|---|---|---|
| Motherboard | Milk-V Titan | `/sys/firmware/devicetree/base/model` |
| SoC | UltraRISC UR-DP1000 | `compatible = milkv,titan ultrarisc,dp1000` |
| CPU | 8 x UltraRISC CP100, all identical harts | `/proc/cpuinfo`: `uarch ultrarisc,cp100`, `mimpid 0x5510000` on all 8 |
| `mvendorid` | `0x70a` | `/proc/cpuinfo` |
| RISC-V ISA | `rv64imafdch_zicbom_zicbop_zicboz_ziccamoa_ziccif_ziccrse_zicntr_zicsr_zifencei_zihpm_za64rs_zaamo_zalrsc_zca_zcd_zba_zbb_zbc_zbs_zkt_svade_svvptc` | `/proc/cpuinfo` `isa`, quoted verbatim |
| `marchid` | `0x8000000000413031` | `/proc/cpuinfo` |
| MMU | `sv48` | `/proc/cpuinfo` |
| Memory | 62.7 GiB (65 796 480 kB) | `/proc/meminfo` `MemTotal` |
| Storage | 1 TB NVMe, EDILOCA EN870 | `lsblk` |
| Ethernet | 1 Gb/s link on `eth0` | `/sys/class/net/eth0/speed` |
| Operating system | Fedora Linux 45 (Server Edition), `RELEASE_TYPE=stable` | `/etc/os-release` |
| Kernel | `7.3.8-300.0.riscv64.omni.fc45.riscv64`, SMP PREEMPT_DYNAMIC | `uname -r` |
| Target triple | `riscv64gc-unknown-linux-gnu` | `rustc -vV` host line |

All eight harts report the same ISA string and the same `mimpid`, so the toolchain saw a uniform
eight-core machine. Rust compiles natively with no cross toolchain and no emulation, and the C++ codegen
build described below also ran on this board.

The kernel is a Fedora RISC-V SIG build (`omni`), not a vanilla upstream release, which is why the version
looks ahead of mainline. The Titan's own vendor BSP is not what is running here.

### Rust

| Tool | Version |
|---|---|
| `rustc` | 1.102.0-nightly (fb83c26bd 2026-12-12), LLVM 23.1.7 |
| `cargo` | 1.102.0-nightly (7eba9fe95 2026-12-11) |
| `rustfmt` | 1.12.0-nightly (fb83c26bd6 2026-12-12) |
| `clippy` | 0.1.102 (fb83c26bd6) |
| Workspace edition / MSRV | edition 2024, `rust-version = "1.88"` |

The grpc-rust crates declare edition 2024 and `rust-version = "1.88"`, so a toolchain older than 1.88
cannot build them at all. The nightly above is what is installed on this board; the pinned minimum is
1.88.

### Dependencies, as locked in `Cargo.lock`

| Crate | Version | Source |
|---|---|---|
| `grpc` | 0.10.0 | git, rev `3d2e6089164e9e0e198107b40d4ccf77c2b84cb1` |
| `grpc-protobuf` | 0.10.0 | git, same rev |
| `grpc-tokio` | 0.10.0 | git, same rev |
| `grpc-rustls` | 0.10.0 | git, same rev |
| `protobuf` | 4.36.2-release | crates.io, exact-pinned |
| `rustls` | 0.23.49 | crates.io, `ring` provider, no default features |
| `tokio` | 1.54.2 | crates.io |
| `blake3` | 1.8.9 | crates.io |
| `ring` | 0.17.14 | crates.io, via rustls |
| `rcgen` | 0.14.12 | crates.io, dev-dependency only |
| `hyper` | 1.13.1 | crates.io, via `grpc` |
| `h2` | 0.4.21 | crates.io, via `grpc` |

### Codegen tools, built from source on this board

| Tool | Version | How obtained |
|---|---|---|
| `protoc` | libprotoc 36.2 | native riscv64 C++ build from grpc-rust sources |
| `protoc-gen-grpc-rust` | 0.10.0 | same build |
| `protobuf` (C++) | 36.2 | FetchContent, hash-pinned by the plugin's CMake |
| `abseil-cpp` | 20250512.2 | FetchContent, hash-pinned |
| `cmake` | 4.3.0 | Fedora |
| `ninja` | 1.13.2 | Fedora, package `ninja-build` |
| `g++` | 16.2.1 20260819 (Red Hat 16.2.1-2) | Fedora; built the C++ graph clean |
| `clang++` | 22.1.8 | Fedora; measured about 2.3x faster on the same graph |
| `ccache` | 4.13.6 | Fedora, optional |
| `prettyplease` | 0.2.37 | formats the generated stubs |

A distro `protoc` cannot be substituted. Fedora ships protobuf 33.5, and protobuf-codegen emits an
`assert_compatible_gencode_version` that the 4.34+ runtime rejects, so the stubs have to come from a
36.2 `protoc` built here. See [BUILDING-riscv64.md](BUILDING-riscv64.md).

### Other tools used during verification

| Tool | Version | Used for |
|---|---|---|
| `openssl` | 4.0.1 | minting the CA and leaf for the two-process check |
| CPython | 3.15.0rc1 | independent BLAKE3, to derive the known-answer digests |
| `blake3` (pip) | 1.0.12 | the independent BLAKE3 implementation itself |

The known-answer digests in the suite were computed by that independent implementation over the same
input bytes, not by the Rust code under test, so the test can actually catch a change to the recipe.
The Python module is a `pip` install under `~/.local/lib/python3.15/site-packages`; Fedora ships no
`python3-blake3` RPM and nothing provides one, so it cannot be installed any other way here.

## Licence

MIT, see `LICENSE`.

## Credits

The migration off `tonic` and onto the official grpc-rust stack, the generated stubs, the end-to-end TLS
test suite, and the riscv64 build tooling in this repository were produced with [Jcode](https://github.com/1jehuang/jcode),
an open-source coding agent. Jcode ran natively on the Milk-V Titan described under Toolchain versions
and did the work there: building `protoc` and `protoc-gen-grpc-rust` from C++ source for riscv64,
generating and verifying the committed stubs, porting both binaries, and writing and running the tests.
The documentation in this tree reflects measurements taken on that machine rather than assumptions.

Upstream credit belongs where it is due: [grpc/grpc-rust](https://github.com/grpc/grpc-rust) for the
implementation this project now runs on, the [protobuf](https://github.com/protocolbuffers/protobuf) and
[abseil-cpp](https://github.com/abseil/abseil-cpp) projects that the codegen tools compile from source,
[rustls](https://github.com/rustls/rustls) and [ring](https://github.com/briansmith/ring) for TLS on
riscv64, and [rcgen](https://github.com/rustls/rcgen) for the certificates the tests mint.
