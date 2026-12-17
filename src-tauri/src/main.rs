#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod db;
mod media_scan;

use tauri::menu::{Menu, MenuItem, Submenu};
use tauri::{Emitter, Manager};

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            media_scan::create_tag,
            media_scan::create_tag_category,
            media_scan::delete_media,
            media_scan::import_media_file,
            media_scan::import_media_folder,
            media_scan::load_comic_pages,
            media_scan::load_library_snapshot,
            media_scan::load_media_items,
            media_scan::set_comic_progress,
            media_scan::set_media_series,
            media_scan::set_media_source_from_url,
            media_scan::set_media_tags,
            media_scan::touch_last_viewed
        ])
        .setup(|app| {
            db::initialize(app.handle())?;

            let menu = Menu::with_items(app.handle(), &[
                &Submenu::with_items(app.handle(), "ファイル", true, &[
                    &MenuItem::with_id(app.handle(), "import_image", "画像を取り込む", true, None::<&str>)?,
                    &MenuItem::with_id(app.handle(), "import_video", "動画を取り込む", true, None::<&str>)?,
                    &MenuItem::with_id(app.handle(), "import_comic", "漫画を取り込む", true, None::<&str>)?,
                    &MenuItem::with_id(app.handle(), "import_folder", "フォルダを取り込む", true, None::<&str>)?,
                ])?,
                &Submenu::with_items(app.handle(), "ヘルプ", true, &[
                    &MenuItem::with_id(app.handle(), "about", "アプリについて", true, None::<&str>)?,
                ])?,
            ])?;

            app.set_menu(menu)?;

            app.on_menu_event(|app, event| {
                match event.id().as_ref() {
                    "import_image" => {
                        if let Some(window) = app.get_webview_window("main") {
                            let _ = window.emit("menu-import-image", ());
                        }
                    }
                    "import_video" => {
                        if let Some(window) = app.get_webview_window("main") {
                            let _ = window.emit("menu-import-video", ());
                        }
                    }
                    "import_comic" => {
                        if let Some(window) = app.get_webview_window("main") {
                            let _ = window.emit("menu-import-comic", ());
                        }
                    }
                    "import_folder" => {
                        if let Some(window) = app.get_webview_window("main") {
                            let _ = window.emit("menu-import-folder", ());
                        }
                    }
                    "about" => {
                        if let Some(window) = app.get_webview_window("main") {
                            let _ = window.emit("menu-about", ());
                        }
                    }
                    _ => {}
                }
            });

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running Media Shelf");
}
