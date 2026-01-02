use std::path::PathBuf;
use std::sync::{Arc, atomic::AtomicBool};

use windows::Win32::{Foundation::HWND, UI::Controls::HIMAGELIST};

pub const ID_SEARCH: i32 = 1001;
pub const ID_COPY: i32 = 1002;
pub const ID_MOVE: i32 = 1003;
pub const ID_TABS: i32 = 1004;
pub const ID_TREE: i32 = 1005;
pub const ID_LIST: i32 = 1006;

#[derive(Clone, Copy, Default)]
pub struct DriveItem {
    pub total_bytes: u64,
    pub free_bytes: u64,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ViewMode {
    Drives,
    Directory,
}

impl Default for ViewMode {
    fn default() -> Self {
        ViewMode::Drives
    }
}

#[derive(Clone)]
pub struct Entry {
    pub path: PathBuf,
    pub is_dir: bool,
    pub is_up: bool,
    pub label: String,
}

#[derive(Default)]
pub struct App {
    pub hwnd: HWND,
    pub search: HWND,
    pub copy_btn: HWND,
    pub move_btn: HWND,
    pub tabs: HWND,
    pub tree: HWND,
    pub list: HWND,
    pub progress: HWND,
    pub drives: Vec<DriveItem>,
    pub drive_icons: Option<HIMAGELIST>,
    pub entries: Vec<Entry>,
    pub all_entries: Vec<Entry>,
    pub all_drives: Vec<DriveItem>,
    pub current_path: Option<PathBuf>,
    pub view_mode: ViewMode,
    pub search_query: String,
    pub search_task_id: u64,
    pub search_cancel: Option<Arc<AtomicBool>>,
    pub search_active: bool,
}

pub fn app_from_hwnd(hwnd: HWND) -> Option<&'static mut App> {
    unsafe {
        let ptr = windows::Win32::UI::WindowsAndMessaging::GetWindowLongPtrW(
            hwnd,
            windows::Win32::UI::WindowsAndMessaging::GWLP_USERDATA,
        ) as *mut App;
        if ptr.is_null() {
            None
        } else {
            Some(&mut *ptr)
        }
    }
}
