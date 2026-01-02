#![allow(unsafe_op_in_unsafe_fn)]

use std::ffi::c_void;

use windows::{
    core::{w, PCWSTR},
    Win32::{
        Graphics::Dwm::{DwmSetWindowAttribute, DWMWINDOWATTRIBUTE},
        System::Registry::{RegGetValueW, HKEY_CURRENT_USER, RRF_RT_REG_DWORD},
        UI::Controls::SetWindowTheme,
    },
};

use crate::ui::App;

pub unsafe fn apply_theme(app: &App) {
    let is_dark = is_dark_mode();
    let theme = if is_dark { w!("DarkMode_Explorer") } else { w!("Explorer") };

    let _ = SetWindowTheme(app.tree, theme, PCWSTR::null());
    let _ = SetWindowTheme(app.list, theme, PCWSTR::null());
    let _ = SetWindowTheme(app.tabs, theme, PCWSTR::null());
    let _ = SetWindowTheme(app.search, theme, PCWSTR::null());

    let dark_value: i32 = if is_dark { 1 } else { 0 };
    if DwmSetWindowAttribute(
        app.hwnd,
        DWMWINDOWATTRIBUTE(20),
        &dark_value as *const _ as *const c_void,
        std::mem::size_of_val(&dark_value) as u32,
    )
    .is_err()
    {
        let _ = DwmSetWindowAttribute(
            app.hwnd,
            DWMWINDOWATTRIBUTE(19),
            &dark_value as *const _ as *const c_void,
            std::mem::size_of_val(&dark_value) as u32,
        );
    }
}

pub fn is_dark_mode() -> bool {
    let mut value: u32 = 1;
    let mut size = std::mem::size_of::<u32>() as u32;
    let status = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            w!("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize"),
            w!("AppsUseLightTheme"),
            RRF_RT_REG_DWORD,
            None,
            Some(&mut value as *mut _ as *mut c_void),
            Some(&mut size),
        )
    };

    status.is_ok() && value == 0
}
