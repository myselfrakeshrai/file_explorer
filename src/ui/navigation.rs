#![allow(unsafe_op_in_unsafe_fn)]

use std::path::{Path, PathBuf};

use std::os::windows::fs::MetadataExt;

use windows::Win32::{
    Foundation::{FILETIME, SYSTEMTIME, WPARAM},
    Globalization::{GetDateFormatW, GetTimeFormatW, DATE_SHORTDATE, LOCALE_USER_DEFAULT, TIME_NOSECONDS},
    Storage::FileSystem::{FILE_ATTRIBUTE_DIRECTORY, FILE_ATTRIBUTE_NORMAL},
    System::Time::{FileTimeToSystemTime, SystemTimeToTzSpecificLocalTime},
    UI::Controls::{LVIF_IMAGE, LVM_GETNEXTITEM, LVNI_SELECTED},
    UI::Shell::{
        SHGetFileInfoW, SHFILEINFOW, SHGFI_SMALLICON, SHGFI_SYSICONINDEX, SHGFI_TYPENAME,
        SHGFI_USEFILEATTRIBUTES,
    },
    UI::WindowsAndMessaging::SendMessageW,
};

use crate::ui::{format_bytes, set_used_header, App, Entry, ViewMode};

pub unsafe fn handle_list_activate(app: &mut App) {
    let index = list_selected_index(app.list);
    if index < 0 {
        return;
    }
    let Some(entry) = app.entries.get(index as usize) else {
        return;
    };
    if entry.is_dir {
        populate_directory(app, entry.path.clone());
    }
}

pub unsafe fn populate_directory(app: &mut App, path: PathBuf) {
    crate::ui::cancel_search(app);
    app.entries.clear();
    app.drives.clear();
    app.all_entries.clear();
    app.all_drives.clear();
    app.current_path = Some(path.clone());
    app.view_mode = ViewMode::Directory;

    let parent = path.parent().map(|p| p.to_path_buf());
    if let Some(parent_path) = parent {
        app.all_entries.push(Entry {
            path: parent_path,
            is_dir: true,
            is_up: true,
            label: "..".to_string(),
        });
    }

    let Ok(read_dir) = std::fs::read_dir(&path) else {
        return;
    };

    for entry in read_dir.flatten() {
        let entry_path = entry.path();
        let is_dir = entry_path.is_dir();
        let label = entry.file_name().to_string_lossy().into_owned();
        app.all_entries.push(Entry {
            path: entry_path,
            is_dir,
            is_up: false,
            label,
        });
    }

    crate::ui::apply_search_filter(app);
}

pub unsafe fn render_directory_list(app: &mut App) {
    clear_list(app.list);
    set_used_header(app.list, "Modified");
    let entries = app.entries.clone();
    append_directory_entries(app, &entries);
}

pub unsafe fn append_directory_entries(app: &mut App, entries: &[Entry]) {
    let start = app.entries.len() - entries.len();
    for (offset, entry) in entries.iter().enumerate() {
        let idx = (start + offset) as i32;
        let icon_index = get_icon_index(&entry.path, entry.is_dir || entry.is_up);
        insert_list_item(app.list, idx, &entry.label, icon_index);
        if entry.is_up {
            set_list_subitem(app.list, idx, 1, "");
            set_list_subitem(app.list, idx, 2, "Up");
            set_list_subitem(app.list, idx, 3, "");
            continue;
        }

        if entry.is_dir {
            set_list_subitem(app.list, idx, 1, "");
            let type_label = file_type_label(&entry.path, true);
            let modified = modified_label(&entry.path);
            set_list_subitem(app.list, idx, 2, &type_label);
            set_list_subitem(app.list, idx, 3, &modified);
        } else {
            let size = entry.path.metadata().map(|m| m.len()).unwrap_or(0);
            let size_label = format_bytes(size);
            let type_label = file_type_label(&entry.path, false);
            let modified = modified_label(&entry.path);
            set_list_subitem(app.list, idx, 1, &size_label);
            set_list_subitem(app.list, idx, 2, &type_label);
            set_list_subitem(app.list, idx, 3, &modified);
        }
    }
}

fn list_selected_index(list: windows::Win32::Foundation::HWND) -> i32 {
    unsafe { SendMessageW(list, LVM_GETNEXTITEM, WPARAM(usize::MAX), windows::Win32::Foundation::LPARAM(LVNI_SELECTED as isize)).0 as i32 }
}

fn file_type_label(path: &Path, is_dir: bool) -> String {
    if is_dir {
        return "File folder".to_string();
    }

    let mut sfi = SHFILEINFOW::default();
    let wide = to_wide_null(path.to_string_lossy().as_ref());
    let _ = unsafe {
        SHGetFileInfoW(
            windows::core::PCWSTR(wide.as_ptr()),
            FILE_ATTRIBUTE_NORMAL,
            Some(&mut sfi),
            std::mem::size_of::<SHFILEINFOW>() as u32,
            SHGFI_TYPENAME | SHGFI_USEFILEATTRIBUTES,
        )
    };
    let len = sfi
        .szTypeName
        .iter()
        .position(|&c| c == 0)
        .unwrap_or(sfi.szTypeName.len());
    if len == 0 {
        "File".to_string()
    } else {
        String::from_utf16_lossy(&sfi.szTypeName[..len])
    }
}

fn clear_list(list: windows::Win32::Foundation::HWND) {
    unsafe {
        let _ = SendMessageW(
            list,
            windows::Win32::UI::Controls::LVM_DELETEALLITEMS,
            WPARAM(0),
            windows::Win32::Foundation::LPARAM(0),
        );
    }
}

fn insert_list_item(list: windows::Win32::Foundation::HWND, index: i32, text: &str, icon_index: i32) {
    let mut item = windows::Win32::UI::Controls::LVITEMW::default();
    let text_w = to_wide_null(text);
    item.mask = windows::Win32::UI::Controls::LVIF_TEXT | LVIF_IMAGE;
    item.iItem = index;
    item.iSubItem = 0;
    item.iImage = icon_index;
    item.pszText = windows::core::PWSTR(text_w.as_ptr() as *mut u16);
    unsafe {
        SendMessageW(
            list,
            windows::Win32::UI::Controls::LVM_INSERTITEMW,
            WPARAM(0),
            windows::Win32::Foundation::LPARAM(&item as *const _ as isize),
        );
    }
}

fn set_list_subitem(list: windows::Win32::Foundation::HWND, row: i32, col: i32, text: &str) {
    let text_w = to_wide_null(text);
    let mut item = windows::Win32::UI::Controls::LVITEMW::default();
    item.iItem = row;
    item.iSubItem = col;
    item.pszText = windows::core::PWSTR(text_w.as_ptr() as *mut u16);
    unsafe {
        SendMessageW(
            list,
            windows::Win32::UI::Controls::LVM_SETITEMTEXTW,
            WPARAM(row as usize),
            windows::Win32::Foundation::LPARAM(&item as *const _ as isize),
        );
    }
}

fn to_wide_null(value: &str) -> Vec<u16> {
    let mut wide: Vec<u16> = value.encode_utf16().collect();
    wide.push(0);
    wide
}

fn modified_label(path: &Path) -> String {
    let Ok(meta) = std::fs::metadata(path) else {
        return String::new();
    };
    let ft = meta.last_write_time();
    format_filetime(ft)
}

fn format_filetime(filetime: u64) -> String {
    let ft = FILETIME {
        dwLowDateTime: (filetime & 0xffff_ffff) as u32,
        dwHighDateTime: (filetime >> 32) as u32,
    };
    let mut utc = SYSTEMTIME::default();
    let mut local = SYSTEMTIME::default();
    unsafe {
        if FileTimeToSystemTime(&ft, &mut utc).is_err() {
            return String::new();
        }
        if SystemTimeToTzSpecificLocalTime(None, &utc, &mut local).is_err() {
            return String::new();
        }
    }

    let mut date_buf = [0u16; 64];
    let mut time_buf = [0u16; 64];
    let date_len = unsafe {
        GetDateFormatW(
            LOCALE_USER_DEFAULT,
            DATE_SHORTDATE.0,
            Some(&local),
            None,
            Some(&mut date_buf),
        )
    };
    let time_len = unsafe {
        GetTimeFormatW(
            LOCALE_USER_DEFAULT,
            TIME_NOSECONDS.0,
            Some(&local),
            None,
            Some(&mut time_buf),
        )
    };

    if date_len == 0 || time_len == 0 {
        return String::new();
    }

    let date = String::from_utf16_lossy(&date_buf[..(date_len as usize - 1)]);
    let time = String::from_utf16_lossy(&time_buf[..(time_len as usize - 1)]);
    format!("{} {}", date, time)
}

fn get_icon_index(path: &Path, is_dir: bool) -> i32 {
    let mut sfi = SHFILEINFOW::default();
    let wide = to_wide_null(path.to_string_lossy().as_ref());
    let attrs = if is_dir {
        FILE_ATTRIBUTE_DIRECTORY
    } else {
        FILE_ATTRIBUTE_NORMAL
    };
    let _ = unsafe {
        SHGetFileInfoW(
            windows::core::PCWSTR(wide.as_ptr()),
            attrs,
            Some(&mut sfi),
            std::mem::size_of::<SHFILEINFOW>() as u32,
            SHGFI_SYSICONINDEX | SHGFI_SMALLICON | SHGFI_USEFILEATTRIBUTES,
        )
    };
    sfi.iIcon
}
