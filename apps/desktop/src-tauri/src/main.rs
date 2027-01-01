#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#[cfg(windows)]
mod mini;
fn main() {
    #[cfg(windows)]
    if mini::run() {
        return;
    }
    paperbat_desktop_lib::run();
}
