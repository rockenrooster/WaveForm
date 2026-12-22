//! The lines on stdin, for the commands that are told more while they work: the app's picture lane (api stills), and a render, which
//! can be paused (Hold).
//!
//! They are read on the caller's thread only. Whether one has come is asked of the pipe (PeekNamedPipe), which does not wait. A thread
//! waiting in a read of stdin would make the process hang: Windows holds every DLL loaded meanwhile (the graphics driver's) until
//! that read returns, as each DLL's C runtime asks the standard handles what they are when it starts.

use std::cell::RefCell;
use std::io::BufRead;
use std::ptr::null_mut;
use std::time::{Duration, Instant};

use serde_json::{Value, json};
use windows_sys::Win32::System::Console::{GetStdHandle, STD_INPUT_HANDLE};
use windows_sys::Win32::System::Pipes::PeekNamedPipe;

use crate::win;

#[derive(Default)]
pub struct Lines {
    held: Vec<u8>,
    ended: bool,
}

pub enum Next {
    Line(Vec<u8>),
    /// none has come yet, and it was not to wait for one
    Nothing,
    End,
}

/// Bytes, or the pipe's end, are there to read without waiting.
fn waiting() -> bool {
    let mut there = 0u32;
    // SAFETY: only asks how much is there; every buffer it could fill is absent.
    let ok = unsafe { PeekNamedPipe(GetStdHandle(STD_INPUT_HANDLE), null_mut(), 0, null_mut(), &mut there, null_mut()) };
    ok == 0 || there > 0 // an error is the pipe's end (or not a pipe): the read says
}

impl Lines {
    pub fn next(&mut self, wait: bool) -> Next {
        loop {
            if let Some(end) = self.held.iter().position(|b| *b == b'\n') {
                let rest = self.held.split_off(end + 1);
                return Next::Line(std::mem::replace(&mut self.held, rest));
            }
            if self.ended {
                let last = std::mem::take(&mut self.held);
                return if last.is_empty() { Next::End } else { Next::Line(last) };
            }
            if !wait && !waiting() {
                return Next::Nothing;
            }
            let mut stdin = std::io::stdin().lock(); // all it reads is taken at once: nothing waits in its own buffer
            let n = stdin.fill_buf().map_or(0, |b| {
                self.held.extend_from_slice(b);
                b.len()
            });
            stdin.consume(n);
            self.ended = n == 0;
        }
    }

    /// The JSON value stdin begins with, on as many lines as it takes: what comes after it can still be read. None: nothing came.
    pub fn first_json(&mut self) -> Result<Option<Value>, String> {
        let mut text = Vec::new();
        loop {
            let ended = match self.next(true) {
                Next::Line(line) => {
                    text.extend(line);
                    false
                }
                _ => true,
            };
            let src = text.strip_prefix(b"\xef\xbb\xbf").unwrap_or(&text);
            match serde_json::from_slice(src) {
                Ok(v) => return Ok(Some(v)),
                Err(_) if ended && src.trim_ascii().is_empty() => return Ok(None),
                Err(e) if e.is_eof() && !ended => {} // it goes on on the next line
                Err(e) => return Err(format!("the request is not JSON: {e}")),
            }
        }
    }
}

/// A render's pause: {"pause": true} on a line of stdin holds it between two frames, {"pause": false} lets it go on. The graphics card
/// and ffmpeg then have nothing to do, and the song in progress is kept.
pub struct Hold<'a> {
    lines: RefCell<Lines>,
    say: &'a dyn Fn(Value),
}

impl<'a> Hold<'a> {
    pub fn new(lines: Lines, say: &'a dyn Fn(Value)) -> Hold<'a> {
        Hold { lines: RefCell::new(lines), say }
    }

    /// What was asked last, when something was since the last time.
    fn asked(&self) -> Option<bool> {
        let mut last = None;
        while let Next::Line(line) = self.lines.borrow_mut().next(false) {
            last = serde_json::from_slice::<Value>(&line).ok().and_then(|v| v["pause"].as_bool()).or(last);
        }
        last
    }

    /// Between two frames: waits here while the render is paused. How long it did. The end of stdin (nobody left to say go on) ends a pause.
    pub fn wait(&self) -> Duration {
        if self.asked() != Some(true) {
            return Duration::ZERO;
        }
        let since = Instant::now();
        win::awake(false); // the computer may sleep meanwhile
        (self.say)(json!({"event": "paused"}));
        while self.asked() != Some(false) && !self.lines.borrow().ended {
            std::thread::sleep(Duration::from_millis(100));
        }
        win::awake(true);
        (self.say)(json!({"event": "resumed"}));
        since.elapsed()
    }
}
