#![allow(unsafe_op_in_unsafe_fn)]

use windows::{
    core::{PCWSTR, PWSTR},
    Win32::{
        Foundation::{HWND, WPARAM},
        Storage::FileSystem::{
            GetDiskFreeSpaceExW, GetDriveTypeW, GetLogicalDrives, GetVolumeInformationW,
            FILE_ATTRIBUTE_DIRECTORY,
        },
        UI::{
            Controls::{
                HIMAGELIST, LVIF_IMAGE, LVIF_TEXT, LVITEMW, LVM_DELETEALLITEMS, LVM_INSERTITEMW,
                LVM_SETIMAGELIST, LVM_SETITEMTEXTW, LVSIL_SMALL,
            },
            Shell::{
                SHGetFileInfoW, SHFILEINFOW, SHGFI_SMALLICON, SHGFI_SYSICONINDEX,
                SHGFI_USEFILEATTRIBUTES,
            },
            WindowsAndMessaging::SendMessageW,
        },
    },
};

use crate::ui::{App, DriveItem};

const DRIVE_UNKNOWN: u32 = 0;
const DRIVE_NO_ROOT_DIR: u32 = 1;
const DRIVE_REMOVABLE: u32 = 2;
const DRIVE_FIXED: u32 = 3;
const DRIVE_REMOTE: u32 = 4;

pub unsafe fn init_drive_icons(app: &mut App) {
    let mut sfi = SHFILEINFOW::default();
    let himl = SHGetFileInfoW(
        PCWSTR::null(),
        FILE_ATTRIBUTE_DIRECTORY,
        Some(&mut sfi),
        std::mem::size_of::<SHFILEINFOW>() as u32,
        SHGFI_SYSICONINDEX | SHGFI_SMALLICON | SHGFI_USEFILEATTRIBUTES,
    );

    if himl != 0 {
        let himl_handle = HIMAGELIST(himl as isize);
        SendMessageW(
            app.list,
            LVM_SETIMAGELIST,
            WPARAM(LVSIL_SMALL as usize),
            windows::Win32::Foundation::LPARAM(himl_handle.0 as isize),
        );
        app.drive_icons = Some(himl_handle);
    }
}

pub unsafe fn populate_drives(app: &mut App) {
    let _ = SendMessageW(
        app.list,
        LVM_DELETEALLITEMS,
        WPARAM(0),
        windows::Win32::Foundation::LPARAM(0),
    );

    app.drives.clear();

    let drives = GetLogicalDrives();
    let mut item_index = 0;
    for i in 0..26 {
        if (drives >> i) & 1 == 0 {
            continue;
        }
        let letter = (b'A' + i as u8) as char;
        let root = format!("{}:\\", letter);
        let root_w = to_wide_null(&root);

        let drive_type = GetDriveTypeW(PCWSTR(root_w.as_ptr()));
        let type_label = match drive_type {
            DRIVE_REMOVABLE => "Removable Disk",
            DRIVE_FIXED => "Local Disk",
            DRIVE_REMOTE => "Network Drive",
            DRIVE_UNKNOWN | DRIVE_NO_ROOT_DIR => "Unknown",
            _ => "Drive",
        };

        let mut vol_name = [0u16; 260];
        let _ = GetVolumeInformationW(
            PCWSTR(root_w.as_ptr()),
            Some(&mut vol_name),
            None,
            None,
            None,
            None,
        );
        let vol_len = vol_name.iter().position(|&c| c == 0).unwrap_or(vol_name.len());
        let label = if vol_len > 0 {
            String::from_utf16_lossy(&vol_name[..vol_len])
        } else {
            String::new()
        };

        let display = if label.is_empty() {
            format!("{} ({})", type_label, &root[..2])
        } else {
            format!("{} ({})", label, &root[..2])
        };

        let mut total_bytes: u64 = 0;
        let mut free_bytes: u64 = 0;
        let _ = GetDiskFreeSpaceExW(
            PCWSTR(root_w.as_ptr()),
            Some(&mut free_bytes),
            Some(&mut total_bytes),
            None,
        );

        let size_text = if total_bytes > 0 {
            format_bytes(total_bytes)
        } else {
            String::new()
        };

        let type_text = type_label.to_string();
        let usage_text = if total_bytes > 0 {
            format!(
                "{} free of {}",
                format_bytes(free_bytes),
                format_bytes(total_bytes)
            )
        } else {
            String::new()
        };

        let icon_index = get_drive_icon_index(PCWSTR(root_w.as_ptr()));

        let name_w = to_wide_null(&display);
        let mut item = LVITEMW::default();
        item.mask = LVIF_TEXT | LVIF_IMAGE;
        item.iItem = item_index;
        item.iSubItem = 0;
        item.iImage = icon_index;
        item.pszText = PWSTR(name_w.as_ptr() as *mut u16);
        SendMessageW(
            app.list,
            LVM_INSERTITEMW,
            WPARAM(0),
            windows::Win32::Foundation::LPARAM(&item as *const _ as isize),
        );

        set_list_subitem(app.list, item_index, 1, &size_text);
        set_list_subitem(app.list, item_index, 2, &type_text);
        set_list_subitem(app.list, item_index, 3, &usage_text);

        app.drives.push(DriveItem {
            total_bytes,
            free_bytes,
        });

        item_index += 1;
    }
}

pub fn format_bytes(bytes: u64) -> String {
    const GB: f64 = 1024.0 * 1024.0 * 1024.0;
    const MB: f64 = 1024.0 * 1024.0;
    let bytes_f = bytes as f64;
    if bytes_f >= GB {
        format!("{:.1} GB", bytes_f / GB)
    } else if bytes_f >= MB {
        format!("{:.1} MB", bytes_f / MB)
    } else {
        format!("{} B", bytes)
    }
}

fn set_list_subitem(list: HWND, row: i32, col: i32, text: &str) {
    let text_w = to_wide_null(text);
    let mut item = LVITEMW::default();
    item.iItem = row;
    item.iSubItem = col;
    item.pszText = PWSTR(text_w.as_ptr() as *mut u16);
    unsafe {
        SendMessageW(
            list,
            LVM_SETITEMTEXTW,
            WPARAM(row as usize),
            windows::Win32::Foundation::LPARAM(&item as *const _ as isize),
        );
    }
}

fn get_drive_icon_index(path: PCWSTR) -> i32 {
    let mut sfi = SHFILEINFOW::default();
    let _ = unsafe {
        SHGetFileInfoW(
            path,
            FILE_ATTRIBUTE_DIRECTORY,
            Some(&mut sfi),
            std::mem::size_of::<SHFILEINFOW>() as u32,
            SHGFI_SYSICONINDEX | SHGFI_SMALLICON,
        )
    };
    sfi.iIcon
}

fn to_wide_null(value: &str) -> Vec<u16> {
    let mut wide: Vec<u16> = value.encode_utf16().collect();
    wide.push(0);
    wide
}
