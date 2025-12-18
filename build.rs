fn main() {
    prost_build::compile_protos(&["src/dnstap.proto"], &["src/"]).unwrap();

}
