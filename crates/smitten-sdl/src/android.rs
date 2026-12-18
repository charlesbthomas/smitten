//! The start of a game on Android, where SDL's Java side loads the game as
//! a library and calls its `SDL_main` (made by `smitten::android_main!`).
//!
//! `cargo smitten package --android` builds that library and the app around
//! it. Its Activity copies the game's assets out of the APK into the app's
//! own storage and passes that folder as the first argument, so the game
//! reads its files as it does on the desktop.

use std::ffi::{CStr, CString, c_char, c_int};

/// Android's log priority for errors.
const LOG_ERROR: c_int = 6;

#[link(name = "log")]
unsafe extern "C" {
    fn __android_log_write(priority: c_int, tag: *const c_char, text: *const c_char) -> c_int;
}

/// Writes `text` to Android's log as an error under `tag`: a phone has no
/// console, so this is where a panic goes. Read it with `adb logcat -s <tag>`.
fn log_error(tag: &str, text: &str) {
    let tag = CString::new(tag.replace('\0', "")).expect("NULs were removed");
    let text = CString::new(text.replace('\0', "")).expect("NULs were removed");
    // SAFETY: both strings are NUL-terminated and live through the call.
    unsafe {
        __android_log_write(LOG_ERROR, tag.as_ptr(), text.as_ptr());
    }
}

/// Runs the game: panics go to the log under `tag`, and the game runs from
/// the folder in `argv[1]`, where its assets are. Returns `SDL_main`'s
/// exit code.
///
/// # Safety
///
/// `argv` holds `argc` NUL-terminated strings, as SDL passes them.
pub unsafe fn main(
    argc: c_int,
    argv: *const *const c_char,
    tag: &'static str,
    game: fn(),
) -> c_int {
    std::panic::set_hook(Box::new(move |info| log_error(tag, &info.to_string())));
    if argc < 2 {
        log_error(
            tag,
            "SDL_main wants the game's folder as its first argument",
        );
        return 1;
    }
    // SAFETY: argv[1] exists (argc > 1) and is NUL-terminated.
    let folder = unsafe { CStr::from_ptr(*argv.add(1)) };
    let folder = std::path::PathBuf::from(folder.to_string_lossy().into_owned());
    if let Err(error) = std::env::set_current_dir(&folder) {
        log_error(
            tag,
            &format!("cannot run from {}: {error}", folder.display()),
        );
        return 1;
    }
    game();
    0
}
