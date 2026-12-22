use std::{env, io};

fn main() -> io::Result<()> {
    println!("cargo:rerun-if-changed=assets/icon.ico");
    if env::var_os("CARGO_CFG_WINDOWS").is_some() {
        #[cfg(windows)]
        winresource::WindowsResource::new()
            .set_icon("assets/icon.ico")
            .set("ProductName", "MovieServer")
            .set("FileDescription", "MovieServer - Guvenli Ev Medya Sunucusu")
            .compile()?;
    }
    Ok(())
}
