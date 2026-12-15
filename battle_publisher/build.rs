fn main() {
    tonic_prost_build::compile_protos("../proto/battle/battle.proto").unwrap();
}
