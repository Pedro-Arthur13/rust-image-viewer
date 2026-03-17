use std::ptr::null_mut;
use std::ffi::CString;

type HWND = *mut std::ffi::c_void;
type HINSTANCE = *mut std::ffi::c_void;
type LPCSTR = *const i8;
type UINT = u32;
type WPARAM = usize;
type LPARAM = isize;
type LRESULT = isize;

const WM_DESTROY: UINT = 0x0002;
const CS_HREDRAW: u32 = 0x0002;
const CS_VREDRAW: u32 = 0x0001;

#[repr(C)]
struct WNDCLASSA {
    style: u32,
    lpfnWndProc: unsafe extern "system" fn(HWND, UINT, WPARAM, LPARAM) -> LRESULT,
    cbClsExtra: i32,
    cbWndExtra: i32,
    hInstance: HINSTANCE,
    hIcon: HWND,
    hCursor: HWND,
    hbrBackground: HWND,
    lpszMenuName: LPCSTR,
    lpszClassName: LPCSTR,
}

#[repr(C)]
struct MSG {
    hwnd: HWND,
    message: UINT,
    wParam: WPARAM,
    lParam: LPARAM,
    time: u32,
    pt_x: i32,
    pt_y: i32,
}

#[link(name = "user32")]
unsafe extern "system" {
    fn RegisterClassA(lpWndClass: *const WNDCLASSA) -> u16;
    fn CreateWindowExA(
        dwExStyle: u32,
        lpClassName: LPCSTR,
        lpWindowName: LPCSTR,
        dwStyle: u32,
        x: i32,
        y: i32,
        nWidth: i32,
        nHeight: i32,
        hWndParent: HWND,
        hMenu: HWND,
        hInstance: HINSTANCE,
        lpParam: *mut std::ffi::c_void,
    ) -> HWND;

    fn ShowWindow(hwnd: HWND, nCmdShow: i32) -> i32;
    fn UpdateWindow(hwnd: HWND) -> i32;

    fn DefWindowProcA(hwnd: HWND, msg: UINT, w: WPARAM, l: LPARAM) -> LRESULT;
    fn DispatchMessageA(msg: *const MSG) -> LRESULT;
    fn GetMessageA(msg: *mut MSG, hwnd: HWND, min: u32, max: u32) -> i32;
    fn TranslateMessage(msg: *const MSG) -> i32;
    fn PostQuitMessage(code: i32);
}

#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetModuleHandleA(name: LPCSTR) -> HINSTANCE;
}

unsafe extern "system" fn wnd_proc(
    hwnd: HWND,
    msg: UINT,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_DESTROY => {
            unsafe { PostQuitMessage(0) };
            0
        }
        _ => unsafe { DefWindowProcA(hwnd, msg, wparam, lparam) },
    }
}

fn main() {
    unsafe {
        let class_name = CString::new("my_window").unwrap();

        let h_instance = GetModuleHandleA(null_mut());

        let wc = WNDCLASSA {
            style: CS_HREDRAW | CS_VREDRAW,
            lpfnWndProc: wnd_proc,
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: h_instance,
            hIcon: null_mut(),
            hCursor: null_mut(),
            hbrBackground: null_mut(),
            lpszMenuName: null_mut(),
            lpszClassName: class_name.as_ptr(),
        };

        RegisterClassA(&wc);

        let hwnd = CreateWindowExA(
            0,
            class_name.as_ptr(),
            CString::new("Rust Image Viewer").unwrap().as_ptr(),
            0x10CF0000, // WS_OVERLAPPEDWINDOW
            100,
            100,
            800,
            600,
            null_mut(),
            null_mut(),
            h_instance,
            null_mut(),
        );

        ShowWindow(hwnd, 1);
        UpdateWindow(hwnd);

        let mut msg = MSG {
            hwnd: null_mut(),
            message: 0,
            wParam: 0,
            lParam: 0,
            time: 0,
            pt_x: 0,
            pt_y: 0,
        };

        while GetMessageA(&mut msg, null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageA(&msg);
        }
    }
}