//! Dải ảnh nhỏ đã lưu; bấm hoặc rê chuột vào ảnh để phóng to (không mở tab mới).

use leptos::prelude::*;
use super::{AnhMuc, AnhNho, AnhPhongTo, PhongTo, CO_ANH};

/// `co`: lớp Tailwind cỡ ảnh nhỏ. `pt`: truyền vào khi dải bị dựng lại mà ảnh lớn đang xem phải còn. `children`: ô nối sau dải ảnh (ô thêm ảnh).
#[component]
pub fn DaiAnh(anh: Vec<AnhMuc>, #[prop(default = CO_ANH)] co: &'static str, #[prop(optional)] pt: PhongTo, #[prop(optional)] children: Option<Children>) -> impl IntoView {
    let ds = Signal::stored(anh.clone());
    view! {
        <div class="flex flex-wrap gap-2.5">
            {anh.into_iter().enumerate().map(|(i, a)| view! { <AnhNho pt i src=a.url ten=a.ten nhan=a.nhan co /> }).collect_view()}
            {children.map(|c| c())}
            <AnhPhongTo pt anh=ds />
        </div>
    }
}
