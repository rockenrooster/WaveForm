//! The few Windows calls the app needs: text conversion, error text, ShellExecute, a Job Object
//! for the engine's process tree, and the single-instance check.

use std::ffi::c_void;
use std::mem::zeroed;
use std::os::windows::io::AsRawHandle;
use std::process::Child;
use std::ptr::null;

use windows_sys::Win32::Foundation::{CloseHandle, ERROR_ALREADY_EXISTS, GetLastError, HANDLE, HWND, LPARAM, WAIT_ABANDONED, WAIT_OBJECT_0};
use windows_sys::Win32::Media::Audio::{PlaySoundW, SND_ASYNC, SND_FILENAME, SND_NODEFAULT};
use windows_sys::Win32::System::Diagnostics::Debug::{FORMAT_MESSAGE_FROM_SYSTEM, FORMAT_MESSAGE_IGNORE_INSERTS, FormatMessageW};
use windows_sys::Win32::System::JobObjects::{
    AssignProcessToJobObject, CreateJobObjectW, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE, JOBOBJECT_EXTENDED_LIMIT_INFORMATION, JobObjectExtendedLimitInformation,
    SetInformationJobObject, TerminateJobObject,
};
use windows_sys::Win32::System::Threading::{
    CreateMutexW, OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW, WaitForSingleObject,
};
use windows_sys::Win32::UI::Shell::{SEE_MASK_FLAG_NO_UI, SEE_MASK_NOASYNC, SHELLEXECUTEINFOW, ShellExecuteExW};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GetWindowThreadProcessId, IsIconic, IsWindowVisible, MB_ICONWARNING, MB_OK, MB_SETFOREGROUND, MessageBoxW, SW_HIDE, SW_RESTORE, SW_SHOWNORMAL,
    SetForegroundWindow, ShowWindow,
};
use windows_sys::core::BOOL;

use crate::{Error, Result};

pub fn last_error() -> u32 {
    unsafe { GetLastError() }
}

/// The system's text for a Win32 error code, e.g. "Access is denied."
pub fn error_message(code: u32) -> String {
    let mut buffer = [0u16; 512];
    let length = unsafe {
        FormatMessageW(FORMAT_MESSAGE_FROM_SYSTEM | FORMAT_MESSAGE_IGNORE_INSERTS, null(), code, 0, buffer.as_mut_ptr(), buffer.len() as u32, null())
    };
    let text = String::from_utf16_lossy(&buffer[..(length as usize).min(buffer.len())]);
    let text = text.trim_end();
    if text.is_empty() { format!("Windows error {code}") } else { text.to_string() }
}

/// NUL-terminated UTF-16 copy of `text`, for passing to W APIs.
pub fn to_wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(Some(0)).collect()
}

/// Decodes up to the first NUL (or the whole slice when there is none).
pub fn from_wide_nul(text: &[u16]) -> String {
    let end = text.iter().position(|&unit| unit == 0).unwrap_or(text.len());
    String::from_utf16_lossy(&text[..end])
}

/// Opens a file, folder or program the way Explorer would.
pub fn shell_execute(file: &str, parameters: Option<&str>, verb: Option<&str>) -> Result<()> {
    let file = to_wide(file);
    let parameters = parameters.map(to_wide);
    let verb = verb.map(to_wide);
    let mut info: SHELLEXECUTEINFOW = unsafe { zeroed() };
    info.cbSize = size_of::<SHELLEXECUTEINFOW>() as u32;
    // NOASYNC: finish launching before returning, because the caller may exit right away.
    info.fMask = SEE_MASK_FLAG_NO_UI | SEE_MASK_NOASYNC;
    info.lpFile = file.as_ptr();
    info.lpParameters = parameters.as_ref().map_or(null(), |text| text.as_ptr());
    info.lpVerb = verb.as_ref().map_or(null(), |text| text.as_ptr());
    info.nShow = SW_SHOWNORMAL;
    if unsafe { ShellExecuteExW(&mut info) } != 0 { Ok(()) } else { Err(Error::msg(error_message(last_error()))) }
}

/// Opens a file or folder; errors are shown nowhere (the click simply does nothing).
pub fn open(path: &str) {
    let _ = shell_execute(path, None, None);
}

/// Opens Explorer with the file selected.
pub fn show_in_folder(path: &str) {
    let _ = shell_execute("explorer.exe", Some(&format!("/select,\"{path}\"")), None);
}

/// A Job Object that kills every process in it when it is closed or killed: the engine starts
/// ffmpeg as its own child, so killing python.exe alone would leave the encoder running.
pub struct Job(HANDLE, std::sync::atomic::AtomicBool);

// A job handle may be used from any thread.
unsafe impl Send for Job {}
unsafe impl Sync for Job {}

impl Job {
    pub fn new() -> Option<Job> {
        let handle = unsafe { CreateJobObjectW(null(), null()) };
        if handle.is_null() {
            return None;
        }
        let job = Job(handle, std::sync::atomic::AtomicBool::new(false));
        let mut limits: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = unsafe { zeroed() };
        limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
        let ok = unsafe {
            SetInformationJobObject(
                job.0,
                JobObjectExtendedLimitInformation,
                (&limits as *const JOBOBJECT_EXTENDED_LIMIT_INFORMATION).cast::<c_void>(),
                size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
            )
        };
        (ok != 0).then_some(job)
    }

    /// Puts a freshly started process in the job; the processes it starts later join it too.
    // ponytail: assigned after spawn, not from a suspended start; the engine starts ffmpeg only after
    // seconds of imports and analysis, so nothing escapes in between.
    pub fn assign(&self, child: &Child) -> bool {
        unsafe { AssignProcessToJobObject(self.0, child.as_raw_handle() as HANDLE) != 0 }
    }

    /// Ends what is in the job, and anything put in it later (a Stop that comes before the process).
    pub fn kill(&self) {
        self.1.store(true, std::sync::atomic::Ordering::SeqCst);
        unsafe { TerminateJobObject(self.0, 1) };
    }

    pub fn killed(&self) -> bool {
        self.1.load(std::sync::atomic::Ordering::SeqCst)
    }
}

impl Drop for Job {
    fn drop(&mut self) {
        unsafe { CloseHandle(self.0) };
    }
}

/// The visible top-level window of another running copy of this exe (by its file name), if any. Not by
/// title: an Explorer window on Videos\WaveForm has the same one, and a render puts its progress in it.
fn other_window() -> HWND {
    struct Search {
        exe: String,
        own: u32,
        found: HWND,
    }
    unsafe extern "system" fn visit(window: HWND, data: LPARAM) -> BOOL {
        let search = unsafe { &mut *(data as *mut Search) };
        let mut pid = 0u32;
        unsafe { GetWindowThreadProcessId(window, &mut pid) };
        if pid == search.own || unsafe { IsWindowVisible(window) } == 0 {
            return 1;
        }
        let process = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid) };
        if process.is_null() {
            return 1;
        }
        let mut buffer = [0u16; 1024];
        let mut length = buffer.len() as u32;
        let ok = unsafe { QueryFullProcessImageNameW(process, PROCESS_NAME_WIN32, buffer.as_mut_ptr(), &mut length) };
        unsafe { CloseHandle(process) };
        let path = String::from_utf16_lossy(&buffer[..length as usize]);
        if ok != 0 && path.rsplit('\\').next().is_some_and(|name| name.eq_ignore_ascii_case(&search.exe)) {
            search.found = window;
            return 0;
        }
        1
    }
    let exe = std::env::current_exe().ok().and_then(|p| p.file_name().map(|n| n.to_string_lossy().into_owned())).unwrap_or_default();
    let mut search = Search { exe, own: std::process::id(), found: std::ptr::null_mut() };
    unsafe { EnumWindows(Some(visit), &mut search as *mut Search as LPARAM) };
    search.found
}

/// True when this is the only running WaveForm. A second start brings the first window forward and returns false.
/// The mutex is owned for the life of the process: a copy started while this one closes (its window already hidden,
/// saving) finds no window, waits for it to end, then runs, instead of quitting with nothing left running.
pub fn single_instance() -> bool {
    let name = to_wide("Local\\WaveForm.SingleInstance");
    let handle = unsafe { CreateMutexW(null(), 1, name.as_ptr()) };
    if handle.is_null() || last_error() != ERROR_ALREADY_EXISTS {
        return true; // created, and owned
    }
    for _ in 0..30 {
        let window = other_window();
        if !window.is_null() {
            unsafe {
                if IsIconic(window) != 0 {
                    ShowWindow(window, SW_RESTORE);
                }
                SetForegroundWindow(window);
            }
            return false;
        }
        // No window yet (still starting) or any more (closing): wait a little for it to end.
        match unsafe { WaitForSingleObject(handle, 500) } {
            WAIT_OBJECT_0 | WAIT_ABANDONED => return true,
            _ => {}
        }
    }
    false
}

/// Hides this process's windows at once (closing: what remains is saving and stopping, out of sight).
pub fn hide_own_windows() {
    unsafe extern "system" fn visit(window: HWND, own: LPARAM) -> BOOL {
        let mut pid = 0u32;
        unsafe { GetWindowThreadProcessId(window, &mut pid) };
        if pid as LPARAM == own && unsafe { IsWindowVisible(window) } != 0 {
            unsafe { ShowWindow(window, SW_HIDE) };
        }
        1
    }
    unsafe { EnumWindows(Some(visit), std::process::id() as LPARAM) };
}

/// A plain Windows message box (the app has no console: this is how a failure at start is said).
pub fn message_box(title: &str, text: &str) {
    let (title, text) = (to_wide(title), to_wide(text));
    unsafe { MessageBoxW(std::ptr::null_mut(), text.as_ptr(), title.as_ptr(), MB_OK | MB_ICONWARNING | MB_SETFOREGROUND) };
}

/// Plays a WAV file without waiting; a new sound stops the last one.
pub fn play_wav(path: &std::path::Path) {
    let wide = to_wide(&path.to_string_lossy());
    unsafe { PlaySoundW(wide.as_ptr(), std::ptr::null_mut(), SND_FILENAME | SND_ASYNC | SND_NODEFAULT) };
}

pub fn stop_sound() {
    unsafe { PlaySoundW(null(), std::ptr::null_mut(), 0) };
}
