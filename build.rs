use std::env;

fn main() {
    let target_os = match std::env::var("CARGO_CFG_TARGET_OS") {
        Ok(t)  => t,
        Err(e) => {
            println!("cargo::warning=Unable to get target os! This may not work!");
            return;
        }
    };

    if target_os != "linux" {
        panic!("This project is only officialy supported on Linux! If you know what you are doing, delete build.rs");
    }
}