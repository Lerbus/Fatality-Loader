use std::{ffi::c_void, mem, ptr};
use windows_sys::{
    core::{w, GUID, HRESULT},
    Win32::{
        Foundation::HWND,
        System::Com::{
            CoCreateInstance, CoInitializeEx, CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED,
        },
        UI::WindowsAndMessaging::{
            ChangeWindowMessageFilterEx, FlashWindowEx, RegisterWindowMessageW, FLASHWINFO,
            FLASHW_TRAY, MSGFLT_ALLOW,
        },
    },
};

const CLSID_TASKBAR_LIST: GUID = GUID::from_u128(0x56fdf344_fd6d_11d0_958a_006097c9a090);
const IID_TASKBAR_LIST3: GUID = GUID::from_u128(0xea1afb91_9e28_4b86_90e9_9e9f8a5eefaf);

const TBPF_NOPROGRESS: i32 = 0;
const TBPF_INDETERMINATE: i32 = 1;
const TBPF_NORMAL: i32 = 2;
const TBPF_ERROR: i32 = 4;

const STEPS: u64 = 1000;
const FLASHES: u32 = 3;

#[repr(C)]
struct Vtbl {
    query_interface: usize,
    add_ref: usize,
    release: unsafe extern "system" fn(*mut c_void) -> u32,
    hr_init: unsafe extern "system" fn(*mut c_void) -> HRESULT,
    add_tab: usize,
    delete_tab: usize,
    activate_tab: usize,
    set_active_alt: usize,
    mark_fullscreen_window: usize,
    set_progress_value: unsafe extern "system" fn(*mut c_void, HWND, u64, u64) -> HRESULT,
    set_progress_state: unsafe extern "system" fn(*mut c_void, HWND, i32) -> HRESULT,
}

#[derive(Clone, Copy, PartialEq)]
pub enum State {
    None,
    Busy,
    Value(f32),
    Error,
}

pub struct Taskbar {
    list: *mut *const Vtbl,
    hwnd: HWND,
    shown: Option<State>,
}

pub unsafe fn button_created_message() -> u32 {
    RegisterWindowMessageW(w!("TaskbarButtonCreated"))
}

impl Taskbar {
    pub unsafe fn new(hwnd: HWND) -> Self {
        ChangeWindowMessageFilterEx(
            hwnd,
            button_created_message(),
            MSGFLT_ALLOW,
            ptr::null_mut(),
        );
        CoInitializeEx(ptr::null(), COINIT_APARTMENTTHREADED as u32);
        let mut list: *mut c_void = ptr::null_mut();
        let created = CoCreateInstance(
            &CLSID_TASKBAR_LIST,
            ptr::null_mut(),
            CLSCTX_INPROC_SERVER,
            &IID_TASKBAR_LIST3,
            &mut list,
        );
        let mut taskbar = Self {
            list: ptr::null_mut(),
            hwnd,
            shown: None,
        };
        if created >= 0 && !list.is_null() {
            taskbar.list = list.cast();
            if taskbar.call(|v, this| (v.hr_init)(this)) < 0 {
                taskbar.release();
            }
        }
        taskbar
    }

    unsafe fn call(&self, f: impl FnOnce(&Vtbl, *mut c_void) -> HRESULT) -> HRESULT {
        if self.list.is_null() {
            return -1;
        }
        f(&**self.list, self.list.cast())
    }

    unsafe fn release(&mut self) {
        if !self.list.is_null() {
            ((**self.list).release)(self.list.cast());
            self.list = ptr::null_mut();
        }
    }

    pub fn button_created(&mut self) {
        self.shown = None;
    }

    pub unsafe fn set(&mut self, state: State) {
        let state = match state {
            State::Value(v) => {
                State::Value((v.clamp(0.0, 1.0) * STEPS as f32).round() / STEPS as f32)
            }
            other => other,
        };
        if self.shown == Some(state) {
            return;
        }
        let hwnd = self.hwnd;
        let kind = |s: Option<State>| s.as_ref().map(mem::discriminant);
        let entering = kind(self.shown) != kind(Some(state));
        let sent = match state {
            State::None => self.call(|v, this| (v.set_progress_state)(this, hwnd, TBPF_NOPROGRESS)),
            State::Busy => {
                self.call(|v, this| (v.set_progress_state)(this, hwnd, TBPF_INDETERMINATE))
            }
            State::Value(x) => {
                if entering {
                    self.call(|v, this| (v.set_progress_state)(this, hwnd, TBPF_NORMAL));
                }
                let done = (x * STEPS as f32) as u64;
                self.call(|v, this| (v.set_progress_value)(this, hwnd, done, STEPS))
            }
            State::Error => {
                self.call(|v, this| (v.set_progress_value)(this, hwnd, STEPS, STEPS));
                let sent = self.call(|v, this| (v.set_progress_state)(this, hwnd, TBPF_ERROR));
                if entering {
                    let flash = FLASHWINFO {
                        cbSize: mem::size_of::<FLASHWINFO>() as u32,
                        hwnd,
                        dwFlags: FLASHW_TRAY,
                        uCount: FLASHES,
                        dwTimeout: 0,
                    };
                    FlashWindowEx(&flash);
                }
                sent
            }
        };
        self.shown = (sent >= 0).then_some(state);
    }
}

impl Drop for Taskbar {
    fn drop(&mut self) {
        unsafe { self.release() }
    }
}
