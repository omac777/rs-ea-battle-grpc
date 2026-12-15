# Building on riscv64 (Milk-V Titan, Fedora 45)

Every step here runs natively on `riscv64`. Nothing in this project requires an
x86_64 binary or emulation. Do not substitute a downloaded prebuilt `protoc`; the
generated stubs must be reproducible with tools compiled on this architecture.

## 1. Toolchain

The whole project is built and tested natively on a Milk-V Titan running Fedora 45 for riscv64. The
board and OS details, read from the running machine, are in README.md under Toolchain versions. The
toolchain that matters for the build:

| Tool | Version on the Titan | Required for |
|---|---|---|
| `rustc` / `cargo` | 1.102.0-nightly (fb83c26bd), host `riscv64gc-unknown-linux-gnu` | workspace build |
| `cmake` | 4.3.0 | building the protoc plugin from C++ source |
| `ninja-build` | 1.13.2, provides the `ninja` command | faster cmake generator, recommended |
| `g++` | 16.2.1 20260819 (Red Hat 16.2.1-2) | C++17 compile of abseil, protobuf, generator |
| `clang++` | 22.1.8 | measured about 2.3x faster on the same graph; see below |
| `ccache` | 4.13.6 | optional, speeds rebuilds |
| `git` | 2.55.0 | fetching the pinned grpc-rust rev |

Note the package name: Fedora ships ninja as `ninja-build`. `dnf install ninja` fails, because no
package of that name exists; the binary it provides is `/usr/bin/ninja`.

`rustc` needs edition 2024 support: the grpc-rust crates declare `edition = "2024"` and
`rust-version = "1.88"`. A pinned older toolchain will not build them.

## 2. What the Rust build needs, and why versions are pinned

The generated code under `generated/battle/` names three crates that do not exist
in a usable form on crates.io for a server:

- Published `grpc` 0.9 declares `pub(crate) mod server` (see `grpc-0.9.0/src/lib.rs`
  line 59), so a server cannot be written against the published crates at all.
- The server API became `pub mod server` on git master (`grpc/src/lib.rs` line 67).

So `grpc`, `grpc-protobuf`, `grpc-tokio` and `grpc-rustls` are pinned to the git rev
`3d2e6089164e9e0e198107b40d4ccf77c2b84cb1` of <https://github.com/grpc/grpc-rust>.

`protobuf` needs an exact pin, `=4.36.2-release`. The `-release` suffix makes it a
SemVer pre-release, so a broad requirement such as `protobuf = "4"` resolves to
nothing.

### Why so much is built from source

Fedora on RISC-V is an alternative architecture maintained by the Fedora RISC-V SIG, not an official
release architecture, and the package set is very much a work in progress. Two consequences show up in
this project directly:

- Version lag. Fedora ships protobuf 33.5 and abseil 20260526; the plugin needs protobuf 36.2, and no
  Fedora package provides it. The gap is the reason section 3 builds the toolchain instead of installing
  it.
- Naming and packaging gaps. There is no package called `ninja` (it is `ninja-build`), and no package
  provides `python3-blake3` at all, so that dependency has to come from `pip`.

Building from source is therefore the normal route here rather than an unusual concession, and it is also
the route this project wants: every artifact is reproducible from source on the same architecture the
shipped binary runs on, with no cross-compiled or downloaded prebuilt anywhere in the chain. The pinned
git rev for the `grpc-rust` crates follows the same logic, because published `grpc` 0.9 cannot express a
server at all.

## 3. Codegen tools: build from source, once

Stub generation needs a `protoc` whose Rust backend matches the runtime, plus the
C++ `protoc-gen-grpc-rust` generator. Fedora's `protobuf` 33.5 / `protobuf-devel`
cannot be used:

- `protoc-gen-grpc-rust` fetches and compiles its own protobuf 36.2 and abseil
  20250512.2 by URL with hard SHA256 pins (`src/cpp_source/CMakeLists.txt`,
  `cmake/FetchProtobuf.cmake`), which only accepts 36.2, 35.1, 34.0, 33.0.
  System libraries are therefore bypassed, not reused.
- Output from an older protoc is rejected. `protoc` 33.5 emits
  `assert_compatible_gencode_version("4.33.5-release")`, and the runtime's
  `are_versions_compatible` returns false for any gencode with major < 4 or
  `4.<= 33`, so that code can never compile against a 4.34+ runtime.
- protobuf 36.2 is the deliberate choice: it is the highest version the plugin's
  allow-list accepts and it matches the published `protobuf` 4.36.2-release runtime.
  Upstream protobuf is already at v37.0, but no 4.37 Rust runtime is published, so
  moving to 37.0 would break the pairing.

### Install build prerequisites

```sh
sudo dnf install -y cmake ninja-build gcc-c++ git
```

`ninja-build` is the package name. Fedora has no package called `ninja`, so `dnf install ninja` fails;
the binary that package provides is `/usr/bin/ninja`. The `clang` package is an optional faster compiler,
covered below.

`abseil-cpp-devel` and `protobuf-devel` are not needed and are not consulted. The plugin build uses
FetchContent with `CMAKE_PREFIX_PATH` force-emptied, so nothing is found under `/usr`: verified by
inspecting the generated `compile_commands.json`, which has no `/usr` include directories for those two
projects. Having them installed is harmless either way.

### Build protoc and the plugin natively

```sh
SCRATCH="$HOME/.jcode/scratch"           # or any disposable directory
git clone https://github.com/grpc/grpc-rust "$SCRATCH/grpc-rust-sam/repo"
cd "$SCRATCH/grpc-rust-sam/repo"
git checkout 3d2e6089164e9e0e198107b40d4ccf77c2b84cb1
cargo build -p protoc-gen-grpc-rust --release
```

That single command drives `cmake` over `protoc-gen-grpc-rust/src/cpp_source` with
`BUILD_PROTOC=ON` and `BUILD_PLUGIN=ON`, downloading, verifying and compiling abseil
and protobuf 36.2 from source for riscv64. It is a real C++ build, not a fetch of
binaries. The dependency graph is 630 ninja targets and cannot be trimmed much,
because `libprotoc` transitively needs most of abseil plus `libupb`, and protoc itself
is needed for `--rust_out`.

Measured on this board with `-j6`, cold, from an empty build directory. Both compilers completed all 630
targets with zero errors:

| Compiler | Wall clock |
|---|---|
| `g++` 16.2.1 | 15.7 min |
| `clang++` 22.1.8 | 6.7 min |

So plan on roughly 7 to 16 minutes, not an hour. The time is dominated by abseil and then protobuf; the
generator itself is three files. RAM is not the constraint (single-digit GB against 62 GB available).

g++ 16.2.1 builds abseil 20250512.2 cleanly, so no fallback is required for correctness. clang is
nonetheless the faster choice on the same graph, about 2.3x on whole cold builds and 1.59x when measured
over the 14 largest translation units. Both produce byte-identical generated Rust, so the compiler is a
speed decision only.

### Locate the binaries

`build.rs` installs into `install/bin` under its own `OUT_DIR`, which cargo nests under a build-script
name and hash that vary per machine, profile, and `cargo clean`:

```sh
ls target/release/build/protoc-gen-grpc-rust-*/out/install/bin
# protoc  protoc-gen-grpc-rust
```

Do not hard-code that path. Resolve the glob, or copy both binaries somewhere stable. On this board they
are staged at a fixed location, which is also the fallback the regenerate script uses:

```sh
install -d ~/.local/lib/grpc-rust-protoc-sam/bin
cp "$SRC"/protoc "$SRC"/protoc-gen-grpc-rust ~/.local/lib/grpc-rust-protoc-sam/bin/
~/.local/lib/grpc-rust-protoc-sam/bin/protoc --version            # libprotoc 36.2
~/.local/lib/grpc-rust-protoc-sam/bin/protoc-gen-grpc-rust --version  # "0.10.0"
```

Keep these binaries on the local system, not inside the repository. They are architecture-specific build
tools, and the generated Rust output is not.

## 4. Regenerating the stubs

Stub output is committed under `generated/battle/` and is what a normal build
consumes, so a plain `cargo build` never invokes the C++ toolchain. Regenerate only
after editing `proto/battle/battle.proto`:

```sh
export GRPC_RUST_PROTOC_DIR="$HOME/.local/lib/grpc-rust-protoc-sam/bin"
./scripts/regenerate-grpc-stubs.sh
```

That directory is the script's own fallback, so with the tools staged there the export is optional and a
bare `./scripts/regenerate-grpc-stubs.sh` works.

The script honours `GRPC_RUST_PROTOC_DIR`, falls back to `PATH`, and refuses with
instructions rather than silently starting a multi-hour C++ compile. It delegates to
`tools/codegen`, which calls `grpc_protobuf_build::CodeGen` the same way upstream
examples do: `protobuf-codegen` (pure Rust) for messages, the C++ plugin for service
stubs, then `prettyplease` for formatting.

`tools/codegen/build.rs` is gated on `GRPC_RUST_REGENERATE_PROTO`, the same variable
upstream `examples/build.rs` uses. With it unset, `build.rs` prints a `cargo:warning`
and returns before touching codegen, so `cargo check`, `cargo clippy` and `cargo test`
succeed with no protoc installed. The script sets it for you. Both
`GRPC_RUST_REGENERATE_PROTO` and `GRPC_RUST_PROTOC_DIR` are declared with
`rerun-if-env-changed`, so flipping either re-executes `build.rs` instead of serving a
stale fingerprint.

Details that matter:

- `tools/codegen/Cargo.toml` sets `default-features = false` on `grpc-protobuf-build`.
  Its default `build-plugin` feature would pull in `protoc-gen-grpc-rust` and compile
  the whole C++ tree inside `target/` on every fresh build.
- The flag names follow the binary, not the generator's internal namespace:
  `--grpc-rust_out` with `--plugin=protoc-gen-grpc-rust=PATH`, and separately
  `--rust_out` with `--rust_opt=experimental-codegen=enabled,kernel=upb` for messages.
  There is no `--rust-grpc_out` and no `--grpc_out`.
- `-I` determines output layout: `-I proto` produces a nested `battle/` directory,
  `-I proto/battle` produces flat files. The committed stubs use the flat form, which
  also fixes the message module name to `battle_proto`.

Output is deterministic. Regenerating through two independent routes produced
byte-identical files, so a rebuild gives a clean diff.

## 5. Building and testing the workspace

```sh
cargo build --release
cargo clippy --release
cargo test --release
```

## 6. Skipping the C++ build deliberately

`PROTOC_GEN_GRPC_RUST_NO_BUILD=1` makes the plugin crate's `build.rs` return early.
`grpc-protobuf-build` then resolves binaries from `GRPC_RUST_PROTOC_DIR`, then `PATH`.
Use this when binaries already exist, and expect the C++ build otherwise.

## 7. TLS provider note

`RustlsServerCredentials::new` and `RustlsChannelCredentials::new` both read
`CryptoProvider::get_default()` and fail with "No crypto provider installed" if nothing
was installed first. Upstream installs `aws_lc_rs`. This project standardises on `ring`
(the tonic code used `tonic/tls-ring` and `tokio-rustls` with the `ring` feature), so
each binary must install the ring provider explicitly before building credentials.
