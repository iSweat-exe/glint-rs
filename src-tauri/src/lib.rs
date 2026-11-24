#[cfg(not(windows))]
compile_error!("Glint targets Windows only.");

mod accent;
mod apps;
mod autostart;
mod bluetooth;
mod config_file;
mod controls;
mod diagnostics;
mod geo;
mod glass;
mod home;
mod i18n;
mod launcher;
mod migrate;
mod mixer;
mod online;
mod ping;
mod previews;
mod providers;
mod radios;
mod secrets;
mod shell;
mod stats;
mod tray;
mod tray_spy;
mod updates;
mod wallpaper_engine;
mod web;
mod win;

use tauri::{Manager, RunEvent};

pub fn run() {
    // The uninstaller runs this (src-tauri/windows/hooks.nsi): put the
    // taskbar back without starting the dock.
    if std::env::args().any(|a| a == "--restore-taskbar") {
        if let Some(dir) = migrate::roaming_dir() {
            shell::taskbar::restore(&shell::taskbar::marker_path(&dir));
        }
        return;
    }
    stats::mark_boot();
    // Before Tauri opens the WebView2 profile: localStorage must already be in place.
    let migrated = migrate::run();
    let app = tauri::Builder::default()
        .plugin(diagnostics::plugin())
        .plugin(tauri_plugin_store::Builder::new().build())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .manage(providers::Registry::new())
        .setup(move |app| {
            diagnostics::init(app.handle());
            migrate::report(&migrated);
            let window = app
                .get_webview_window("dock")
                .expect("dock window missing from tauri.conf.json");
            shell::init(app.handle(), &window);
            launcher::spawn(app.handle().clone());
            // Before anything asks for a tray menu: the apps take a moment to answer.
            tray_spy::start();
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
            shell::shell_set_reserve,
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
            tray_spy::tray_menu,
            radios::radios_state,
            radios::radio_set,
            radios::open_settings,
            bluetooth::bluetooth_devices,
            web::calendar_events,
            providers::ai_usage::ai_usage_set_live,
            web::github_contributions,
            updates::update_check,
            updates::update_install,
            secrets::secret_set,
            secrets::secret_has,
            secrets::secret_delete,
            config_file::config_export,
            config_file::config_import,
            geo::geo_locate,
            glass::glass_start,
            glass::glass_stop,
            glass::glass_set_fps,
            glass::glass_ack,
            glass::glass_stats,
            glass::glass_full_frame,
            glass::glass_native_start,
            glass::glass_native_surfaces,
            glass::glass_native_look,
            autostart::autostart_get,
            autostart::autostart_set,
            providers::ai_usage::claude_account,
            providers::ai_usage::claude_sign_in,
            providers::clipboard::clipboard_use,
            providers::clipboard::clipboard_pin,
            providers::clipboard::clipboard_delete,
            providers::media::media_artwork,
            providers::media::media_control,
            providers::media::media_set_sources,
            controls::system_action,
            mixer::audio_apps,
            mixer::audio_app_set,
            controls::system_open,
            controls::wallpaper_current,
            controls::wallpaper_gallery,
            controls::wallpaper_apply,
            wallpaper_engine::wallpaper_engine_current,
            wallpaper_engine::wallpaper_engine_preview,
            wallpaper_engine::wallpaper_engine_control,
            accent::wallpaper_accent,
            online::online_fetch,
            home::home_status,
            home::home_devices,
            home::home_set,
            home::home_ha_connect,
            home::home_hue_discover,
            home::home_hue_pair,
            home::home_forget,
            ping::ping_send,
            stats::app_stats,
            previews::app_windows,
            previews::preview_show,
            previews::preview_hide,
            previews::window_focus,
            previews::window_close,
            launcher::launcher_hotkey,
            launcher::dock_focus_hotkey,
            launcher::dock_focus_release,
            diagnostics::log_frontend,
            diagnostics::diagnostics_open_logs,
            diagnostics::diagnostics_last_crash,
            i18n::i18n_system_locale,
            i18n::i18n_set_locale,
        ])
        .build(tauri::generate_context!())
        .expect("error while building Glint");

    app.run(|_, event| {
        if let RunEvent::Exit = event {
            log::info!("Glint exiting");
            shell::cleanup();
        }
    });
}
