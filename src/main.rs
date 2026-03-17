#![allow(non_snake_case)]

use std::ffi::{CString, c_void};
use std::ptr::null_mut;
use std::env;

type HWND = *mut c_void;
type HINSTANCE = *mut c_void;
type HDC = *mut c_void;
type LPCSTR = *const i8;
type UINT = u32;
type WPARAM = usize;
type LPARAM = isize;
type LRESULT = isize;

const WM_DESTROY: UINT = 0x0002;
const WM_PAINT: UINT = 0x000F;
const WM_MOUSEWHEEL: UINT = 0x020A;
const WM_LBUTTONDOWN: UINT = 0x0201;
const WM_LBUTTONUP: UINT = 0x0202;
const WM_MOUSEMOVE: UINT = 0x0200;

const HALFTONE: i32 = 4;
const GWLP_USERDATA: i32 = -21;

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

#[repr(C)]
struct PAINTSTRUCT {
    hdc: HDC,
    fErase: i32,
    rcPaint: [i32; 4],
    fRestore: i32,
    fIncUpdate: i32,
    rgbReserved: [u8; 32],
}

#[repr(C)]
struct BITMAPINFOHEADER {
    biSize: u32,
    biWidth: i32,
    biHeight: i32,
    biPlanes: u16,
    biBitCount: u16,
    biCompression: u32,
    biSizeImage: u32,
    biXPelsPerMeter: i32,
    biYPelsPerMeter: i32,
    biClrUsed: u32,
    biClrImportant: u32,
}

#[repr(C)]
struct BITMAPINFO {
    bmiHeader: BITMAPINFOHEADER,
    bmiColors: [u32; 1],
}

#[link(name = "user32")]
unsafe extern "system" {
    fn RegisterClassA(lpWndClass: *const WNDCLASSA) -> u16;
    fn CreateWindowExA(dwExStyle: u32, lpClassName: LPCSTR, lpWindowName: LPCSTR, dwStyle: u32, x: i32, y: i32, nWidth: i32, nHeight: i32, hWndParent: HWND, hMenu: HWND, hInstance: HINSTANCE, lpParam: *mut c_void) -> HWND;
    fn ShowWindow(hwnd: HWND, nCmdShow: i32) -> i32;
    fn UpdateWindow(hwnd: HWND) -> i32;
    fn DefWindowProcA(hwnd: HWND, msg: UINT, w: WPARAM, l: LPARAM) -> LRESULT;
    fn DispatchMessageA(msg: *const MSG) -> LRESULT;
    fn GetMessageA(msg: *mut MSG, hwnd: HWND, min: u32, max: u32) -> i32;
    fn TranslateMessage(msg: *const MSG) -> i32;
    fn PostQuitMessage(code: i32);
    fn BeginPaint(hwnd: HWND, ps: *mut PAINTSTRUCT) -> HDC;
    fn EndPaint(hwnd: HWND, ps: *const PAINTSTRUCT) -> i32;
    fn SetWindowLongPtrA(hwnd: HWND, index: i32, value: isize) -> isize;
    fn GetWindowLongPtrA(hwnd: HWND, index: i32) -> isize;
    fn InvalidateRect(hwnd: HWND, rect: *const c_void, erase: i32) -> i32;
}

#[link(name = "gdi32")]
unsafe extern "system" {
    fn StretchDIBits(hdc: HDC, xDest: i32, yDest: i32, DestWidth: i32, DestHeight: i32, xSrc: i32, ySrc: i32, SrcWidth: i32, SrcHeight: i32, lpBits: *const u8, lpbmi: *const BITMAPINFO, iUsage: u32, rop: u32) -> i32;
    fn SetStretchBltMode(hdc: HDC, mode: i32) -> i32;
}

#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetModuleHandleA(name: LPCSTR) -> HINSTANCE;
}

#[link(name = "stb_image")]
unsafe extern "C" {
    fn stbi_load(filename: *const i8, x: *mut i32, y: *mut i32, comp: *mut i32, req_comp: i32) -> *mut u8;
    fn stbi_image_free(data: *mut c_void);
}

struct VSt {
    b: Vec<u8>,
    w: i32,
    h: i32,
    z: f32,
    ox: i32,
    oy: i32,
    lx: i32,
    ly: i32,
    d: bool,
}

fn ld_img(p: &str) -> VSt {
    unsafe {
        let cp = CString::new(p).unwrap();
        let mut w = 0;
        let mut h = 0;
        let mut c = 0;

        let dt = stbi_load(cp.as_ptr(), &mut w, &mut h, &mut c, 4);
        let sz = (w * h * 4) as usize;
        let sl = std::slice::from_raw_parts(dt, sz);
        let mut b = vec![0u8; sz];

        for i in 0..(w * h) as usize {
            let j = i * 4;
            b[j] = sl[j + 2];
            b[j + 1] = sl[j + 1];
            b[j + 2] = sl[j];
            b[j + 3] = 0;
        }

        stbi_image_free(dt as *mut c_void);

        VSt { b, w, h, z: 1.0, ox: 0, oy: 0, lx: 0, ly: 0, d: false }
    }
}

unsafe extern "system" fn w_proc(h: HWND, m: UINT, wp: WPARAM, lp: LPARAM) -> LRESULT {
    let p = GetWindowLongPtrA(h, GWLP_USERDATA) as *mut VSt;

    match m {
        WM_PAINT => {
            let mut ps: PAINTSTRUCT = std::mem::zeroed();
            let dc = BeginPaint(h, &mut ps);

            if !p.is_null() {
                let st = &mut *p;
                SetStretchBltMode(dc, HALFTONE);

                let dw = (st.w as f32 * st.z) as i32;
                let dh = (st.h as f32 * st.z) as i32;

                let bmi = BITMAPINFO {
                    bmiHeader: BITMAPINFOHEADER {
                        biSize: 40,
                        biWidth: st.w,
                        biHeight: -st.h,
                        biPlanes: 1,
                        biBitCount: 32,
                        biCompression: 0,
                        biSizeImage: 0,
                        biXPelsPerMeter: 0,
                        biYPelsPerMeter: 0,
                        biClrUsed: 0,
                        biClrImportant: 0,
                    },
                    bmiColors: [0],
                };

                StretchDIBits(dc, st.ox, st.oy, dw, dh, 0, 0, st.w, st.h, st.b.as_ptr(), &bmi, 0, 0x00CC0020);
            }

            EndPaint(h, &ps);
            0
        }

        WM_MOUSEWHEEL => {
            if !p.is_null() {
                let st = &mut *p;
                let dl = (wp >> 16) as i16 as f32 / 120.0;
                st.z = (st.z + dl * 0.1).max(0.1);
                InvalidateRect(h, null_mut(), 0);
            }
            0
        }

        WM_LBUTTONDOWN => {
            if !p.is_null() {
                let st = &mut *p;
                st.d = true;
                st.lx = (lp & 0xFFFF) as i16 as i32;
                st.ly = ((lp >> 16) & 0xFFFF) as i16 as i32;
            }
            0
        }

        WM_LBUTTONUP => {
            if !p.is_null() {
                (*p).d = false;
            }
            0
        }

        WM_MOUSEMOVE => {
            if !p.is_null() {
                let st = &mut *p;
                if st.d {
                    let cx = (lp & 0xFFFF) as i16 as i32;
                    let cy = ((lp >> 16) & 0xFFFF) as i16 as i32;
                    st.ox += cx - st.lx;
                    st.oy += cy - st.ly;
                    st.lx = cx;
                    st.ly = cy;
                    InvalidateRect(h, null_mut(), 0);
                }
            }
            0
        }

        WM_DESTROY => {
            PostQuitMessage(0);
            0
        }

        _ => DefWindowProcA(h, m, wp, lp),
    }
}

fn main() {
    let mut st = Box::new(ld_img(&env::args().nth(1).unwrap()));

    unsafe {
        let cn = CString::new("v").unwrap();
        let hi = GetModuleHandleA(null_mut());

        let wc = WNDCLASSA {
            style: 0,
            lpfnWndProc: w_proc,
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: hi,
            hIcon: null_mut(),
            hCursor: null_mut(),
            hbrBackground: null_mut(),
            lpszMenuName: null_mut(),
            lpszClassName: cn.as_ptr(),
        };

        RegisterClassA(&wc);

        let h = CreateWindowExA(0, cn.as_ptr(), CString::new("BR_Viewer").unwrap().as_ptr(), 0x10CF0000, 100, 100, 800, 600, null_mut(), null_mut(), hi, null_mut());

        SetWindowLongPtrA(h, GWLP_USERDATA, st.as_mut() as *mut _ as isize);

        ShowWindow(h, 1);
        UpdateWindow(h);

        let mut m: MSG = std::mem::zeroed();

        while GetMessageA(&mut m, null_mut(), 0, 0) > 0 {
            TranslateMessage(&m);
            DispatchMessageA(&m);
        }
    }
}