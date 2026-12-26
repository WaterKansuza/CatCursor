#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod mouse_hook;

use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use std::sync::Mutex;
use tauri::{
    menu::{Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    AppHandle, Emitter, Manager, PhysicalPosition, PhysicalSize, RunEvent, State, WindowEvent,
};
use tauri_plugin_autostart::{MacosLauncher, ManagerExt};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
struct Settings {
    enabled: bool,
    coat: String,
    size: f64,
    sit_after: f64,
    sleep_after: f64,
    follow: bool,
    clicks: bool,
    drag_stretch: bool,
    system_loading: bool,
    volume_meow: bool,
    scroll_roll: bool,
    shake: bool,
    idle_sleep: bool,
    sound: bool,
    volume: f64,
    autostart: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            enabled: true,
            coat: "black".into(),
            size: 1.0,
            sit_after: 1.0,
            sleep_after: 2.2,
            follow: true,
            clicks: true,
            drag_stretch: true,
            system_loading: true,
            volume_meow: true,
            scroll_roll: true,
            shake: true,
            idle_sleep: true,
            sound: true,
            volume: 0.7,
            autostart: false,
        }
    }
}
struct AppState {
    settings: Mutex<Settings>,
    config_path: PathBuf,
}

fn load_settings(path: &PathBuf) -> Settings {
    fs::read_to_string(path)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

fn save_settings(path: &PathBuf, settings: &Settings) {
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    if let Ok(json) = serde_json::to_string_pretty(settings) {
        let _ = fs::write(path, json);
    }
}

fn show_settings_window(app: &AppHandle) {
    if let Some(win) = app.get_webview_window("settings") {
        let _ = win.show();
        let _ = win.unminimize();
        let _ = win.set_focus();
    }
}

fn apply_autostart(app: &AppHandle, enabled: bool) {
    let mgr = app.autolaunch();
    if enabled {
        let _ = mgr.enable();
    } else {
        let _ = mgr.disable();
    }
}

#[tauri::command]
fn get_settings(state: State<'_, AppState>) -> Settings {
    state.settings.lock().unwrap().clone()
}

#[tauri::command]
fn set_settings(app: AppHandle, state: State<'_, AppState>, mut settings: Settings) -> Settings {
    settings.size = settings.size.clamp(0.25, 4.0);
    settings.sit_after = settings.sit_after.max(0.0);
    settings.sleep_after = settings.sleep_after.max(0.0);
    settings.volume = settings.volume.clamp(0.0, 1.0);

    apply_autostart(&app, settings.autostart);
    save_settings(&state.config_path, &settings);

    {
        let mut cur = state.settings.lock().unwrap();
        *cur = settings.clone();
    }

    let _ = app.emit_to("overlay", "settings-changed", settings.clone());
    let _ = app.emit_to("settings", "settings-changed", settings.clone());
    settings
}

#[tauri::command]
fn trigger_action(app: AppHandle, action: String) {
    let _ = app.emit_to("overlay", "cat-action", action);
}

#[tauri::command]
fn get_overlay_bounds() -> mouse_hook::Bounds {
    mouse_hook::virtual_screen_bounds()
}

#[tauri::command]
fn get_cursor_pos() -> (i32, i32) {
    mouse_hook::cursor_pos()
}

#[tauri::command]
fn hide_settings(app: AppHandle) {
    if let Some(win) = app.get_webview_window("settings") {
        let _ = win.hide();
    }
}

#[tauri::command]
fn quit_app(app: AppHandle) {
    mouse_hook::stop();
    app.exit(0);
}

fn main() {
    let start_hidden = std::env::args().any(|a| a == "--hidden");

    let app = tauri::Builder::default()
        .plugin(tauri_plugin_autostart::init(
            MacosLauncher::LaunchAgent,
            Some(vec!["--hidden"]),
        ))
        .invoke_handler(tauri::generate_handler![
            get_settings,
            set_settings,
            trigger_action,
            get_overlay_bounds,
            get_cursor_pos,
            hide_settings,
            quit_app,
        ])
        .setup(move |app| {
            let config_path = app
                .path()
                .app_config_dir()
                .unwrap_or_else(|_| PathBuf::from("."))
                .join("settings.json");

            let mut settings = load_settings(&config_path);
            if let Ok(is_auto) = app.autolaunch().is_enabled() {
                settings.autostart = is_auto;
            }

            app.manage(AppState {
                settings: Mutex::new(settings),
                config_path,
            });

            // Thiết lập cửa sổ overlay phủ màn hình, xuyên chuột 100%
            if let Some(overlay) = app.get_webview_window("overlay") {
                let b = mouse_hook::virtual_screen_bounds();
                let _ = overlay.set_position(PhysicalPosition::new(b.x, b.y));
                let _ = overlay.set_size(PhysicalSize::new(b.width as u32, b.height as u32));
                let _ = overlay.set_always_on_top(true);
                let _ = overlay.set_ignore_cursor_events(true);
            }

            if start_hidden {
                if let Some(win) = app.get_webview_window("settings") {
                    let _ = win.hide();
                }
            }

            // System Tray icon (không đặt menu nổi trên màn hình)
            let open_i = MenuItem::with_id(app, "open", "Mở cài đặt", true, None::<&str>)?;
            let toggle_i = MenuItem::with_id(app, "toggle", "Hiện / Ẩn thú", true, None::<&str>)?;
            let quit_i = MenuItem::with_id(app, "quit", "Thoát", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&open_i, &toggle_i, &quit_i])?;

            let mut tray = TrayIconBuilder::new()
                .tooltip("CatCursor")
                .menu(&menu)
                .show_menu_on_left_click(false)
                .on_menu_event(|app, event| match event.id.as_ref() {
                    "open" => show_settings_window(app),
                    "toggle" => {
                        let state = app.state::<AppState>();
                        let updated = {
                            let mut s = state.settings.lock().unwrap();
                            s.enabled = !s.enabled;
                            save_settings(&state.config_path, &s);
                            s.clone()
                        };
                        let _ = app.emit_to("overlay", "settings-changed", updated.clone());
                        let _ = app.emit_to("settings", "settings-changed", updated);
                    }
                    "quit" => {
                        mouse_hook::stop();
                        app.exit(0);
                    }
                    _ => {}
                })
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } = event
                    {
                        show_settings_window(tray.app_handle());
                    }
                });

            if let Some(icon) = app.default_window_icon() {
                tray = tray.icon(icon.clone());
            }
            let _tray = tray.build(app)?;

            // Bắt đầu hook chuột toàn hệ thống
            mouse_hook::start(app.handle().clone());

            Ok(())
        })
        .on_window_event(|window, event| {
            // Bấm X ở cửa sổ cài đặt chỉ ẩn xuống khay hệ thống, thú vẫn chạy
            if window.label() == "settings" {
                if let WindowEvent::CloseRequested { api, .. } = event {
                    let _ = window.hide();
                    api.prevent_close();
                }
            }
        })
        .build(tauri::generate_context!())
        .expect("lỗi khởi tạo CatCursor");

    app.run(|_app_handle, event| {
        if let RunEvent::Exit = event {
            mouse_hook::stop();
        }
    });
}