//! Trình chiếu toàn màn hình: bấm hoặc phím mũi tên để chuyển, Esc để thoát. Slide đang ẩn được bỏ qua.

use leptos::html;
use leptos::prelude::*;

/// `slide`: hình SVG của từng slide.
#[component]
pub fn TrinhChieu(slide: Vec<String>, #[prop(optional)] dau: usize, on_dong: Callback<()>) -> impl IntoView {
    let n = slide.len();
    let slide = StoredValue::new(slide);
    let i = RwSignal::new(dau.min(n.saturating_sub(1)));
    let o = NodeRef::<html::Div>::new();
    let di = move |toi: bool| i.update(|i| *i = if toi { (*i + 1).min(n.saturating_sub(1)) } else { i.saturating_sub(1) });
    Effect::new(move |_| {
        if let Some(o) = o.get() {
            // Máy không cho toàn màn hình thì vẫn phủ kín cửa sổ
            let _ = o.request_fullscreen();
            let _ = o.focus();
        }
    });
    let dong = move || {
        #[cfg(feature = "hydrate")]
        if document().fullscreen_element().is_some() {
            document().exit_fullscreen();
        }
        on_dong.run(());
    };
    // Thoát toàn màn hình bằng Esc hay nút của trình duyệt thì đóng luôn
    let doi = move |_| {
        #[cfg(feature = "hydrate")]
        if document().fullscreen_element().is_none() {
            on_dong.run(());
        }
    };
    view! {
        <div
            node_ref=o
            tabindex="-1"
            role="dialog"
            aria-modal="true"
            aria-label="Trình chiếu"
            data-testid="trinh-chieu"
            class="fixed inset-0 z-[1000] flex items-center justify-center bg-black outline-none"
            on:fullscreenchange=doi
            on:keydown=move |e| {
                match e.key().as_str() {
                    "ArrowRight" | "ArrowDown" | "PageDown" | " " | "Enter" => di(true),
                    "ArrowLeft" | "ArrowUp" | "PageUp" | "Backspace" => di(false),
                    "Home" => i.set(0),
                    "End" => i.set(n.saturating_sub(1)),
                    "Escape" => dong(),
                    _ => return,
                }
                e.prevent_default();
                e.stop_propagation();
            }
        >
            <div style="width:min(100vw,177.78vh)" role="img" aria-label=move || format!("Slide {} trên {n}", i.get() + 1) inner_html=move || slide.with_value(|s| s.get(i.get()).cloned().unwrap_or_default())></div>
            <button type="button" class="absolute inset-y-0 left-0 w-1/3 cursor-w-resize" tabindex="-1" aria-label="Slide trước" on:click=move |_| di(false)></button>
            <button type="button" class="absolute inset-y-0 right-0 w-2/3 cursor-e-resize" tabindex="-1" aria-label="Slide sau" on:click=move |_| di(true)></button>
            <div class="absolute bottom-2 right-3 flex items-center gap-3 rounded-full px-3 py-1 text-sm opacity-60 hover:opacity-100" style="background:#333;color:#fff">
                <span>{move || format!("{} / {n}", i.get() + 1)}</span>
                <button type="button" class="min-h-8 font-semibold" on:click=move |_| dong()>"Thoát"</button>
            </div>
        </div>
    }
}
