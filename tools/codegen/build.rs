//! Regenerates the official (non-tonic) grpc-rust stubs for battle.proto into
//! the workspace `generated/battle` directory.
//!
//! Uses `grpc_protobuf_build::CodeGen`, the same entry point upstream examples
//! use, so the committed files are byte-reproducible: CodeGen runs the pure-Rust
//! `protobuf-codegen` plugin for messages, the C++ `protoc-gen-grpc-rust` plugin
//! for the service, and prettyplease over both.
//!
//! Binary discovery is CodeGen's own order: `GRPC_RUST_PROTOC_DIR`, then PATH.
//! Build the plugin once (CMake >= 3.14 plus a C++17 compiler, several minutes
//! on riscv64) and point the variable at its `install/bin`:
//!
//! ```sh
//! git clone https://github.com/grpc/grpc-rust /tmp/grpc-rust
//! cd /tmp/grpc-rust && cargo build -p protoc-gen-grpc-rust
//! export GRPC_RUST_PROTOC_DIR=/tmp/grpc-rust/target/debug/build/protoc-gen-grpc-rust/*/out/install/bin
//! ```

use std::env;
use std::path::{Path, PathBuf};

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-env-changed=GRPC_RUST_PROTOC_DIR");

    let manifest_dir = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap());
    // tools/codegen -> workspace root
    let root = manifest_dir.join("../..");
    let proto_dir = root.join("proto/battle");
    let out_dir = root.join("generated/battle");

    println!("cargo:rerun-if-changed={}", proto_dir.display());

    std::fs::create_dir_all(&out_dir).expect("failed to create generated/battle");

    let mut codegen = grpc_protobuf_build::CodeGen::new();
    codegen
        .output_dir(&out_dir)
        .input("battle.proto")
        .include(Path::new(&proto_dir))
        .should_format_code(true)
        .compile()
        .unwrap_or_else(|e| panic!("battle proto codegen failed: {e}"));

    println!(
        "cargo:warning=regenerated grpc-rust stubs in {}",
        out_dir.display()
    );
}
