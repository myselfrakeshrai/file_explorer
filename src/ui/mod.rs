pub mod controls;
pub mod draw;
pub mod drives;
pub mod navigation;
pub mod search;
pub mod layout;
pub mod theme;
pub mod types;

pub use controls::create_controls;
pub use draw::handle_list_custom_draw;
pub use drives::{format_bytes, init_drive_icons, populate_drives, render_drives_list, set_used_header};
#[allow(unused_imports)]
pub use navigation::{
    append_directory_entries, handle_list_activate, populate_directory, render_directory_list,
};
pub use search::{apply_search_filter, handle_search_change};
pub use search::{cancel_search, handle_search_results, SearchChunk};
pub use layout::layout_controls;
pub use theme::{apply_theme, is_dark_mode};
pub use types::{
    app_from_hwnd, App, DriveItem, Entry, ID_COPY, ID_LIST, ID_MOVE, ID_SEARCH, ID_TABS, ID_TREE,
    ViewMode,
};
