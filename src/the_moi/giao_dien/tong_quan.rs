//! Trang Tổng quan (`/the/<khóa>/tong-quan`): các số đã chọn, bảng gom, các dòng gần đây.

use leptos::prelude::*;
use leptos_router::components::A;
use leptos_router::hooks::use_navigate;

use super::bang::{bang_dong, theo_doi_anh, HopDong, MoDong};
use super::chung::*;
use crate::components::anh::nen::tham_so;
use crate::components::nav::card_name;
use crate::components::ui::{overview_page, use_period_query, NutAnHien, OSo, SectionCard};
use crate::the_moi::api::*;

#[derive(Clone, Copy)]
struct Trang {
    m: DangMo,
    hop: MoDong,
    /// Bảng gần đây, bảng gom
    mo: (RwSignal<bool>, RwSignal<bool>),
}

#[component]
pub fn TongQuanPage() -> impl IntoView {
    theo_the(trang)
}

fn trang(m: DangMo) -> impl IntoView {
    let q = use_period_query();
    let moi = RwSignal::new(0u32);
    let anh = theo_doi_anh();
    let hop = MoDong::new(m);
    provide_context(Trang { m, hop, mo: (RwSignal::new(true), RwSignal::new(false)) });
    view! {
        {overview_page(m.khoa(), Resource::new(move || (q.get(), moi.get(), anh()), move |(q, ..)| the_moi_tong_quan(m.so, q.ky.map(|k| k.param()), q.nam)), than)}
        <HopDong mo=hop on_doi=Callback::new(move |_| moi.update(|n| *n += 1)) />
    }
}

fn than(t: TongQuanThe) -> AnyView {
    let Trang { m, hop, mo: (mo_gan, mo_gom) } = expect_context();
    let nhap = t.quyen.nhap.then(|| view! { <A href=m.duong("/nhap") attr:class=NUT_MAU>{format!("+ Nhập {}", t.the.goi)}</A> });
    // Số lấy từ thẻ khác đứng nhóm riêng, có cả khi thẻ này chưa có dòng nào
    let (khac, minh): (Vec<_>, Vec<_>) = t.the.so.iter().map(|s| s.trang_khac).zip(t.so).partition(|(k, _)| k.is_some());
    let khac = (!khac.is_empty()).then(|| {
        let o = khac.into_iter().map(|(k, (ten, so))| {
            let nguon = k.map(|k| card_name(k.the().0)).unwrap_or_default();
            view! { <div class="flex min-w-0 flex-col gap-1"><OSo label=ten chu=so class="flex-1" /><span class="px-1 text-xs text-ui-muted">{format!("Lấy từ {nguon}")}</span></div> }
        }).collect_view();
        view! { <section class="flex flex-col gap-2" data-testid="so-trang-khac"><h2 class="m-0 text-base font-semibold">"Số liệu từ trang khác"</h2><div class="grid grid-cols-2 gap-2 md:grid-cols-4 md:gap-3">{o}</div></section> }
    });
    if !t.co_dong {
        return view! { <div class="flex flex-col items-center gap-3 rounded-xl border border-ui-line bg-ui-surface p-8 text-sm text-ui-muted">{format!("Chưa có {} nào", t.the.goi)}{nhap}</div>{khac} }.into_any();
    }
    // 1 đến 4 số chia đều một hàng, nhiều hơn thì 4 ô một hàng
    let cot = ["", "md:grid-cols-1", "md:grid-cols-2", "md:grid-cols-3"].get(minh.len()).copied().unwrap_or("md:grid-cols-4");
    let gom = t.gom.filter(|g| !g.dong.is_empty()).map(|g| {
        let (ten, scope) = (format!("Theo {}", g.cot.first().cloned().unwrap_or_default().to_lowercase()), t.ky.clone());
        let g = StoredValue::new(g);
        view! {
            <SectionCard title=ten scope action=view! { <NutAnHien mo=mo_gom/> }.into_any()>
                {move || mo_gom.get().then(|| g.with_value(bang_gom))}
            </SectionCard>
        }
    });
    let gan = t.quyen.xem.then(|| {
        let the = StoredValue::new((t.the.clone(), t.gan_day));
        let trong = the.with_value(|t| t.1.is_empty());
        let di = use_navigate();
        let (go, duong) = (RwSignal::new(String::new()), m.duong(""));
        view! {
            <SectionCard title="Gần đây" scope=t.ky.clone() action=view! { <NutAnHien mo=mo_gan/> }.into_any()>
                {move || mo_gan.get().then(|| {
                    let (di, duong) = (di.clone(), duong.clone());
                    view! {
                        <div class="flex flex-col gap-2 px-3 py-3 md:px-4">
                            <form class="flex gap-2 md:self-end" on:submit=move |e| { e.prevent_default(); di(&format!("{duong}?tim={}", tham_so(&go.get_untracked())), Default::default()) }>
                                <input type="search" class="h-9 min-w-0 flex-1 rounded-lg border border-ui-line-strong bg-ui-surface px-3 text-[0.8125rem] text-ui-ink md:w-64" aria-label="Tìm trong danh sách" placeholder="Tìm" prop:value=move || go.get() on:input=move |e| go.set(event_target_value(&e)) />
                                <button type="submit" class="h-9 rounded-lg border border-ui-line-strong bg-ui-surface px-3 text-[0.8125rem] text-ui-ink">"Tìm"</button>
                            </form>
                            {if trong { view! { <p class="m-0 p-4 text-center text-sm text-ui-muted">"Kỳ này chưa có dòng nào"</p> }.into_any() } else { the.with_value(|(t, ds)| bang_dong(hop, t, ds.clone())).into_any() }}
                        </div>
                    }
                })}
            </SectionCard>
        }
    });
    view! {
        {nhap.map(|n| view! { <div class="flex justify-end">{n}</div> })}
        {(!minh.is_empty()).then(|| view! { <div class=format!("grid grid-cols-2 gap-2 md:gap-3 {cot}") data-testid="cac-so">{minh.into_iter().map(|(_, (ten, so))| view! { <OSo label=ten chu=so /> }).collect_view()}</div> })}
        {khac}
        {gom}
        {gan}
    }
    .into_any()
}

fn bang_gom(g: &BangGom) -> impl IntoView + use<> {
    let canh = |i: usize| if i == 0 { "text-left" } else { "text-right tabular-nums" };
    view! {
        <div class="overflow-x-auto px-3 pb-2 md:px-5" data-testid="bang-gom">
            <table class="w-full border-collapse text-sm">
                <thead class="text-xs text-ui-muted"><tr>{g.cot.iter().cloned().enumerate().map(|(i, c)| view! { <th scope="col" class=format!("border-b border-ui-line px-1.5 py-2 font-semibold {}", canh(i))>{c}</th> }).collect_view()}</tr></thead>
                <tbody>{g.dong.iter().cloned().map(|d| view! {
                    <tr class="border-t border-ui-line-soft">{d.into_iter().enumerate().map(|(i, c)| view! { <td class=format!("px-1.5 py-2 [overflow-wrap:anywhere] {}", canh(i))>{c}</td> }).collect_view()}</tr>
                }).collect_view()}</tbody>
            </table>
        </div>
    }
}
