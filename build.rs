//! Embeds the app icon and version details in the Windows executable.

fn main() -> std::io::Result<()> {
    println!("cargo::rerun-if-changed=assets/blinkr.ico");
    let mut resource = winresource::WindowsResource::new();
    resource.set_icon("assets/blinkr.ico");
    resource.compile()
}
