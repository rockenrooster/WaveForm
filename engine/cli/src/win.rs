//! What the engine asks of Windows itself: free space, no sleeping while a batch runs, the time on the wall, Ctrl+C, and where
//! a crash inside a driver was.

use std::path::{Path, PathBuf};
use std::ptr::null_mut;
use std::sync::atomic::{AtomicBool, Ordering};

use windows_sys::Win32::Foundation::{EXCEPTION_ACCESS_VIOLATION, HMODULE, SYSTEMTIME};
use windows_sys::Win32::Storage::FileSystem::GetDiskFreeSpaceExW;
use windows_sys::Win32::System::Console::{CTRL_BREAK_EVENT, CTRL_C_EVENT, SetConsoleCtrlHandler};
use windows_sys::Win32::System::Diagnostics::Debug::{EXCEPTION_POINTERS, SetUnhandledExceptionFilter};
use windows_sys::Win32::System::LibraryLoader::{
    GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS, GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT, GetModuleFileNameW, GetModuleHandleExW,
};
use windows_sys::Win32::System::Power::{ES_CONTINUOUS, ES_SYSTEM_REQUIRED, SetThreadExecutionState};
use windows_sys::Win32::System::SystemInformation::GetLocalTime;

fn wide(path: &Path) -> Vec<u16> {
    use std::os::windows::ffi::OsStrExt;
    path.as_os_str().encode_wide().chain([0]).collect()
}

/// Free bytes on the drive of a folder that exists; 0 when Windows cannot say.
pub fn free_bytes(folder: &Path) -> u64 {
    let (mut mine, mut total, mut free) = (0u64, 0u64, 0u64);
    // SAFETY: a nul-terminated path and three numbers to fill.
    let ok = unsafe { GetDiskFreeSpaceExW(wide(folder).as_ptr(), &mut mine, &mut total, &mut free) };
    if ok == 0 { 0 } else { free }
}

/// Keep Windows from sleeping while a batch runs.
pub fn awake(on: bool) {
    // SAFETY: changes only what this thread asks of the power manager.
    unsafe { SetThreadExecutionState(if on { ES_CONTINUOUS | ES_SYSTEM_REQUIRED } else { ES_CONTINUOUS }) };
}

/// The local time: (year, month, day, hour, minute, second).
fn now() -> [u16; 6] {
    // SAFETY: fills the structure it is given.
    let t = unsafe {
        let mut t: SYSTEMTIME = std::mem::zeroed();
        GetLocalTime(&mut t);
        t
    };
    [t.wYear, t.wMonth, t.wDay, t.wHour, t.wMinute, t.wSecond]
}

/// 2026-12-21 16:05:09
pub fn now_text() -> String {
    let [y, mo, d, h, mi, s] = now();
    format!("{y:04}-{mo:02}-{d:02} {h:02}:{mi:02}:{s:02}")
}

/// 20261221-160509
pub fn now_stamp() -> String {
    let [y, mo, d, h, mi, s] = now();
    format!("{y:04}{mo:02}{d:02}-{h:02}{mi:02}{s:02}")
}

/// A program of this name on PATH.
pub fn which(name: &str) -> Option<PathBuf> {
    let path = std::env::var_os("PATH")?;
    std::env::split_paths(&path).map(|d| d.join(format!("{name}.exe"))).find(|p| p.is_file())
}

static STOP: AtomicBool = AtomicBool::new(false);

/// Ctrl+C was pressed: the song in progress is let go.
pub fn stopped() -> bool {
    STOP.load(Ordering::Relaxed)
}

unsafe extern "system" fn on_ctrl(event: u32) -> i32 {
    if event == CTRL_C_EVENT || event == CTRL_BREAK_EVENT {
        STOP.store(true, Ordering::Relaxed);
        return 1;
    }
    0
}

/// Ctrl+C asks the batch to stop (stopped()) instead of ending the program where it stands.
pub fn catch_ctrl_c() {
    // SAFETY: the handler only sets a flag.
    unsafe { SetConsoleCtrlHandler(Some(on_ctrl), 1) };
}

/// Lets Ctrl+C end the program again (at a question, between songs).
pub fn release_ctrl_c() {
    // SAFETY: removes the handler set above.
    unsafe { SetConsoleCtrlHandler(Some(on_ctrl), 0) };
}

unsafe extern "system" fn on_crash(info: *const EXCEPTION_POINTERS) -> i32 {
    // SAFETY: Windows hands a valid record; only addresses are read, and stderr is written.
    unsafe {
        let record = &*(*info).ExceptionRecord;
        let at = record.ExceptionAddress as usize;
        let mut module: HMODULE = null_mut();
        let flags = GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS | GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT;
        let mut name = [0u16; 260];
        let known = GetModuleHandleExW(flags, record.ExceptionAddress.cast(), &mut module) != 0;
        let len = if known { GetModuleFileNameW(module, name.as_mut_ptr(), name.len() as u32) as usize } else { 0 };
        let file = String::from_utf16_lossy(&name[..len]);
        let what = if record.ExceptionCode == EXCEPTION_ACCESS_VIOLATION { "access violation" } else { "exception" };
        let place = if known { format!("{file}+{:#x}", at - module as usize) } else { format!("{at:#x}") };
        eprintln!("Fatal error: {what} {:#010x} at {place}", record.ExceptionCode as u32);
    }
    0 // EXCEPTION_CONTINUE_SEARCH: the program ends as it would have
}

/// A crash inside a native library (the graphics driver) leaves no words of its own: this writes where it was to stderr, which
/// the app keeps in engine.log, so a crash on someone else's machine can be read afterwards.
pub fn say_where_it_crashes() {
    // SAFETY: the filter stays valid for the life of the program.
    unsafe { SetUnhandledExceptionFilter(Some(on_crash)) };
}
