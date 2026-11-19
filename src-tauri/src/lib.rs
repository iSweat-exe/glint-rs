#[cfg(not(windows))]
compile_error!("Open Dock targets Windows only.");

mod apps;
mod controls;
mod geo;
mod online;
mod glass;
mod providers;
mod radios;
mod secrets;
mod shell;
mod tray;
mod updates;
mod web;
mod win;

use tauri::{Manager, RunEvent};

pub fn run() {
    let app = tauri::Builder::default()
        .plugin(tauri_plugin_store::Builder::new().build())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .manage(providers::Registry::new())
        .setup(|app| {
            let window = app.get_webview_window("dock").expect("dock window missing from tauri.conf.json");
            shell::init(app.handle(), &window);
            if let Ok(dir) = app.path().app_cache_dir() {
                apps::init_icon_cache(dir.join("icons"));
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            shell::shell_set_shape,
            shell::shell_set_interactive,
            shell::shell_set_hide_taskbar,
            shell::shell_info,
            shell::app_quit,
            shell::shell_set_follow,
            providers::provider_list,
            providers::provider_snapshot,
            providers::provider_subscribe,
            providers::provider_unsubscribe,
            providers::provider_reset,
            apps::app_icon,
            apps::app_activate,
            apps::default_pins,
            apps::installed_apps,
            tray::tray_items,
            radios::radios_state,
            radios::radio_set,
            radios::open_settings,
            web::calendar_events,
            providers::ai_usage::ai_usage_set_live,
            web::github_contributions,
            updates::update_check,
            updates::update_install,
            secrets::secret_set,
            secrets::secret_has,
            secrets::secret_delete,
            glass::glass_start,
            glass::glass_stop,
            glass::glass_set_fps,
            geo::geo_locate,
            providers::media::media_artwork,
            providers::media::media_control,
            providers::media::media_set_sources,
            controls::system_action,
            controls::system_open,
            controls::wallpaper_current,
            online::online_fetch,
        ])
        .build(tauri::generate_context!())
        .expect("error while building Open Dock");

    app.run(|_, event| {
        if let RunEvent::Exit = event {
            shell::cleanup();
        }
    });
}
