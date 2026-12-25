//! Bộ lọc của trang danh sách nằm trên địa chỉ (`?tab=CLOSED&tim=...`): bấm Quay lại hoặc tải lại trang thì còn nguyên.

use std::time::Duration;

use leptos::prelude::*;
use leptos_router::hooks::{use_location, use_navigate};
use leptos_router::NavigateOptions;

/// Giá trị ban đầu của một bộ lọc, đọc từ địa chỉ. Không có thì trống.
pub fn loc_dau(khoa: &str) -> String {
    use_location().query.with_untracked(|q| q.get(khoa).unwrap_or_default())
}

/// Ghi các bộ lọc lên địa chỉ mỗi khi đổi (thay địa chỉ đang có, không thêm bước Quay lại, không cuộn). Trống thì bỏ khóa.
/// Các khóa khác trên địa chỉ giữ nguyên.
pub fn giu_loc(khoa: Vec<(&'static str, Signal<String>)>) {
    let location = use_location();
    let navigate = use_navigate();
    Effect::new(move |lan_dau: Option<()>| {
        let moi: Vec<(&'static str, String)> = khoa.iter().map(|(k, s)| (*k, s.get())).collect();
        if lan_dau.is_none() {
            return;
        }
        let navigate = navigate.clone();
        // Đợi gõ xong mới ghi; rời trang trước đó thì thôi, để không kéo người dùng về trang cũ
        let hen = set_timeout_with_handle(
            move || {
                let mut q = location.query.get_untracked();
                for (k, v) in &moi {
                    q.remove(k);
                    if !v.is_empty() {
                        q.insert(*k, v.clone());
                    }
                }
                let url = format!("{}{}", location.pathname.get_untracked(), q.to_query_string());
                navigate(&url, NavigateOptions { replace: true, scroll: false, ..Default::default() });
            },
            Duration::from_millis(250),
        );
        if let Ok(h) = hen {
            on_cleanup(move || h.clear());
        }
    });
}
