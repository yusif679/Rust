use serde::Serialize;
use std::{collections::{BTreeMap, VecDeque}, sync::Mutex, time::Instant};

// Supported keys grouped by keyboard rows.
const GROUPS: &[&[&str]] = &[
    &["Escape", "F1", "F2", "F3", "F4", "F5", "F6", "F7", "F8", "F9", "F10", "F11", "F12", "PrintScreen", "ScrollLock", "Pause"],
    &["Backquote", "Digit1", "Digit2", "Digit3", "Digit4", "Digit5", "Digit6", "Digit7", "Digit8", "Digit9", "Digit0", "Minus", "Equal", "Backspace", "Insert", "Home", "PageUp", "NumLock", "NumpadDivide", "NumpadMultiply", "NumpadSubtract"],
    &["Tab", "KeyQ", "KeyW", "KeyE", "KeyR", "KeyT", "KeyY", "KeyU", "KeyI", "KeyO", "KeyP", "BracketLeft", "BracketRight", "Backslash", "Delete", "End", "PageDown", "Numpad7", "Numpad8", "Numpad9", "NumpadAdd"],
    &["CapsLock", "KeyA", "KeyS", "KeyD", "KeyF", "KeyG", "KeyH", "KeyJ", "KeyK", "KeyL", "Semicolon", "Quote", "Enter", "Numpad4", "Numpad5", "Numpad6"],
    &["ShiftLeft", "KeyZ", "KeyX", "KeyC", "KeyV", "KeyB", "KeyN", "KeyM", "Comma", "Period", "Slash", "ShiftRight", "ArrowUp", "Numpad1", "Numpad2", "Numpad3", "NumpadEnter"],
    &["ControlLeft", "MetaLeft", "AltLeft", "Space", "AltRight", "MetaRight", "ContextMenu", "ControlRight", "ArrowLeft", "ArrowDown", "ArrowRight", "Numpad0", "NumpadDecimal"],
];

// Represents a validated keyboard key.
struct Key(String);

// TECHNIQUE 1: TryFrom / TryInto
// Safely converts a String into a validated Key.
impl TryFrom<String> for Key {
    type Error = String;

    // Check if the received key code is supported.
    fn try_from(code: String) -> Result<Self, Self::Error> {
        // TECHNIQUE 2: Closures
        // Anonymous functions used to search supported keys.
        if GROUPS.iter().flat_map(|row| row.iter().copied()).any(|k| k == code.as_str()) { Ok(Self(code)) }
        else { Err(format!("Unsupported key: {code}")) }
    }
}

// Stores press count and hold duration for each key.
#[derive(Default)]
struct KeyStats { presses: u32, started: Option<Instant>, hold_ms: u128 }

// Stores the current keyboard test session.
#[derive(Default)]
struct Session { keys: BTreeMap<String, KeyStats>, last: String, peak: usize }

// Individual key data sent to the frontend.
#[derive(Serialize)]
struct KeyView { code: String, presses: u32, down: bool, hold_ms: u64 }

// Overall statistics sent to the frontend.
#[derive(Serialize)]
struct Snapshot { keys: Vec<KeyView>, total: u32, last: String, peak: usize, active: usize }

// TECHNIQUE 3: Higher-Order Function (HOF)
// Accepts another function as a parameter (predicate).
// A reusable higher-order function for counting matching keys.
fn count_keys<F: Fn(&KeyStats) -> bool>(session: &Session, predicate: F) -> usize {
    session.keys.values().filter(|key| predicate(key)).count()
}

impl Session {
    // Collect current keyboard statistics for the GUI.
    fn snapshot(&self) -> Snapshot {
        Snapshot {
            // TECHNIQUE 2: Closures
            // Transform stored key statistics into frontend data.
            keys: self.keys.iter().map(|(code, key)| KeyView {
                code: code.clone(), presses: key.presses, down: key.started.is_some(),
                hold_ms: key.hold_ms as u64,
            }).collect(),
            total: self.keys.values().map(|key| key.presses).sum(),
            last: self.last.clone(), peak: self.peak,
            // TECHNIQUE 3: Higher-Order Function usage
            active: count_keys(self, |key| key.started.is_some()),
        }
    }

    // Release all currently held keys.
    fn release_all(&mut self) {
        // Focus loss can prevent the corresponding key-up event from arriving.
        for key in self.keys.values_mut() { key.started = None; }
    }
}

// Handle keyboard press and release events from the frontend.
#[tauri::command]
fn key_event(state: tauri::State<'_, Mutex<Session>>, code: String, down: bool) -> Result<Snapshot, String> {
    // TECHNIQUE 1: TryInto
    // Converts the received String into a validated Key.
    let key: Key = code.try_into()?;

    // TECHNIQUE 4: Error Handling
    // Uses Result, map_err() and ? to propagate errors safely.
    let mut session = state.lock().map_err(|e| e.to_string())?;
    let stats = session.keys.entry(key.0.clone()).or_default();
    if down {
        // Ignore repeated events while a key is held.
        if stats.started.is_none() {
            stats.presses += 1;
            stats.started = Some(Instant::now());
            session.last = key.0;
        }
    } else if let Some(start) = stats.started.take() {
        // Calculate how long the key was held in milliseconds.
        stats.hold_ms = start.elapsed().as_millis();
    }
    // Update the maximum number of simultaneously held keys.
    // TECHNIQUE 3: Higher-Order Function usage
    session.peak = session.peak.max(count_keys(&session, |key| key.started.is_some()));
    Ok(session.snapshot())
}

// Clear all statistics and start a new session.
#[tauri::command]
fn reset(state: tauri::State<'_, Mutex<Session>>) -> Result<Snapshot, String> {
    // TECHNIQUE 4: Error Handling
    let mut session = state.lock().map_err(|e| e.to_string())?;
    *session = Session::default();
    Ok(session.snapshot())
}

// Release held keys when the application loses focus.
#[tauri::command]
fn release_all(state: tauri::State<'_, Mutex<Session>>) -> Result<Snapshot, String> {
    // TECHNIQUE 4: Error Handling
    let mut session = state.lock().map_err(|e| e.to_string())?;
    session.release_all();
    Ok(session.snapshot())
}

// Export keyboard test results to a text file.
#[tauri::command]
fn export_report(state: tauri::State<'_, Mutex<Session>>, layout: Vec<String>) -> Result<String, String> {
    let session = state.lock().map_err(|e| e.to_string())?;
    let mut queue: VecDeque<_> = layout.into_iter().collect();
    let mut report = format!("KeyLab diagnostic report\nTotal presses: {}\nPeak simultaneous keys: {}\n\n", session.snapshot().total, session.peak);

    // TECHNIQUE 5: While Let
    // Processes elements until the queue becomes empty.
    // Process each key in the selected keyboard layout.
    while let Some(code) = queue.pop_front() {
        if let Some(key) = session.keys.get(&code) {
            report.push_str(&format!("{code}: {} presses, last hold {} ms\n", key.presses, key.hold_ms));
        } else { report.push_str(&format!("{code}: not tested\n")); }
    }

    // Save the report in the project working directory.
    // TECHNIQUE 4: Error Handling
    // Handles directory access and file-writing errors.
    let path = std::env::current_dir().map_err(|e| e.to_string())?.join("keylab-report.txt");
    std::fs::write(&path, report).map_err(|e| e.to_string())?;
    Ok(path.display().to_string())
}

// Initialize the application and register Tauri commands.
fn main() {
    tauri::Builder::default().manage(Mutex::new(Session::default()))
        .invoke_handler(tauri::generate_handler![key_event, reset, release_all, export_report])
        .run(tauri::generate_context!()).expect("Could not start KeyLab");
}

// Unit tests for key validation and session initialization.
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn valid_key() { assert!(Key::try_from("KeyA".to_string()).is_ok()); }
    #[test] fn invalid_key() { assert!(Key::try_from("Unknown".to_string()).is_err()); }
    #[test] fn empty_session() { assert_eq!(Session::default().snapshot().total, 0); }
}