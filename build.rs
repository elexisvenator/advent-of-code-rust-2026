fn main() {
    // rstest's `#[files(...)]` expands at compile time, so re-run when examples change.
    println!("cargo::rerun-if-changed=data/examples");
}
