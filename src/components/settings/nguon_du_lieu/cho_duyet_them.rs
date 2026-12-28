//! Hai khung thêm ở màn hình "Chờ duyệt ghi Sheet" (28/12/2026): "ID đổi trên Google Sheet" (4a) và "Chưa có trên Google Sheet" (6a).

use std::collections::HashSet;

use leptos::prelude::*;

use crate::api::ghi_sheet::{sheet_chua_len, sheet_ghi_bu, ChuaLen, ChuaLenData, NghiDoi, GHI_BU_TOI_DA};
use crate::components::equipment_table::{ErrorNotice, TableSkeleton};
use crate::components::toast::Toasts;
use crate::components::ui::nut_an_hien::NutAnHien;
use crate::tool::api::tool_dm_tu_sheet;
use super::cho_duyet::{NUT, NUT_CHINH, TD, TH};
use super::chung::NETWORK_ERROR;

const KHUNG: &str = "flex flex-col gap-2 rounded-xl border border-ui-line bg-ui-surface px-3 py-2.5";

#[component]
pub(super) fn KhungNghiDoi(ds: Vec<NghiDoi>, on_xong: Callback<()>) -> impl IntoView {
    let toasts = expect_context::<Toasts>();
    // (id, ID cũ được chọn; rỗng = thiết bị mới)
    let lam = Action::new(|(id, ma): &(String, String)| tool_dm_tu_sheet(id.clone(), ma.clone()));
    let busy = lam.pending();
    Effect::new(move |_| match lam.value().get() {
        Some(Ok(r)) => {
            toasts.push(r.ok, r.message);
            on_xong.run(());
        }
        Some(Err(_)) => toasts.push(false, NETWORK_ERROR),
        None => {}
    });
    (!ds.is_empty()).then(|| {
        view! {
            <section class=KHUNG data-testid="nghi-doi-id">
                <h3 class="m-0 text-sm font-semibold text-ui-ink">{format!("ID đổi trên Google Sheet ({})", ds.len())}</h3>
                <div class="bang-cuon overflow-x-auto">
                    <table class="w-full border-separate border-spacing-0">
                        <thead>
                            <tr>
                                <th class=TH>"ID trên Sheet"</th>
                                <th class=TH>"Tên"</th>
                                <th class=format!("{TH} max-md:hidden")>"Nguồn"</th>
                                <th class=TH>"Là thiết bị"</th>
                            </tr>
                        </thead>
                        <tbody>{ds.into_iter().map(|n| view! { <DongNghi n=n busy=busy on_lam=Callback::new(move |v| { lam.dispatch(v); }) /> }).collect_view()}</tbody>
                    </table>
                </div>
            </section>
        }
    })
}

#[component]
fn DongNghi(n: NghiDoi, #[prop(into)] busy: Signal<bool>, on_lam: Callback<(String, String)>) -> impl IntoView {
    let id = StoredValue::new(n.id);
    let ma = RwSignal::new(n.ung_vien.first().cloned().unwrap_or_default());
    let chon = if n.ung_vien.len() > 1 {
        view! {
            <select
                aria-label=format!("ID cũ của {}", n.ma_moi)
                class="h-8 rounded-lg border border-ui-line-strong bg-ui-surface px-2 font-mono text-xs text-ui-ink"
                on:change=move |ev| ma.set(event_target_value(&ev))
            >
                {n.ung_vien.iter().map(|m| view! { <option value=m.clone()>{m.clone()}</option> }).collect_view()}
            </select>
        }
        .into_any()
    } else {
        view! { <span class="font-mono text-xs">{ma.get_untracked()}</span> }.into_any()
    };
    view! {
        <tr data-ma=n.ma_moi.clone()>
            <td class=format!("{TD} whitespace-nowrap font-mono")>{n.ma_moi.clone()}</td>
            <td class=TD>{n.ten}</td>
            <td class=format!("{TD} text-xs max-md:hidden")>{n.nguon}</td>
            <td class=TD>
                <span class="flex flex-wrap items-center gap-1.5">
                    {chon}
                    <button type="button" class=NUT disabled=move || busy.get() on:click=move |_| on_lam.run((id.get_value(), ma.get_untracked()))>"Đổi ID thiết bị này"</button>
                    <button type="button" class=NUT disabled=move || busy.get() on:click=move |_| on_lam.run((id.get_value(), String::new()))>"Thiết bị mới"</button>
                </span>
            </td>
        </tr>
    }
}

/// Thu gọn sẵn; bấm Hiện mới đọc Google Sheet để so.
#[component]
pub(super) fn KhungChuaLen(on_xong: Callback<()>) -> impl IntoView {
    let toasts = expect_context::<Toasts>();
    let mo = RwSignal::new(false);
    let bao_tri = RwSignal::new(false);
    let lan = RwSignal::new(0u32);
    let chon = RwSignal::new(HashSet::<String>::new());
    let ds = LocalResource::new(move || {
        let (co, bt, _) = (mo.get(), bao_tri.get(), lan.get());
        async move { if co { sheet_chua_len(bt).await } else { Ok(ChuaLenData::default()) } }
    });
    let ghi = Action::new_local(move |_: &()| sheet_ghi_bu(bao_tri.get_untracked(), chon.get_untracked().into_iter().collect()));
    let busy = ghi.pending();
    Effect::new(move |_| match ghi.value().get() {
        Some(Ok(r)) => {
            if r.ok {
                chon.update(|c| c.clear());
                lan.update(|n| *n += 1);
                on_xong.run(());
            }
            toasts.push(r.ok, r.message);
        }
        Some(Err(_)) => toasts.push(false, NETWORK_ERROR),
        None => {}
    });
    let loai = move |bt: bool, ten: &'static str| {
        view! {
            <button
                type="button"
                aria-pressed=move || (bao_tri.get() == bt).to_string()
                class=move || {
                    let c = if bao_tri.get() == bt { "border-ui-accent-2 font-semibold text-ui-accent" } else { "border-transparent font-medium text-ui-muted" };
                    format!("h-9 border-0 border-b-2 border-solid bg-transparent px-3 text-[0.8125rem] {c}")
                }
                on:click=move |_| { bao_tri.set(bt); chon.update(|c| c.clear()); }
            >
                {ten}
            </button>
        }
    };
    view! {
        <section class=KHUNG data-testid="chua-len-sheet">
            <div class="flex items-center justify-between gap-2">
                <h3 class="m-0 text-sm font-semibold text-ui-ink">"Chưa có trên Google Sheet"</h3>
                <NutAnHien mo=mo />
            </div>
            {move || mo.get().then(|| view! {
                <div class="flex flex-wrap items-center justify-between gap-1.5">
                    <div class="flex">{loai(false, "Thiết bị")}{loai(true, "Lần bảo trì")}</div>
                    <div class="flex flex-wrap items-center gap-1.5">
                        <span class="text-xs text-ui-muted">"Đã chọn " {move || chon.with(|c| c.len())}</span>
                        <button type="button" class=NUT_CHINH disabled=move || busy.get() || chon.with(|c| c.is_empty()) on:click=move |_| { ghi.dispatch(()); }>
                            {move || if busy.get() { "Đang xử lý..." } else { "Ghi lên Sheet" }}
                        </button>
                    </div>
                </div>
                <Suspense fallback=|| view! { <TableSkeleton /> }>
                    {move || Suspend::new(async move {
                        match ds.await {
                            Ok(d) if !d.loi.is_empty() => view! { <p class="m-0 rounded-lg bg-ui-warn-bg px-3 py-2 text-[0.8125rem] text-ui-warn-ink">{d.loi}</p> }.into_any(),
                            Ok(d) => view! { <BangChuaLen d=d chon=chon /> }.into_any(),
                            Err(e) => view! { <ErrorNotice title="Không tải được danh sách." message=crate::components::ui::err_text(&e) /> }.into_any(),
                        }
                    })}
                </Suspense>
            })}
        </section>
    }
}

#[component]
fn BangChuaLen(d: ChuaLenData, chon: RwSignal<HashSet<String>>) -> impl IntoView {
    if d.ds.is_empty() {
        return view! { <p class="m-0 px-2 py-6 text-center text-[0.8125rem] text-ui-muted">"Mọi dòng đều đã có trên Google Sheet."</p> }.into_any();
    }
    let dau: HashSet<String> = d.ds.iter().take(GHI_BU_TOI_DA).map(|x| x.khoa.clone()).collect();
    let con = d.tong - d.ds.len();
    view! {
        <div class="flex flex-wrap items-center gap-2 text-xs text-ui-muted">
            <span>{d.tong}" dòng"</span>
            <button type="button" class=NUT on:click=move |_| chon.set(if chon.with_untracked(|c| c.is_empty()) { dau.clone() } else { HashSet::new() })>
                {move || if chon.with(|c| c.is_empty()) { format!("Chọn {}", if d.tong > GHI_BU_TOI_DA { format!("{GHI_BU_TOI_DA} dòng đầu") } else { "tất cả".into() }) } else { "Bỏ chọn".into() }}
            </button>
        </div>
        <div class="bang-cuon max-h-[26rem] overflow-auto">
            <table class="w-full border-separate border-spacing-0">
                <thead class="sticky top-0 bg-ui-surface">
                    <tr>
                        <th class=format!("{TH} w-8")><span class="sr-only">"Chọn"</span></th>
                        <th class=TH>"ID"</th>
                        <th class=TH>"Nội dung"</th>
                        <th class=TH>"Ngày"</th>
                    </tr>
                </thead>
                <tbody>{d.ds.into_iter().map(|x| dong(x, chon)).collect_view()}</tbody>
            </table>
        </div>
        {(con > 0).then(|| view! { <p class="m-0 text-xs text-ui-muted">{format!("Còn {con} dòng nữa, hiện sau khi ghi các dòng trên.")}</p> })}
    }
    .into_any()
}

fn dong(x: ChuaLen, chon: RwSignal<HashSet<String>>) -> impl IntoView {
    let khoa = StoredValue::new(x.khoa);
    view! {
        <tr data-ma=x.ma.clone()>
            <td class=format!("{TD} text-center")>
                <input
                    type="checkbox"
                    class="size-4 accent-ui-accent-2"
                    aria-label=format!("Chọn {}", x.ma)
                    prop:checked=move || chon.with(|c| khoa.with_value(|k| c.contains(k)))
                    on:change=move |ev| {
                        let bat = event_target_checked(&ev);
                        chon.update(|c| { if bat { c.insert(khoa.get_value()); } else { khoa.with_value(|k| c.remove(k)); } });
                    }
                />
            </td>
            <td class=format!("{TD} whitespace-nowrap font-mono")>{x.ma.clone()}</td>
            <td class=format!("{TD} [overflow-wrap:anywhere]")>
                {x.noi_dung}
                {x.tung_co.then(|| view! { <span class="ml-1.5 whitespace-nowrap rounded-full bg-ui-count-2-bg px-2 text-[0.6875rem] font-semibold text-ui-count-2-ink">"Từng có trên Sheet"</span> })}
            </td>
            <td class=format!("{TD} whitespace-nowrap text-xs text-ui-muted")>{x.ngay}</td>
        </tr>
    }
}
