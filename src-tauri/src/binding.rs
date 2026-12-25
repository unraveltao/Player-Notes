use tauri_plugin_global_shortcut::Shortcut;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Binding {
    Registered(Shortcut),
    DoubleTap(Modifier),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Modifier {
    Ctrl,
    Alt,
    Shift,
}

pub fn parse_binding(binding: &str) -> Result<Binding, String> {
    match binding {
        "Ctrl+Ctrl" => return Ok(Binding::DoubleTap(Modifier::Ctrl)),
        "Alt+Alt" => return Ok(Binding::DoubleTap(Modifier::Alt)),
        "Shift+Shift" => return Ok(Binding::DoubleTap(Modifier::Shift)),
        _ => {}
    }
    let (prefix, key) = binding.rsplit_once('+').unwrap_or(("", binding));
    let function = matches!(
        key.as_bytes(),
        [b'F', b'1'..=b'9'] | [b'F', b'1', b'0'..=b'9'] | [b'F', b'2', b'0'..=b'4']
    );
    let valid_key = function
        || matches!(key.as_bytes(), [b'A'..=b'Z' | b'0'..=b'9'])
        || matches!(
            key,
            "Space" | "Insert" | "Home" | "End" | "PageUp" | "PageDown" | "Backquote"
        )
        || matches!(
            key.strip_prefix("Numpad").map(str::as_bytes),
            Some([b'0'..=b'9'])
        );
    if !(matches!(
        prefix,
        "Ctrl" | "Alt" | "Shift" | "Ctrl+Shift" | "Ctrl+Alt" | "Alt+Shift" | "Ctrl+Alt+Shift"
    ) || (prefix.is_empty() && function))
        || !valid_key
        || key == "F12"
    {
        return Err("Use a shortcut or double-tap. F12 is reserved.".into());
    }
    if (prefix == "Shift" && !function)
        || (prefix == "Ctrl"
            && matches!(
                key,
                "A" | "C"
                    | "F"
                    | "H"
                    | "L"
                    | "N"
                    | "O"
                    | "P"
                    | "R"
                    | "S"
                    | "T"
                    | "V"
                    | "W"
                    | "X"
                    | "Y"
                    | "Z"
                    | "Space"
                    | "Home"
                    | "End"
                    | "Insert"
            ))
        || matches!(
            binding,
            "Alt+F4"
                | "Alt+Space"
                | "Ctrl+F4"
                | "Ctrl+Shift+T"
                | "Ctrl+Shift+N"
                | "Ctrl+Shift+W"
                | "Ctrl+Shift+P"
                | "Ctrl+Shift+S"
                | "Ctrl+Shift+V"
                | "Ctrl+Shift+I"
                | "Ctrl+Shift+R"
                | "Ctrl+Alt+F4"
                | "Alt+Shift+F4"
        )
    {
        return Err(format!("{binding} is reserved. Choose another."));
    }
    binding
        .parse::<Shortcut>()
        .map(Binding::Registered)
        .map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn supports_chords_and_function_keys() {
        for key in [
            "Ctrl+Alt+Shift+P",
            "Ctrl+Shift+Q",
            "Ctrl+Alt+F11",
            "Ctrl+Alt+0",
            "Ctrl+Alt+A",
            "Alt+Shift+Z",
            "Alt+V",
            "Ctrl+M",
            "F8",
            "F24",
            "Shift+F7",
            "Ctrl+Numpad3",
            "Alt+PageUp",
            "Ctrl+Backquote",
        ] {
            assert!(
                matches!(parse_binding(key), Ok(Binding::Registered(_))),
                "{key}"
            );
        }
    }

    #[test]
    fn protects_typing_and_reserved_combinations() {
        for key in [
            "P",
            "P+P",
            "Ctrl+Shift+P",
            "Ctrl+Shift+T",
            "Ctrl+Alt+F12",
            "Ctrl+P",
            "Ctrl+Shift+",
            "Ctrl+Alt+F4",
            "Ctrl+Alt+中",
            "Ctrl+Alt+A+B",
            "Shift+X",
            "Ctrl+C",
            "Alt+F4",
            "F12",
            "F25",
            "Alt+Space",
            "Ctrl+Space",
            "Ctrl+Ctrl+A",
        ] {
            assert!(parse_binding(key).is_err(), "{key}");
        }
    }

    #[test]
    fn accepts_only_repeated_modifiers_as_double_taps() {
        for key in ["Ctrl+Ctrl", "Alt+Alt", "Shift+Shift"] {
            assert!(matches!(parse_binding(key), Ok(Binding::DoubleTap(_))));
        }
        for key in ["A+W", "P>N", "P+P", "P", "Alt+Shift", "Shift+A"] {
            assert!(parse_binding(key).is_err());
        }
    }
}
