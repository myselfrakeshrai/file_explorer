#![allow(unsafe_op_in_unsafe_fn)]

use std::ffi::c_void;

use windows::{
    core::{w, PWSTR},
    Win32::{
        Foundation::WPARAM,
        System::LibraryLoader::GetModuleHandleW,
        UI::{
            Controls::{
                LVCOLUMNW, LVCFMT_LEFT, LVCF_FMT, LVCF_TEXT, LVCF_WIDTH, LVM_INSERTCOLUMNW,
                LVM_SETEXTENDEDLISTVIEWSTYLE, LVS_EX_DOUBLEBUFFER, LVS_EX_FULLROWSELECT,
                LVS_EX_GRIDLINES, LVS_REPORT, LVS_SHAREIMAGELISTS, PBS_MARQUEE, PROGRESS_CLASSW,
                TVS_HASBUTTONS, TVS_HASLINES, TVS_LINESATROOT, WC_LISTVIEWW, WC_TABCONTROLW,
                WC_TREEVIEWW,
            },
            WindowsAndMessaging::{
                CreateWindowExW, SendMessageW, WINDOW_EX_STYLE, WINDOW_STYLE, WS_CHILD,
                WS_EX_CLIENTEDGE, WS_VISIBLE,
            },
        },
    },
};

use crate::ui::{
    apply_theme, init_drive_icons, App, ID_COPY, ID_LIST, ID_MOVE, ID_SEARCH, ID_TABS, ID_TREE,
};

pub unsafe fn create_controls(app: &mut App) {
    let hinstance: windows::Win32::Foundation::HINSTANCE =
        GetModuleHandleW(None).unwrap_or_default().into();

    app.search = CreateWindowExW(
        WS_EX_CLIENTEDGE,
        w!("EDIT"),
        w!(""),
        WINDOW_STYLE(WS_CHILD.0 | WS_VISIBLE.0),
        0,
        0,
        0,
        0,
        app.hwnd,
        windows::Win32::UI::WindowsAndMessaging::HMENU(ID_SEARCH as usize as *mut c_void),
        hinstance,
        None,
    )
    .expect("CreateWindowExW search failed");

    app.copy_btn = CreateWindowExW(
        WINDOW_EX_STYLE(0),
        w!("BUTTON"),
        w!("Copy"),
        WINDOW_STYLE(WS_CHILD.0 | WS_VISIBLE.0),
        0,
        0,
        0,
        0,
        app.hwnd,
        windows::Win32::UI::WindowsAndMessaging::HMENU(ID_COPY as usize as *mut c_void),
        hinstance,
        None,
    )
    .expect("CreateWindowExW copy failed");

    app.move_btn = CreateWindowExW(
        WINDOW_EX_STYLE(0),
        w!("BUTTON"),
        w!("Move"),
        WINDOW_STYLE(WS_CHILD.0 | WS_VISIBLE.0),
        0,
        0,
        0,
        0,
        app.hwnd,
        windows::Win32::UI::WindowsAndMessaging::HMENU(ID_MOVE as usize as *mut c_void),
        hinstance,
        None,
    )
    .expect("CreateWindowExW move failed");

    app.tabs = CreateWindowExW(
        WINDOW_EX_STYLE(0),
        WC_TABCONTROLW,
        w!(""),
        WINDOW_STYLE(WS_CHILD.0 | WS_VISIBLE.0),
        0,
        0,
        0,
        0,
        app.hwnd,
        windows::Win32::UI::WindowsAndMessaging::HMENU(ID_TABS as usize as *mut c_void),
        hinstance,
        None,
    )
    .expect("CreateWindowExW tabs failed");

    app.tree = CreateWindowExW(
        WS_EX_CLIENTEDGE,
        WC_TREEVIEWW,
        w!(""),
        WINDOW_STYLE(WS_CHILD.0 | WS_VISIBLE.0 | TVS_HASLINES | TVS_LINESATROOT | TVS_HASBUTTONS),
        0,
        0,
        0,
        0,
        app.hwnd,
        windows::Win32::UI::WindowsAndMessaging::HMENU(ID_TREE as usize as *mut c_void),
        hinstance,
        None,
    )
    .expect("CreateWindowExW tree failed");

    app.list = CreateWindowExW(
        WS_EX_CLIENTEDGE,
        WC_LISTVIEWW,
        w!(""),
        WINDOW_STYLE(WS_CHILD.0 | WS_VISIBLE.0 | LVS_REPORT | LVS_SHAREIMAGELISTS),
        0,
        0,
        0,
        0,
        app.hwnd,
        windows::Win32::UI::WindowsAndMessaging::HMENU(ID_LIST as usize as *mut c_void),
        hinstance,
        None,
    )
    .expect("CreateWindowExW list failed");

    app.progress = CreateWindowExW(
        WINDOW_EX_STYLE(0),
        PROGRESS_CLASSW,
        w!(""),
        WINDOW_STYLE(WS_CHILD.0 | PBS_MARQUEE),
        0,
        0,
        0,
        0,
        app.hwnd,
        windows::Win32::UI::WindowsAndMessaging::HMENU(0 as *mut c_void),
        hinstance,
        None,
    )
    .expect("CreateWindowExW progress failed");

    apply_theme(app);
    init_drive_icons(app);

    let list_style = LVS_EX_FULLROWSELECT | LVS_EX_GRIDLINES | LVS_EX_DOUBLEBUFFER;
    SendMessageW(
        app.list,
        LVM_SETEXTENDEDLISTVIEWSTYLE,
        WPARAM(0),
        windows::Win32::Foundation::LPARAM(list_style as isize),
    );

    let headers = [
        (w!("Name"), 320),
        (w!("Size"), 120),
        (w!("Type"), 180),
        (w!("Used"), 220),
    ];

    for (idx, (title, width)) in headers.iter().enumerate() {
        let mut col = LVCOLUMNW::default();
        col.mask = LVCF_FMT | LVCF_TEXT | LVCF_WIDTH;
        col.fmt = LVCFMT_LEFT;
        col.cx = *width;
        col.pszText = PWSTR(title.as_ptr() as *mut u16);
        SendMessageW(
            app.list,
            LVM_INSERTCOLUMNW,
            WPARAM(idx),
            windows::Win32::Foundation::LPARAM(&col as *const _ as isize),
        );
    }
}
