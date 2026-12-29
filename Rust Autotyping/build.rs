fn main() {
    println!("cargo:rerun-if-changed=Logo Mas Rori.ico");
    #[cfg(target_os = "windows")]
    {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("Logo Mas Rori.ico");
        res.set("ProductName", "Auto Typing By Mas Rori");
        res.set("FileDescription", "Auto Typing By Mas Rori");
        if let Err(err) = res.compile() {
            panic!("failed to embed Windows icon resource: {err}");
        }
    }
}
