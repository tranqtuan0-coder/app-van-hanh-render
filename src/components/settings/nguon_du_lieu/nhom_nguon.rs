//! Một nhóm nguồn cùng loại: tên + số nguồn + Hướng dẫn cài đặt + Thêm nguồn + các hàng.

use leptos::prelude::*;
use crate::api::sheet_sources::{chon_file_nhan, SheetSourceItem};
use super::chung::{OpenGuides, ShareInfo, SUBMIT_CLASS, kind_label};
use super::form_nguon::FormTarget;
use super::hang_nguon::HangNguon;
use super::huong_dan::HuongDan;

#[component]
pub(super) fn NhomNguon(
    kind: &'static str,
    /// Tên hiển thị của nhóm (mặc định = tên loại).
    #[prop(optional_no_strip)] title: Option<&'static str>,
    items: Vec<SheetSourceItem>,
    share: Option<ShareInfo>,
    keys_failed: bool,
    form_open: RwSignal<Option<FormTarget>>,
    delete_target: RwSignal<Option<SheetSourceItem>>,
    sync_target: RwSignal<Option<SheetSourceItem>>,
    on_changed: Callback<()>,
) -> impl IntoView {
    let on_sync = Callback::new(move |i: SheetSourceItem| sync_target.set(Some(i)));
    let on_edit = Callback::new(move |i: SheetSourceItem| form_open.set(Some(FormTarget::Edit(i))));
    let on_delete = Callback::new(move |i: SheetSourceItem| delete_target.set(Some(i)));
    // "Hướng dẫn cài đặt" mở/đóng: trạng thái nằm ở ngoài nhóm để làm mới danh sách không làm hướng dẫn tự đóng
    let guides = expect_context::<OpenGuides>();
    let guide_open = Signal::derive(move || guides.0.with(|v| v.contains(&kind)));
    let toggle_guide = move |_| {
        guides.0.update(|v| match v.iter().position(|k| *k == kind) {
            Some(p) => {
                v.remove(p);
            }
            None => v.push(kind),
        })
    };

    // Nguồn Vật tư chia nhóm theo mục
    let in_group: Vec<SheetSourceItem> = items.into_iter().filter(|i| if i.muc.is_empty() { i.kind == kind } else { i.muc == kind }).collect();
    let count = in_group.len();
    // Nhiều file cùng loại đang bật: phải chọn một file nhận dòng mới app ghi lên (3a, 28/12/2026)
    let nhieu = chon_file_nhan(kind) && in_group.iter().filter(|i| i.is_active).count() > 1;
    let chua_chon = nhieu && !in_group.iter().any(|i| i.is_active && i.nhan_dong_moi);
    let body = if in_group.is_empty() {
        view! { <p class="border-t border-white/10 py-4 text-sm text-slate-500">"Chưa có nguồn"</p> }.into_any()
    } else {
        in_group
            .into_iter()
            .map(|item| view! { <HangNguon item=item on_edit=on_edit on_delete=on_delete on_sync=on_sync on_changed=on_changed share=share.clone() keys_failed=keys_failed chon_nhan=nhieu /> })
            .collect_view()
            .into_any()
    };

    view! {
        <section class="mb-6" data-testid="nhom-nguon" data-kind=kind>
            <div class="mb-2 flex flex-wrap items-center justify-between gap-2">
                <div class="flex flex-wrap items-center gap-3">
                    <h3 class="text-sm font-semibold text-white">{title.unwrap_or_else(|| kind_label(kind))}</h3>
                    <span class="text-xs text-slate-400" data-testid="nhom-count">{count}" nguồn"</span>
                    <button
                        type="button"
                        class="text-xs text-cyan-300 transition hover:text-cyan-200"
                        aria-expanded=move || guide_open.get().to_string()
                        on:click=toggle_guide
                    >
                        {move || if guide_open.get() { "Hướng dẫn cài đặt ▴" } else { "Hướng dẫn cài đặt ▾" }}
                    </button>
                </div>
                <button type="button" class=SUBMIT_CLASS on:click=move |_| form_open.set(Some(FormTarget::New(kind.to_string())))>
                    "+ Thêm nguồn"
                </button>
            </div>
            {move || guide_open.get().then(|| view! { <HuongDan kind=kind /> })}
            {chua_chon.then(|| view! {
                <p class="mb-2 rounded-lg bg-ui-warn-bg px-3 py-2 text-xs text-ui-warn-ink" data-testid="chua-chon-file-nhan">"Có nhiều file đang bật. Bấm Nhận dòng mới ở file app sẽ ghi dòng mới vào."</p>
            })}
            {body}
        </section>
    }
}
