// app/build.rs

#[cfg(target_os = "windows")]
use winresource::*;

fn main() {
    #[cfg(target_os = "windows")]
    {
        let mut resource = WindowsResource::new();
        resource.set_icon("assets/icon.ico");

        println!("cargo:rerun-if-changed=assets/icon.ico");

        match resource.compile() {
            Ok(_) => (),
            Err(error) => panic!("cargo:warning=Failed to compile resources: {}", error),
        }
    }
}
