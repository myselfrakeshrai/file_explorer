#![allow(unsafe_op_in_unsafe_fn)]

use std::{
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    },
    thread,
};

use windows::Win32::{
    Foundation::{HWND, LPARAM, WPARAM},
    UI::WindowsAndMessaging::{GetWindowTextLengthW, GetWindowTextW, PostMessageW, SetWindowTextW},
};

use crate::ui::{render_directory_list, render_drives_list, App, Entry, ViewMode};

const WM_SEARCH_RESULTS: u32 = 0x8000 + 1;

pub unsafe fn handle_search_change(app: &mut App) {
    app.search_query = get_window_text(app.search);
    apply_search_filter(app);
}

pub unsafe fn apply_search_filter(app: &mut App) {
    let query = app.search_query.trim().to_lowercase();

    app.entries.clear();
    app.drives.clear();

    match app.view_mode {
        ViewMode::Drives => {
            cancel_search(app);
            for (idx, entry) in app.all_entries.iter().enumerate() {
                let drive = app.all_drives.get(idx).copied().unwrap_or_default();
                if query.is_empty() || entry.label.to_lowercase().contains(&query) {
                    app.entries.push(entry.clone());
                    app.drives.push(drive);
                }
            }
            render_drives_list(app);
        }
        ViewMode::Directory => {
            if query.is_empty() {
                cancel_search(app);
                for entry in &app.all_entries {
                    app.entries.push(entry.clone());
                }
                set_window_title(app.hwnd, "Rust File Explorer");
            } else if let Some(root) = app.current_path.clone() {
                start_search(app, root, query);
            }
            unsafe { render_directory_list(app) };
        }
    }
}

fn get_window_text(hwnd: HWND) -> String {
    unsafe {
        let len = GetWindowTextLengthW(hwnd);
        if len == 0 {
            return String::new();
        }
        let mut buffer = vec![0u16; (len + 1) as usize];
        let _ = GetWindowTextW(hwnd, &mut buffer);
        let end = buffer.iter().position(|&c| c == 0).unwrap_or(buffer.len());
        String::from_utf16_lossy(&buffer[..end])
    }
}

pub fn handle_search_results(app: &mut App, task_id: u64, results_ptr: *mut Vec<Entry>) {
    let results = unsafe { Box::from_raw(results_ptr) };
    if task_id != app.search_task_id || app.search_query.trim().is_empty() {
        return;
    }
    app.entries = *results;
    unsafe { render_directory_list(app) };
    set_window_title(app.hwnd, "Rust File Explorer");
}

pub fn cancel_search(app: &mut App) {
    if let Some(flag) = app.search_cancel.take() {
        flag.store(true, Ordering::Release);
    }
}

fn start_search(app: &mut App, root: PathBuf, query: String) {
    cancel_search(app);
    app.search_task_id = app.search_task_id.wrapping_add(1);
    let task_id = app.search_task_id;
    let cancel = Arc::new(AtomicBool::new(false));
    app.search_cancel = Some(cancel.clone());

    set_window_title(app.hwnd, "Rust File Explorer - Searching...");

    let hwnd_raw = app.hwnd.0 as isize;
    thread::spawn(move || {
        let results = recursive_search_entries(&root, &query, &cancel);
        if cancel.load(Ordering::Acquire) {
            return;
        }
        let boxed = Box::new(results);
        unsafe {
            let _ = PostMessageW(
                windows::Win32::Foundation::HWND(hwnd_raw as *mut core::ffi::c_void),
                WM_SEARCH_RESULTS,
                WPARAM(task_id as usize),
                LPARAM(Box::into_raw(boxed) as isize),
            );
        }
    });
}

fn set_window_title(hwnd: HWND, title: &str) {
    let mut wide: Vec<u16> = title.encode_utf16().collect();
    wide.push(0);
    unsafe {
        let _ = SetWindowTextW(hwnd, windows::core::PCWSTR(wide.as_ptr()));
    }
}

fn recursive_search_entries(root: &Path, query: &str, cancel: &Arc<AtomicBool>) -> Vec<Entry> {
    const MAX_RESULTS: usize = 5000;
    let mut results = Vec::new();

    if let Some(parent) = root.parent() {
        results.push(Entry {
            path: parent.to_path_buf(),
            is_dir: true,
            is_up: true,
            label: "..".to_string(),
        });
    }

    let mut stack: Vec<PathBuf> = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        if cancel.load(Ordering::Acquire) {
            return results;
        }
        let Ok(read_dir) = std::fs::read_dir(&dir) else {
            continue;
        };
        for entry in read_dir.flatten() {
            let path = entry.path();
            let Ok(meta) = std::fs::symlink_metadata(&path) else {
                continue;
            };
            if meta.file_type().is_symlink() {
                continue;
            }
            let is_dir = meta.is_dir();
            let label = entry.file_name().to_string_lossy().into_owned();
            if label.to_lowercase().contains(query) {
                results.push(Entry {
                    path: path.clone(),
                    is_dir,
                    is_up: false,
                    label,
                });
                if results.len() >= MAX_RESULTS {
                    return results;
                }
            }
            if is_dir {
                stack.push(path);
            }
        }
    }

    results
}
