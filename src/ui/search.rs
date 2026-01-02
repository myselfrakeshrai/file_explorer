#![allow(unsafe_op_in_unsafe_fn)]

use std::{
    path::PathBuf,
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    },
    thread,
};

use windows::Win32::{
    Foundation::{HWND, LPARAM, WPARAM},
    UI::{
        Controls::PBM_SETMARQUEE,
        WindowsAndMessaging::{
            GetWindowTextLengthW, GetWindowTextW, PostMessageW, SendMessageW, SetWindowTextW,
            ShowWindow, SW_HIDE, SW_SHOW,
        },
    },
};

use crate::ui::{
    append_directory_entries, render_directory_list, render_drives_list, App, Entry, ViewMode,
};

const WM_SEARCH_RESULTS: u32 = windows::Win32::UI::WindowsAndMessaging::WM_APP + 1;
const SEARCH_BATCH: usize = 100;
const SEARCH_MAX_RESULTS: usize = 5000;

pub struct SearchChunk {
    pub entries: Vec<Entry>,
    pub done: bool,
    pub total_found: usize,
}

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
                unsafe { render_directory_list(app) };
            } else if let Some(root) = app.current_path.clone() {
                start_search(app, root, query);
            }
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

pub fn handle_search_results(app: &mut App, task_id: u64, results_ptr: *mut SearchChunk) {
    let chunk = unsafe { Box::from_raw(results_ptr) };
    if task_id != app.search_task_id || app.search_query.trim().is_empty() {
        return;
    }
    app.entries.extend(chunk.entries.iter().cloned());
    unsafe { append_directory_entries(app, &chunk.entries) };
    let title = format!("Rust File Explorer - {} result(s)", chunk.total_found);
    set_window_title(app.hwnd, &title);
    if chunk.done {
        set_search_ui(app, false);
        set_window_title(app.hwnd, "Rust File Explorer");
    }
}

pub fn cancel_search(app: &mut App) {
    if let Some(flag) = app.search_cancel.take() {
        flag.store(true, Ordering::Release);
    }
    set_search_ui(app, false);
}

fn start_search(app: &mut App, root: PathBuf, query: String) {
    cancel_search(app);
    app.search_task_id = app.search_task_id.wrapping_add(1);
    let task_id = app.search_task_id;
    let cancel = Arc::new(AtomicBool::new(false));
    app.search_cancel = Some(cancel.clone());

    app.entries.clear();
    if let Some(parent) = root.parent() {
        app.entries.push(Entry {
            path: parent.to_path_buf(),
            is_dir: true,
            is_up: true,
            label: "..".to_string(),
        });
    }
    unsafe { render_directory_list(app) };

    set_search_ui(app, true);
    set_window_title(app.hwnd, "Rust File Explorer - Searching...");

    let hwnd_raw = app.hwnd.0 as isize;
    thread::spawn(move || {
        let hwnd = windows::Win32::Foundation::HWND(hwnd_raw as *mut core::ffi::c_void);
        let mut total_found = 0usize;
        let mut batch = Vec::with_capacity(SEARCH_BATCH);

        let mut stack: Vec<PathBuf> = vec![root.to_path_buf()];
        while let Some(dir) = stack.pop() {
            if cancel.load(Ordering::Acquire) {
                return;
            }
            let Ok(read_dir) = std::fs::read_dir(&dir) else {
                continue;
            };
            for entry in read_dir.flatten() {
                if cancel.load(Ordering::Acquire) {
                    return;
                }
                let path = entry.path();
                let Ok(meta) = std::fs::symlink_metadata(&path) else {
                    continue;
                };
                if meta.file_type().is_symlink() {
                    continue;
                }
                let is_dir = meta.is_dir();
                let label = entry.file_name().to_string_lossy().into_owned();
                if label.to_lowercase().contains(&query) {
                    total_found += 1;
                    batch.push(Entry {
                        path: path.clone(),
                        is_dir,
                        is_up: false,
                        label,
                    });
                    if total_found >= SEARCH_MAX_RESULTS {
                        if !batch.is_empty() {
                            post_chunk(
                                hwnd,
                                task_id,
                                std::mem::take(&mut batch),
                                true,
                                total_found,
                            );
                        } else {
                            post_chunk(hwnd, task_id, Vec::new(), true, total_found);
                        }
                        return;
                    }
                    if batch.len() >= SEARCH_BATCH {
                        post_chunk(hwnd, task_id, std::mem::take(&mut batch), false, total_found);
                    }
                }
                if is_dir {
                    stack.push(path);
                }
            }
        }

        if !batch.is_empty() {
            post_chunk(hwnd, task_id, batch, true, total_found);
        } else {
            post_chunk(hwnd, task_id, Vec::new(), true, total_found);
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

fn set_search_ui(app: &mut App, active: bool) {
    app.search_active = active;
    unsafe {
        let _ = ShowWindow(app.progress, if active { SW_SHOW } else { SW_HIDE });
        let _ = SendMessageW(app.progress, PBM_SETMARQUEE, WPARAM(active as usize), LPARAM(0));
    }
}

fn post_chunk(
    hwnd: HWND,
    task_id: u64,
    entries: Vec<Entry>,
    done: bool,
    total_found: usize,
) {
    let chunk = Box::new(SearchChunk {
        entries,
        done,
        total_found,
    });
    unsafe {
        let _ = PostMessageW(
            hwnd,
            WM_SEARCH_RESULTS,
            WPARAM(task_id as usize),
            LPARAM(Box::into_raw(chunk) as isize),
        );
    }
}
