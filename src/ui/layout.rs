#![allow(unsafe_op_in_unsafe_fn)]

use windows::Win32::{Foundation::RECT, UI::WindowsAndMessaging::GetClientRect};

use crate::ui::App;

pub unsafe fn layout_controls(app: &App) {
    let mut rect = RECT::default();
    if GetClientRect(app.hwnd, &mut rect).is_err() {
        return;
    }

    let width = rect.right - rect.left;
    let height = rect.bottom - rect.top;

    let padding = 8;
    let top_bar_height = 28;
    let progress_height = 6;
    let tabs_height = 28;
    let button_width = 90;
    let search_width = (width - padding * 4 - button_width * 2).max(100);

    let mut x = padding;
    let mut y = padding;

    let _ = windows::Win32::UI::WindowsAndMessaging::MoveWindow(
        app.search,
        x,
        y,
        search_width,
        top_bar_height,
        true,
    );
    x += search_width + padding;
    let _ = windows::Win32::UI::WindowsAndMessaging::MoveWindow(
        app.copy_btn,
        x,
        y,
        button_width,
        top_bar_height,
        true,
    );
    x += button_width + padding;
    let _ = windows::Win32::UI::WindowsAndMessaging::MoveWindow(
        app.move_btn,
        x,
        y,
        button_width,
        top_bar_height,
        true,
    );

    y += top_bar_height + padding;
    let _ = windows::Win32::UI::WindowsAndMessaging::MoveWindow(
        app.progress,
        padding,
        y,
        width - padding * 2,
        progress_height,
        true,
    );

    y += progress_height + padding;
    let _ = windows::Win32::UI::WindowsAndMessaging::MoveWindow(
        app.tabs,
        padding,
        y,
        width - padding * 2,
        tabs_height,
        true,
    );

    y += tabs_height + padding;
    let content_height = height - y - padding;
    let tree_width = 260;
    let _ = windows::Win32::UI::WindowsAndMessaging::MoveWindow(
        app.tree,
        padding,
        y,
        tree_width,
        content_height,
        true,
    );

    let _ = windows::Win32::UI::WindowsAndMessaging::MoveWindow(
        app.list,
        padding + tree_width + padding,
        y,
        width - tree_width - padding * 3,
        content_height,
        true,
    );
}
