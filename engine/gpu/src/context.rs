//! The OpenGL context, made the way moderngl's `create_standalone_context(require=330)` makes one on Windows
//! (glcontext's WGL backend): a hidden window of its own, a pixel format on its device context, a legacy context only to
//! find `wglCreateContextAttribsARB`, then a core 3.3 context. Then moderngl's own defaults: primitive restart on with
//! index -1, seamless cube maps, blending `SRC_ALPHA, ONE_MINUS_SRC_ALPHA` (measured on its context: section 4 of
//! docs/RUST_PORT_PLAN.md). A context is current on the thread that made it, and stays there.

use std::ffi::{CStr, c_void};
use std::ptr::null;

use glow::HasContext;
use windows_sys::Win32::Foundation::{GetLastError, HMODULE, HWND};
use windows_sys::Win32::Graphics::Gdi::{GetDC, HDC, ReleaseDC};
use windows_sys::Win32::Graphics::OpenGL::{
    ChoosePixelFormat, HGLRC, PFD_DOUBLEBUFFER, PFD_DRAW_TO_WINDOW, PFD_GENERIC_ACCELERATED, PFD_MAIN_PLANE, PFD_SUPPORT_OPENGL, PFD_TYPE_RGBA,
    PIXELFORMATDESCRIPTOR, SetPixelFormat, wglCreateContext, wglDeleteContext, wglGetProcAddress, wglMakeCurrent,
};
use windows_sys::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress, LoadLibraryA};
use windows_sys::Win32::UI::WindowsAndMessaging::{CS_OWNDC, CreateWindowExW, DefWindowProcW, DestroyWindow, RegisterClassW, WNDCLASSW};

const WGL_CONTEXT_MAJOR_VERSION_ARB: i32 = 0x2091;
const WGL_CONTEXT_MINOR_VERSION_ARB: i32 = 0x2092;
const WGL_CONTEXT_PROFILE_MASK_ARB: i32 = 0x9126;
const WGL_CONTEXT_CORE_PROFILE_BIT_ARB: i32 = 0x0001;

type CreateContextAttribs = unsafe extern "system" fn(HDC, HGLRC, *const i32) -> HGLRC;

/// A GL context of its own, current on this thread while it lives.
pub struct Context {
    pub gl: glow::Context,
    hwnd: HWND,
    hdc: HDC,
    hglrc: HGLRC,
    /// The texture unit uploads and mipmaps use (moderngl's `default_texture_unit`: the last), so they never disturb the
    /// units a pass reads from.
    pub scratch_unit: u32,
    pub version: String,
    pub renderer: String,
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

impl Context {
    /// A core 3.3 context (or later, as the driver gives it) with moderngl's defaults. A card that refuses is asked twice more, a
    /// moment later: a busy computer short of memory refused one once (2026-12-21) and gave it a second after.
    pub fn new() -> Result<Context, String> {
        let mut tried = Context::made();
        for wait in [400, 1500] {
            if tried.is_ok() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(wait));
            tried = Context::made();
        }
        tried
    }

    fn made() -> Result<Context, String> {
        // SAFETY: plain Win32 and WGL calls on handles made here; each failure is checked before the next call uses it.
        unsafe {
            let inst = GetModuleHandleW(null());
            let class = wide("waveform-gl");
            let wc = WNDCLASSW {
                style: CS_OWNDC,
                lpfnWndProc: Some(DefWindowProcW),
                cbClsExtra: 0,
                cbWndExtra: 0,
                hInstance: inst,
                hIcon: std::ptr::null_mut(),
                hCursor: std::ptr::null_mut(),
                hbrBackground: std::ptr::null_mut(),
                lpszMenuName: null(),
                lpszClassName: class.as_ptr(),
            };
            RegisterClassW(&wc); // fails harmlessly when this process registered it already
            let hwnd = CreateWindowExW(0, class.as_ptr(), null(), 0, 0, 0, 0, 0, std::ptr::null_mut(), std::ptr::null_mut(), inst, null());
            if hwnd.is_null() {
                return Err("the GL context's window could not be made".into());
            }
            let hdc = GetDC(hwnd);
            let pfd = PIXELFORMATDESCRIPTOR {
                nSize: size_of::<PIXELFORMATDESCRIPTOR>() as u16,
                nVersion: 1,
                dwFlags: PFD_DRAW_TO_WINDOW | PFD_SUPPORT_OPENGL | PFD_GENERIC_ACCELERATED | PFD_DOUBLEBUFFER,
                iPixelType: PFD_TYPE_RGBA,
                cColorBits: 24,
                iLayerType: PFD_MAIN_PLANE as u8,
                ..std::mem::zeroed()
            };
            let format = ChoosePixelFormat(hdc, &pfd);
            if format == 0 || SetPixelFormat(hdc, format, &pfd) == 0 {
                let error = GetLastError();
                ReleaseDC(hwnd, hdc);
                DestroyWindow(hwnd);
                return Err(format!("no pixel format for OpenGL (Windows error {error})"));
            }
            let legacy = wglCreateContext(hdc);
            if legacy.is_null() || wglMakeCurrent(hdc, legacy) == 0 {
                let error = GetLastError();
                if !legacy.is_null() {
                    wglDeleteContext(legacy);
                }
                ReleaseDC(hwnd, hdc);
                DestroyWindow(hwnd);
                return Err(format!("OpenGL is not available (wglCreateContext, Windows error {error})"));
            }
            let create = wglGetProcAddress(c"wglCreateContextAttribsARB".as_ptr().cast());
            wglMakeCurrent(std::ptr::null_mut(), std::ptr::null_mut());
            wglDeleteContext(legacy);
            let Some(create) = create else {
                ReleaseDC(hwnd, hdc);
                DestroyWindow(hwnd);
                return Err("the graphics driver cannot make an OpenGL 3.3 context (no wglCreateContextAttribsARB)".into());
            };
            let create: CreateContextAttribs = std::mem::transmute(create);
            let attribs =
                [WGL_CONTEXT_PROFILE_MASK_ARB, WGL_CONTEXT_CORE_PROFILE_BIT_ARB, WGL_CONTEXT_MAJOR_VERSION_ARB, 3, WGL_CONTEXT_MINOR_VERSION_ARB, 3, 0, 0];
            let hglrc = create(hdc, std::ptr::null_mut(), attribs.as_ptr());
            if hglrc.is_null() || wglMakeCurrent(hdc, hglrc) == 0 {
                let error = GetLastError();
                if !hglrc.is_null() {
                    wglDeleteContext(hglrc);
                }
                ReleaseDC(hwnd, hdc);
                DestroyWindow(hwnd);
                return Err(format!("the graphics driver cannot make an OpenGL 3.3 core context (Windows error {error})"));
            }
            let opengl32: HMODULE = LoadLibraryA(c"opengl32.dll".as_ptr().cast());
            let load = |name: &CStr| -> *const c_void {
                let p = wglGetProcAddress(name.as_ptr().cast()).map_or(0, |f| f as usize);
                // wglGetProcAddress gives 0, 1, 2, 3 or -1 for what opengl32 exports itself (GL 1.1)
                if p > 3 && p != usize::MAX {
                    p as *const c_void
                } else {
                    GetProcAddress(opengl32, name.as_ptr().cast()).map_or(null(), |f| f as *const c_void)
                }
            };
            let gl = glow::Context::from_loader_function_cstr(load);
            let version = gl.get_parameter_string(glow::VERSION);
            let renderer = gl.get_parameter_string(glow::RENDERER);
            gl.enable(glow::PRIMITIVE_RESTART);
            let restart = load(c"glPrimitiveRestartIndex");
            if !restart.is_null() {
                let restart: unsafe extern "system" fn(u32) = std::mem::transmute(restart);
                restart(u32::MAX);
            }
            gl.enable(glow::TEXTURE_CUBE_MAP_SEAMLESS);
            gl.blend_func(glow::SRC_ALPHA, glow::ONE_MINUS_SRC_ALPHA);
            let units = gl.get_parameter_i32(glow::MAX_COMBINED_TEXTURE_IMAGE_UNITS).max(1) as u32;
            Ok(Context { gl, hwnd, hdc, hglrc, scratch_unit: units - 1, version, renderer })
        }
    }
}

impl Drop for Context {
    fn drop(&mut self) {
        // SAFETY: the handles were made in new() and are released once, in the reverse order.
        unsafe {
            wglMakeCurrent(std::ptr::null_mut(), std::ptr::null_mut());
            wglDeleteContext(self.hglrc);
            ReleaseDC(self.hwnd, self.hdc);
            DestroyWindow(self.hwnd);
        }
    }
}
