//! Lớp chữ và mẩu giao diện dùng chung cho form, bảng của các thẻ: ô nhập, nhãn, nút, câu lỗi, hộp hỏi trước khi xóa.

use leptos::prelude::*;

use super::{Dialog, DialogActions};

pub const O: &str = "h-11 w-full rounded-lg border border-ui-line-strong bg-ui-surface px-3 text-sm text-ui-ink focus:outline-none focus:ring-2 focus:ring-ui-accent/30";
pub const NHAN: &str = "mb-1 block text-xs font-medium text-ui-ink-3";
pub const NUT_PHU: &str = "h-10 rounded-lg border border-ui-line-strong bg-ui-surface px-4 text-sm text-ui-ink hover:bg-ui-chip-soft";
pub const NUT_CHINH: &str = "h-10 whitespace-nowrap rounded-lg bg-ui-accent-2 px-4 text-sm font-semibold text-ui-surface disabled:cursor-not-allowed disabled:opacity-60";
pub const NUT_NHO: &str = "h-8 whitespace-nowrap rounded-lg border border-ui-line-strong bg-ui-surface px-2.5 text-xs text-ui-ink hover:bg-ui-chip-soft";
pub const NUT_XOA: &str = "h-10 rounded-lg border border-ui-count-3-ink/40 bg-ui-surface px-4 text-sm text-ui-count-3-ink hover:bg-ui-count-3-bg";
pub const TRONG: &str = "m-0 rounded-xl border border-ui-line bg-ui-surface p-8 text-center text-sm text-ui-muted";
pub const DAU_COT: &str = "border-b border-ui-line px-2.5 py-2.5 text-left font-semibold";
pub const O_BANG: &str = "px-2.5 py-2 [overflow-wrap:anywhere]";

#[component]
pub fn CauLoi(#[prop(into)] loi: Signal<Option<String>>) -> impl IntoView {
    move || loi.get().map(|l| view! { <p role="alert" class="m-0 rounded-lg bg-ui-count-3-bg px-3 py-2 text-sm text-ui-count-3-ink">{l}</p> })
}

/// Hỏi lại trước khi xóa thật. `noi_dung` ghi rõ mất những gì.
#[component]
pub fn HoiXoa(
    #[prop(into)] tieu_de: String,
    #[prop(into)] noi_dung: String,
    #[prop(into)] ban: Signal<bool>,
    #[prop(into)] loi: Signal<Option<String>>,
    on_dong: Callback<()>,
    on_xoa: Callback<()>,
) -> impl IntoView {
    view! {
        <Dialog title=tieu_de on_close=on_dong narrow=true>
            <div class="flex flex-col gap-3 p-4 md:p-5">
                <p class="m-0 text-sm [overflow-wrap:anywhere]">{noi_dung}</p>
                <CauLoi loi />
                <DialogActions>
                    <button type="button" class=NUT_PHU on:click=move |_| on_dong.run(())>"Hủy"</button>
                    <button type="button" data-main="" data-testid="xoa-that" class="h-10 rounded-lg bg-ui-count-3-ink px-5 text-sm font-semibold text-ui-surface disabled:opacity-60" disabled=move || ban.get() on:click=move |_| on_xoa.run(())>
                        {move || if ban.get() { "Đang xóa…" } else { "Xóa" }}
                    </button>
                </DialogActions>
            </div>
        </Dialog>
    }
}
