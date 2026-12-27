//! Bước 1: kỳ báo cáo và nguồn trong app.

use leptos::prelude::*;

use super::chung::*;
use super::ket_hop::KetHopNguon;
use super::trang_thai::Soan;
use crate::bao_cao::ket_hop::la_ket_hop;
use crate::bao_cao::kieu::*;
use crate::components::format::fmt_int;
use crate::components::ui::day::Day;

#[component]
pub fn BuocNguon(soan: Soan, hom_nay: Day, dang: Memo<bool>, loi: Signal<Option<String>>) -> impl IntoView {
    let (ky, so_voi) = soan.noi.with_untracked(|n| (RwSignal::new(n.ky), RwSignal::new(n.so_voi)));
    Effect::new(move |_| {
        let (k, s) = (ky.get(), so_voi.get());
        if soan.noi.with_untracked(|n| (n.ky, n.so_voi) != (k, s)) {
            soan.noi.update(|n| n.doi_ky(k, s));
        }
    });
    // Mỗi thẻ một khung, bên trong là các bộ số của thẻ
    let the = Memo::new(move |_| {
        let mut v: Vec<(String, String, Vec<BoSo>)> = Vec::new();
        for b in soan.bo.get().into_iter().filter(|b| !la_ket_hop(&b.khoa)) {
            match v.iter_mut().find(|t| t.0 == b.the) {
                Some(t) => t.2.push(b),
                None => v.push((b.the.clone(), b.ten_the.clone(), vec![b])),
            }
        }
        v
    });
    view! {
        <section class=KHOI>
            <h2 class=format!("{TEN_KHOI} mb-3")>"Kỳ báo cáo"</h2>
            <ChonKy ky so_voi />
            // Kỳ đang chạy mà so với cả kỳ trước thì số nào cũng thấp hơn: phải báo trước
            {move || {
                let (k, s) = (ky.get(), so_voi.get());
                if k.chua_bat_dau(hom_nay.year, hom_nay.month) {
                    return Some(view! { <p class="m-0 mt-3 rounded-lg bg-ui-warn-bg px-3 py-2 text-sm text-ui-warn-ink">{format!("{} chưa bắt đầu.", k.ten())}</p> });
                }
                (k.nam == hom_nay.year && k.thang().contains(&hom_nay.month) && s != SoVoi::Khong).then(|| view! {
                    <p class="m-0 mt-3 rounded-lg bg-ui-warn-bg px-3 py-2 text-sm text-ui-warn-ink">{format!("{} chưa hết: số tính đến hôm nay, còn kỳ so sánh tính đủ cả kỳ.", k.ten())}</p>
                })
            }}
        </section>
        <section class=KHOI>
            <h2 class=format!("{TEN_KHOI} mb-3 flex items-center gap-3")>"Nguồn trong app" {move || dang.get().then(|| view! { <span class="text-sm font-normal text-ui-ink-3" role="status">"Đang đọc số liệu…"</span> })}</h2>
            <CauLoi loi />
            <div class=move || format!("grid grid-cols-2 gap-3 xl:grid-cols-3 {}", if dang.get() { "opacity-60" } else { "" })>
                {move || the.get().into_iter().map(|(khoa, ten, bo)| view! {
                    <div class=format!("mau-{khoa} overflow-hidden rounded-xl border border-[var(--app)]")>
                        <div class="bg-[var(--app)] px-3 py-1.5 text-sm font-semibold text-[var(--app-on)]">{ten}</div>
                        <div class="flex flex-col p-1.5">{bo.into_iter().map(|b| view! { <MotBo soan b /> }).collect_view()}</div>
                    </div>
                }).collect_view()}
            </div>
        </section>
        <KetHopNguon soan />
    }
}

#[component]
pub(super) fn MotBo(soan: Soan, b: BoSo) -> impl IntoView {
    let (k, k2) = (b.khoa.clone(), b.khoa.clone());
    let doc_duoc = b.loi.is_empty();
    let dem = if !doc_duoc { b.loi.clone() } else if b.so_dong == 0 { "Không có số trong kỳ".into() } else { format!("{} dòng", fmt_int(b.so_dong as i64)) };
    view! {
        <label class="flex min-h-10 cursor-pointer items-center gap-2.5 rounded-lg px-1.5 text-sm hover:bg-ui-chip-soft">
            <input type="checkbox" class="size-4 shrink-0" disabled=!doc_duoc prop:checked=move || soan.noi.with(|n| n.nguon.contains(&k)) on:change=move |_| soan.noi.update(|n| if n.nguon.contains(&k2) { n.nguon.retain(|x| *x != k2) } else { n.nguon.push(k2.clone()) }) />
            <span class=if doc_duoc { "flex min-w-0 flex-1 items-center justify-between gap-2.5" } else { "min-w-0 flex-1 py-1" }>
                <span class="min-w-0 break-words">{b.ten}</span>
                <span class=if doc_duoc { "shrink-0 text-xs text-ui-ink-3" } else { "block text-xs text-ui-count-3-ink" }>{dem}</span>
            </span>
        </label>
    }
}
