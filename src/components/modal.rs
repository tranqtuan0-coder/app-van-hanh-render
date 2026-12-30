use leptos::prelude::*;

use super::icons::{Icon, IconKind};
use super::ui::close_on_escape;

/// Hộp thoại. Bên ngoài tự quyết định lúc nào hiển thị bằng cách chỉ dựng component này khi cần
/// (`{move || open.get().then(|| view! { <Modal ...> })}`), nên mỗi lần mở là một form mới tinh.
#[component]
pub fn Modal(
    #[prop(into)] title: String,
    on_close: Callback<()>,
    /// Hộp rộng cho nội dung dạng bảng (mặc định hẹp).
    #[prop(optional)] wide: bool,
    children: Children,
) -> impl IntoView {
    close_on_escape(on_close);
    let width = if wide { "max-w-3xl" } else { "max-w-lg" };
    view! {
        <div class="fixed inset-0 z-[60] flex items-center justify-center p-4" role="dialog" aria-modal="true">
            // Lớp nền: bấm vào để đóng
            <div class="absolute inset-0 bg-slate-950/70 backdrop-blur-sm" on:click=move |_| on_close.run(())></div>
            <div class=format!("relative max-h-[calc(100dvh-2rem)] w-full {width} scroll-pt-20 animate-fade-up overflow-y-auto rounded-3xl border border-white/10 bg-slate-900 px-6 pb-6 shadow-2xl")>
                <div class="sticky top-0 z-20 -mx-6 mb-5 flex items-start justify-between gap-4 bg-slate-900 px-6 pb-3 pt-6">
                    <h2 class="text-lg font-semibold text-white">{title}</h2>
                    <button
                        type="button"
                        aria-label="Đóng"
                        class="shrink-0 rounded-lg border border-white/20 bg-white/10 p-1.5 text-white transition hover:border-rose-400 hover:text-rose-300"
                        on:click=move |_| on_close.run(())
                    >
                        <Icon kind=IconKind::Close class="size-5" />
                    </button>
                </div>
                {children()}
            </div>
        </div>
    }
}