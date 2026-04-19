// Don't open a console window in release on Windows.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    phalanx_app_lib::run();
}
