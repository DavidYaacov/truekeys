//! Read-only live Wooting key travel test for the installer Settings tab.
//! Uses the same SDK calls and VirtualKey mode as the game adapter.

use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc};

use crate::editor::doc::{Doc, Info};

const GROUPS: [&str; 4] = ["@LS_UP", "@LS_DOWN", "@LS_LEFT", "@LS_RIGHT"];
pub const DIRECTIONS: [&str; 5] = ["Forward", "Back", "Left", "Right", "Selected key"];

#[derive(Clone, Debug, PartialEq)]
pub struct Key {
    pub name: String,
    pub vk: u16,
}

/// Resolve movement keys from the current [foot] bindings, including remapped layouts.
pub fn movement_keys(text: &str) -> [Option<Key>; 4] {
    let doc = Doc::parse(text);
    let mut keys = std::array::from_fn(|_| None);
    for section in doc
        .sections()
        .into_iter()
        .filter(|s| s.name.eq_ignore_ascii_case("foot"))
    {
        for line in &doc.lines[section.start..section.end] {
            let Info::Bind(bind) = &line.info else {
                continue;
            };
            let Some(name) = crate::editor::keys::canon_key(&bind.key) else {
                continue;
            };
            let Some(vk) = virtual_key(&name) else {
                continue;
            };
            for (i, group) in GROUPS.iter().enumerate() {
                if bind
                    .words
                    .iter()
                    .any(|word| word.eq_ignore_ascii_case(group))
                {
                    keys[i] = Some(Key {
                        name: name.clone(),
                        vk,
                    });
                }
            }
        }
    }
    keys
}

fn virtual_key(name: &str) -> Option<u16> {
    if name.len() == 1 && name.as_bytes()[0].is_ascii_alphanumeric() {
        return Some(u16::from(name.as_bytes()[0]));
    }
    if let Some(n) = name.strip_prefix('F').and_then(|n| n.parse::<u16>().ok()) {
        if (1..=24).contains(&n) {
            return Some(0x70 + n - 1);
        }
    }
    if let Some(n) = name.strip_prefix("Num").and_then(|n| n.parse::<u16>().ok()) {
        if n <= 9 {
            return Some(0x60 + n);
        }
    }
    Some(match name {
        "Up" => 0x26,
        "Down" => 0x28,
        "Left" => 0x25,
        "Right" => 0x27,
        "Space" => 0x20,
        "Tab" => 0x09,
        "LShift" => 0xA0,
        "RShift" => 0xA1,
        "LCtrl" => 0xA2,
        "RCtrl" => 0xA3,
        "LAlt" => 0xA4,
        "RAlt" => 0xA5,
        "Semicolon" => 0xBA,
        "Equals" => 0xBB,
        "Comma" => 0xBC,
        "Minus" => 0xBD,
        "Period" => 0xBE,
        "Slash" => 0xBF,
        "Grave" => 0xC0,
        "LBracket" => 0xDB,
        "Backslash" => 0xDC,
        "RBracket" => 0xDD,
        "Quote" => 0xDE,
        _ => return None,
    })
}

pub fn selectable_keys() -> Vec<String> {
    crate::editor::keys::all_keys()
        .iter()
        .filter(|name| virtual_key(name).is_some())
        .cloned()
        .collect()
}

pub enum Reading {
    Status(String),
    Values([Option<f32>; 5]),
}

pub struct Tester {
    pub keys: [Option<Key>; 5],
    pub receiver: mpsc::Receiver<Reading>,
    stop: Arc<AtomicBool>,
}

impl Drop for Tester {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Release);
    }
}

pub fn start(game_folder: &str, selected: &str) -> Tester {
    let folder = Path::new(game_folder);
    let ini = std::fs::read_to_string(folder.join("truekeys.ini"))
        .unwrap_or_else(|_| crate::payload::INI.to_string());
    let movement = movement_keys(&ini);
    let selected = crate::editor::keys::canon_key(selected)
        .and_then(|name| virtual_key(&name).map(|vk| Key { name, vk }));
    let keys = [
        movement[0].clone(),
        movement[1].clone(),
        movement[2].clone(),
        movement[3].clone(),
        selected,
    ];
    let (sender, receiver) = mpsc::sync_channel(2);
    let stop = Arc::new(AtomicBool::new(false));
    let worker_stop = stop.clone();
    let game_folder = folder.to_path_buf();
    let worker_keys = keys.clone();
    std::thread::spawn(move || worker(&game_folder, &worker_keys, &worker_stop, sender));
    Tester {
        keys,
        receiver,
        stop,
    }
}

#[cfg(not(windows))]
fn worker(
    _folder: &Path,
    _keys: &[Option<Key>; 5],
    _stop: &AtomicBool,
    sender: mpsc::SyncSender<Reading>,
) {
    let _ = sender.send(Reading::Status(
        "Live SDK testing is available in the Windows app.".into(),
    ));
}

#[cfg(windows)]
fn worker(
    folder: &Path,
    keys: &[Option<Key>; 5],
    stop: &AtomicBool,
    sender: mpsc::SyncSender<Reading>,
) {
    use std::ffi::{c_void, CStr};
    use std::os::windows::ffi::OsStrExt;
    use std::time::Duration;

    #[link(name = "kernel32")]
    extern "system" {
        fn LoadLibraryW(name: *const u16) -> isize;
        fn GetProcAddress(module: isize, name: *const u8) -> *const c_void;
        fn FreeLibrary(module: isize) -> i32;
    }
    let dll = "wooting_analog_sdk_dist.dll";
    let path = [
        folder.join(dll),
        std::env::current_exe()
            .unwrap_or_default()
            .with_file_name(dll),
    ]
    .into_iter()
    .find(|path| path.is_file());
    let Some(path) = path else {
        let _ = sender.send(Reading::Status(
            "Wooting SDK distributable DLL not found beside the game or this app.".into(),
        ));
        return;
    };
    let wide: Vec<u16> = path.as_os_str().encode_wide().chain(Some(0)).collect();
    let module = unsafe { LoadLibraryW(wide.as_ptr()) };
    if module == 0 {
        let _ = sender.send(Reading::Status(format!(
            "Could not load SDK DLL: {}",
            path.display()
        )));
        return;
    }
    let symbol = |name: &CStr| unsafe { GetProcAddress(module, name.as_ptr().cast()) };
    let init = symbol(c"wooting_analog_initialise");
    let mode = symbol(c"wooting_analog_set_keycode_mode");
    let read = symbol(c"wooting_analog_read_analog");
    let uninit = symbol(c"wooting_analog_uninitialise");
    if init.is_null() || mode.is_null() || read.is_null() || uninit.is_null() {
        let _ = sender.send(Reading::Status(
            "SDK DLL is missing required Analog API functions.".into(),
        ));
        unsafe {
            FreeLibrary(module);
        }
        return;
    }
    let init: extern "C" fn() -> i32 = unsafe { std::mem::transmute(init) };
    let mode: extern "C" fn(i32) -> i32 = unsafe { std::mem::transmute(mode) };
    let read: extern "C" fn(u16) -> f32 = unsafe { std::mem::transmute(read) };
    let uninit: extern "C" fn() -> i32 = unsafe { std::mem::transmute(uninit) };
    let count = init();
    let mode_result = if count >= 0 { mode(2) } else { count };
    if mode_result < 0 {
        let _ = sender.send(Reading::Status(format!(
            "Wooting SDK initialization failed (code {mode_result})."
        )));
        if count >= 0 {
            uninit();
        }
        unsafe {
            FreeLibrary(module);
        }
        return;
    }
    let status = if count == 0 {
        "SDK loaded, but no analog device was found. Connect the keyboard and restart the test.".to_string()
    } else {
        format!("SDK ready: {count} analog device(s). Press the movement keys.")
    };
    let _ = sender.send(Reading::Status(status));
    while !stop.load(Ordering::Acquire) {
        let values = std::array::from_fn(|i| {
            keys[i].as_ref().and_then(|key| {
                let v = read(key.vk);
                (v.is_finite() && (0.0..=1.0).contains(&v)).then_some(v)
            })
        });
        match sender.try_send(Reading::Values(values)) {
            Ok(()) | Err(mpsc::TrySendError::Full(_)) => {}
            Err(mpsc::TrySendError::Disconnected(_)) => break,
        }
        std::thread::sleep(Duration::from_millis(33));
    }
    uninit();
    unsafe {
        FreeLibrary(module);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn movement_test_tracks_remapped_foot_keys() {
        let keys = movement_keys("[foot]\nZ = @LS_UP\nS = @LS_DOWN\nQ = @LS_LEFT\nD = @LS_RIGHT\n");
        assert_eq!(keys.map(|k| k.unwrap().name), ["Z", "S", "Q", "D"]);
    }
}
