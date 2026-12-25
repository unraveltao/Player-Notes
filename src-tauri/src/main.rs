#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod binding;
#[cfg(windows)]
mod double_tap;
mod orb;
mod placement;

use binding::{parse_binding, Binding};
type Active = std::sync::Mutex<Option<Binding>>;

use std::sync::{
    atomic::{AtomicBool, Ordering},
    Mutex,
};
use tauri::{
    menu::{Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    Emitter, Manager, WebviewWindow,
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
    if window.label() != "quick" {
        return Err("Only the quick panel can record shortcuts.".into());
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
    if window.label() != "quick" {
        return Err("Quick panel only.".into());
    }
    let next = parse_binding(&binding)?;
    let mut current = state.lock().map_err(|_| "Shortcut unavailable.")?;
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
                        .map_err(|_| "Shortcut in use. Choose another.".to_string())
                } else {
                    manager.unregister(key).map_err(|e| e.to_string())
                }
            }
            Binding::DoubleTap(modifier) => {
                #[cfg(windows)]
                {
                    app.state::<double_tap::Watch>()
                        .send(enable.then_some(modifier))
                        .map_err(|_| "Double-tap unavailable. Restart the app.".to_string())
                }
                #[cfg(not(windows))]
                {
                    let _ = modifier;
                    Err("Double-tap requires Windows.".into())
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
                    .map_err(|rollback| format!("Restart the app. {error} / {rollback}"))?;
                return Err(format!("Could not release shortcut. {error}"));
            }
        }
    }
    *current = Some(next);
    Ok(())
}

#[tauri::command]
fn hide_quick(window: WebviewWindow) -> Result<(), String> {
    if window.label() != "quick" {
        return Err("Quick panel only.".into());
    }
    hide_panel(&window).map_err(|e| e.to_string())
}

#[tauri::command]
fn resize_quick(window: WebviewWindow, height: u32) -> Result<(), String> {
    if window.label() != "quick" || !(56..=720).contains(&height) {
        return Err("Invalid panel size.".into());
    }
    placement::layout(&window, height, false).map_err(|e| e.to_string())
}

#[tauri::command]
fn drag_quick(window: WebviewWindow) -> Result<(), String> {
    if window.label() != "quick" {
        return Err("Quick panel only.".into());
    }
    window.start_dragging().map_err(|e| e.to_string())
}

fn hide_panel(panel: &WebviewWindow) -> tauri::Result<()> {
    panel.hide()?;
    orb::pause(panel.app_handle(), false);
    Ok(())
}

fn show_panel(panel: &WebviewWindow) -> tauri::Result<()> {
    let height = panel
        .inner_size()?
        .to_logical::<u32>(panel.scale_factor()?)
        .height;
    placement::layout(panel, height, true)?;
    panel.show()?;
    orb::pause(panel.app_handle(), true);
    panel.set_focus()?;
    panel.as_ref().set_focus()
}

fn tray_panel(app: &tauri::AppHandle, mode: &str) -> tauri::Result<()> {
    if let Some(panel) = app.get_webview_window("quick") {
        panel.emit_to("quick", "tray-panel", mode)?;
        show_panel(&panel)?;
    }
    Ok(())
}

fn setup_tray(app: &mut tauri::App) -> Result<(), Box<dyn std::error::Error>> {
    let settings = MenuItem::with_id(app, "open-settings", "Change shortcut", true, None::<&str>)?;
    let letters = MenuItem::with_id(app, "letters", "Orb letters", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&settings, &letters, &quit])?;
    let icon = app
        .default_window_icon()
        .ok_or("Missing Player Notes icon")?;
    TrayIconBuilder::new()
        .icon(icon.clone())
        .tooltip("Player Notes")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_tray_icon_event(|tray, event| {
            if matches!(
                event,
                TrayIconEvent::Click {
                    button: MouseButton::Left,
                    button_state: MouseButtonState::Up,
                    ..
                }
            ) {
                if let Err(error) = tray_panel(tray.app_handle(), "search") {
                    eprintln!("Opening search: {error}");
                }
            }
        })
        .on_menu_event(|app, event| match event.id().as_ref() {
            "open-settings" => {
                if let Err(error) = tray_panel(app, "shortcut") {
                    eprintln!("Opening Player Notes settings: {error}");
                }
            }
            "letters" => {
                if let Err(error) = tray_panel(app, "letters") {
                    eprintln!("Orb settings: {error}");
                }
            }
            "quit" => {
                if let Some(panel) = app.get_webview_window("quick") {
                    if panel.emit("flush-quit", ()).is_err() {
                        let _ = show_panel(&panel);
                    }
                }
            }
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
        let result = match panel.is_visible() {
            Ok(true) => hide_panel(&panel),
            Ok(false) => show_panel(&panel),
            Err(error) => Err(error),
        };
        if let Err(error) = result {
            eprintln!("Quick Panel: {error}");
        }
    }
}

use spike_core::store::{directory, Notebook, Store};
type Library = Mutex<Store>;

fn quick_only(window: &WebviewWindow) -> Result<(), String> {
    if window.label() == "quick" {
        Ok(())
    } else {
        Err("Quick panel only".into())
    }
}

#[tauri::command]
fn load_notebook(window: WebviewWindow, state: tauri::State<Library>) -> Result<Notebook, String> {
    quick_only(&window)?;
    state.lock().map_err(|_| "Database unavailable")?.read()
}
#[tauri::command]
fn notebook_revision(window: WebviewWindow, state: tauri::State<Library>) -> Result<u64, String> {
    quick_only(&window)?;
    state.lock().map_err(|_| "Database unavailable")?.revision()
}
#[tauri::command]
fn save_notebook(
    window: WebviewWindow,
    state: tauri::State<Library>,
    book: Notebook,
) -> Result<u64, String> {
    quick_only(&window)?;
    state
        .lock()
        .map_err(|_| "Database unavailable")?
        .save(&book)
}
#[tauri::command]
fn finish_quit(window: WebviewWindow, saved: bool) -> Result<(), String> {
    quick_only(&window)?;
    if saved {
        window.app_handle().exit(0)
    } else {
        show_panel(&window).map_err(|e| e.to_string())?
    }
    Ok(())
}

fn startup() -> Result<(std::fs::File, Store), String> {
    let dir = directory()?;
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let lock = std::fs::File::options()
        .create(true)
        .write(true)
        .truncate(false)
        .open(dir.join("desktop.lock"))
        .map_err(|e| e.to_string())?;
    lock.try_lock()
        .map_err(|_| "Cannot lock library. Check whether Player Notes is already running.")?;
    Ok((lock, Store::open(&dir, true)?))
}

fn main() {
    let (_lock, store) = match startup() {
        Ok(pair) => pair,
        Err(err) => {
            eprintln!("{err}");
            #[cfg(windows)]
            unsafe {
                let message: Vec<u16> = err.encode_utf16().chain([0]).collect();
                windows_sys::Win32::UI::WindowsAndMessaging::MessageBoxW(
                    std::ptr::null_mut(),
                    message.as_ptr(),
                    windows_sys::core::w!("Player Notes"),
                    16,
                );
            }
            return;
        }
    };
    tauri::Builder::default()
        .manage(Mutex::new(store))
        .setup(|app| {
            #[cfg(windows)]
            app.manage(double_tap::start(app.handle())?);
            #[cfg(windows)]
            placement::move_event_target();
            orb::setup(app.handle())?;
            setup_tray(app)
        })
        .manage(Mutex::new(orb::Orb::default()))
        .manage(Mutex::new(placement::Placement::default()))
        .manage(AtomicBool::new(false))
        .manage(Mutex::new(None::<Binding>))
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, shortcut, event| {
                    if event.state == ShortcutState::Pressed && !recording(app) {
                        let primary = app
                            .state::<Active>()
                            .lock()
                            .is_ok_and(|binding| *binding == Some(Binding::Registered(*shortcut)));
                        if primary {
                            toggle_quick(app);
                        } else {
                            orb::pressed(app, shortcut);
                        }
                    }
                })
                .build(),
        )
        .on_window_event(|window, event| match event {
            tauri::WindowEvent::CloseRequested { api, .. } if window.label() == "quick" => {
                api.prevent_close();
                if let Some(panel) = window.get_webview_window("quick") {
                    if let Err(error) = hide_panel(&panel) {
                        eprintln!("Hiding panel: {error}");
                    }
                }
            }
            tauri::WindowEvent::Focused(false) if window.label() == "quick" => {
                window.state::<AtomicBool>().store(false, Ordering::Relaxed)
            }
            _ => {}
        })
        .invoke_handler(tauri::generate_handler![
            orb::orb_status,
            orb::orb_action,
            native_health,
            load_notebook,
            save_notebook,
            notebook_revision,
            finish_quit,
            bind_shortcut,
            set_recording,
            resize_quick,
            drag_quick,
            hide_quick
        ])
        .run(tauri::generate_context!())
        .expect("error while running Player Notes P0 shell");
}
