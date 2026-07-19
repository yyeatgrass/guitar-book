mod download;
mod image_search;
mod library;
mod models;
mod search;
mod sheet_image_filter;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            search::search_sheets,
            image_search::search_sheet_images,
            image_search::search_google_sheet_images,
            image_search::search_baidu_sheet_images,
            download::download_sheet,
            library::get_settings,
            library::set_library_root,
            library::scan_library,
            library::delete_song_folder,
            library::open_library_path
        ])
        .run(tauri::generate_context!())
        .expect("error while running Guitar Book");
}
