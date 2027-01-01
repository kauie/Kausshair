#![cfg_attr(not(test), windows_subsystem = "windows")]
#![allow(unsafe_op_in_unsafe_fn)]
mod crosshair;
mod gpu;
mod native;
mod recoil;
mod render;
mod settings;
mod ui;
mod verification;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|a| a == "--self-test") {
        if let Err(e) = verification::run(&args) {
            eprintln!("{e}");
            std::process::exit(1);
        }
        return;
    }
    if let Err(e) = ui::run() {
        unsafe {
            native::error_box(&e);
        }
    }
}
