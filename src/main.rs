#![windows_subsystem = "windows"]
mod taskbar;

use loader::{
    changelog::{scrollbar_hit, view_hit, WHEEL_STEP},
    products::{self, Products},
    scene::{self, Scene},
    timeline::{
        changelog_at, ease_out_quint, frame_at, glitch_at, is_settled, logo_frame, progress_at,
        switch_in, switch_out, BUTTON_FADE, HOVER_FADE, INTRO_TIME, MESSAGE_AT, PROGRESS_TIME,
        SHOW_PRODUCTS, SWITCH_FADE, WINDOW_FADE,
    },
};
use std::{
    cell::RefCell,
    mem, ptr,
    sync::atomic::{AtomicU32, Ordering},
    time::Instant,
};
use taskbar::{State as Bar, Taskbar};
use windows_sys::{
    core::w,
    Win32::{
        Foundation::*,
        Graphics::{Dwm::DwmFlush, Gdi::*},
        System::LibraryLoader::GetModuleHandleW,
        UI::{
            HiDpi::{SetProcessDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2},
            Input::KeyboardAndMouse::{
                ReleaseCapture, SetCapture, TrackMouseEvent, TME_LEAVE, TRACKMOUSEEVENT,
            },
            WindowsAndMessaging::*,
        },
    },
};

const WM_MOUSELEAVE: u32 = 0x02A3;

#[derive(Clone, Copy, PartialEq)]
enum Button {
    Close,
    Exit,
    Load,
}

#[derive(Clone, Copy, Default, PartialEq)]
enum View {
    #[default]
    Logo,
    Message,
    Products,
}

impl View {
    fn button_at(self, x: i32, y: i32) -> Option<Button> {
        match self {
            View::Message if scene::close_hit(x, y) => Some(Button::Close),
            View::Products if products::exit_hit(x, y) => Some(Button::Exit),
            View::Products if products::load_hit(x, y) => Some(Button::Load),
            _ => None,
        }
    }
}

#[derive(Default)]
struct Input {
    view: View,
    hovered: Option<Button>,
    pressed: Option<Button>,
    close: bool,
    load: bool,
    drag: Option<(i32, i32)>,
    scrollable: bool,
    wheel: f32,
    bar: Option<(i32, i32)>,
    button_created: bool,
}

static BUTTON_CREATED: AtomicU32 = AtomicU32::new(0);

thread_local! {
    static INPUT: RefCell<Input> = RefCell::default();
}

unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    let (x, y) = (
        (lp & 0xFFFF) as i16 as i32,
        (lp >> 16 & 0xFFFF) as i16 as i32,
    );
    match msg {
        WM_MOUSEMOVE => {
            let drag = INPUT.with_borrow_mut(|i| {
                let free = i.drag.is_none() && i.bar.is_none();
                i.hovered = if free { i.view.button_at(x, y) } else { None };
                if let Some((_, now)) = &mut i.bar {
                    *now = y;
                }
                i.drag
            });
            if let Some((dx, dy)) = drag {
                let mut p = POINT { x, y };
                ClientToScreen(hwnd, &mut p);
                let flags = SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE;
                SetWindowPos(hwnd, ptr::null_mut(), p.x - dx, p.y - dy, 0, 0, flags);
            }
            let mut track = TRACKMOUSEEVENT {
                cbSize: mem::size_of::<TRACKMOUSEEVENT>() as u32,
                dwFlags: TME_LEAVE,
                hwndTrack: hwnd,
                dwHoverTime: 0,
            };
            TrackMouseEvent(&mut track);
            0
        }
        WM_MOUSELEAVE => {
            INPUT.with_borrow_mut(|i| (i.hovered, i.pressed) = (None, None));
            0
        }
        WM_LBUTTONDOWN => {
            let capture = INPUT.with_borrow_mut(|i| {
                i.pressed = i.view.button_at(x, y);
                if i.view == View::Products && i.scrollable && scrollbar_hit(x, y) {
                    i.bar = Some((y, y));
                } else if i.pressed.is_none() {
                    i.drag = Some((x, y));
                }
                i.bar.is_some() || i.drag.is_some()
            });
            if capture {
                SetCapture(hwnd);
            }
            0
        }
        WM_LBUTTONUP => {
            INPUT.with_borrow_mut(|i| {
                let clicked = i
                    .pressed
                    .take()
                    .filter(|b| i.view.button_at(x, y) == Some(*b));
                i.load |= clicked == Some(Button::Load);
                i.close |= matches!(clicked, Some(Button::Close | Button::Exit));
            });
            ReleaseCapture();
            0
        }
        WM_CAPTURECHANGED => {
            INPUT.with_borrow_mut(|i| (i.drag, i.bar) = (None, None));
            0
        }
        WM_MOUSEWHEEL => {
            let mut p = POINT { x, y };
            ScreenToClient(hwnd, &mut p);
            let notches = (wp >> 16 & 0xFFFF) as i16 as f32 / WHEEL_DELTA as f32;
            INPUT.with_borrow_mut(|i| {
                if i.view == View::Products && view_hit(p.x, p.y) {
                    i.wheel += notches;
                }
            });
            0
        }
        WM_CLOSE => {
            INPUT.with_borrow_mut(|i| i.close = true);
            0
        }
        WM_DESTROY => {
            PostQuitMessage(0);
            0
        }
        _ if msg != 0 && msg == BUTTON_CREATED.load(Ordering::Relaxed) => {
            INPUT.with_borrow_mut(|i| i.button_created = true);
            0
        }
        _ => DefWindowProcW(hwnd, msg, wp, lp),
    }
}

struct Surface {
    size: SIZE,
    dc: HDC,
    bitmap: HBITMAP,
    bits: *mut u8,
}

impl Surface {
    unsafe fn new(w: usize, h: usize) -> Option<Self> {
        let size = SIZE {
            cx: w as i32,
            cy: h as i32,
        };
        let mut info: BITMAPINFO = mem::zeroed();
        info.bmiHeader = BITMAPINFOHEADER {
            biSize: mem::size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: size.cx,
            biHeight: -size.cy,
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB,
            ..mem::zeroed()
        };
        let mut bits = ptr::null_mut();
        let dc = CreateCompatibleDC(ptr::null_mut());
        let bitmap = CreateDIBSection(dc, &info, DIB_RGB_COLORS, &mut bits, ptr::null_mut(), 0);
        if dc.is_null() || bitmap.is_null() {
            return None;
        }
        SelectObject(dc, bitmap);
        Some(Self {
            size,
            dc,
            bitmap,
            bits: bits.cast(),
        })
    }

    fn pixels(&mut self) -> &mut [u8] {
        unsafe {
            std::slice::from_raw_parts_mut(self.bits, (self.size.cx * self.size.cy * 4) as usize)
        }
    }

    unsafe fn present(&self, hwnd: HWND, alpha: f32, pos: Option<POINT>) {
        let origin = POINT { x: 0, y: 0 };
        let blend = BLENDFUNCTION {
            BlendOp: AC_SRC_OVER as u8,
            BlendFlags: 0,
            SourceConstantAlpha: (alpha.clamp(0.0, 1.0) * 255.0 + 0.5) as u8,
            AlphaFormat: AC_SRC_ALPHA as u8,
        };
        let pos = pos.as_ref().map_or(ptr::null(), |p| p as *const POINT);
        UpdateLayeredWindow(
            hwnd,
            ptr::null_mut(),
            pos,
            &self.size,
            self.dc,
            &origin,
            0,
            &blend,
            ULW_ALPHA,
        );
    }
}

impl Drop for Surface {
    fn drop(&mut self) {
        unsafe {
            DeleteDC(self.dc);
            DeleteObject(self.bitmap);
        }
    }
}

unsafe fn create_window() -> HWND {
    let title: Vec<u16> = loader::name::random_name()
        .encode_utf16()
        .chain([0])
        .collect();
    SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    let instance = GetModuleHandleW(ptr::null());
    let class = w!("LoaderWindow");
    let wc = WNDCLASSEXW {
        cbSize: mem::size_of::<WNDCLASSEXW>() as u32,
        lpfnWndProc: Some(wndproc),
        hInstance: instance,
        hIcon: LoadIconW(instance, 1 as _),
        hCursor: LoadCursorW(ptr::null_mut(), IDC_ARROW),
        lpszClassName: class,
        ..mem::zeroed()
    };
    RegisterClassExW(&wc);
    let (w, h) = (scene::WIDTH as i32, scene::HEIGHT as i32);
    CreateWindowExW(
        WS_EX_LAYERED | WS_EX_APPWINDOW,
        class,
        title.as_ptr(),
        WS_POPUP,
        (GetSystemMetrics(SM_CXSCREEN) - w) / 2,
        (GetSystemMetrics(SM_CYSCREEN) - h) / 2,
        w,
        h,
        ptr::null_mut(),
        ptr::null_mut(),
        instance,
        ptr::null(),
    )
}

unsafe fn centered_on(hwnd: HWND, size: SIZE) -> POINT {
    let mut r: RECT = mem::zeroed();
    GetWindowRect(hwnd, &mut r);
    let mut info: MONITORINFO = mem::zeroed();
    info.cbSize = mem::size_of::<MONITORINFO>() as u32;
    GetMonitorInfoW(MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST), &mut info);
    let area = info.rcWork;
    let fit = |center: i32, len: i32, lo: i32, hi: i32| (center - len / 2).min(hi - len).max(lo);
    POINT {
        x: fit((r.left + r.right) / 2, size.cx, area.left, area.right),
        y: fit((r.top + r.bottom) / 2, size.cy, area.top, area.bottom),
    }
}

const SCROLL_SPEED: f32 = 18.0;

fn approach(value: &mut f32, on: bool, step: f32) {
    *value += (if on { 1.0 } else { 0.0 } - *value).clamp(-step, step);
}

#[derive(Clone, Copy, PartialEq)]
enum Stage {
    Intro,
    Products,
    Progress,
}

#[derive(PartialEq)]
enum Drawn {
    Small(loader::timeline::Frame),
    Products(products::Frame),
}

fn main() {
    let scene = Scene::default();
    let product_window = Products::default();
    unsafe {
        BUTTON_CREATED.store(taskbar::button_created_message(), Ordering::Relaxed);
        let hwnd = create_window();
        let Some(mut surface) = Surface::new(scene::WIDTH, scene::HEIGHT) else {
            return;
        };
        if hwnd.is_null() {
            return;
        }
        let mut taskbar = Taskbar::new(hwnd);
        surface.present(hwnd, 0.0, None);
        ShowWindow(hwnd, SW_SHOW);

        let mut stage = Stage::Intro;
        let mut since = Instant::now();
        let mut leaving: Option<Instant> = None;
        let mut closing: Option<Instant> = None;
        let mut last = since;
        let (mut close_hover, mut exit_hover, mut load_hover) = (0.0f32, 0.0f32, 0.0f32);
        let (mut scroll, mut scroll_target) = (0.0f32, 0.0f32);
        let mut bar_from: Option<f32> = None;
        let max_scroll = product_window.changelog.max_scroll();
        INPUT.with_borrow_mut(|i| i.scrollable = max_scroll > 0.0);
        let mut drawn: Option<Drawn> = None;
        let mut msg: MSG = mem::zeroed();

        loop {
            while PeekMessageW(&mut msg, ptr::null_mut(), 0, 0, PM_REMOVE) != 0 {
                if msg.message == WM_QUIT {
                    return;
                }
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }

            let now = Instant::now();
            let elapsed = |from: Instant| (now - from).as_secs_f32();
            let dt = elapsed(last).min(1.0 / 30.0);
            last = now;

            let mut pos = None;
            if closing.is_none() && leaving.is_some_and(|l| elapsed(l) >= SWITCH_FADE) {
                let (next, w, h) = match stage {
                    Stage::Intro => (Stage::Products, products::WIDTH, products::HEIGHT),
                    Stage::Products => (Stage::Progress, scene::WIDTH, scene::HEIGHT),
                    Stage::Progress => {
                        DestroyWindow(hwnd);
                        continue;
                    }
                };
                let Some(next_surface) = Surface::new(w, h) else {
                    return;
                };
                surface = next_surface;
                pos = Some(centered_on(hwnd, surface.size));
                (stage, since, leaving) = (next, now, None);
                ReleaseCapture();
            }
            let t = elapsed(since);

            let view = match stage {
                Stage::Products if leaving.is_none() => View::Products,
                Stage::Intro if !SHOW_PRODUCTS && t > MESSAGE_AT => View::Message,
                _ => View::Logo,
            };
            let (hovered, close, load, wheel, bar, button_created) = INPUT.with_borrow_mut(|i| {
                i.view = view;
                let hovered = i.hovered.filter(|_| view != View::Logo);
                let (load, wheel) = (mem::take(&mut i.load), mem::take(&mut i.wheel));
                (
                    hovered,
                    i.close,
                    load,
                    wheel,
                    i.bar,
                    mem::take(&mut i.button_created),
                )
            });
            if button_created {
                taskbar.button_created();
            }
            taskbar.set(match stage {
                Stage::Intro if view == View::Message => Bar::Error,
                Stage::Intro => Bar::Busy,
                Stage::Products => Bar::None,
                Stage::Progress => Bar::Value(progress_at(t)),
            });
            if close && closing.is_none() {
                closing = Some(now);
            }
            let done = match stage {
                Stage::Intro => SHOW_PRODUCTS && t >= INTRO_TIME,
                Stage::Products => load,
                Stage::Progress => t >= PROGRESS_TIME,
            };
            if done && leaving.is_none() {
                leaving = Some(now);
            }
            approach(
                &mut close_hover,
                hovered == Some(Button::Close),
                dt / HOVER_FADE,
            );
            approach(
                &mut exit_hover,
                hovered == Some(Button::Exit),
                dt / BUTTON_FADE,
            );
            approach(
                &mut load_hover,
                hovered == Some(Button::Load),
                dt / BUTTON_FADE,
            );

            if let Some((from, to)) = bar {
                let start = *bar_from.get_or_insert(scroll);
                let moved = (to - from) as f32 * product_window.changelog.drag_ratio();
                scroll = (start + moved).clamp(0.0, max_scroll);
                scroll_target = scroll;
            } else {
                bar_from = None;
                scroll_target = (scroll_target - wheel * WHEEL_STEP).clamp(0.0, max_scroll);
                scroll += (scroll_target - scroll) * (1.0 - (-dt * SCROLL_SPEED).exp());
                if (scroll_target - scroll).abs() < 0.5 {
                    scroll = scroll_target;
                }
            }

            let mut alpha = match stage {
                Stage::Intro => ease_out_quint(t / WINDOW_FADE),
                _ => switch_in(t),
            };
            if let Some(l) = leaving {
                alpha *= switch_out(elapsed(l));
            }
            if let Some(c) = closing {
                let k = elapsed(c) / WINDOW_FADE;
                if k >= 1.0 {
                    DestroyWindow(hwnd);
                    continue;
                }
                alpha *= 1.0 - ease_out_quint(k);
            }

            let logo_t = leaving.map_or(t, |l| (l - since).as_secs_f32());
            let frame = match stage {
                Stage::Intro if SHOW_PRODUCTS => Drawn::Small(logo_frame(logo_t, None)),
                Stage::Intro => Drawn::Small(frame_at(t, close_hover)),
                Stage::Progress => Drawn::Small(logo_frame(logo_t, Some(progress_at(t)))),
                Stage::Products => Drawn::Products(products::Frame {
                    glitch: glitch_at(t),
                    exit_hover,
                    load_hover,
                    changelog: changelog_at(t),
                    scroll,
                }),
            };
            if drawn.as_ref() != Some(&frame) {
                match &frame {
                    Drawn::Small(f) => scene.render(f, surface.pixels()),
                    Drawn::Products(f) => {
                        let previous = match &drawn {
                            Some(Drawn::Products(d)) => Some(d),
                            _ => None,
                        };
                        product_window.render(f, previous, surface.pixels());
                    }
                }
                drawn = Some(frame);
            }
            surface.present(hwnd, alpha, pos);

            let hover_target = if hovered == Some(Button::Close) {
                1.0
            } else {
                0.0
            };
            if view == View::Message
                && is_settled(t)
                && closing.is_none()
                && close_hover == hover_target
            {
                WaitMessage();
            } else if DwmFlush() < 0 {
                std::thread::sleep(std::time::Duration::from_millis(16));
            }
        }
    }
}
