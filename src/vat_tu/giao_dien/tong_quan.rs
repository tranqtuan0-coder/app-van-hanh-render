//! Tổng quan Vật tư (`/vat-tu/tong-quan`).

use leptos::prelude::*;
use leptos_router::components::A;

use super::chung::{nhan_muc, TRONG};
use crate::components::format::fmt_int;
use crate::components::ui::{overview_page, use_period_query, BlockGrid, NutAnHien, SectionCard, StatTile};
use crate::vat_tu::api::{vattu_overview, TongQuan, VatTu};
use crate::vat_tu::logic::viet_so;

/// Nằm ở thân trang nên đổi kỳ không làm bảng đang mở bị thu lại.
#[derive(Clone, Copy)]
struct DangMo(RwSignal<bool>, RwSignal<bool>);

#[component]
pub fn TongQuanPage() -> impl IntoView {
    let q = use_period_query();
    provide_context(DangMo(RwSignal::new(false), RwSignal::new(false)));
    overview_page("vattu", Resource::new(move || q.get(), |q| vattu_overview(q.ky.map(|k| k.param()), q.nam)), than)
}

fn than(t: TongQuan) -> AnyView {
    if t.so_vat_tu == 0 {
        return view! { <p class=TRONG>"Chưa có vật tư"</p> }.into_any();
    }
    let DangMo(mo_mua, mo_dung) = expect_context::<DangMo>();
    let (so_mua, so_dung) = (t.can_mua.len(), t.dung_nhieu.len());
    let (mua, dung) = (StoredValue::new(t.can_mua), StoredValue::new(t.dung_nhieu));
    view! {
        <div class="grid grid-cols-2 gap-2 md:grid-cols-3 md:gap-3 lg:grid-cols-6">
            <StatTile label="Số vật tư" value=t.so_vat_tu />
            <StatTile label="Đã hết" value=t.het warn={t.het > 0} />
            <StatTile label="Sắp hết" value=t.sap_het />
            <StatTile label="Chưa kiểm" value=t.chua_kiem />
            <StatTile label="Kiểm kê lệch" value=t.lech warn={t.lech > 0} />
            <StatTile label="Lượt xuất" value=t.so_xuat />
        </div>
        <BlockGrid>
            <SectionCard title="Cần mua thêm" scope=format!("{} vật tư", fmt_int(so_mua as i64)) action=view! { <NutAnHien mo=mo_mua/> }.into_any()>
                {move || mo_mua.get().then(|| mua.with_value(|m| bang_mua(m)))}
            </SectionCard>
            <SectionCard title="Dùng nhiều" scope=t.ky action=view! { <NutAnHien mo=mo_dung/> }.into_any()>
                {move || mo_dung.get().then(|| if so_dung == 0 { view! { <p class="m-0 p-5 text-center text-sm text-ui-muted">"Chưa xuất vật tư nào"</p> }.into_any() } else { dung.with_value(|d| thanh(d)) })}
            </SectionCard>
        </BlockGrid>
    }
    .into_any()
}

fn bang_mua(ds: &[VatTu]) -> AnyView {
    if ds.is_empty() {
        return view! { <p class="m-0 p-5 text-center text-sm text-ui-muted">"Không có vật tư nào hết hoặc sắp hết"</p> }.into_any();
    }
    view! {
        <div class="max-h-[32rem] overflow-y-auto px-3 pb-2 md:px-5">
            <table class="w-full border-collapse text-sm">
                <thead class="text-xs text-ui-muted"><tr>{[(crate::giao_dien::cot_vt("TÊN VẬT TƯ", "Vật tư"), "text-left"), ("Còn", "text-right"), ("Mức tối thiểu", "text-right"), ("", "")].map(|(t, c)| view! { <th scope="col" class=format!("border-b border-ui-line px-1.5 py-2 font-semibold {c}")>{t}</th> }).collect_view()}</tr></thead>
                <tbody>{ds.iter().cloned().map(|v| view! {
                    <tr class="border-t border-ui-line-soft">
                        <td class="px-1.5 py-2 [overflow-wrap:anywhere]"><A href=format!("/vat-tu/{}", v.id) attr:class="font-semibold text-ui-accent no-underline">{v.ten.clone()}</A><span class="block text-xs text-ui-muted">{v.ma.clone()}</span></td>
                        <td class="px-1.5 py-2 text-right font-semibold tabular-nums">{v.con.map(viet_so)}</td>
                        <td class="px-1.5 py-2 text-right tabular-nums">{v.toi_thieu.map(viet_so)}</td>
                        <td class="px-1.5 py-2 text-right">{nhan_muc(v.con, v.toi_thieu)}</td>
                    </tr>
                }).collect_view()}</tbody>
            </table>
        </div>
    }
    .into_any()
}

/// 10 vật tư xuất nhiều nhất trong kỳ.
fn thanh(ds: &[(String, String, String, f64)]) -> AnyView {
    let max = ds.iter().map(|d| d.3).fold(0.0, f64::max).max(f64::MIN_POSITIVE);
    view! {
        <ul class="m-0 flex list-none flex-col gap-1 px-4 py-3 text-sm md:px-5">
            {ds.iter().cloned().map(|(id, ten, dvt, so)| {
                let chu = format!("{} {dvt}", viet_so(so));
                let mo_ta = format!("{ten}: {chu}");
                view! {
                    <li class="noi-3d nen -mx-2 grid grid-cols-[minmax(0,2fr)_minmax(0,3fr)_max-content] items-center gap-2 px-2 py-1" title=mo_ta>
                        <A href=format!("/vat-tu/{id}") attr:class="truncate text-ui-ink no-underline">{ten}</A>
                        <span class="h-3.5 overflow-hidden rounded-[3px] bg-ui-chip-soft"><span class="thanh-3d block h-full rounded-[3px] bg-[var(--app)]" style=format!("width: {:.1}%", so * 100.0 / max)></span></span>
                        <b class="min-w-16 text-right tabular-nums">{chu}</b>
                    </li>
                }
            }).collect_view()}
        </ul>
    }
    .into_any()
}
