//! Cửa sổ thêm/sửa nguồn.

use leptos::prelude::*;
use crate::components::modal::Modal;
use crate::components::toast::Toasts;
use crate::api::ghep_cot::{Ghep, GhepXem};
use crate::api::sheet_sources::{create_sheet_source, sheet_source_cot, test_sheet_source, update_sheet_source, SheetCheckResult, SheetSourceInput, la_the, SheetSourceItem, KINDS};
use super::chung::{CANCEL_CLASS, ERROR_CLASS, INPUT_CLASS, LABEL_CLASS, NETWORK_ERROR, SMALL_BTN_CLASS, SUBMIT_CLASS, kind_label};
use crate::components::ui::OGhepCot;
use super::ket_qua_kiem_tra::CheckResultView;

/// Thêm nguồn mới (loại chọn sẵn từ nhóm, không đổi được) hoặc sửa nguồn có sẵn.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum FormTarget {
    New(String),
    Edit(SheetSourceItem),
}

#[component]
pub(super) fn SourceFormModal(
    target: FormTarget,
    on_close: Callback<()>,
    on_saved: Callback<()>,
) -> impl IntoView {
    let item = match &target {
        FormTarget::Edit(i) => Some(i.clone()),
        FormTarget::New(_) => None,
    };
    let initial_kind = match &target {
        FormTarget::New(k) => k.clone(),
        FormTarget::Edit(i) => i.kind.clone(),
    };
    let toasts = expect_context::<Toasts>();
    let editing_id = item.as_ref().map(|i| i.id.clone());
    let is_edit = editing_id.is_some();
    let kind = RwSignal::new(initial_kind);
    let label = RwSignal::new(item.as_ref().map(|i| i.label.clone()).unwrap_or_default());
    let sheet_input = RwSignal::new(item.as_ref().map(|i| i.sheet_id.clone()).unwrap_or_default());
    let range = RwSignal::new(item.as_ref().map(|i| i.sheet_range.clone()).unwrap_or_else(|| "A:Z".to_string()));
    let header_row = RwSignal::new(item.as_ref().map(|i| i.header_row.to_string()).unwrap_or_else(|| "1".to_string()));
    let error = RwSignal::new(None::<String>);
    let check_result = RwSignal::new(None::<SheetCheckResult>);
    // Lưu chỉ sáng khi có nội dung mới / thay đổi so với đã lưu (task-ccdc-cai-dat.md, 21/12/2026)
    let cot = RwSignal::new(None::<GhepXem>);
    let ghep = RwSignal::new(None::<Ghep>);
    let snap = move || (kind.get(), label.get(), sheet_input.get(), range.get(), header_row.get());
    let goc = untrack(snap);
    let doi = Memo::new(move |_| {
        let now = snap();
        if is_edit { now != goc || ghep.with(|g| g.is_some()) } else { !now.1.trim().is_empty() && !now.2.trim().is_empty() }
    });

    let build = move || -> Result<SheetSourceInput, String> {
        let h = header_row
            .get_untracked()
            .trim()
            .parse::<i32>()
            .map_err(|_| "Hàng tiêu đề phải là số từ 0 đến 50 (0 = không có tiêu đề)".to_string())?;
        Ok(SheetSourceInput {
            kind: kind.get_untracked(),
            label: label.get_untracked(),
            sheet_input: sheet_input.get_untracked(),
            sheet_range: range.get_untracked(),
            header_row: h,
            // Chỉ gửi khi người dùng đã chọn lại cột; không thì giữ cách đang lưu
            ghep_cot: ghep.get_untracked().and_then(|g| leptos::serde_json::to_string(&g).ok()).unwrap_or_default(),
        })
    };

    let editing_cot = editing_id.clone();
    let save = Action::new(move |input: &SheetSourceInput| {
        let input = input.clone();
        let id = editing_id.clone();
        async move {
            match id {
                Some(id) => update_sheet_source(id, input).await,
                None => create_sheet_source(input).await,
            }
        }
    });
    let id_cot = StoredValue::new(editing_cot);
    let doc_cot = Action::new(move |input: &SheetSourceInput| sheet_source_cot(id_cot.get_value().unwrap_or_default(), input.clone()));
    Effect::new(move |_| match doc_cot.value().get() {
        Some(Ok(x)) => {
            // Có cột app vừa đoán: Lưu sáng để người dùng xem rồi lưu cách ghép mới
            ghep.set((!x.doan.is_empty()).then(|| x.ghep.clone()));
            cot.set(Some(x));
        }
        Some(Err(_)) => cot.set(Some(GhepXem { loi: NETWORK_ERROR.into(), ..Default::default() })),
        None => {}
    });
    let test = Action::new(move |input: &SheetSourceInput| {
        let input = input.clone();
        async move { test_sheet_source(None, Some(input)).await }
    });
    let busy = Signal::derive(move || save.pending().get() || test.pending().get());

    Effect::new(move |_| match save.value().get() {
        Some(Ok(r)) if r.ok => {
            toasts.push(true, r.message.clone());
            leptos::task::spawn_local(crate::api::giao_dien::nap_lai_cot());
            on_saved.run(());
        }
        Some(Ok(r)) => error.set(Some(r.message)),
        Some(Err(_)) => error.set(Some(NETWORK_ERROR.to_string())),
        None => {}
    });
    Effect::new(move |_| match test.value().get() {
        Some(Ok(r)) => check_result.set(Some(r)),
        Some(Err(_)) => check_result.set(Some(SheetCheckResult::failure(NETWORK_ERROR))),
        None => {}
    });

    let on_test = move |_| match build() {
        Ok(input) => {
            error.set(None);
            check_result.set(None);
            test.dispatch(input);
        }
        Err(m) => error.set(Some(m)),
    };
    let doc_lai = move || if let Ok(input) = build() {
        cot.set(None);
        doc_cot.dispatch(input);
    };
    if is_edit {
        Effect::new(move |_| untrack(doc_lai));
    }
    let on_save = move |_| match build() {
        Ok(input) => {
            error.set(None);
            save.dispatch(input);
        }
        Err(m) => error.set(Some(m)),
    };

    // Nguồn Dữ liệu chung có cửa sổ riêng (o_du_lieu_chung/them_nguon.rs)
    let kind_options = KINDS
        .iter()
        .filter(|k| **k != crate::api::du_lieu_chung::KIND)
        .map(|k| {
            let k = *k;
            view! { <option value=k selected=move || kind.get() == k>{kind_label(k)}</option> }
        })
        .collect_view();

    view! {
        <Modal title=if is_edit { "Sửa nguồn Google Sheet" } else { "Thêm nguồn Google Sheet" } on_close=on_close wide=true>
            <div class="space-y-4">
                <label class="block">
                    <span class=LABEL_CLASS>"Loại dữ liệu"</span>
                    {if is_edit && !la_the(&kind.get_untracked()) {
                        view! {
                            <select class=INPUT_CLASS on:change=move |ev| kind.set(event_target_value(&ev))>
                                {kind_options}
                            </select>
                        }
                        .into_any()
                    } else {
                        // Loại đã chọn từ nhóm đang bấm "+ Thêm nguồn", hoặc nguồn đi theo thẻ: không cho đổi
                        view! {
                            <p class="flex h-11 items-center rounded-xl border border-white/10 bg-white/5 px-3.5 text-sm text-white" data-testid="source-kind">
                                {kind_label(&kind.get_untracked())}
                            </p>
                        }
                        .into_any()
                    }}
                </label>
                <label class="block">
                    <span class=LABEL_CLASS>"Nhãn (tên gọi, không trùng nhau)"</span>
                    <input
                        type="text"
                        class=INPUT_CLASS
                        maxlength="60"
                        placeholder="Ví dụ: Danh sách thiết bị 2026"
                        prop:value=move || label.get()
                        on:input=move |ev| label.set(event_target_value(&ev))
                    />
                </label>
                <label class="block">
                    <span class=LABEL_CLASS>"ID hoặc đường link Google Sheet"</span>
                    <input
                        type="text"
                        class=INPUT_CLASS
                        autocomplete="off"
                        spellcheck="false"
                        placeholder="Dán ID hoặc link https://docs.google.com/spreadsheets/d/…"
                        prop:value=move || sheet_input.get()
                        on:input=move |ev| sheet_input.set(event_target_value(&ev))
                    />
                </label>
                <div class="grid gap-4 sm:grid-cols-[2fr_1fr]">
                    <label class="block">
                        <span class=LABEL_CLASS>"Tên tab / vùng đọc"</span>
                        <input
                            type="text"
                            class=INPUT_CLASS
                            autocomplete="off"
                            placeholder="A:Z hoặc Sheet1!A:Z"
                            prop:value=move || range.get()
                            on:input=move |ev| range.set(event_target_value(&ev))
                        />
                    </label>
                    <label class="block">
                        <span class=LABEL_CLASS>"Hàng tiêu đề"</span>
                        <input
                            type="text"
                            inputmode="numeric"
                            class=INPUT_CLASS
                            prop:value=move || header_row.get()
                            on:input=move |ev| header_row.set(event_target_value(&ev))
                        />
                    </label>
                </div>
                <p class="text-xs text-slate-500">
                    "Chỉ ghi tên tab (ví dụ Sheet1) hoặc A:Z là ứng dụng đọc tab đầu tiên. Hàng tiêu đề 0 nghĩa là sheet không có hàng tiêu đề."
                </p>
                <div class="rounded-xl border border-ui-line p-3">
                    {move || match cot.get() {
                        Some(x) if x.loi.is_empty() => {
                            let goc = x.ghep.clone();
                            view! { <OGhepCot xem=x ghep=Signal::derive(move || ghep.get().unwrap_or_else(|| goc.clone())) khoa_lai=busy on_doi=Callback::new(move |g| ghep.set(Some(g))) /> }.into_any()
                        }
                        Some(x) => view! { <p class="m-0 text-[0.8125rem] text-ui-late-ink" role="alert">{x.loi}</p> }.into_any(),
                        None if doc_cot.pending().get() => view! { <p class="m-0 text-[0.8125rem] text-ui-muted" role="status">"Đang đọc các cột…"</p> }.into_any(),
                        None => ().into_any(),
                    }}
                    <button type="button" class=format!("{SMALL_BTN_CLASS} mt-2") disabled=move || busy.get() || doc_cot.pending().get() on:click=move |_| doc_lai()>"Đọc lại cột"</button>
                </div>
                {move || check_result.get().map(|r| view! { <CheckResultView result=r /> })}
                <p class=ERROR_CLASS class:hidden=move || error.get().is_none() role="alert">{move || error.get()}</p>
            </div>
            <div class="mt-6 flex flex-wrap justify-end gap-2">
                <button type="button" class=CANCEL_CLASS on:click=move |_| on_close.run(())>"Hủy"</button>
                <button type="button" class=CANCEL_CLASS disabled=move || busy.get() on:click=on_test>
                    {move || if test.pending().get() { "Đang kiểm tra..." } else { "Kiểm tra kết nối" }}
                </button>
                <button type="button" class=SUBMIT_CLASS disabled=move || busy.get() || !doi.get() on:click=on_save>
                    {move || if save.pending().get() { "Đang lưu..." } else { "Lưu" }}
                </button>
            </div>
        </Modal>
    }
}
