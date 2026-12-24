mod binaries;
mod commands;
mod downloader;
mod portable;
mod proc;
mod progress;
mod queue;
mod settings;
mod ytdlp_args;

use std::sync::Arc;
use tauri::{Manager, RunEvent};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    // Must run before the webview starts: keeps the WebView2 profile out of
    // %LOCALAPPDATA% in portable mode.
    if let Some(data) = portable::data_dir() {
        std::env::set_var("WEBVIEW2_USER_DATA_FOLDER", data.join("webview"));
    }

    let app = tauri::Builder::default()
        // Must be first: a second launch would run the same queue twice.
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            if let Some(w) = app.get_webview_window("main") {
                let _ = w.unminimize();
                let _ = w.show();
                let _ = w.set_focus();
            }
        }))
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_clipboard_manager::init())
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let core = queue::Core::load(app.handle().clone())?;
            app.manage(core.clone());
            core.on_startup();
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_snapshot,
            commands::add_urls,
            commands::remove_items,
            commands::clear_finished,
            commands::reorder,
            commands::start_items,
            commands::pause_items,
            commands::start_all,
            commands::pause_all,
            commands::save_settings,
            commands::install_binaries,
            commands::ytdlp_version,
            commands::latest_ytdlp,
            commands::update_ytdlp,
            commands::open_folder,
            commands::reveal_file,
            commands::free_space,
        ])
        .build(tauri::generate_context!())
        .expect("error while building tauri application");

    app.run(|handle, event| {
        if let RunEvent::Exit = event {
            if let Some(core) = handle.try_state::<Arc<queue::Core>>() {
                core.shutdown();
            }
        }
    });
}
