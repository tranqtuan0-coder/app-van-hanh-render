//! Ảnh trong khung nền nhạt: hiện đủ ảnh, không cắt; nhấp nháy khi đang tải; ảnh lỗi thì có chữ thay thế.

use leptos::{html, prelude::*};

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Tai {
    Cho,
    Duoc,
    Loi,
}

/// Trạng thái tải của ảnh; gọi kèm `on:load`, `on:error`. Ảnh tải xong trước khi trang chạy mã thì xem lại sau khi gắn.
pub(super) fn trang_thai(img: NodeRef<html::Img>) -> RwSignal<Tai> {
    let tt = RwSignal::new(Tai::Cho);
    #[cfg(feature = "hydrate")]
    Effect::new(move |_| {
        if let Some(i) = img.get().filter(|i| i.complete()) {
            tt.set(if i.natural_width() > 0 { Tai::Duoc } else { Tai::Loi });
        }
    });
    #[cfg(not(feature = "hydrate"))]
    let _ = img;
    tt
}

/// `co`: lớp Tailwind cỡ khung. `day`: ảnh phủ kín khung (cắt mép), dùng cho ảnh nhỏ trong danh sách.
#[component]
pub fn AnhKhung(#[prop(into)] src: String, #[prop(into)] alt: String, co: &'static str, #[prop(default = false)] day: bool) -> impl IntoView {
    let img = NodeRef::<html::Img>::new();
    let tt = trang_thai(img);
    view! {
        <span class=format!("relative block shrink-0 overflow-hidden rounded-lg bg-ui-chip-soft {co}") class:animate-pulse=move || tt.get() == Tai::Cho>
            <img node_ref=img src=src alt=alt loading="lazy" class=if day { "block size-full object-cover" } else { "block size-full object-contain" } class:invisible=move || tt.get() == Tai::Loi
                on:load=move |_| tt.set(Tai::Duoc) on:error=move |_| tt.set(Tai::Loi) />
            {move || (tt.get() == Tai::Loi).then(|| view! {
                <span class="absolute inset-0 flex items-center justify-center p-1 text-center text-[0.625rem] leading-tight text-ui-muted">"Không tải được ảnh"</span>
            })}
        </span>
    }
}
