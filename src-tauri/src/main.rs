// Hide the extra console window that Windows opens for GUI apps in release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    guitar_sheet_downloader_lib::run();
}
