use gtk4::prelude::*;
use std::cell::Cell;
use std::ffi::{CStr, CString};
use std::os::raw::{c_char, c_double, c_int, c_void};
use std::path::Path;
use std::ptr;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

#[repr(C)]
pub struct MpvHandle {
    _private: [u8; 0],
}

#[repr(C)]
pub struct MpvRenderContext {
    _private: [u8; 0],
}

#[repr(C)]
struct MpvRenderParam {
    param_type: c_int,
    data: *mut c_void,
}

#[repr(C)]
struct MpvOpenglInitParams {
    get_proc_address: Option<unsafe extern "C" fn(ctx: *mut c_void, name: *const c_char) -> *mut c_void>,
    get_proc_address_ctx: *mut c_void,
}

#[repr(C)]
struct MpvOpenglFbo {
    fbo: c_int,
    w: c_int,
    h: c_int,
    internal_format: c_int,
}

const MPV_FORMAT_STRING: c_int = 1;
const MPV_FORMAT_FLAG: c_int = 3;
const MPV_FORMAT_INT64: c_int = 4;
const MPV_FORMAT_DOUBLE: c_int = 5;

const MPV_RENDER_PARAM_INVALID: c_int = 0;
const MPV_RENDER_PARAM_API_TYPE: c_int = 1;
const MPV_RENDER_PARAM_OPENGL_INIT_PARAMS: c_int = 2;
const MPV_RENDER_PARAM_OPENGL_FBO: c_int = 3;
const MPV_RENDER_PARAM_FLIP_Y: c_int = 4;

const GL_FRAMEBUFFER_BINDING: u32 = 0x8CA6;

#[cfg(target_os = "linux")]
#[link(name = "c")]
extern "C" {
    fn setlocale(category: c_int, locale: *const c_char) -> *mut c_char;
}

#[cfg(target_os = "macos")]
extern "C" {
    fn setlocale(category: c_int, locale: *const c_char) -> *mut c_char;
    fn dlsym(handle: *mut c_void, symbol: *const c_char) -> *mut c_void;
}

#[cfg(target_os = "windows")]
extern "C" {
    fn setlocale(category: c_int, locale: *const c_char) -> *mut c_char;
}

#[cfg(target_os = "linux")]
const LC_NUMERIC: c_int = 1;

#[cfg(any(target_os = "macos", target_os = "windows"))]
const LC_NUMERIC: c_int = 4;

#[link(name = "mpv")]
extern "C" {
    fn mpv_create() -> *mut MpvHandle;
    fn mpv_initialize(ctx: *mut MpvHandle) -> c_int;
    fn mpv_terminate_destroy(ctx: *mut MpvHandle);
    fn mpv_command(ctx: *mut MpvHandle, args: *const *const c_char) -> c_int;
    fn mpv_set_option_string(ctx: *mut MpvHandle, name: *const c_char, data: *const c_char) -> c_int;
    fn mpv_set_property(ctx: *mut MpvHandle, name: *const c_char, format: c_int, data: *mut c_void) -> c_int;
    fn mpv_get_property(ctx: *mut MpvHandle, name: *const c_char, format: c_int, data: *mut c_void) -> c_int;

    fn mpv_render_context_create(
        res: *mut *mut MpvRenderContext,
        mpv: *mut MpvHandle,
        params: *mut MpvRenderParam,
    ) -> c_int;
    fn mpv_render_context_set_update_callback(
        ctx: *mut MpvRenderContext,
        callback: Option<unsafe extern "C" fn(cb_ctx: *mut c_void)>,
        callback_ctx: *mut c_void,
    );
    fn mpv_render_context_render(ctx: *mut MpvRenderContext, params: *mut MpvRenderParam) -> c_int;
    fn mpv_render_context_free(ctx: *mut MpvRenderContext);
}

#[cfg(target_os = "linux")]
#[link(name = "EGL")]
extern "C" {
    fn eglGetProcAddress(procname: *const c_char) -> *mut c_void;
}

#[cfg(target_os = "linux")]
#[link(name = "GL")]
extern "C" {
    fn glGetIntegerv(pname: u32, data: *mut c_int);
}

#[cfg(target_os = "macos")]
#[link(name = "OpenGL", kind = "framework")]
extern "C" {
    fn glGetIntegerv(pname: u32, data: *mut c_int);
}

#[cfg(target_os = "windows")]
#[link(name = "opengl32")]
extern "system" {
    fn wglGetProcAddress(procname: *const c_char) -> *mut c_void;
    fn glGetIntegerv(pname: u32, data: *mut c_int);
}

#[cfg(target_os = "windows")]
#[link(name = "kernel32")]
extern "system" {
    fn GetModuleHandleA(lpModuleName: *const c_char) -> *mut c_void;
    fn GetProcAddress(hModule: *mut c_void, lpProcName: *const c_char) -> *mut c_void;
}

unsafe extern "C" fn get_proc_address(_ctx: *mut c_void, name: *const c_char) -> *mut c_void {
    if name.is_null() {
        return ptr::null_mut();
    }
    #[cfg(target_os = "linux")]
    {
        eglGetProcAddress(name)
    }
    #[cfg(target_os = "macos")]
    {
        let rtld_default = (-2isize) as *mut c_void;
        dlsym(rtld_default, name)
    }
    #[cfg(target_os = "windows")]
    {
        let p = wglGetProcAddress(name);
        if !p.is_null() {
            return p;
        }
        let gl_dll = CString::new("opengl32.dll").unwrap();
        let h = GetModuleHandleA(gl_dll.as_ptr());
        if !h.is_null() {
            GetProcAddress(h, name)
        } else {
            ptr::null_mut()
        }
    }
}

unsafe extern "C" fn on_mpv_render_update(cb_ctx: *mut c_void) {
    if !cb_ctx.is_null() {
        let flag = &*(cb_ctx as *const AtomicBool);
        flag.store(true, Ordering::Release);
    }
}

pub struct MpvPlayer {
    handle: *mut MpvHandle,
    render_ctx: Cell<*mut MpvRenderContext>,
    update_pending: Arc<AtomicBool>,
    pub gl_area: gtk4::GLArea,
}

impl MpvPlayer {
    pub fn new() -> Self {
        let handle = unsafe {
            let c_locale = CString::new("C").unwrap();
            setlocale(LC_NUMERIC, c_locale.as_ptr());

            let h = mpv_create();
            assert!(!h.is_null(), "Failed to create mpv handle");
            let vo = CString::new("vo").unwrap();
            let libmpv = CString::new("libmpv").unwrap();
            mpv_set_option_string(h, vo.as_ptr(), libmpv.as_ptr());

            let hwdec = CString::new("hwdec").unwrap();
            let auto_safe = CString::new("auto-safe").unwrap();
            mpv_set_option_string(h, hwdec.as_ptr(), auto_safe.as_ptr());

            let keep_open = CString::new("keep-open").unwrap();
            let yes = CString::new("yes").unwrap();
            mpv_set_option_string(h, keep_open.as_ptr(), yes.as_ptr());

            let sub_auto = CString::new("sub-auto").unwrap();
            let fuzzy = CString::new("fuzzy").unwrap();
            mpv_set_option_string(h, sub_auto.as_ptr(), fuzzy.as_ptr());

            let emb_fonts = CString::new("embeddedfonts").unwrap();
            mpv_set_option_string(h, emb_fonts.as_ptr(), yes.as_ptr());

            let rc = mpv_initialize(h);
            assert!(rc >= 0, "Failed to initialize mpv: {rc}");
            h
        };

        let render_ctx = std::rc::Rc::new(Cell::new(ptr::null_mut::<MpvRenderContext>()));
        let update_pending = Arc::new(AtomicBool::new(false));

        let gl_area = gtk4::GLArea::new();
        gl_area.set_hexpand(true);
        gl_area.set_vexpand(true);
        gl_area.set_auto_render(false);

        let render_ctx_realize = render_ctx.clone();
        let pending_realize = update_pending.clone();
        gl_area.connect_realize(move |area| {
            area.make_current();
            if area.error().is_some() {
                return;
            }
            unsafe {
                let api_type = CString::new("opengl").unwrap();
                let mut init_params = MpvOpenglInitParams {
                    get_proc_address: Some(get_proc_address),
                    get_proc_address_ctx: ptr::null_mut(),
                };
                let mut params = [
                    MpvRenderParam {
                        param_type: MPV_RENDER_PARAM_API_TYPE,
                        data: api_type.as_ptr() as *mut c_void,
                    },
                    MpvRenderParam {
                        param_type: MPV_RENDER_PARAM_OPENGL_INIT_PARAMS,
                        data: (&mut init_params as *mut MpvOpenglInitParams) as *mut c_void,
                    },
                    MpvRenderParam {
                        param_type: MPV_RENDER_PARAM_INVALID,
                        data: ptr::null_mut(),
                    },
                ];
                let mut ctx: *mut MpvRenderContext = ptr::null_mut();
                let err = mpv_render_context_create(&mut ctx, handle, params.as_mut_ptr());
                if err >= 0 && !ctx.is_null() {
                    let raw_flag = Arc::as_ptr(&pending_realize) as *mut c_void;
                    mpv_render_context_set_update_callback(
                        ctx,
                        Some(on_mpv_render_update),
                        raw_flag,
                    );
                    render_ctx_realize.set(ctx);
                }
            }
        });

        let render_ctx_unrealize = render_ctx.clone();
        gl_area.connect_unrealize(move |area| {
            let ctx = render_ctx_unrealize.replace(ptr::null_mut());
            if !ctx.is_null() {
                area.make_current();
                unsafe {
                    mpv_render_context_set_update_callback(ctx, None, ptr::null_mut());
                    mpv_render_context_free(ctx);
                }
            }
        });

        let render_ctx_draw = render_ctx.clone();
        gl_area.connect_render(move |area, _gl_ctx| {
            let ctx = render_ctx_draw.get();
            if ctx.is_null() {
                return gtk4::glib::Propagation::Stop;
            }
            let scale = area.scale_factor();
            let width = (area.width() * scale).max(1);
            let height = (area.height() * scale).max(1);
            unsafe {
                let mut fbo_id: c_int = 0;
                glGetIntegerv(GL_FRAMEBUFFER_BINDING, &mut fbo_id);
                let mut fbo = MpvOpenglFbo {
                    fbo: fbo_id,
                    w: width,
                    h: height,
                    internal_format: 0,
                };
                let mut flip_y: c_int = 1;
                let mut params = [
                    MpvRenderParam {
                        param_type: MPV_RENDER_PARAM_OPENGL_FBO,
                        data: (&mut fbo as *mut MpvOpenglFbo) as *mut c_void,
                    },
                    MpvRenderParam {
                        param_type: MPV_RENDER_PARAM_FLIP_Y,
                        data: (&mut flip_y as *mut c_int) as *mut c_void,
                    },
                    MpvRenderParam {
                        param_type: MPV_RENDER_PARAM_INVALID,
                        data: ptr::null_mut(),
                    },
                ];
                mpv_render_context_render(ctx, params.as_mut_ptr());
            }
            gtk4::glib::Propagation::Stop
        });

        // Drive frame updates from mpv render callback
        let area_weak = gl_area.downgrade();
        let pending_tick = update_pending.clone();
        gtk4::glib::timeout_add_local(std::time::Duration::from_millis(16), move || {
            let Some(area) = area_weak.upgrade() else {
                return gtk4::glib::ControlFlow::Break;
            };
            if pending_tick.swap(false, Ordering::AcqRel) {
                area.queue_render();
            }
            gtk4::glib::ControlFlow::Continue
        });

        Self {
            handle,
            render_ctx: Cell::new(ptr::null_mut()),
            update_pending,
            gl_area,
        }
    }

    pub fn load_file(&self, path: &Path, start_seconds: Option<f64>) {
        let start_prop = CString::new("start").unwrap();
        let start_val = CString::new(match start_seconds {
            Some(s) if s > 0.0 => format!("{s:.2}"),
            _ => "none".to_string(),
        })
        .unwrap();
        let mut start_ptr = start_val.as_ptr();
        unsafe {
            mpv_set_property(
                self.handle,
                start_prop.as_ptr(),
                MPV_FORMAT_STRING,
                (&mut start_ptr as *mut *const c_char) as *mut c_void,
            );
        }

        let cmd = CString::new("loadfile").unwrap();
        let file = CString::new(path.to_string_lossy().as_bytes()).unwrap_or_default();
        let args = [cmd.as_ptr(), file.as_ptr(), ptr::null()];
        unsafe {
            mpv_command(self.handle, args.as_ptr());
        }
        self.set_pause(false);
        self.update_pending.store(true, Ordering::Release);
    }

    pub fn stop(&self) {
        let cmd = CString::new("stop").unwrap();
        let args = [cmd.as_ptr(), ptr::null()];
        unsafe {
            mpv_command(self.handle, args.as_ptr());
        }
    }

    pub fn toggle_pause(&self) {
        let paused = self.is_paused();
        self.set_pause(!paused);
    }

    pub fn set_pause(&self, paused: bool) {
        let name = CString::new("pause").unwrap();
        let mut val: c_int = if paused { 1 } else { 0 };
        unsafe {
            mpv_set_property(
                self.handle,
                name.as_ptr(),
                MPV_FORMAT_FLAG,
                (&mut val as *mut c_int) as *mut c_void,
            );
        }
    }

    pub fn is_paused(&self) -> bool {
        let name = CString::new("pause").unwrap();
        let mut val: c_int = 0;
        let rc = unsafe {
            mpv_get_property(
                self.handle,
                name.as_ptr(),
                MPV_FORMAT_FLAG,
                (&mut val as *mut c_int) as *mut c_void,
            )
        };
        rc >= 0 && val != 0
    }

    pub fn seek_absolute(&self, seconds: f64) {
        let name = CString::new("time-pos").unwrap();
        let mut val: c_double = seconds.max(0.0);
        unsafe {
            mpv_set_property(
                self.handle,
                name.as_ptr(),
                MPV_FORMAT_DOUBLE,
                (&mut val as *mut c_double) as *mut c_void,
            );
        }
    }

    pub fn seek_relative(&self, delta_seconds: f64) {
        let cmd = CString::new("seek").unwrap();
        let val = CString::new(format!("{delta_seconds}")).unwrap();
        let mode = CString::new("relative").unwrap();
        let args = [cmd.as_ptr(), val.as_ptr(), mode.as_ptr(), ptr::null()];
        unsafe {
            mpv_command(self.handle, args.as_ptr());
        }
    }

    pub fn cycle_subtitle(&self) {
        let cmd = CString::new("cycle").unwrap();
        let prop = CString::new("sub").unwrap();
        let args = [cmd.as_ptr(), prop.as_ptr(), ptr::null()];
        unsafe {
            mpv_command(self.handle, args.as_ptr());
        }
    }

    pub fn cycle_audio(&self) {
        let cmd = CString::new("cycle").unwrap();
        let prop = CString::new("audio").unwrap();
        let args = [cmd.as_ptr(), prop.as_ptr(), ptr::null()];
        unsafe {
            mpv_command(self.handle, args.as_ptr());
        }
    }

    pub fn is_sub_active(&self) -> bool {
        let name = CString::new("sid").unwrap();
        let mut val: i64 = 0;
        let rc = unsafe {
            mpv_get_property(
                self.handle,
                name.as_ptr(),
                MPV_FORMAT_INT64,
                (&mut val as *mut i64) as *mut c_void,
            )
        };
        rc >= 0 && val > 0
    }

    pub fn is_audio_active(&self) -> bool {
        if self.is_muted() {
            return false;
        }
        let name = CString::new("aid").unwrap();
        let mut val: i64 = 0;
        let rc = unsafe {
            mpv_get_property(
                self.handle,
                name.as_ptr(),
                MPV_FORMAT_INT64,
                (&mut val as *mut i64) as *mut c_void,
            )
        };
        rc >= 0 && val > 0
    }

    pub fn set_volume(&self, volume_0_to_100: f64) {
        let name = CString::new("volume").unwrap();
        let mut val: c_double = volume_0_to_100.clamp(0.0, 150.0);
        unsafe {
            mpv_set_property(
                self.handle,
                name.as_ptr(),
                MPV_FORMAT_DOUBLE,
                (&mut val as *mut c_double) as *mut c_void,
            );
        }
    }

    pub fn set_mute(&self, muted: bool) {
        let name = CString::new("mute").unwrap();
        let mut val: c_int = if muted { 1 } else { 0 };
        unsafe {
            mpv_set_property(
                self.handle,
                name.as_ptr(),
                MPV_FORMAT_FLAG,
                (&mut val as *mut c_int) as *mut c_void,
            );
        }
    }

    pub fn is_muted(&self) -> bool {
        let name = CString::new("mute").unwrap();
        let mut val: c_int = 0;
        let rc = unsafe {
            mpv_get_property(
                self.handle,
                name.as_ptr(),
                MPV_FORMAT_FLAG,
                (&mut val as *mut c_int) as *mut c_void,
            )
        };
        rc >= 0 && val != 0
    }

    pub fn position(&self) -> f64 {
        let name = CString::new("time-pos").unwrap();
        let mut val: c_double = 0.0;
        let rc = unsafe {
            mpv_get_property(
                self.handle,
                name.as_ptr(),
                MPV_FORMAT_DOUBLE,
                (&mut val as *mut c_double) as *mut c_void,
            )
        };
        if rc >= 0 { val.max(0.0) } else { 0.0 }
    }

    pub fn duration(&self) -> f64 {
        let name = CString::new("duration").unwrap();
        let mut val: c_double = 0.0;
        let rc = unsafe {
            mpv_get_property(
                self.handle,
                name.as_ptr(),
                MPV_FORMAT_DOUBLE,
                (&mut val as *mut c_double) as *mut c_void,
            )
        };
        if rc >= 0 { val.max(0.0) } else { 0.0 }
    }

    pub fn is_eof(&self) -> bool {
        let name = CString::new("eof-reached").unwrap();
        let mut val: c_int = 0;
        let rc = unsafe {
            mpv_get_property(
                self.handle,
                name.as_ptr(),
                MPV_FORMAT_FLAG,
                (&mut val as *mut c_int) as *mut c_void,
            )
        };
        rc >= 0 && val != 0
    }

    pub fn set_speed(&self, speed: f64) {
        let name = CString::new("speed").unwrap();
        let mut val: c_double = speed.clamp(0.25, 4.0);
        unsafe {
            mpv_set_property(
                self.handle,
                name.as_ptr(),
                MPV_FORMAT_DOUBLE,
                (&mut val as *mut c_double) as *mut c_void,
            );
        }
    }

    #[allow(dead_code)]
    pub fn media_title(&self) -> Option<String> {
        let name = CString::new("media-title").unwrap();
        let mut ptr_str: *mut c_char = ptr::null_mut();
        let rc = unsafe {
            mpv_get_property(
                self.handle,
                name.as_ptr(),
                1, // MPV_FORMAT_STRING
                (&mut ptr_str as *mut *mut c_char) as *mut c_void,
            )
        };
        if rc >= 0 && !ptr_str.is_null() {
            let s = unsafe { CStr::from_ptr(ptr_str) }
                .to_string_lossy()
                .into_owned();
            Some(s)
        } else {
            None
        }
    }
}

impl Drop for MpvPlayer {
    fn drop(&mut self) {
        let ctx = self.render_ctx.replace(ptr::null_mut());
        if !ctx.is_null() {
            unsafe {
                mpv_render_context_free(ctx);
            }
        }
        if !self.handle.is_null() {
            unsafe {
                mpv_terminate_destroy(self.handle);
            }
        }
    }
}
