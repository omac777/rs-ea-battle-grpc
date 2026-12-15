#!/usr/bin/env bash
# Regenerate the official (non-tonic) grpc-rust stubs for proto/battle/battle.proto.
#
# Writes generated/battle/{generated.rs,battle.u.pb.rs,battle_grpc.pb.rs}.
# Those files are committed and are the source of truth for normal builds, so
# run this only after editing the proto. Verified byte-reproducible: it delegates
# to tools/codegen, which calls grpc_protobuf_build::CodeGen exactly as upstream
# examples do (protoc, protobuf-codegen for messages, protoc-gen-grpc-rust for
# the service, prettyplease for formatting).
#
# Requires protoc 36.2 and protoc-gen-grpc-rust 0.10.0 discoverable by CodeGen,
# i.e. both in GRPC_RUST_PROTOC_DIR, else both on PATH. It will not build them.
set -euo pipefail

REPO="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
BIN="${GRPC_RUST_PROTOC_DIR:-$HOME/.local/lib/grpc-rust-protoc-sam/bin}"

if [[ -x "$BIN/protoc" && -x "$BIN/protoc-gen-grpc-rust" ]]; then
  export GRPC_RUST_PROTOC_DIR="$BIN"
  echo "protoc:  $("$BIN/protoc" --version)"
  echo "plugin:  $("$BIN/protoc-gen-grpc-rust" --version)"
elif command -v protoc >/dev/null && command -v protoc-gen-grpc-rust >/dev/null; then
  echo "using protoc and protoc-gen-grpc-rust from PATH"
else
  cat >&2 <<'EOF'
error: need protoc (v36.2) and protoc-gen-grpc-rust (v0.10.0).

Either point GRPC_RUST_PROTOC_DIR at a directory holding both, or build the
pair once from the plugin's C++ sources (needs CMake >= 3.14 and a C++17
compiler; several minutes on riscv64):

  git clone https://github.com/grpc/grpc-rust "$SCRATCH/grpc-rust"
  cd "$SCRATCH/grpc-rust" && cargo build -p protoc-gen-grpc-rust
  ls "$SCRATCH"/grpc-rust/target/debug/build/protoc-gen-grpc-rust/*/out/install/bin

Note protobuf-codegen rejects a protoc whose version is not exactly 36.2, so a
distro protoc (e.g. Fedora's 33.5) cannot be substituted.
EOF
  exit 1
fi

# build.rs does the work, but only when gated on. Forcing a rebuild re-runs it.
touch "$REPO/tools/codegen/build.rs"
GRPC_RUST_REGENERATE_PROTO=1 cargo build --quiet --manifest-path "$REPO/tools/codegen/Cargo.toml"
"$REPO/tools/codegen/target/debug/battle-codegen"
