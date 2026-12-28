//! Ô của Vật tư (nhóm Danh sách vật tư, nhóm Kiểm kê) và của từng thẻ tự tạo (một nhóm), dùng chung hàng nguồn với các ô khác.

use leptos::prelude::*;

use super::chung::{ShareInfo, ROW_GRID};
use super::form_nguon::FormTarget;
use super::nhom_nguon::NhomNguon;
use crate::api::sheet_sources::{SheetSourceItem, VAT_TU, VT_KIEM_KE, VT_NHAP_XUAT};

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
    // Nhập, xuất chỉ hiện khi đã có nguồn đó: thêm ở Danh sách vật tư, app nhận ra theo cột
    let nhom: Vec<(&'static str, Option<&'static str>)> = if kind != VAT_TU {
        vec![(kind, None)]
    } else {
        let mut ds = vec![(VAT_TU, Some("Danh sách vật tư")), (VT_KIEM_KE, None)];
        if items.iter().any(|i| i.muc == VT_NHAP_XUAT) {
            ds.push((VT_NHAP_XUAT, None));
        }
        ds
    };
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
                {nhom.into_iter().map(|(kind, title)| view! { <NhomNguon kind title items=items.clone() share=share.clone() keys_failed form_open delete_target sync_target on_changed /> }).collect_view()}
            </div>
        </div>
    }
}
