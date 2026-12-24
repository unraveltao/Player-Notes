use std::sync::Mutex;
use tauri::{Manager, PhysicalPosition, PhysicalSize, WebviewWindow};

type Point = PhysicalPosition<i32>;

#[derive(Default)]
pub struct Placement {
    anchor: Option<Point>,
    last: Option<Point>,
    manual: bool,
}

fn clamp_axis(value: i32, origin: i32, available: u32, extent: u32) -> i32 {
    value.clamp(
        origin,
        origin.saturating_add(available.saturating_sub(extent) as i32),
    )
}

impl Placement {
    fn locate(&mut self, current: Point, cursor: Option<Point>) -> Point {
        // Detect a native drag by comparing with the last position we requested.
        if self.last.is_some_and(|last| last != current) {
            self.manual = true;
            self.anchor = Some(current);
        }
        if !self.manual && cursor.is_some() {
            self.anchor = cursor;
        }
        self.anchor.unwrap_or(current)
    }
}

pub fn layout(panel: &WebviewWindow, height: u32, opening: bool) -> tauri::Result<()> {
    let state = panel.state::<Mutex<Placement>>();
    let mut placement = state.lock().unwrap_or_else(|e| e.into_inner());
    let current = panel.outer_position()?;
    let cursor = if opening && !placement.manual {
        panel.cursor_position().ok()
    } else {
        None
    };
    let moved = placement.last.is_some_and(|last| last != current);
    let monitor = if let Some(point) = cursor.filter(|_| !moved) {
        panel.monitor_from_point(point.x, point.y)?
    } else {
        None
    };
    let Some(monitor) = monitor.or(panel.current_monitor()?) else {
        return panel.set_size(tauri::LogicalSize::new(520, height));
    };
    let scale = monitor.scale_factor();
    let area = monitor.work_area();
    let width = (520.0 * scale).round() as u32;
    let height = ((height as f64 * scale).round() as u32).min(area.size.height);
    let near_pointer = cursor.map(|p| {
        Point::new(
            p.x as i32 - (width / 2) as i32,
            p.y as i32 - (28.0 * scale) as i32,
        )
    });
    let anchor = placement.locate(current, near_pointer);
    let pos = Point::new(
        clamp_axis(anchor.x, area.position.x, area.size.width, width),
        clamp_axis(anchor.y, area.position.y, area.size.height, height),
    );
    if current != pos {
        panel.set_position(pos)?;
    }
    placement.last = Some(pos);
    panel.set_size(PhysicalSize::new(width, height))
}

// Tao 0.38 needs its layered message target visible for WM_PAINT.
// Keep its native frame outside the desktop without hiding or destroying it.
#[cfg(windows)]
pub fn move_event_target() {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        FindWindowExW, GetWindowThreadProcessId, SetWindowPos, SWP_NOACTIVATE, SWP_NOSIZE,
        SWP_NOZORDER,
    };
    let class = windows_sys::w!("Tao Thread Event Target");
    let mut hwnd = std::ptr::null_mut();
    unsafe {
        loop {
            hwnd = FindWindowExW(std::ptr::null_mut(), hwnd, class, std::ptr::null());
            if hwnd.is_null() {
                break;
            }
            let mut pid = 0;
            GetWindowThreadProcessId(hwnd, &mut pid);
            if pid == std::process::id() {
                if SetWindowPos(
                    hwnd,
                    std::ptr::null_mut(),
                    -32000,
                    -32000,
                    0,
                    0,
                    SWP_NOACTIVATE | SWP_NOSIZE | SWP_NOZORDER,
                ) == 0
                {
                    eprintln!("Moving event target: {}", std::io::Error::last_os_error());
                }
                break;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn follows_pointer_until_drag_and_keeps_anchor_during_resize() {
        let mut p = Placement::default();
        let start = Point::new(100, 200);
        let next = Point::new(200, 300);
        let drag = Point::new(-500, 400);
        assert_eq!(p.locate(start, Some(next)), next);
        p.last = Some(next);
        assert_eq!(p.locate(next, None), next);
        assert_eq!(p.locate(next, Some(start)), start);
        p.last = Some(start);
        assert_eq!(p.locate(drag, Some(start)), drag);
        p.last = Some(next);
        assert_eq!(p.locate(next, None), drag);
    }

    #[test]
    fn respects_negative_monitor_and_work_area() {
        assert_eq!(clamp_axis(-2000, -1920, 1920, 780), -1920);
        assert_eq!(clamp_axis(-20, -1920, 1920, 780), -780);
        assert_eq!(clamp_axis(800, 0, 1080, 900), 180);
        assert_eq!(clamp_axis(0, 20, 500, 780), 20);
    }
}
