use std::sync::Mutex;
use tauri::{AppHandle, Emitter, Manager, WebviewWindow};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut};

#[derive(Clone, serde::Serialize)]
pub struct Status {
    enabled: bool,
    keys: String,
    paused: bool,
}

pub struct Orb {
    status: Status,
    reserved: Vec<(u8, Shortcut)>,
}

fn letters(keys: &str) -> Result<Vec<u8>, String> {
    let mut codes = Vec::new();
    for key in keys.split('+') {
        match key.as_bytes() {
            [c @ b'A'..=b'Z'] if !codes.contains(c) => codes.push(*c),
            _ => return Err("Use distinct letters A–Z.".into()),
        }
    }
    Ok(codes)
}

fn complete(keys: &[(u8, Shortcut)], pressed: &Shortcut, down: impl Fn(u8) -> bool) -> bool {
    keys.iter().any(|(_, key)| key == pressed)
        && keys.iter().all(|(code, key)| key == pressed || down(*code))
}

pub fn pressed(app: &AppHandle, shortcut: &Shortcut) {
    let state = app.state::<Mutex<Orb>>();
    let matches = state.lock().is_ok_and(|orb| {
        orb.status.enabled
            && !orb.status.paused
            && complete(&orb.reserved, shortcut, |code| {
                #[cfg(windows)]
                unsafe {
                    windows_sys::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState(code.into())
                        < 0
                }
                #[cfg(not(windows))]
                {
                    let _ = code;
                    false
                }
            })
    });
    if matches {
        if let Err(error) = super::tray_panel(app, "search") {
            eprintln!("Orb search: {error}");
        }
    }
}

impl Orb {
    // Reserve every component before a chord starts. Waiting for the last
    // letter would let the foreground application receive the first one.
    fn reserve(
        &mut self,
        codes: &[u8],
        mut change: impl FnMut(Shortcut, bool) -> bool,
    ) -> Result<(), String> {
        if self
            .reserved
            .iter()
            .map(|(code, _)| *code)
            .eq(codes.iter().copied())
        {
            return Ok(());
        }
        let release = |keys: &mut Vec<(u8, Shortcut)>,
                       change: &mut dyn FnMut(Shortcut, bool) -> bool| {
            keys.retain(|(_, key)| !change(*key, false));
            if keys.is_empty() {
                Ok(())
            } else {
                Err("Release failed. Quit Player Notes to free keys.".to_string())
            }
        };
        release(&mut self.reserved, &mut change)?;
        for &code in codes {
            let letter = char::from(code);
            let key = letter
                .to_string()
                .parse::<Shortcut>()
                .map_err(|e| e.to_string())?;
            if !change(key, true) {
                release(&mut self.reserved, &mut change)?;
                return Err(format!("{letter} is in use. Choose another letter."));
            }
            self.reserved.push((code, key));
        }
        Ok(())
    }

    fn update(&mut self, app: &AppHandle, mut next: Status) -> Result<Status, String> {
        let keys = letters(&next.keys)?;
        let requested = if next.enabled && !next.paused {
            keys.as_slice()
        } else {
            &[]
        };
        let manager = app.global_shortcut();
        let result = self.reserve(requested, |key, enable| {
            if enable {
                manager.register(key).is_ok()
            } else {
                manager.unregister(key).is_ok()
            }
        });
        if result.is_err() {
            next.enabled = !self.reserved.is_empty();
        }
        self.status = next.clone();
        app.emit_to("orb", "orb-status", &next)
            .map_err(|e| e.to_string())?;
        if let Err(error) = result {
            app.emit_to("orb", "orb-error", &error)
                .map_err(|e| e.to_string())?;
            return Err(error);
        }
        Ok(next)
    }
}

pub fn pause(app: &AppHandle, paused: bool) {
    let state = app.state::<Mutex<Orb>>();
    let mut orb = state.lock().unwrap_or_else(|e| e.into_inner());
    let mut next = orb.status.clone();
    next.paused = paused;
    if let Err(error) = orb.update(app, next) {
        eprintln!("Orb status: {error}");
    }
}

#[tauri::command]
pub fn orb_status(
    window: WebviewWindow,
    state: tauri::State<Mutex<Orb>>,
    enabled: Option<bool>,
    keys: Option<String>,
) -> Result<Status, String> {
    let mut orb = state.lock().map_err(|_| "Orb unavailable.")?;
    let mut next = orb.status.clone();
    match (window.label(), enabled, keys) {
        ("orb", Some(value), None) => next.enabled = value,
        ("quick", None, Some(keys)) => next.keys = keys,
        ("orb" | "quick", None, None) => return Ok(next),
        _ => return Err("Invalid orb request.".into()),
    }
    orb.update(window.app_handle(), next)
}

#[tauri::command]
pub fn orb_action(window: WebviewWindow, action: String) -> Result<(), String> {
    if window.label() != "orb" {
        return Err("Orb only.".into());
    }
    match action.as_str() {
        "drag" => window.start_dragging(),
        "settings" => super::tray_panel(window.app_handle(), "letters"),
        _ => return Err("Invalid orb action.".into()),
    }
    .map_err(|e| e.to_string())
}

impl Default for Orb {
    fn default() -> Self {
        Self {
            status: Status {
                enabled: false,
                keys: "V".into(),
                paused: false,
            },
            reserved: Vec::new(),
        }
    }
}

pub fn setup(app: &AppHandle) -> Result<(), Box<dyn std::error::Error>> {
    if let Some(orb) = app.get_webview_window("orb") {
        if let Some(monitor) = orb.primary_monitor()? {
            let area = monitor.work_area();
            let margin = (60.0 * monitor.scale_factor()) as i32;
            orb.set_position(tauri::PhysicalPosition::new(
                area.position.x + area.size.width as i32 - margin,
                area.position.y + area.size.height as i32 / 2,
            ))?;
        }
        orb.set_size(tauri::LogicalSize::new(34, 34))?;
        orb.show()?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_distinct_ascii_letters() {
        assert_eq!(letters("W+A+S").unwrap(), b"WAS");
        for invalid in ["", "A+A", "A+", "A+1", "Ctrl+V", "AB", "a"] {
            assert!(letters(invalid).is_err());
        }
    }
    #[test]
    fn only_trigger_when_all_other_letters_are_held() {
        let mut orb = Orb::default();
        orb.reserve(b"AW", |_, _| true).unwrap();
        let a = orb.reserved[0].1;
        let w = orb.reserved[1].1;
        assert!(!complete(&orb.reserved, &a, |_| false));
        assert!(complete(&orb.reserved, &a, |code| code == b'W'));
        assert!(complete(&orb.reserved, &w, |code| code == b'A'));
        assert!(!complete(&orb.reserved, &"Z".parse().unwrap(), |_| true));
        orb.reserve(b"A", |_, _| true).unwrap();
        assert!(complete(&orb.reserved, &a, |_| false));
        orb.reserve(&[], |_, _| true).unwrap();
        assert!(!complete(&orb.reserved, &a, |_| true));
    }

    #[test]
    fn conflicts_release_earlier_letters_and_failed_cleanup_can_retry() {
        let mut orb = Orb::default();
        let mut changes = Vec::new();
        assert!(orb
            .reserve(b"AW", |key, enable| {
                changes.push(enable);
                key != "W".parse::<Shortcut>().unwrap()
            })
            .is_err());
        assert_eq!(changes, [true, true, false]);
        assert!(orb.reserved.is_empty());
        orb.reserve(b"V", |_, _| true).unwrap();
        assert!(orb.reserve(&[], |_, _| false).is_err());
        assert_eq!(orb.reserved.len(), 1);
        orb.reserve(&[], |_, _| true).unwrap();
        assert!(orb.reserved.is_empty());
    }
}
