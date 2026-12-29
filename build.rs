fn main() {
    println!("cargo:rerun-if-changed=prune.ico");
    winresource::WindowsResource::new()
        .set_icon("prune.ico")
        .set("FileDescription", "Prune — Disk usage and file cleanup")
        .set("ProductName", "Prune")
        .compile()
        .unwrap();
}
