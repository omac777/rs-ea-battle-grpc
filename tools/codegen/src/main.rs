//! The codegen runs in `build.rs`, so building this binary is what regenerates
//! the stubs. This main() only confirms the outcome.

use std::path::Path;

fn main() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../generated/battle");
    let expected = ["generated.rs", "battle.u.pb.rs", "battle_grpc.pb.rs"];
    let missing: Vec<&str> = expected
        .iter()
        .copied()
        .filter(|f| !dir.join(f).is_file())
        .collect();
    if missing.is_empty() {
        println!("ok: {} contains {}", dir.display(), expected.join(", "));
    } else {
        eprintln!("missing {} in {}", missing.join(", "), dir.display());
        std::process::exit(1);
    }
}
