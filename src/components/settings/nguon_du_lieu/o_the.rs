//! Ô của Vật tư và của từng thẻ tự tạo: một nhóm nguồn Google Sheet, dùng chung hàng nguồn với các ô khác.

use leptos::prelude::*;

use super::chung::{ShareInfo, ROW_GRID};
use super::form_nguon::FormTarget;
use super::nhom_nguon::NhomNguon;
use crate::api::sheet_sources::SheetSourceItem;

#[component]
pub(super) fn OThe(
    kind: &'static str,
    items: Vec<SheetSourceItem>,
    share: Option<ShareInfo>,
    keys_failed: bool,
    form_open: RwSignal<Option<FormTarget>>,
    delete_target: RwSignal<Option<SheetSourceItem>>,
    sync_target: RwSignal<Option<SheetSourceItem>>,
    on_changed: Callback<()>,
) -> impl IntoView {
    view! {
        <div class="overflow-x-auto" data-testid="o-the">
            <div class="min-w-[61.25rem]">
                <div class=format!("{ROW_GRID} mb-3 border-b border-white/10 pb-2 text-xs font-semibold uppercase tracking-wide text-slate-400")>
                    <span>"Nguồn"</span>
                    <span>"Trạng thái"</span>
                    <span>"Tự đồng bộ"</span>
                    <span>"Lần gần nhất"</span>
                    <span></span>
                </div>
                <NhomNguon kind items share keys_failed form_open delete_target sync_target on_changed />
            </div>
        </div>
    }
}
