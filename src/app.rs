#![allow(unsafe_op_in_unsafe_fn)]

use std::ffi::c_void;

use windows::{
    core::w,
    Win32::{
        Foundation::{HWND, LPARAM, LRESULT, WPARAM},
        Graphics::Gdi::{COLOR_WINDOW, HBRUSH},
        System::LibraryLoader::GetModuleHandleW,
        UI::{
            Controls::{
                InitCommonControlsEx, ICC_LISTVIEW_CLASSES, ICC_TAB_CLASSES, ICC_TREEVIEW_CLASSES,
                INITCOMMONCONTROLSEX, NMHDR, NM_CUSTOMDRAW, NM_DBLCLK, LVN_ITEMACTIVATE,
            },
            WindowsAndMessaging::{
                CreateWindowExW, DefWindowProcW, DispatchMessageW, GetMessageW, LoadCursorW,
                PostQuitMessage, RegisterClassW, SetWindowLongPtrW, ShowWindow, TranslateMessage,
                CW_USEDEFAULT, GWLP_USERDATA, HMENU, IDC_ARROW, MSG, SW_SHOW, WINDOW_EX_STYLE,
                WM_APP, WM_COMMAND, WM_CREATE, WM_DESTROY, WM_NCCREATE, WM_NCDESTROY, WM_NOTIFY,
                WM_SETTINGCHANGE, WM_SIZE, WNDCLASSW, WS_CLIPCHILDREN, WS_OVERLAPPEDWINDOW,
                EN_CHANGE,
            },
        },
    },
};

use crate::ui::{
    app_from_hwnd, apply_theme, create_controls, handle_list_activate, handle_list_custom_draw,
    handle_search_change, handle_search_results, layout_controls, populate_drives, App, ID_COPY,
    ID_MOVE, ID_SEARCH,
};

pub fn run() -> windows::core::Result<()> {
    unsafe {
        let hinstance: windows::Win32::Foundation::HINSTANCE = GetModuleHandleW(None)?.into();

        let icc = INITCOMMONCONTROLSEX {
            dwSize: std::mem::size_of::<INITCOMMONCONTROLSEX>() as u32,
            dwICC: ICC_TREEVIEW_CLASSES | ICC_LISTVIEW_CLASSES | ICC_TAB_CLASSES,
        };
        let _ = InitCommonControlsEx(&icc);

        let class_name = w!("FileExplorerWindow");
        let wc = WNDCLASSW {
            hCursor: LoadCursorW(None, IDC_ARROW)?,
            hInstance: hinstance,
            lpszClassName: class_name,
            style: windows::Win32::UI::WindowsAndMessaging::WNDCLASS_STYLES(0),
            lpfnWndProc: Some(wndproc),
            hbrBackground: HBRUSH((COLOR_WINDOW.0 + 1) as usize as *mut c_void),
            ..Default::default()
        };
        RegisterClassW(&wc);

        let app = Box::new(App::default());
        let hwnd = CreateWindowExW(
            WINDOW_EX_STYLE(0),
            class_name,
            w!("Rust File Explorer"),
            WS_OVERLAPPEDWINDOW | WS_CLIPCHILDREN,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            1200,
            800,
            HWND(std::ptr::null_mut()),
            HMENU(std::ptr::null_mut()),
            hinstance,
            Some(Box::into_raw(app) as *const c_void),
        )
        .expect("CreateWindowExW failed");

        let _ = ShowWindow(hwnd, SW_SHOW);

        let mut msg = MSG::default();
        while GetMessageW(&mut msg, HWND(std::ptr::null_mut()), 0, 0).into() {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }

    Ok(())
}

unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    const WM_SEARCH_RESULTS: u32 = WM_APP + 1;
    match msg {
        WM_NCCREATE => {
            let createstruct = &*(lparam.0 as *const windows::Win32::UI::WindowsAndMessaging::CREATESTRUCTW);
            let app_ptr = createstruct.lpCreateParams as *mut App;
            if !app_ptr.is_null() {
                (*app_ptr).hwnd = hwnd;
                SetWindowLongPtrW(hwnd, GWLP_USERDATA, app_ptr as isize);
            }
            return DefWindowProcW(hwnd, msg, wparam, lparam);
        }
        WM_CREATE => {
            if let Some(app) = app_from_hwnd(hwnd) {
                create_controls(app);
                layout_controls(app);
                populate_drives(app);
            }
            return LRESULT(0);
        }
        WM_SIZE => {
            if let Some(app) = app_from_hwnd(hwnd) {
                layout_controls(app);
            }
            return LRESULT(0);
        }
        WM_COMMAND => {
            let cmd_id = (wparam.0 & 0xffff) as i32;
            let notify = ((wparam.0 >> 16) & 0xffff) as u16;
            if let Some(app) = app_from_hwnd(hwnd) {
                if cmd_id == ID_SEARCH && notify == EN_CHANGE as u16 {
                    handle_search_change(app);
                }
            }
            if cmd_id == ID_COPY || cmd_id == ID_MOVE {
                let title = if cmd_id == ID_COPY { w!("Copy") } else { w!("Move") };
                let message = w!("Command wiring placeholder. Next step: hook into selection and file ops.");
                let _ = windows::Win32::UI::WindowsAndMessaging::MessageBoxW(
                    hwnd,
                    message,
                    title,
                    windows::Win32::UI::WindowsAndMessaging::MESSAGEBOX_STYLE(0),
                );
            }
            return LRESULT(0);
        }
        WM_SETTINGCHANGE => {
            if let Some(app) = app_from_hwnd(hwnd) {
                apply_theme(app);
            }
            return LRESULT(0);
        }
        WM_SEARCH_RESULTS => {
            let task_id = wparam.0 as u64;
            let results_ptr = lparam.0 as *mut crate::ui::SearchChunk;
            if let Some(app) = app_from_hwnd(hwnd) {
                handle_search_results(app, task_id, results_ptr);
            } else if !results_ptr.is_null() {
                unsafe { drop(Box::from_raw(results_ptr)) };
            }
            return LRESULT(0);
        }
        WM_NOTIFY => {
            let hdr = &*(lparam.0 as *const NMHDR);
            if let Some(app) = app_from_hwnd(hwnd) {
                if hdr.code == NM_CUSTOMDRAW as u32 {
                    let result = handle_list_custom_draw(app, lparam);
                    if result.0 != 0 {
                        return result;
                    }
                }
                if hdr.code == NM_DBLCLK as u32 || hdr.code == LVN_ITEMACTIVATE as u32 {
                    handle_list_activate(app);
                }
            }
            return LRESULT(0);
        }
        WM_DESTROY => {
            PostQuitMessage(0);
            return LRESULT(0);
        }
        WM_NCDESTROY => {
            let ptr = windows::Win32::UI::WindowsAndMessaging::GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut App;
            if !ptr.is_null() {
                drop(Box::from_raw(ptr));
                SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
            }
        }
        _ => {}
    }

    DefWindowProcW(hwnd, msg, wparam, lparam)
}
