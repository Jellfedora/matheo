//! His own window in front: not a film. On Windows, a click on Mathéo brings his window (as big as
//! the screen) in front: taken for a film, it hid him.

/// The window in front is Mathéo's own.
#[cfg(windows)]
pub(crate) fn ours() -> bool {
    use windows_sys::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowThreadProcessId};
    // SAFETY: plain Win32 calls on values owned here.
    unsafe {
        let front = GetForegroundWindow();
        if front.is_null() {
            return false;
        }
        let mut pid = 0u32;
        GetWindowThreadProcessId(front, &mut pid);
        pid == std::process::id()
    }
}

/// Elsewhere, `full_screen` leaves his own process out itself.
#[cfg(not(windows))]
pub(crate) fn ours() -> bool {
    false
}
