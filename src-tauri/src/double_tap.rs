use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Manager};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, GetLastInputInfo, LASTINPUTINFO, VK_CONTROL, VK_LWIN, VK_MENU, VK_RWIN,
    VK_SHIFT,
};

use super::binding::Modifier;

const MAX_PRESS: Duration = Duration::from_millis(230);
const MAX_GAP: Duration = Duration::from_millis(350);

#[derive(Default)]
struct Gesture {
    ready: bool,
    input_stamp: Option<u32>,
    pressed: Option<Instant>,
    released: Option<Instant>,
}

impl Gesture {
    // Ignore intervening input without reading its keys or text.
    fn observe(&mut self, down: bool, stamp: u32, now: Instant) -> bool {
        let changed = self
            .input_stamp
            .replace(stamp)
            .is_some_and(|old| old != stamp);
        if changed && down == self.pressed.is_some() {
            *self = Self::default();
        }
        self.sample(down, now)
    }

    fn sample(&mut self, down: bool, now: Instant) -> bool {
        // Start only after all recording keys have been released.
        if !self.ready {
            self.ready = !down;
            return false;
        }
        if down {
            self.pressed.get_or_insert(now);
            return false;
        }
        let Some(start) = self.pressed.take() else {
            return false;
        };
        if now.duration_since(start) > MAX_PRESS {
            self.released = None;
            return false;
        }
        if self
            .released
            .take()
            .is_some_and(|last| start.duration_since(last) <= MAX_GAP)
        {
            return true;
        }
        self.released = Some(now);
        false
    }
}

fn down(code: u16) -> bool {
    // Only modifier states are sampled, never printable keys or text.
    unsafe { GetAsyncKeyState(i32::from(code)) < 0 }
}

pub type Watch = Sender<Option<Modifier>>;

pub fn start(app: &AppHandle) -> std::io::Result<Watch> {
    let (tx, rx) = mpsc::channel::<Option<Modifier>>();
    let handle = app.clone();
    std::thread::Builder::new()
        .name("double-tap".into())
        .spawn(move || {
            let mut selected: Option<Modifier> = None;
            let mut gesture = Gesture::default();
            loop {
                // No keyboard polling at all for normal registered shortcuts.
                let Some(modifier) = selected else {
                    let Ok(next) = rx.recv() else { break };
                    selected = next;
                    continue;
                };
                match rx.recv_timeout(Duration::from_millis(8)) {
                    Ok(next) => {
                        selected = next;
                        gesture = Gesture::default();
                        continue;
                    }
                    Err(RecvTimeoutError::Disconnected) => break,
                    Err(RecvTimeoutError::Timeout) => {}
                }

                let code = match modifier {
                    Modifier::Ctrl => VK_CONTROL,
                    Modifier::Alt => VK_MENU,
                    Modifier::Shift => VK_SHIFT,
                };
                if super::recording(&handle)
                    || [VK_CONTROL, VK_MENU, VK_SHIFT, VK_LWIN, VK_RWIN]
                        .into_iter()
                        .any(|other| other != code && down(other))
                {
                    gesture = Gesture::default();
                    continue;
                }

                let mut input = LASTINPUTINFO {
                    cbSize: std::mem::size_of::<LASTINPUTINFO>() as u32,
                    dwTime: 0,
                };
                if unsafe { GetLastInputInfo(&mut input) } == 0 {
                    gesture = Gesture::default();
                    continue;
                }
                if gesture.observe(down(code), input.dwTime, Instant::now()) {
                    let app = handle.clone();
                    if handle
                        .run_on_main_thread(move || {
                            if super::recording(&app) {
                                return;
                            }
                            let state = app.state::<super::Active>();
                            if state.lock().is_ok_and(|current| {
                                *current == Some(super::Binding::DoubleTap(modifier))
                            }) {
                                super::toggle_quick(&app);
                            }
                        })
                        .is_err()
                    {
                        break;
                    }
                }
            }
        })?;
    Ok(tx)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn double_release_fires_once_and_ignores_initial_held_key() {
        let mut g = Gesture::default();
        let t = Instant::now();
        let mut sample = |down, ms| g.sample(down, t + Duration::from_millis(ms));
        for (ms, down) in [
            (0, true),
            (20, false),
            (50, true),
            (80, false),
            (140, true),
            (150, true),
        ] {
            assert!(!sample(down, ms));
        }
        assert!(sample(false, 180));
        assert!(!sample(false, 190));
        assert!(!sample(true, 230));
        assert!(!sample(false, 270));
    }
    #[test]

    fn other_input_during_press_or_gap_cancels_taps() {
        for interruption in [50, 110] {
            let mut gesture = Gesture::default();
            let start = Instant::now();
            for ms in [0, 20, 50, 80, 110, 140, 180] {
                let down = (20..80).contains(&ms) || ms == 140;
                let stamp = match ms {
                    50 if interruption != ms => 20,
                    110 if interruption != ms => 80,
                    _ => ms,
                };
                assert!(!gesture.observe(down, stamp, start + Duration::from_millis(ms.into())));
            }
        }
    }
    #[test]
    fn slow_or_held_taps_do_not_fire() {
        let mut g = Gesture::default();
        let t = Instant::now();
        for (ms, down) in [
            (0, false),
            (20, true),
            (50, false),
            (500, true),
            (550, false),
            (590, true),
            (900, false),
            (950, true),
            (990, false),
        ] {
            assert!(!g.sample(down, t + Duration::from_millis(ms)));
        }
    }
}
