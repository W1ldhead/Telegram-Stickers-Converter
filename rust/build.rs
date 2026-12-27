fn main() {
    println!("cargo:rerun-if-changed=assets/icon.ico");
    tauri_winres::WindowsResource::new()
        .set_icon("assets/icon.ico")
        .set("ProductName", "StickerMaker")
        .set("FileDescription", "StickerMaker")
        .compile()
        .expect("Windows SDK resource compiler");
}
