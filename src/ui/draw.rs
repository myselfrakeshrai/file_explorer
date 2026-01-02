#![allow(unsafe_op_in_unsafe_fn)]

use windows::{
    Win32::{
        Foundation::{COLORREF, HWND, LPARAM, LRESULT, RECT, WPARAM},
        Graphics::Gdi::{
            CreateSolidBrush, DeleteObject, DrawTextW, FillRect, SetBkMode, SetTextColor,
            TRANSPARENT, DT_END_ELLIPSIS, DT_LEFT, DT_SINGLELINE, DT_VCENTER,
        },
        UI::Controls::{
            CDDS_ITEMPREPAINT, CDDS_PREPAINT, CDDS_SUBITEM, CDRF_DODEFAULT,
            CDRF_NOTIFYITEMDRAW, CDRF_NOTIFYSUBITEMDRAW, CDRF_SKIPDEFAULT, LVIR_BOUNDS,
            LVM_GETSUBITEMRECT, NMLVCUSTOMDRAW,
        },
        UI::WindowsAndMessaging::SendMessageW,
    },
};

use crate::ui::{format_bytes, is_dark_mode, App, DriveItem};

pub unsafe fn handle_list_custom_draw(app: &App, lparam: LPARAM) -> LRESULT {
    let cd = &mut *(lparam.0 as *mut NMLVCUSTOMDRAW);
    if cd.nmcd.hdr.hwndFrom != app.list {
        return LRESULT(0);
    }

    let stage = cd.nmcd.dwDrawStage;
    if stage == CDDS_PREPAINT {
        return LRESULT(CDRF_NOTIFYITEMDRAW as isize);
    }
    if stage == CDDS_ITEMPREPAINT {
        return LRESULT(CDRF_NOTIFYSUBITEMDRAW as isize);
    }
    if stage.0 == (CDDS_ITEMPREPAINT.0 | CDDS_SUBITEM.0) {
        if app.view_mode != crate::ui::ViewMode::Drives {
            return LRESULT(CDRF_DODEFAULT as isize);
        }
        if cd.iSubItem == 3 {
            let item_index = cd.nmcd.dwItemSpec as usize;
            if let Some(drive) = app.drives.get(item_index).copied() {
                draw_usage_bar(app.list, cd.nmcd.hdc, item_index as i32, drive);
                return LRESULT(CDRF_SKIPDEFAULT as isize);
            }
        }
        return LRESULT(CDRF_DODEFAULT as isize);
    }

    LRESULT(0)
}

unsafe fn draw_usage_bar(list: HWND, hdc: windows::Win32::Graphics::Gdi::HDC, item: i32, drive: DriveItem) {
    let mut rect = RECT {
        left: LVIR_BOUNDS as i32,
        top: 3,
        right: 0,
        bottom: 0,
    };
    let _ = SendMessageW(
        list,
        LVM_GETSUBITEMRECT,
        WPARAM(item as usize),
        LPARAM(&mut rect as *mut _ as isize),
    );

    let padding_x = 6;
    let padding_y = 6;
    let mut bar = rect;
    bar.left += padding_x;
    bar.right -= padding_x;
    bar.top += padding_y;
    bar.bottom -= padding_y;

    let dark = is_dark_mode();
    let bg = if dark { rgb(40, 40, 40) } else { rgb(230, 230, 230) };
    let fill = if dark { rgb(0, 120, 215) } else { rgb(0, 90, 180) };
    let text = if dark { rgb(230, 230, 230) } else { rgb(30, 30, 30) };

    let bg_brush = CreateSolidBrush(bg);
    FillRect(hdc, &bar, bg_brush);
    let _ = DeleteObject(bg_brush);

    if drive.total_bytes > 0 {
        let used = drive.total_bytes.saturating_sub(drive.free_bytes);
        let percent = used as f64 / drive.total_bytes as f64;
        let fill_width = ((bar.right - bar.left) as f64 * percent).round() as i32;
        if fill_width > 0 {
            let mut fill_rect = bar;
            fill_rect.right = bar.left + fill_width.min(bar.right - bar.left);
            let fill_brush = CreateSolidBrush(fill);
            FillRect(hdc, &fill_rect, fill_brush);
            let _ = DeleteObject(fill_brush);
        }

        let label = format!(
            "{} free of {}",
            format_bytes(drive.free_bytes),
            format_bytes(drive.total_bytes)
        );
        let mut text_rect = rect;
        text_rect.left += padding_x;
        let mut text_w = to_wide(&label);
        let _ = SetBkMode(hdc, TRANSPARENT);
        let _ = SetTextColor(hdc, text);
        let _ = DrawTextW(
            hdc,
            &mut text_w,
            &mut text_rect,
            DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
        );
    }
}

fn to_wide(value: &str) -> Vec<u16> {
    value.encode_utf16().collect()
}

fn rgb(r: u8, g: u8, b: u8) -> COLORREF {
    COLORREF((r as u32) | ((g as u32) << 8) | ((b as u32) << 16))
}
