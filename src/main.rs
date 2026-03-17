use std::ptr::null_mut;
use std::ffi::CString;

type HWND = *mut std::ffi::c_void;
type LPCSTR = *const i8;

#[link(name = "user32")]
unsafe extern "system" {
    fn MessageBoxA(hwnd: HWND, text: LPCSTR, caption: LPCSTR, typ: u32) -> i32;
}

fn main() {
    let text = CString::new("Hello there").unwrap();
    let caption = CString::new("Test").unwrap();

    unsafe {
        MessageBoxA(null_mut(), text.as_ptr(), caption.as_ptr(), 0);
    }
}