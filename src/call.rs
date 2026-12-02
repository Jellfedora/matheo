//! On a call (Teams, Zoom, Meet...): some app takes sound from a microphone. Mathéo then steps
//! away, and comes back once you hang up.

/// Some process takes sound in: each process the sound system knows (macOS 14.2 on); else the
/// default input device running for someone.
#[cfg(target_os = "macos")]
pub(crate) fn on_call() -> bool {
    use std::ffi::c_void;

    #[repr(C)]
    struct Address {
        selector: u32,
        scope: u32,
        element: u32,
    }

    #[link(name = "CoreAudio", kind = "framework")]
    unsafe extern "C" {
        fn AudioObjectGetPropertyDataSize(object: u32, address: *const Address, qualifier_size: u32, qualifier: *const c_void, size: *mut u32) -> i32;
        fn AudioObjectGetPropertyData(object: u32, address: *const Address, qualifier_size: u32, qualifier: *const c_void, size: *mut u32, data: *mut c_void) -> i32;
    }

    const SYSTEM: u32 = 1;
    let code = |s: &[u8; 4]| u32::from_be_bytes(*s);
    let global = |selector: &[u8; 4]| Address { selector: code(selector), scope: code(b"glob"), element: 0 };
    // A u32 property of `object`.
    let read = |object: u32, selector: &[u8; 4]| -> Option<u32> {
        let mut value = 0u32;
        let mut size = 4u32;
        // SAFETY: a 4-byte value read into a u32 of that size.
        let status = unsafe { AudioObjectGetPropertyData(object, &global(selector), 0, std::ptr::null(), &mut size, (&raw mut value).cast()) };
        (status == 0).then_some(value)
    };

    // The processes (`prs#`), each taking sound in or not (`piri`).
    let list = global(b"prs#");
    let mut size = 0u32;
    // SAFETY: the list's size, then the list into a buffer of that size.
    if unsafe { AudioObjectGetPropertyDataSize(SYSTEM, &list, 0, std::ptr::null(), &mut size) } == 0 {
        let mut processes = vec![0u32; size as usize / 4];
        let mut size = (processes.len() * 4) as u32;
        // SAFETY: as many ids as the buffer holds, its size given.
        if unsafe { AudioObjectGetPropertyData(SYSTEM, &list, 0, std::ptr::null(), &mut size, processes.as_mut_ptr().cast()) } == 0 {
            processes.truncate(size as usize / 4);
            return processes.iter().any(|&p| read(p, b"piri").is_some_and(|on| on != 0));
        }
    }
    // Older systems: the default input device (`dIn `) running for some process (`gone`).
    read(SYSTEM, b"dIn ").filter(|&d| d != 0).and_then(|d| read(d, b"gone")).is_some_and(|on| on != 0)
}

/// An app using the microphone right now: Windows notes, for each app (packaged or not), when it
/// last started and stopped using it; started and not stopped yet (`LastUsedTimeStop` 0).
#[cfg(windows)]
pub(crate) fn on_call() -> bool {
    use windows_sys::Win32::System::Registry::{HKEY, HKEY_CURRENT_USER, KEY_READ, RRF_RT_QWORD, RegCloseKey, RegEnumKeyExW, RegGetValueW, RegOpenKeyExW};

    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(Some(0)).collect()
    }

    /// The subkeys of `key`: in use, or (`deeper`) holding one that is (the apps not packaged).
    fn any_in_use(key: HKEY, deeper: bool) -> bool {
        let stop = wide("LastUsedTimeStop");
        let start = wide("LastUsedTimeStart");
        let mut index = 0;
        loop {
            let mut name = [0u16; 512];
            let mut len = name.len() as u32;
            // SAFETY: the subkey's name into a buffer of `len` characters.
            let found = unsafe { RegEnumKeyExW(key, index, name.as_mut_ptr(), &mut len, std::ptr::null(), std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut()) } == 0;
            if !found {
                return false;
            }
            index += 1;
            let sub: Vec<u16> = name[..len as usize].iter().copied().chain(Some(0)).collect();
            if deeper && String::from_utf16_lossy(&name[..len as usize]) == "NonPackaged" {
                let mut inner: HKEY = std::ptr::null_mut();
                // SAFETY: a subkey opened for reading, closed after.
                if unsafe { RegOpenKeyExW(key, sub.as_ptr(), 0, KEY_READ, &mut inner) } == 0 {
                    let used = any_in_use(inner, false);
                    // SAFETY: the key opened above.
                    unsafe { RegCloseKey(inner) };
                    if used {
                        return true;
                    }
                }
                continue;
            }
            let value = |which: &[u16]| {
                let mut v = 0u64;
                let mut size = 8u32;
                // SAFETY: a QWORD read into a u64.
                let ok = unsafe { RegGetValueW(key, sub.as_ptr(), which.as_ptr(), RRF_RT_QWORD, std::ptr::null_mut(), (&raw mut v).cast(), &mut size) } == 0;
                ok.then_some(v)
            };
            if value(&start).is_some_and(|t| t != 0) && value(&stop) == Some(0) {
                return true;
            }
        }
    }

    let path = wide(r"Software\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore\microphone");
    let mut key: HKEY = std::ptr::null_mut();
    // SAFETY: the key opened for reading, closed after.
    if unsafe { RegOpenKeyExW(HKEY_CURRENT_USER, path.as_ptr(), 0, KEY_READ, &mut key) } != 0 {
        return false;
    }
    let used = any_in_use(key, true);
    // SAFETY: the key opened above.
    unsafe { RegCloseKey(key) };
    used
}

/// A sound card taking sound in (ALSA, under PipeWire and PulseAudio too: their devices sleep when
/// nobody records): a capture stream running.
#[cfg(all(unix, not(target_os = "macos")))]
pub(crate) fn on_call() -> bool {
    let Ok(cards) = std::fs::read_dir("/proc/asound") else { return false };
    cards.flatten().filter(|c| c.file_name().to_string_lossy().starts_with("card")).any(|card| {
        let Ok(pcms) = std::fs::read_dir(card.path()) else { return false };
        pcms.flatten().filter(|p| p.file_name().to_string_lossy().starts_with("pcm") && p.file_name().to_string_lossy().ends_with('c')).any(|pcm| {
            let Ok(subs) = std::fs::read_dir(pcm.path()) else { return false };
            subs.flatten().any(|s| std::fs::read_to_string(s.path().join("status")).is_ok_and(|t| t.contains("state: RUNNING")))
        })
    })
}

#[cfg(test)]
mod tests {
    /// Answers without failing (no call while the tests run, most likely).
    #[test]
    fn on_call_answers() {
        let call = super::on_call();
        eprintln!("en appel : {call}");
    }
}
