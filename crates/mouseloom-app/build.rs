fn main() {
    #[cfg(target_os = "windows")]
    {
        let mut resource = winresource::WindowsResource::new();
        resource.set_icon("assets/mouseloom.ico");
        resource.set("ProductName", "Mouseloom");
        resource.set("FileDescription", "Mouseloom 鼠标定制工具");
        resource.set("LegalCopyright", "Copyright © 2026 Mouseloom contributors");
        if let Err(error) = resource.compile() {
            // The icon is polish, not a reason to make a source checkout fail
            // to build on a machine without the Windows resource compiler.
            eprintln!("cargo:warning=无法嵌入 Windows 图标资源: {error}");
        }
        println!("cargo:rerun-if-changed=assets/mouseloom.ico");
    }
}
