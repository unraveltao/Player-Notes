#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod binding;
#[cfg(windows)]
mod double_tap;
mod placement;

use binding::{parse_binding, Binding};
type Active = std::sync::Mutex<Option<Binding>>;

use std::sync::{
    atomic::{AtomicBool, Ordering},
    Mutex,
};
use tauri::{
    menu::{Menu, MenuItem},
    tray::TrayIconBuilder,
    Manager, WebviewWindow,
};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};

#[tauri::command]
fn native_health() -> spike_core::Health {
    spike_core::health()
}

#[tauri::command]
fn set_recording(
    window: WebviewWindow,
    enabled: bool,
    recording: tauri::State<AtomicBool>,
) -> Result<(), String> {
    if window.label() != "main" {
        return Err("仅主窗口可以录制快捷键".into());
    }
    recording.store(enabled, Ordering::Relaxed);
    Ok(())
}
#[tauri::command]
fn bind_shortcut(
    window: WebviewWindow,
    binding: String,
    state: tauri::State<Active>,
) -> Result<(), String> {
    if window.label() != "main" {
        return Err("请在主窗口设置快捷键".into());
    }
    let next = parse_binding(&binding)?;
    let mut current = state.lock().map_err(|_| "快捷键状态不可用")?;
    if *current == Some(next) {
        return Ok(());
    }

    let app = window.app_handle();
    let manager = app.global_shortcut();
    // Reserve the replacement before giving up the active combination.
    let change = |binding: Binding, enable: bool| -> Result<(), String> {
        match binding {
            Binding::Registered(key) => {
                if enable {
                    manager
                        .register(key)
                        .map_err(|_| "快捷键可能已被占用，请换一个组合。".to_string())
                } else {
                    manager.unregister(key).map_err(|e| e.to_string())
                }
            }
            Binding::DoubleTap(modifier) => {
                #[cfg(windows)]
                {
                    app.state::<double_tap::Watch>()
                        .send(enable.then_some(modifier))
                        .map_err(|_| "双击修饰键检测不可用，请重启。".to_string())
                }
                #[cfg(not(windows))]
                {
                    let _ = modifier;
                    Err("仅 Windows 支持双击修饰键。".into())
                }
            }
        }
    };
    change(next, true)?;
    if let Some(old) = *current {
        // The watcher replaces its modifier in one message.
        if !matches!((old, next), (Binding::DoubleTap(_), Binding::DoubleTap(_))) {
            if let Err(error) = change(old, false) {
                change(next, false)
                    .map_err(|rollback| format!("请重启应用。{error} / {rollback}"))?;
                return Err(format!("无法解除原快捷键。{error}"));
            }
        }
    }
    *current = Some(next);
    Ok(())
}

#[tauri::command]
fn hide_quick(window: WebviewWindow) -> Result<(), String> {
    if window.label() != "quick" {
        return Err("仅适用于快捷栏".into());
    }
    window.hide().map_err(|e| e.to_string())
}

#[tauri::command]
fn resize_quick(window: WebviewWindow, height: u32) -> Result<(), String> {
    if window.label() != "quick" || !(56..=720).contains(&height) {
        return Err("快捷栏尺寸无效".into());
    }
    placement::layout(&window, height, false).map_err(|e| e.to_string())
}

#[tauri::command]
fn drag_quick(window: WebviewWindow) -> Result<(), String> {
    if window.label() != "quick" {
        return Err("仅适用于快捷栏".into());
    }
    window.start_dragging().map_err(|e| e.to_string())
}

fn toggle(panel: &WebviewWindow) -> tauri::Result<()> {
    if panel.is_visible()? {
        return panel.hide();
    }
    let height = panel
        .inner_size()?
        .to_logical::<u32>(panel.scale_factor()?)
        .height;
    placement::layout(panel, height, true)?;
    panel.show()?;
    panel.set_focus()?;
    panel.as_ref().set_focus()
}

fn show_settings(app: &tauri::AppHandle) -> tauri::Result<()> {
    if let Some(main) = app.get_webview_window("main") {
        // The always-on-top quick panel would cover the centered settings.
        if let Some(panel) = app.get_webview_window("quick") {
            panel.hide()?;
        }
        main.unminimize()?;
        main.show()?;
        main.set_focus()?;
    }
    Ok(())
}

fn setup_tray(app: &mut tauri::App) -> Result<(), Box<dyn std::error::Error>> {
    let settings = MenuItem::with_id(app, "open-settings", "打开设置", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "退出软件", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&settings, &quit])?;
    let icon = app
        .default_window_icon()
        .ok_or("Missing Player Notes icon")?;
    TrayIconBuilder::new()
        .icon(icon.clone())
        .tooltip("Player Notes")
        .menu(&menu)
        .on_menu_event(|app, event| match event.id().as_ref() {
            "open-settings" => {
                if let Err(error) = show_settings(app) {
                    eprintln!("Opening Player Notes settings: {error}");
                }
            }
            "quit" => app.exit(0),
            _ => {}
        })
        .build(app)?;
    Ok(())
}

fn recording(app: &tauri::AppHandle) -> bool {
    app.state::<AtomicBool>().load(Ordering::Relaxed)
}

fn toggle_quick(app: &tauri::AppHandle) {
    if let Some(panel) = app.get_webview_window("quick") {
        if let Err(error) = toggle(&panel) {
            eprintln!("Quick Panel: {error}");
        }
    }
}

fn main() {
    tauri::Builder::default()
        .setup(|app| {
            #[cfg(windows)]
            app.manage(double_tap::start(app.handle())?);
            #[cfg(windows)]
            placement::move_event_target();
            setup_tray(app)
        })
        .manage(Mutex::new(placement::Placement::default()))
        .manage(AtomicBool::new(false))
        .manage(Mutex::new(None::<Binding>))
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, _, event| {
                    if event.state == ShortcutState::Pressed && !recording(app) {
                        toggle_quick(app);
                    }
                })
                .build(),
        )
        .on_window_event(|window, event| match event {
            tauri::WindowEvent::CloseRequested { api, .. }
                if matches!(window.label(), "quick" | "main") =>
            {
                api.prevent_close();
                if window.label() == "main" {
                    window.state::<AtomicBool>().store(false, Ordering::Relaxed);
                    if let Some(panel) = window.get_webview_window("quick") {
                        if let Err(error) = panel.hide() {
                            eprintln!("Hiding Quick Panel: {error}");
                        }
                    }
                }
                if let Err(error) = window.hide() {
                    eprintln!("Hiding {}: {error}", window.label());
                }
            }
            tauri::WindowEvent::Focused(false) if window.label() == "main" => {
                window.state::<AtomicBool>().store(false, Ordering::Relaxed)
            }
            tauri::WindowEvent::Destroyed if window.label() == "main" => {
                window.app_handle().exit(0)
            }
            _ => {}
        })
        .invoke_handler(tauri::generate_handler![
            native_health,
            bind_shortcut,
            set_recording,
            resize_quick,
            drag_quick,
            hide_quick
        ])
        .run(tauri::generate_context!())
        .expect("error while running Player Notes P0 shell");
}
