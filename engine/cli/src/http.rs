//! HTTPS GET through WinHTTP: the system's own TLS, certificate store and proxy settings (as the app's updater does it,
//! ui/src/update/http.rs). Only HTTPS addresses are accepted.

use std::ffi::c_void;
use std::ptr::{null, null_mut};

use windows_sys::Win32::Foundation::GetLastError;
use windows_sys::Win32::Networking::WinHttp::{
    URL_COMPONENTS, WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, WINHTTP_FLAG_SECURE, WINHTTP_INTERNET_SCHEME_HTTPS, WINHTTP_QUERY_FLAG_NUMBER,
    WINHTTP_QUERY_STATUS_CODE, WinHttpCloseHandle, WinHttpConnect, WinHttpCrackUrl, WinHttpOpen, WinHttpOpenRequest, WinHttpQueryHeaders, WinHttpReadData,
    WinHttpReceiveResponse, WinHttpSendRequest, WinHttpSetTimeouts,
};

struct Handle(*mut c_void);

impl Drop for Handle {
    fn drop(&mut self) {
        if !self.0.is_null() {
            // SAFETY: a WinHTTP handle made here, closed once.
            unsafe { WinHttpCloseHandle(self.0) };
        }
    }
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}

fn went_wrong() -> String {
    // SAFETY: reads this thread's last error.
    match unsafe { GetLastError() } {
        12002 => "the connection timed out".into(),
        12007 => "the server's name could not be found: is there an internet connection?".into(),
        12029 => "no connection to the server could be made".into(),
        12030 | 12152 => "the connection to the server was interrupted".into(),
        12175 => "no secure connection to the server could be made".into(),
        code => format!("network error {code}"),
    }
}

/// Host, port and path of an HTTPS address.
fn parts(url: &str) -> Result<(String, u16, String), String> {
    let text = wide(url);
    // SAFETY: the structure is filled with pointers into `text`, which outlives their use below.
    unsafe {
        let mut p: URL_COMPONENTS = std::mem::zeroed();
        p.dwStructSize = size_of::<URL_COMPONENTS>() as u32;
        (p.dwHostNameLength, p.dwUrlPathLength, p.dwExtraInfoLength) = (u32::MAX, u32::MAX, u32::MAX); // asks for pointers into the text
        if WinHttpCrackUrl(text.as_ptr(), 0, 0, &mut p) == 0 || p.lpszHostName.is_null() {
            return Err(format!("{url} is not a web address"));
        }
        if p.nScheme != WINHTTP_INTERNET_SCHEME_HTTPS {
            return Err(format!("{url}: only https is used"));
        }
        let piece =
            |at: *const u16, n: u32| if at.is_null() || n == 0 { String::new() } else { String::from_utf16_lossy(std::slice::from_raw_parts(at, n as usize)) };
        let path = piece(p.lpszUrlPath, p.dwUrlPathLength) + &piece(p.lpszExtraInfo, p.dwExtraInfoLength);
        Ok((piece(p.lpszHostName, p.dwHostNameLength), p.nPort, if path.is_empty() { "/".into() } else { path }))
    }
}

/// The body of a GET, chunk by chunk, redirects followed. An error for any answer but 200.
pub fn get(url: &str, on_data: &mut dyn FnMut(&[u8]) -> Result<(), String>) -> Result<(), String> {
    let (host, port, path) = parts(url)?;
    let made = |h: *mut c_void| if h.is_null() { Err(went_wrong()) } else { Ok(Handle(h)) };
    // SAFETY: each handle is checked before the next call uses it, and closed when this returns; the buffers outlive the calls.
    unsafe {
        let session = made(WinHttpOpen(wide("WaveForm").as_ptr(), WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, null(), null(), 0))?;
        WinHttpSetTimeouts(session.0, 15_000, 15_000, 60_000, 60_000);
        let connection = made(WinHttpConnect(session.0, wide(&host).as_ptr(), port, 0))?;
        let request = made(WinHttpOpenRequest(connection.0, wide("GET").as_ptr(), wide(&path).as_ptr(), null(), null(), null(), WINHTTP_FLAG_SECURE))?;
        if WinHttpSendRequest(request.0, null(), 0, null(), 0, 0, 0) == 0 || WinHttpReceiveResponse(request.0, null_mut()) == 0 {
            return Err(went_wrong());
        }
        let (mut status, mut size) = (0u32, 4u32);
        WinHttpQueryHeaders(request.0, WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER, null(), (&raw mut status).cast(), &mut size, null_mut());
        if status != 200 {
            return Err(format!("the server answered {status} for {url}"));
        }
        let mut buf = vec![0u8; 1 << 17];
        loop {
            let mut n = 0u32;
            if WinHttpReadData(request.0, buf.as_mut_ptr().cast(), buf.len() as u32, &mut n) == 0 {
                return Err(went_wrong());
            }
            if n == 0 {
                return Ok(());
            }
            on_data(&buf[..n as usize])?;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_https_addresses() {
        assert_eq!(parts("https://example.com:8443/a/b?c=d").unwrap(), ("example.com".into(), 8443, "/a/b?c=d".into()));
        assert_eq!(parts("https://example.com").unwrap().2, "/");
        assert!(parts("http://example.com/x").is_err() && parts("not one").is_err());
    }
}
