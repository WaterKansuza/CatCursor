use serde::Serialize;
use std::cell::RefCell;
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicU32, Ordering};
use std::sync::mpsc::{self, Sender};
use std::thread;
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter};
use windows_sys::Win32::Foundation::{LPARAM, LRESULT, POINT, WPARAM};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Threading::GetCurrentThreadId;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    VK_VOLUME_DOWN, VK_VOLUME_MUTE, VK_VOLUME_UP,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, GetCursorInfo, GetCursorPos, GetMessageW, GetSystemMetrics, LoadCursorW,
    PostThreadMessageW, SetWindowsHookExW, UnhookWindowsHookEx, CURSORINFO, IDC_APPSTARTING,
    IDC_WAIT, KBDLLHOOKSTRUCT, MSG, MSLLHOOKSTRUCT, SM_CXVIRTUALSCREEN, SM_CYVIRTUALSCREEN,
    SM_XVIRTUALSCREEN, SM_YVIRTUALSCREEN, WH_KEYBOARD_LL, WH_MOUSE_LL, WM_KEYDOWN, WM_LBUTTONDOWN,
    WM_LBUTTONUP, WM_MBUTTONDOWN, WM_MOUSEHWHEEL, WM_MOUSEMOVE, WM_MOUSEWHEEL, WM_QUIT,
    WM_RBUTTONDOWN, WM_SYSKEYDOWN,
};

#[derive(Clone, Serialize)]
pub struct Bounds {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

#[derive(Clone, Serialize)]
struct MovePayload {
    x: i32,
    y: i32,
}

#[derive(Clone, Serialize)]
struct ClickPayload {
    side: &'static str,
    x: i32,
    y: i32,
}

#[derive(Clone, Serialize)]
struct ScrollPayload {
    dx: f64,
    dy: f64,
}

#[derive(Clone, Serialize)]
struct DragPayload {
    active: bool,
}

#[derive(Clone, Serialize)]
struct VolumePayload {
    loud: f64,
}

enum HookMsg {
    MoveWake,
    Click {
        side: &'static str,
        x: i32,
        y: i32,
    },
    Scroll {
        dx: f64,
        dy: f64,
    },
    Drag {
        active: bool,
    },
    Volume {
        loud: f64,
    },
    Stop,
}

struct MouseState {
    left_down: bool,
    dragging: bool,
    down_x: i32,
    down_y: i32,
}

static HAS_MOVE: AtomicBool = AtomicBool::new(false);
static PENDING_X: AtomicI32 = AtomicI32::new(0);
static PENDING_Y: AtomicI32 = AtomicI32::new(0);
static HOOK_THREAD_ID: AtomicU32 = AtomicU32::new(0);
static RUNNING: AtomicBool = AtomicBool::new(false);

// WH_MOUSE_LL và WH_KEYBOARD_LL đều chạy trên duy nhất luồng đã cài hook -> dùng thread_local an toàn.
thread_local! {
    static TX: RefCell<Option<Sender<HookMsg>>> = const { RefCell::new(None) };
    static MOUSE_STATE: RefCell<MouseState> = const {
        RefCell::new(MouseState {
            left_down: false,
            dragging: false,
            down_x: 0,
            down_y: 0,
        })
    };
}

pub fn virtual_screen_bounds() -> Bounds {
    unsafe {
        Bounds {
            x: GetSystemMetrics(SM_XVIRTUALSCREEN),
            y: GetSystemMetrics(SM_YVIRTUALSCREEN),
            width: GetSystemMetrics(SM_CXVIRTUALSCREEN).max(1),
            height: GetSystemMetrics(SM_CYVIRTUALSCREEN).max(1),
        }
    }
}

pub fn cursor_pos() -> (i32, i32) {
    unsafe {
        let mut pt = POINT { x: 0, y: 0 };
        if GetCursorPos(&mut pt) != 0 {
            (pt.x, pt.y)
        } else {
            (0, 0)
        }
    }
}

fn send_msg(msg: HookMsg) {
    TX.with(|cell| {
        if let Some(tx) = cell.borrow().as_ref() {
            let _ = tx.send(msg);
        }
    });
}

unsafe extern "system" fn mouse_hook_proc(n_code: i32, w_param: WPARAM, l_param: LPARAM) -> LRESULT {
    if n_code >= 0 {
        let msg = w_param as u32;
        let info = &*(l_param as *const MSLLHOOKSTRUCT);

        match msg {
            WM_MOUSEMOVE => {
                PENDING_X.store(info.pt.x, Ordering::Relaxed);
                PENDING_Y.store(info.pt.y, Ordering::Relaxed);
                if !HAS_MOVE.swap(true, Ordering::AcqRel) {
                    send_msg(HookMsg::MoveWake);
                }

                // Giữ chuột trái kéo > 10px -> vươn vai nắm kéo ("Drag yarn")
                let mut started_drag = false;
                MOUSE_STATE.with(|st| {
                    let mut s = st.borrow_mut();
                    if s.left_down && !s.dragging {
                        let dx = (info.pt.x - s.down_x) as i64;
                        let dy = (info.pt.y - s.down_y) as i64;
                        if dx * dx + dy * dy > 100 {
                            s.dragging = true;
                            started_drag = true;
                        }
                    }
                });
                if started_drag {
                    send_msg(HookMsg::Drag { active: true });
                }
            }
            WM_LBUTTONDOWN => {
                MOUSE_STATE.with(|st| {
                    let mut s = st.borrow_mut();
                    s.left_down = true;
                    s.dragging = false;
                    s.down_x = info.pt.x;
                    s.down_y = info.pt.y;
                });
                send_msg(HookMsg::Click {
                    side: "left",
                    x: info.pt.x,
                    y: info.pt.y,
                });
            }
            WM_LBUTTONUP => {
                let mut ended_drag = false;
                MOUSE_STATE.with(|st| {
                    let mut s = st.borrow_mut();
                    if s.left_down {
                        s.left_down = false;
                        if s.dragging {
                            s.dragging = false;
                            ended_drag = true;
                        }
                    }
                });
                if ended_drag {
                    send_msg(HookMsg::Drag { active: false });
                }
            }
            WM_RBUTTONDOWN => {
                send_msg(HookMsg::Click {
                    side: "right",
                    x: info.pt.x,
                    y: info.pt.y,
                });
            }
            WM_MBUTTONDOWN => {
                send_msg(HookMsg::Click {
                    side: "both",
                    x: info.pt.x,
                    y: info.pt.y,
                });
            }
            WM_MOUSEWHEEL => {
                let delta = ((info.mouseData >> 16) as u16) as i16;
                let dy = -(delta as f64 / 120.0) * 100.0;
                send_msg(HookMsg::Scroll { dx: 0.0, dy });
            }
            WM_MOUSEHWHEEL => {
                let delta = ((info.mouseData >> 16) as u16) as i16;
                let dx = (delta as f64 / 120.0) * 100.0;
                send_msg(HookMsg::Scroll { dx, dy: 0.0 });
            }
            _ => {}
        }
    }

    CallNextHookEx(std::ptr::null_mut(), n_code, w_param, l_param)
}

unsafe extern "system" fn key_hook_proc(n_code: i32, w_param: WPARAM, l_param: LPARAM) -> LRESULT {
    if n_code >= 0 {
        let msg = w_param as u32;
        if msg == WM_KEYDOWN || msg == WM_SYSKEYDOWN {
            let info = &*(l_param as *const KBDLLHOOKSTRUCT);
            let vk = info.vkCode as u16;
            // Chỉ lắng nghe 3 phím âm lượng, không đọc/lưu bất kỳ phím gõ nào khác.
            if vk == VK_VOLUME_UP {
                send_msg(HookMsg::Volume { loud: 1.0 });
            } else if vk == VK_VOLUME_DOWN || vk == VK_VOLUME_MUTE {
                send_msg(HookMsg::Volume { loud: 0.0 });
            }
        }
    }

    CallNextHookEx(std::ptr::null_mut(), n_code, w_param, l_param)
}

pub fn start(app: AppHandle) {
    RUNNING.store(true, Ordering::Release);
    let (tx, rx) = mpsc::channel::<HookMsg>();
    let tx_for_hook = tx;
    let app_for_ipc = app.clone();
    let app_for_load = app;

    // Luồng gửi IPC (~125Hz tối đa cho di chuyển chuột, 0% CPU khi rảnh)
    thread::Builder::new()
        .name("cat-ipc".into())
        .spawn(move || {
            let mut last_move = Instant::now() - Duration::from_millis(20);
            while let Ok(msg) = rx.recv() {
                match msg {
                    HookMsg::MoveWake => {
                        let elapsed = last_move.elapsed();
                        if elapsed < Duration::from_millis(8) {
                            thread::sleep(Duration::from_millis(8) - elapsed);
                        }
                        if HAS_MOVE.swap(false, Ordering::AcqRel) {
                            let x = PENDING_X.load(Ordering::Relaxed);
                            let y = PENDING_Y.load(Ordering::Relaxed);
                            let _ = app_for_ipc.emit_to("overlay", "cat-move", MovePayload { x, y });
                            last_move = Instant::now();
                        }
                    }
                    HookMsg::Click { side, x, y } => {
                        if HAS_MOVE.swap(false, Ordering::AcqRel) {
                            let mx = PENDING_X.load(Ordering::Relaxed);
                            let my = PENDING_Y.load(Ordering::Relaxed);
                            let _ = app_for_ipc.emit_to("overlay", "cat-move", MovePayload { x: mx, y: my });
                            last_move = Instant::now();
                        }
                        let _ = app_for_ipc.emit_to("overlay", "cat-click", ClickPayload { side, x, y });
                    }
                    HookMsg::Scroll { dx, dy } => {
                        let _ = app_for_ipc.emit_to("overlay", "cat-scroll", ScrollPayload { dx, dy });
                    }
                    HookMsg::Drag { active } => {
                        let _ = app_for_ipc.emit_to("overlay", "cat-drag", DragPayload { active });
                    }
                    HookMsg::Volume { loud } => {
                        let _ = app_for_ipc.emit_to("overlay", "cat-volume", VolumePayload { loud });
                    }
                    HookMsg::Stop => break,
                }
            }
        })
        .expect("không tạo được luồng IPC");

    // Luồng kiểm tra con trỏ bận/loading của Windows (mỗi 150ms, rất nhẹ)
    thread::Builder::new()
        .name("cat-loading-watch".into())
        .spawn(move || unsafe {
            let wait_cursor = LoadCursorW(std::ptr::null_mut(), IDC_WAIT);
            let app_starting = LoadCursorW(std::ptr::null_mut(), IDC_APPSTARTING);
            let mut last_busy = false;

            while RUNNING.load(Ordering::Acquire) {
                let mut ci = CURSORINFO {
                    cbSize: std::mem::size_of::<CURSORINFO>() as u32,
                    flags: 0,
                    hCursor: std::ptr::null_mut(),
                    ptScreenPos: POINT { x: 0, y: 0 },
                };
                let busy = GetCursorInfo(&mut ci) != 0
                    && !ci.hCursor.is_null()
                    && (ci.hCursor == wait_cursor || ci.hCursor == app_starting);

                if busy != last_busy {
                    last_busy = busy;
                    let _ = app_for_load.emit_to("overlay", "cat-loading", busy);
                }

                thread::sleep(Duration::from_millis(150));
            }
        })
        .expect("không tạo được luồng theo dõi loading");

    // Luồng cài đặt hook chuột + phím âm lượng
    thread::Builder::new()
        .name("cat-input-hook".into())
        .spawn(move || unsafe {
            let tid = GetCurrentThreadId();
            HOOK_THREAD_ID.store(tid, Ordering::Release);

            TX.with(|cell| {
                *cell.borrow_mut() = Some(tx_for_hook);
            });

            let hmod = GetModuleHandleW(std::ptr::null());
            let mouse_hook = SetWindowsHookExW(WH_MOUSE_LL, Some(mouse_hook_proc), hmod, 0);
            let key_hook = SetWindowsHookExW(WH_KEYBOARD_LL, Some(key_hook_proc), hmod, 0);

            if !mouse_hook.is_null() || !key_hook.is_null() {
                let mut msg: MSG = std::mem::zeroed();
                while GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {}
            }

            if !mouse_hook.is_null() {
                let _ = UnhookWindowsHookEx(mouse_hook);
            }
            if !key_hook.is_null() {
                let _ = UnhookWindowsHookEx(key_hook);
            }

            TX.with(|cell| {
                if let Some(tx) = cell.borrow_mut().take() {
                    let _ = tx.send(HookMsg::Stop);
                }
            });
            HOOK_THREAD_ID.store(0, Ordering::Release);
        })
        .expect("không tạo được luồng input hook");
}

pub fn stop() {
    RUNNING.store(false, Ordering::Release);
    let tid = HOOK_THREAD_ID.load(Ordering::Acquire);
    if tid != 0 {
        unsafe {
            let _ = PostThreadMessageW(tid, WM_QUIT, 0, 0);
        }
    }
}