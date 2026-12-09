#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod catalog;
mod config;
mod downloads;
mod engine;
mod monitor;
mod state;

use tauri::Manager;

fn main() {
    let sys = sysinfo::System::new_all();
    let app_state = state::AppState {
        sys: std::sync::Mutex::new(sys),
        engine_pid: std::sync::Mutex::new(None),
        aria_pid: std::sync::Mutex::new(None),
    };

    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            if let Some(w) = app.get_webview_window("main") {
                let _ = w.show();
                let _ = w.set_focus();
            }
        }))
        .plugin(tauri_plugin_dialog::init())
        .manage(app_state)
        .setup(|app| {
            use tauri::menu::{Menu, MenuItem};
            use tauri::tray::TrayIconBuilder;

            let show = MenuItem::with_id(app, "show", "显示 Seppia", true, None::<&str>)?;
            let quit = MenuItem::with_id(app, "quit", "退出", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&show, &quit])?;

            let icon = app
                .default_window_icon()
                .cloned()
                .expect("window icon missing (bundle.icon)");

            let _tray = TrayIconBuilder::new()
                .icon(icon)
                .tooltip("Seppia")
                .menu(&menu)
                .on_menu_event(|app, event| match event.id.as_ref() {
                    "show" => {
                        if let Some(w) = app.get_webview_window("main") {
                            let _ = w.show();
                            let _ = w.set_focus();
                        }
                    }
                    "quit" => {
                        std::process::exit(0);
                    }
                    _ => {}
                })
                .build(app)?;
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            monitor::get_monitor,
            engine::get_engine,
            engine::engine_present,
            engine::start_engine,
            engine::stop_engine,
            engine::restart_engine,
            config::get_settings,
            config::save_settings,
            config::get_params,
            config::save_params,
            downloads::list_downloads,
            downloads::add_download,
            downloads::download_engine,
            downloads::extract_engine,
            downloads::aria2_quit,
            catalog::get_recommendations,
            catalog::download_recommendation,
            catalog::apply_model,
        ])
        .build(tauri::generate_context!())
        .expect("error while building tauri application")
        .run(|app_handle, event| {
            // always leave the machine clean: no orphan aria2c on exit
            if let tauri::RunEvent::Exit = event {
                downloads::aria2_quit(app_handle.clone());
            }
        });
}