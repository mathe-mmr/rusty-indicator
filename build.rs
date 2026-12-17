use std::env;

fn main() {
    let target_os = std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();

    if target_os != "linux" {
        println!("cargo::warning=This project is only officialy supported on Linux! It may or not work.");
    }
}