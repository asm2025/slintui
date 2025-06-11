fn main() {
    // re-run build script if main.slint is modified
    println!("cargo:rerun-if-changed=main.slint");
    // compile main.slint into Rust
    slint_build::compile("src/main.slint").unwrap();
}
