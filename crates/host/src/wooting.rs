//! Optional Wooting Analog SDK reader. Values are key travel, never controller input.
//!
//! The distributable DLL is loaded only when analog input is enabled. The SDK uses the
//! installed system SDK when compatible; callers fall back to digital keys on any error.

use core::sync::atomic::{AtomicUsize, Ordering};

use crate::win::Lazy;

static LOAD_LIBRARY_W: Lazy = Lazy::new("kernel32.dll", "LoadLibraryW");
static GET_PROC_ADDRESS: Lazy = Lazy::new("kernel32.dll", "GetProcAddress");
// 0: not tried, 1: unavailable, 2: ready. The game steps controls on one thread.
static STATE: AtomicUsize = AtomicUsize::new(0);
static READ: AtomicUsize = AtomicUsize::new(0);

const DLL: &[u16] = &[
    b'w' as u16,
    b'o' as u16,
    b'o' as u16,
    b't' as u16,
    b'i' as u16,
    b'n' as u16,
    b'g' as u16,
    b'_' as u16,
    b'a' as u16,
    b'n' as u16,
    b'a' as u16,
    b'l' as u16,
    b'o' as u16,
    b'g' as u16,
    b'_' as u16,
    b's' as u16,
    b'd' as u16,
    b'k' as u16,
    b'_' as u16,
    b'd' as u16,
    b'i' as u16,
    b's' as u16,
    b't' as u16,
    b'.' as u16,
    b'd' as u16,
    b'l' as u16,
    b'l' as u16,
    0,
];

/// Initialise the SDK and select physical Windows virtual-key codes. The latter matches
/// truekeys.ini's printed-key convention on remapped layouts.
pub fn initialise() -> bool {
    if STATE.load(Ordering::Acquire) != 0 {
        return STATE.load(Ordering::Acquire) == 2;
    }
    STATE.store(1, Ordering::Release);
    if crate::native::on() || LOAD_LIBRARY_W.get() == 0 || GET_PROC_ADDRESS.get() == 0 {
        return false;
    }
    let mut path = crate::sys::exe_dir();
    if path.is_empty() {
        return false;
    }
    path.extend_from_slice(DLL);
    // SAFETY: Win32 signatures and a terminated UTF-16 DLL name.
    let library = unsafe {
        core::mem::transmute::<usize, extern "system" fn(*const u16) -> usize>(LOAD_LIBRARY_W.get())(
            path.as_ptr(),
        )
    };
    if library == 0 {
        return false;
    }
    let symbol = |name: &'static core::ffi::CStr| -> usize {
        // SAFETY: Win32 signature and terminated exported symbol names.
        unsafe {
            core::mem::transmute::<usize, extern "system" fn(usize, *const u8) -> usize>(
                GET_PROC_ADDRESS.get(),
            )(library, name.as_ptr().cast())
        }
    };
    let init = symbol(c"wooting_analog_initialise");
    let mode = symbol(c"wooting_analog_set_keycode_mode");
    let read = symbol(c"wooting_analog_read_analog");
    if init == 0 || mode == 0 || read == 0 {
        return false;
    }
    // SAFETY: Signatures are from the SDK's C header. Nonnegative init means success;
    // VirtualKey is enum value 2 (HID=0, ScanCode1=1, VirtualKey=2).
    let found = unsafe { core::mem::transmute::<usize, extern "C" fn() -> i32>(init)() };
    if found < 0 {
        return false;
    }
    let selected = unsafe { core::mem::transmute::<usize, extern "C" fn(i32) -> i32>(mode)(2) };
    if selected < 0 {
        return false;
    }
    READ.store(read, Ordering::Release);
    STATE.store(2, Ordering::Release);
    true
}

/// SDK travel in 0..=1. None means unavailable/error, so callers retain digital input.
pub fn travel(vk: u16) -> Option<f32> {
    let read = READ.load(Ordering::Acquire);
    if read == 0 {
        return None;
    }
    // SAFETY: Signature is from wooting_analog_read_analog in the SDK's C header.
    let value = unsafe { core::mem::transmute::<usize, extern "C" fn(u16) -> f32>(read)(vk) };
    value
        .is_finite()
        .then_some(value)
        .filter(|v| (0.0..=1.0).contains(v))
}

/// A regular keyboard may be held alongside a Wooting. If the SDK sees no travel for a
/// digitally held key, retain its full digital action instead of swallowing that key.
pub fn level(vk: u16, digital_down: bool) -> f32 {
    match travel(vk) {
        Some(0.0) if digital_down => 1.0,
        Some(value) => value,
        None => 1.0,
    }
}
