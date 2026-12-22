//! CTranslate2, the library faster-whisper runs Whisper with: the official ctranslate2.dll, called through bridge.cpp.

use std::ffi::{CStr, CString, c_char, c_void};
use std::os::windows::ffi::OsStrExt;
use std::path::Path;
use std::ptr::{null, null_mut};

use windows_sys::Win32::System::LibraryLoader::{LOAD_WITH_ALTERED_SEARCH_PATH, LoadLibraryExW};

unsafe extern "C" {
    fn ear_error() -> *const c_char;
    fn ear_open(folder: *const c_char, threads: usize) -> *mut c_void;
    fn ear_close(ear: *mut c_void);
    fn ear_encode(ear: *mut c_void, mel: *const f32, bands: usize, frames: usize) -> *mut c_void;
    fn ear_forget(sound: *mut c_void);
    fn ear_languages(ear: *mut c_void, sound: *const c_void) -> *const c_char;
    fn ear_hear(
        ear: *mut c_void,
        sound: *const c_void,
        prompt: *const usize,
        prompt_size: usize,
        suppress: *const i32,
        suppress_size: usize,
        temperature: f32,
        ids: *mut *const usize,
        size: *mut usize,
        score: *mut f32,
        no_speech: *mut f32,
    ) -> bool;
    fn ear_align(
        ear: *mut c_void,
        sound: *const c_void,
        start: *const usize,
        start_size: usize,
        text: *const usize,
        text_size: usize,
        frames: usize,
        pairs: *mut *const i64,
        size: *mut usize,
    ) -> bool;
}

fn words(p: *const c_char) -> String {
    // SAFETY: the bridge's strings end with a nul and live until its next call, which comes after this copy.
    unsafe { CStr::from_ptr(p) }.to_string_lossy().into_owned()
}

/// What went wrong in the call before.
fn wrong() -> String {
    // SAFETY: always a string, empty when nothing did.
    words(unsafe { ear_error() })
}

/// The model, ready to listen.
pub struct Whisper(*mut c_void);

/// A stretch of sound as the model's encoder heard it.
pub struct Sound(*mut c_void);

/// Tokens heard, their score (the mean log probability a token) and how likely there is no speech.
pub struct Heard {
    pub ids: Vec<usize>,
    pub score: f32,
    pub no_speech: f32,
}

impl Whisper {
    /// The model in `model`, run by ctranslate2.dll in `library` (its own libraries beside it) on so many threads.
    pub fn open(library: &Path, model: &Path, threads: usize) -> Result<Whisper, String> {
        let dll = library.join("ctranslate2.dll");
        let name: Vec<u16> = dll.as_os_str().encode_wide().chain([0]).collect();
        // SAFETY: a path with its nul; the DLL stays loaded, so that the bridge's calls find it by its name.
        if unsafe { LoadLibraryExW(name.as_ptr(), null_mut(), LOAD_WITH_ALTERED_SEARCH_PATH) }.is_null() {
            return Err(format!("{} could not be loaded: {}", dll.display(), std::io::Error::last_os_error()));
        }
        let folder = CString::new(model.to_string_lossy().as_bytes()).map_err(|e| e.to_string())?;
        // SAFETY: a nul-terminated UTF-8 path; the library is loaded.
        let ear = unsafe { ear_open(folder.as_ptr(), threads) };
        if ear.is_null() { Err(format!("the speech model could not be loaded: {}", wrong())) } else { Ok(Whisper(ear)) }
    }

    /// mel: the bands one after the other, `frames` floats each.
    pub fn encode(&self, mel: &[f32], frames: usize) -> Result<Sound, String> {
        // SAFETY: mel holds bands x frames floats, read during the call only.
        let sound = unsafe { ear_encode(self.0, mel.as_ptr(), mel.len() / frames, frames) };
        if sound.is_null() { Err(wrong()) } else { Ok(Sound(sound)) }
    }

    /// The languages it could be ("en") with their likelihood, the likeliest first.
    pub fn languages(&self, sound: &Sound) -> Result<Vec<(String, f64)>, String> {
        // SAFETY: both live.
        let said = unsafe { ear_languages(self.0, sound.0) };
        if said.is_null() {
            return Err(wrong());
        }
        let line = |l: &str| l.split_once(' ').and_then(|(token, p)| Some((token.strip_prefix("<|")?.strip_suffix("|>")?.to_owned(), p.parse().ok()?)));
        Ok(words(said).lines().filter_map(line).collect())
    }

    pub fn hear(&self, sound: &Sound, prompt: &[usize], suppress: &[i32], temperature: f64) -> Result<Heard, String> {
        let (mut ids, mut size, mut score, mut no_speech) = (null(), 0, 0.0, 0.0);
        // SAFETY: the lists live through the call; what it answers lives until the next one, after the copy.
        unsafe {
            let ok = ear_hear(
                self.0,
                sound.0,
                prompt.as_ptr(),
                prompt.len(),
                suppress.as_ptr(),
                suppress.len(),
                temperature as f32,
                &mut ids,
                &mut size,
                &mut score,
                &mut no_speech,
            );
            if !ok {
                return Err(wrong());
            }
            let ids = if size == 0 { Vec::new() } else { std::slice::from_raw_parts(ids, size).to_vec() };
            Ok(Heard { ids, score, no_speech })
        }
    }

    /// (token, moment) pairs in order: where each token of the text is sung, in moments of 0.02 s.
    pub fn align(&self, sound: &Sound, start: &[usize], text: &[usize], frames: usize) -> Result<Vec<(i64, i64)>, String> {
        let (mut pairs, mut size) = (null(), 0);
        // SAFETY: as in hear().
        unsafe {
            if !ear_align(self.0, sound.0, start.as_ptr(), start.len(), text.as_ptr(), text.len(), frames, &mut pairs, &mut size) {
                return Err(wrong());
            }
            let all = if size == 0 { &[] } else { std::slice::from_raw_parts(pairs, size * 2) };
            Ok(all.chunks_exact(2).map(|p| (p[0], p[1])).collect())
        }
    }
}

impl Drop for Whisper {
    fn drop(&mut self) {
        // SAFETY: made by ear_open, let go once.
        unsafe { ear_close(self.0) }
    }
}

impl Drop for Sound {
    fn drop(&mut self) {
        // SAFETY: made by ear_encode, let go once.
        unsafe { ear_forget(self.0) }
    }
}
