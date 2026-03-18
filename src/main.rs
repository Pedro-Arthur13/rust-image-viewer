#![allow(non_snake_case)]

use std::ffi::{CString, c_void};
use std::ptr::null_mut;
use std::{env, fs};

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
const WM_SIZE: UINT = 0x0005;
const WM_MOUSEWHEEL: UINT = 0x020A;
const WM_LBUTTONDOWN: UINT = 0x0201;
const WM_LBUTTONUP: UINT = 0x0202;
const WM_MOUSEMOVE: UINT = 0x0200;
const WM_ERASEBKGND: UINT = 0x0014;
const WM_KEYDOWN: UINT = 0x0100;
const HALFTONE: i32 = 4;
const GWLP_USERDATA: i32 = -21;

#[repr(C)]
struct WNDCLASSA {
    style: u32, lpfnWndProc: unsafe extern "system" fn(HWND, UINT, WPARAM, LPARAM) -> LRESULT,
    cbClsExtra: i32, cbWndExtra: i32, hInstance: HINSTANCE, hIcon: HWND, hCursor: HWND,
    hbrBackground: HWND, lpszMenuName: LPCSTR, lpszClassName: LPCSTR,
}

#[repr(C)]
struct MSG { hwnd: HWND, message: UINT, wParam: WPARAM, lParam: LPARAM, time: u32, pt_x: i32, pt_y: i32 }
#[repr(C)]
struct PAINTSTRUCT { hdc: HDC, fErase: i32, rcPaint: [i32; 4], fRestore: i32, fIncUpdate: i32, rgbReserved: [u8; 32] }
#[repr(C)]
struct BITMAPINFOHEADER {
    biSize: u32, biWidth: i32, biHeight: i32, biPlanes: u16, biBitCount: u16,
    biCompression: u32, biSizeImage: u32, biXPelsPerMeter: i32, biYPelsPerMeter: i32, biClrUsed: u32, biClrImportant: u32,
}
#[repr(C)]
struct BITMAPINFO { bmiHeader: BITMAPINFOHEADER, bmiColors: [u32; 1] }

#[link(name = "user32")]
unsafe extern "system" {
    fn RegisterClassA(lp: *const WNDCLASSA) -> u16;
    fn CreateWindowExA(ex: u32, cn: LPCSTR, wn: LPCSTR, st: u32, x: i32, y: i32, w: i32, h: i32, pr: HWND, mn: HWND, hi: HINSTANCE, lp: *mut c_void) -> HWND;
    fn ShowWindow(h: HWND, n: i32) -> i32;
    fn UpdateWindow(h: HWND) -> i32;
    fn DefWindowProcA(h: HWND, m: UINT, w: WPARAM, l: LPARAM) -> LRESULT;
    fn DispatchMessageA(m: *const MSG) -> LRESULT;
    fn GetMessageA(m: *mut MSG, h: HWND, min: u32, max: u32) -> i32;
    fn TranslateMessage(m: *const MSG) -> i32;
    fn PostQuitMessage(c: i32);
    fn BeginPaint(h: HWND, p: *mut PAINTSTRUCT) -> HDC;
    fn EndPaint(h: HWND, p: *const PAINTSTRUCT) -> i32;
    fn SetWindowLongPtrA(h: HWND, i: i32, v: isize) -> isize;
    fn GetWindowLongPtrA(h: HWND, i: i32) -> isize;
    fn InvalidateRect(h: HWND, r: *const c_void, e: i32) -> i32;
    fn GetClientRect(h: HWND, r: *mut i32) -> i32;
    fn TextOutA(h: HDC, x: i32, y: i32, s: LPCSTR, l: i32) -> i32;
    fn SetTextColor(h: HDC, c: u32) -> u32;
    fn SetBkMode(h: HDC, m: i32) -> i32;
    fn SetWindowTextA(h: HWND, s: LPCSTR) -> i32;
    fn CreateFontA(h: i32, w: i32, e: i32, o: i32, wt: i32, it: u32, ud: u32, st: u32, cs: u32, op: u32, cp: u32, q: u32, pf: u32, fnm: LPCSTR) -> HWND;
    fn FillRect(h: HDC, r: *const i32, b: HWND) -> i32;
}

#[link(name = "gdi32")]
unsafe extern "system" {
    fn StretchDIBits(dc: HDC, xd: i32, yd: i32, dw: i32, dh: i32, xs: i32, ys: i32, sw: i32, sh: i32, b: *const u8, bi: *const BITMAPINFO, u: u32, r: u32) -> i32;
    fn SetStretchBltMode(dc: HDC, m: i32) -> i32;
    fn CreateSolidBrush(c: u32) -> HWND;
    fn DeleteObject(o: HWND) -> i32;
    fn CreateCompatibleDC(h: HDC) -> HDC;
    fn CreateCompatibleBitmap(h: HDC, w: i32, h: i32) -> HWND;
    fn SelectObject(h: HDC, o: HWND) -> HWND;
    fn BitBlt(ddc: HDC, x: i32, y: i32, w: i32, h: i32, sdc: HDC, sx: i32, sy: i32, r: u32) -> i32;
    fn DeleteDC(h: HDC) -> i32;
}

#[link(name = "kernel32")]
unsafe extern "system" { fn GetModuleHandleA(n: LPCSTR) -> HINSTANCE; }

#[link(name = "stb_image")]
unsafe extern "C" {
    fn stbi_load(f: *const i8, x: *mut i32, y: *mut i32, c: *mut i32, r: i32) -> *mut u8;
    fn stbi_image_free(d: *mut c_void);
}

struct VSt {
    b: Vec<u8>, w: i32, h: i32, z: f32, ox: i32, oy: i32, lx: i32, ly: i32, d: bool,
    f_list: Vec<String>, f_idx: usize, fnt: HWND, hov: i32,
}

fn ld_img(p: &str) -> (Vec<u8>, i32, i32) {
    unsafe {
        let cp = CString::new(p).unwrap();
        let (mut w, mut h, mut c) = (0, 0, 0);
        let dt = stbi_load(cp.as_ptr(), &mut w, &mut h, &mut c, 4);
        if dt.is_null() { return (vec![], 0, 0); }
        let sz = (w * h * 4) as usize;
        let sl = std::slice::from_raw_parts(dt, sz);
        let mut b = vec![0u8; sz];
        for i in 0..(w * h) as usize {
            let j = i * 4;
            b[j] = sl[j + 2]; b[j + 1] = sl[j + 1]; b[j + 2] = sl[j]; b[j + 3] = 0;
        }
        stbi_image_free(dt as *mut c_void);
        (b, w, h)
    }
}

fn fit(st: &mut VSt, cw: i32, ch: i32) {
    if st.w == 0 || st.h == 0 { return; }
    let zw = cw as f32 / st.w as f32;
    let zh = (ch - 50) as f32 / st.h as f32;
    st.z = zw.min(zh).min(1.0);
    st.ox = (cw - (st.w as f32 * st.z) as i32) / 2;
    st.oy = (ch - 50 - (st.h as f32 * st.z) as i32) / 2;
}

unsafe extern "system" fn w_proc(h: HWND, m: UINT, wp: WPARAM, lp: LPARAM) -> LRESULT {
    let p = GetWindowLongPtrA(h, GWLP_USERDATA) as *mut VSt;
    match m {
        WM_ERASEBKGND => 1,
        WM_SIZE => {
            if !p.is_null() {
                let (nw, nh) = (lp as i32 & 0xFFFF, (lp >> 16) as i32 & 0xFFFF);
                fit(&mut *p, nw, nh);
                InvalidateRect(h, null_mut(), 0);
            }
            0
        }
        WM_PAINT => {
            let mut ps: PAINTSTRUCT = std::mem::zeroed();
            let hdc = BeginPaint(h, &mut ps);
            if !p.is_null() {
                let st = &mut *p;
                let mut r = [0i32; 4]; GetClientRect(h, r.as_mut_ptr());
                let (cw, ch) = (r[2], r[3]);
                let mdc = CreateCompatibleDC(hdc);
                let bmp = CreateCompatibleBitmap(hdc, cw, ch);
                SelectObject(mdc, bmp);

                let br_bg = CreateSolidBrush(0x0A0A0A);
                FillRect(mdc, r.as_ptr(), br_bg);
                DeleteObject(br_bg);

                if !st.b.is_empty() {
                    SetStretchBltMode(mdc, HALFTONE);
                    let (dw, dh) = ((st.w as f32 * st.z) as i32, (st.h as f32 * st.z) as i32);
                    let bmi = BITMAPINFO {
                        bmiHeader: BITMAPINFOHEADER { biSize: 40, biWidth: st.w, biHeight: -st.h, biPlanes: 1, biBitCount: 32, biCompression: 0, biSizeImage: 0, biXPelsPerMeter: 0, biYPelsPerMeter: 0, biClrUsed: 0, biClrImportant: 0 },
                        bmiColors: [0],
                    };
                    StretchDIBits(mdc, st.ox, st.oy, dw, dh, 0, 0, st.w, st.h, st.b.as_ptr(), &bmi, 0, 0x00CC0020);
                }

                SelectObject(mdc, st.fnt); SetBkMode(mdc, 1);
                SetTextColor(mdc, if st.hov == 1 { 0xFFFFFF } else { 0x333333 });
                TextOutA(mdc, 15, ch / 2 - 20, CString::new("<").unwrap().as_ptr(), 1);
                SetTextColor(mdc, if st.hov == 2 { 0xFFFFFF } else { 0x333333 });
                TextOutA(mdc, cw - 35, ch / 2 - 20, CString::new(">").unwrap().as_ptr(), 1);

                let br_hud = CreateSolidBrush(0x181818);
                let hr = [0, ch - 40, cw, ch]; FillRect(mdc, hr.as_ptr(), br_hud); DeleteObject(br_hud);
                SetTextColor(mdc, 0xA0A0A0);
                let txt = format!(" {}  |  {:.0}%  |  F: Fit  R: Reset", st.f_list[st.f_idx], st.z * 100.0);
                let ctxt = CString::new(txt).unwrap();
                TextOutA(mdc, 20, ch - 30, ctxt.as_ptr(), ctxt.to_bytes().len() as i32);

                BitBlt(hdc, 0, 0, cw, ch, mdc, 0, 0, 0x00CC0020);
                DeleteObject(bmp); DeleteDC(mdc);
            }
            EndPaint(h, &ps); 0
        }
        WM_KEYDOWN => {
            if !p.is_null() {
                let st = &mut *p;
                let old = st.f_idx;
                match wp as i32 {
                    0x27 | 0x44 => if st.f_idx < st.f_list.len() - 1 { st.f_idx += 1; },
                    0x25 | 0x41 => if st.f_idx > 0 { st.f_idx -= 1; },
                    0x52 => { st.z = 1.0; st.ox = 0; st.oy = 0; },
                    0x46 => { let mut r = [0i32; 4]; GetClientRect(h, r.as_mut_ptr()); fit(st, r[2], r[3]); },
                    _ => {}
                }
                if old != st.f_idx {
                    let (nb, nw, nh) = ld_img(&st.f_list[st.f_idx]);
                    st.b = nb; st.w = nw; st.h = nh;
                    SetWindowTextA(h, CString::new(format!("RV - {}", st.f_list[st.f_idx])).unwrap().as_ptr());
                }
                InvalidateRect(h, null_mut(), 0);
            }
            0
        }
        WM_MOUSEMOVE => {
            if !p.is_null() {
                let st = &mut *p;
                let (cx, cy) = (lp as i32 & 0xFFFF, (lp >> 16) as i32 & 0xFFFF);
                let mut r = [0i32; 4]; GetClientRect(h, r.as_mut_ptr());
                let old = st.hov;
                st.hov = if cx < 60 { 1 } else if cx > r[2] - 60 { 2 } else { 0 };
                if st.d { st.ox += cx - st.lx; st.oy += cy - st.ly; st.lx = cx; st.ly = cy; }
                if old != st.hov || st.d { InvalidateRect(h, null_mut(), 0); }
            }
            0
        }
        WM_LBUTTONDOWN => {
            if !p.is_null() {
                let st = &mut *p;
                if st.hov == 1 && st.f_idx > 0 { st.f_idx -= 1; let (nb, nw, nh) = ld_img(&st.f_list[st.f_idx]); st.b = nb; st.w = nw; st.h = nh; }
                else if st.hov == 2 && st.f_idx < st.f_list.len() - 1 { st.f_idx += 1; let (nb, nw, nh) = ld_img(&st.f_list[st.f_idx]); st.b = nb; st.w = nw; st.h = nh; }
                else { st.d = true; st.lx = lp as i32 & 0xFFFF; st.ly = (lp >> 16) as i32 & 0xFFFF; }
                InvalidateRect(h, null_mut(), 0);
            }
            0
        }
        WM_LBUTTONUP => { if !p.is_null() { (*p).d = false; } 0 }
        WM_MOUSEWHEEL => {
            if !p.is_null() {
                let st = &mut *p;
                let dl = (wp >> 16) as i16 as f32 / 120.0;
                let oz = st.z; st.z = (st.z + dl * 0.15).max(0.01);
                let mut r = [0i32; 4]; GetClientRect(h, r.as_mut_ptr());
                st.ox -= ((r[2]/2 - st.ox) as f32 * (st.z/oz - 1.0)) as i32;
                st.oy -= ((r[3]/2 - st.oy) as f32 * (st.z/oz - 1.0)) as i32;
                InvalidateRect(h, null_mut(), 0);
            }
            0
        }
        WM_DESTROY => { PostQuitMessage(0); 0 }
        _ => DefWindowProcA(h, m, wp, lp),
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 { return; }
    let mut files = vec![];
    if let Ok(es) = fs::read_dir(".") {
        for e in es.flatten() {
            let p = e.path();
            let ex = p.extension().and_then(|s| s.to_str()).unwrap_or("").to_lowercase();
            if ["jpg", "jpeg", "png", "bmp"].contains(&ex.as_str()) { files.push(p.to_str().unwrap().replace(".\\", "")); }
        }
    }
    files.sort();
    let idx = files.iter().position(|f| f.contains(&args[1])).unwrap_or(0);
    let (ib, iw, ih) = ld_img(&files[idx]);
    unsafe {
        let hi = GetModuleHandleA(null_mut());
        let ft = CreateFontA(32, 0, 0, 0, 900, 0, 0, 0, 1, 0, 0, 2, 0, CString::new("Segoe UI").unwrap().as_ptr());
        let mut st = Box::new(VSt { b: ib, w: iw, h: ih, z: 1.0, ox: 0, oy: 0, lx: 0, ly: 0, d: false, f_list: files, f_idx: idx, fnt: ft, hov: 0 });
        let cn = CString::new("v").unwrap();
        let wc = WNDCLASSA { style: 0, lpfnWndProc: w_proc, cbClsExtra: 0, cbWndExtra: 0, hInstance: hi, hIcon: null_mut(), hCursor: null_mut(), hbrBackground: null_mut(), lpszMenuName: null_mut(), lpszClassName: cn.as_ptr() };
        RegisterClassA(&wc);
        let h = CreateWindowExA(0, cn.as_ptr(), CString::new("RV").unwrap().as_ptr(), 0x10CF0000, 100, 100, 1280, 720, null_mut(), null_mut(), hi, null_mut());
        fit(&mut st, 1280, 720);
        SetWindowLongPtrA(h, GWLP_USERDATA, st.as_mut() as *mut _ as isize);
        ShowWindow(h, 1);
        let mut m: MSG = std::mem::zeroed();
        while GetMessageA(&mut m, null_mut(), 0, 0) > 0 { TranslateMessage(&m); DispatchMessageA(&m); }
    }
}