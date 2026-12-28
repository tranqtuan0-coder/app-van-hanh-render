//! Bảng chọn cột nào trong file là nội dung nào của app, dùng ở Thêm nguồn, Sửa nguồn và nguồn của Hồ sơ.

use leptos::prelude::*;

use crate::api::ghep_cot::{chon, la_tinh, Ghep, GhepXem, TINH};

const CHIP_TIN: &str = "inline-flex items-center rounded-full bg-ui-count-2-bg px-2 py-0.5 text-xs font-semibold text-ui-count-2-ink";
const TH: &str = "whitespace-nowrap border-b border-ui-line px-2 py-1.5 text-left text-xs font-semibold text-ui-muted";
const TD: &str = "border-b border-ui-line-soft px-2 py-1.5 align-middle text-[0.8125rem] text-ui-ink";
const CHON: &str = "h-9 w-full min-w-[9.375rem] rounded-lg border border-ui-line-strong bg-ui-surface px-2 text-[0.8125rem] text-ui-ink";

#[component]
pub fn OGhepCot(xem: GhepXem, #[prop(into)] ghep: Signal<Ghep>, on_doi: Callback<Ghep>, #[prop(into)] khoa_lai: Signal<bool>) -> impl IntoView {
    // Đã rõ hết cột thì thu gọn; còn cột phải chọn hoặc cột app chỉ đoán thì mở sẵn
    let mo = RwSignal::new(!xem.doan.is_empty() || !xem.mat.is_empty() || !untrack(|| ghep.with(|g| xem.thieu(g))).is_empty());
    let x = StoredValue::new(xem);
    let tong = x.with_value(|x| x.can.len());
    let hang = x
        .with_value(|x| x.can.clone())
        .into_iter()
        .map(|c| {
            let khoa = StoredValue::new(c.khoa.clone());
            let dang = Memo::new(move |_| khoa.with_value(|k| ghep.with(|g| g.get(k).cloned().unwrap_or_default())));
            let lua = x
                .with_value(|x| x.tieu_de.clone())
                .into_iter()
                .map(|t| {
                    let so = t.clone();
                    view! { <option value=t.clone() selected=move || dang.with(|d| *d == so)>{t.clone()}</option> }
                })
                .collect_view();
            let doan = move || khoa.with_value(|k| x.with_value(|x| x.doan.contains(k) && dang.with(|d| x.ghep.get(k) == Some(d))));
            let mat = move || khoa.with_value(|k| x.with_value(|x| x.mat.contains(k)) && dang.with(|d| d.is_empty()));
            let mau = move || dang.with(|d| x.with_value(|x| x.tieu_de.iter().position(|t| t == d).and_then(|i| x.mau.get(i).cloned()))).unwrap_or_default();
            let bo = if c.tinh.is_some() { "— Bỏ qua, không tính —" } else { "— Không lấy —" };
            let dang_tinh = Memo::new(move |_| dang.with(|d| la_tinh(d).is_some()));
            let so_san = c.tinh.as_ref().and_then(|t| t.so.as_ref()).map(|s| s.1.clone()).unwrap_or_default();
            let gia_tri_tinh = move |so: &str| format!("{TINH} {}", so.trim()).trim_end().to_string();
            let tinh_san = gia_tri_tinh(&so_san);
            let doi = move |v: String| {
                let mut g = ghep.get_untracked();
                khoa.with_value(|k| chon(&mut g, k, &v));
                on_doi.run(g);
            };
            let lua_tinh = c.tinh.is_some().then(|| view! { <option value=TINH selected=move || dang_tinh.get()>"Tính trên app"</option> });
            let cach = StoredValue::new(c.tinh.clone().unwrap_or_default());
            let ten_o = c.ten.clone();
            let phan_tinh = move || {
                let t = cach.get_value();
                let ten_o = ten_o.clone();
                view! {
                    <div class="flex flex-wrap items-center gap-x-3 gap-y-1">
                        <span>{t.cach}</span>
                        {t.so.map(|(nhan, _)| view! {
                            <label class="flex items-center gap-1.5 whitespace-nowrap">
                                {nhan.clone()}
                                <input type="text" inputmode="decimal" autocomplete="off" class="h-8 w-24 rounded-lg border border-ui-line-strong bg-ui-surface px-2 text-right text-[0.8125rem] text-ui-ink" aria-label=format!("{nhan} của {ten_o}")
                                    disabled=move || khoa_lai.get()
                                    prop:value=move || dang.with(|d| la_tinh(d).unwrap_or_default().to_string())
                                    on:change=move |ev| doi(gia_tri_tinh(&event_target_value(&ev))) />
                            </label>
                        })}
                    </div>
                }
            };
            view! {
                <tr data-cot=c.khoa.clone()>
                    <td class=format!("{TD} font-semibold")>{c.ten.clone()} {c.bat_buoc.then(|| view! { <span class="text-ui-danger">" *"</span> })}</td>
                    <td class=TD>
                        <div class="flex items-center gap-1.5">
                            <select class=CHON aria-label=format!("Cột cho {}", c.ten) disabled=move || khoa_lai.get()
                                on:change=move |ev| {
                                    let v = event_target_value(&ev);
                                    doi(if v == TINH { tinh_san.clone() } else { v });
                                }>
                                <option value="" selected=move || dang.with(|d| d.is_empty())>{bo}</option>
                                {lua_tinh}
                                {lua}
                            </select>
                            {move || doan().then(|| view! { <span class=format!("{CHIP_TIN} whitespace-nowrap")>{if dang_tinh.get() { "đề nghị" } else { "đoán" }}</span> })}
                            {move || mat().then(|| view! { <span class=format!("{CHIP_TIN} whitespace-nowrap")>"cột cũ không còn"</span> })}
                        </div>
                    </td>
                    <td class=format!("{TD} [overflow-wrap:anywhere]")>{move || if dang_tinh.get() { phan_tinh().into_any() } else { mau().into_any() }}</td>
                </tr>
            }
        })
        .collect_view();
    let thieu = move || x.with_value(|x| ghep.with(|g| x.thieu(g)));
    view! {
        <div class="w-full" data-testid="ghep-cot">
            <div class="flex flex-wrap items-center gap-x-3 gap-y-1 text-[0.8125rem]">
                <b class="font-semibold text-ui-ink">{move || x.with_value(|x| ghep.with(|g| format!("Ghép cột {}/{tong}", x.so_ghep(g))))}</b>
                {move || Some(thieu()).filter(|t| !t.is_empty()).map(|t| view! { <span class="text-xs font-semibold text-ui-late-ink" role="alert">{format!("Chưa chọn cột hoặc chưa đủ số để tính: {}", t.join(", "))}</span> })}
                <button type="button" class="ml-auto rounded-md px-2 py-1 text-xs text-ui-accent-2 hover:bg-ui-chip-soft" aria-expanded=move || mo.get().to_string() on:click=move |_| mo.update(|m| *m = !*m)>
                    {move || if mo.get() { "Ẩn ▴" } else { "Hiện ▾" }}
                </button>
            </div>
            <div class="mt-1 overflow-x-auto" class:hidden=move || !mo.get()>
                <table class="w-full border-separate border-spacing-0">
                    <thead><tr><th class=TH>"Nội dung trong app"</th><th class=TH>"Cột trong file"</th><th class=TH>"Dữ liệu mẫu, cách tính"</th></tr></thead>
                    <tbody>{hang}</tbody>
                </table>
            </div>
        </div>
    }
}
