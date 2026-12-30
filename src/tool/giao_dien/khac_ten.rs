//! Khung "Tên, ID khác nhau" ở trang Đổi ID thiết bị: cùng một thiết bị mà nơi khác ghi tên, ID không giống Danh sách.

use leptos::prelude::*;

use super::super::api::*;
use super::super::kieu::KetQua;
use super::super::kieu_doi_ma::*;
use super::chuyen_doi::{Hoi, BANG, DO, H2, NHAN, VANG, XAM, XANH};
use super::doi_ma::dau_bang;
use super::{KHUNG, NUT_CHINH, NUT_LOC, NUT_PHU, TD};
use crate::components::equipment_table::{ErrorNotice, TableSkeleton};
use crate::components::ui::{err_text, NutAnHien, PhanTrang};

/// `moi`: tải lại khi bảng của trang đổi. `xong`: báo kết quả rồi tải lại cả trang.
#[component]
pub(super) fn KhacTen(moi: RwSignal<u32>, admin: Signal<bool>, xong: Callback<Result<KetQua, ServerFnError>, bool>) -> impl IntoView {
    let (mo, da_nhan, trang) = (RwSignal::new(false), RwSignal::new(false), RwSignal::new(1usize));
    let chon = RwSignal::new(Vec::<KhoaKhac>::new());
    let tai = LocalResource::new(move || { moi.track(); tool_dm_khac(da_nhan.get(), trang.get()) });
    let cu = RwSignal::new(None::<Result<TrangKhac, String>>);
    Effect::new(move |_| {
        if let Some(r) = tai.get() {
            chon.set(vec![]);
            cu.set(Some(r.map_err(|e| err_text(&e))));
        }
    });
    let so = move |f: fn(&TrangKhac) -> usize| cu.with(|t| t.as_ref().and_then(|t| t.as_ref().ok()).map(f).unwrap_or_default());
    let hoi = RwSignal::new(false);
    let doi = Action::new(move |k: &Vec<KhoaKhac>| { let f = tool_dm_khac_doi(k.clone()); async move { xong.run(f.await); } });
    let nhan = Action::new(move |(k, n): &(Vec<KhoaKhac>, bool)| { let f = tool_dm_khac_nhan(k.clone(), *n); async move { xong.run(f.await); } });
    let lay = Action::new(move |(id, ten): &(String, String)| { let f = tool_dm_lay_ten(id.clone(), ten.clone()); async move { xong.run(f.await); } });
    let ban = Signal::derive(move || doi.pending().get() || nhan.pending().get() || lay.pending().get());
    let khong = move || ban.get() || chon.with(|c| c.is_empty());
    let nut_loc = move |o: bool, ten: &'static str, f: fn(&TrangKhac) -> usize| view! {
        <button type="button" aria-pressed=move || (da_nhan.get() == o).to_string() on:click=move |_| { trang.set(1); da_nhan.set(o); }
            class=move || format!("{NUT_LOC} {}", if da_nhan.get() == o { "border-ui-accent-2 bg-ui-accent-2 text-ui-surface" } else { "border-ui-line-strong bg-ui-surface text-ui-ink" })>
            {move || format!("{ten} {}", so(f))}
        </button>
    };
    view! {
        <section class=KHUNG data-testid="khac-ten">
            <div class="flex items-center gap-2">
                <h2 class=H2>"Tên, ID khác nhau"</h2>
                <Show when=move || so(|t| t.cho).gt(&0)><span class=format!("{NHAN} {VANG}") data-testid="so-khac-ten">{move || format!("⚠ {}", so(|t| t.cho))}</span></Show>
                <NutAnHien mo=mo />
            </div>
            <Show when=move || mo.get()>
                <div class="flex flex-wrap items-center justify-between gap-2">
                    <div class="flex flex-wrap items-center gap-1.5">{nut_loc(false, "Cần xem", |t| t.cho)} {nut_loc(true, "Đã chấp nhận", |t| t.nhan)}</div>
                    <Show when=move || admin.get() fallback=|| view! { <span class="text-[0.8125rem] text-ui-muted">"Admin đổi hoặc chấp nhận"</span> }>
                        <div class="flex flex-wrap items-center gap-1.5">
                            <button type="button" class=NUT_PHU disabled=khong on:click=move |_| { nhan.dispatch((chon.get_untracked(), !da_nhan.get_untracked())); }>
                                {move || if da_nhan.get() { "Báo lại" } else { "Chấp nhận" }}
                            </button>
                            <Show when=move || !da_nhan.get()>
                                <button type="button" class=NUT_CHINH data-testid="nut-doi-theo-ds" disabled=khong on:click=move |_| hoi.set(true)>
                                    {move || match chon.with(|c| c.len()) { 0 => "Đổi theo Danh sách".to_string(), n => format!("Đổi {n} dòng theo Danh sách") }}
                                </button>
                            </Show>
                        </div>
                    </Show>
                </div>
                {move || match cu.get() {
                    None => view! { <TableSkeleton /> }.into_any(),
                    Some(Err(m)) => view! { <ErrorNotice title="Không so được tên thiết bị." message=m /> }.into_any(),
                    Some(Ok(t)) if t.dong.is_empty() => view! { <p class="m-0 py-3 text-center text-sm text-ui-muted">{if da_nhan.get_untracked() { "Chưa chấp nhận dòng nào." } else { "Tên, ID ở mọi nơi đều giống Danh sách thiết bị." }}</p> }.into_any(),
                    Some(Ok(t)) => {
                        let tong = if da_nhan.get_untracked() { t.nhan } else { t.cho };
                        let het: Vec<KhoaKhac> = t.dong.iter().map(|d| d.khoa.clone()).collect();
                        let n = het.len();
                        view! {
                            <Show when=move || admin.get()>
                                <label class="flex w-fit cursor-pointer items-center gap-1.5 text-[0.8125rem]">
                                    <input type="checkbox" data-testid="chon-het" prop:checked=move || chon.with(|c| c.len()) == n on:change={ let het = het.clone(); move |ev| chon.set(if event_target_checked(&ev) { het.clone() } else { vec![] }) } />
                                    "Chọn cả trang"
                                </label>
                            </Show>
                            <div class="bang-cuon overflow-x-auto"><table class=BANG data-testid="bang-khac-ten">
                                {dau_bang(&["", "Sẽ áp dụng (Danh sách thiết bị)", "Nơi khác đang ghi", "Ở đâu"])}
                                <tbody>{t.dong.into_iter().map(|d| {
                                    let nhan_o = format!("Chọn {}", d.ma);
                                    let khac_id = !d.khoa.ma_khac.is_empty();
                                    let (k1, k2) = (d.khoa.clone(), d.khoa.clone());
                                    let (tb, ten_khac) = (d.khoa.thiet_bi.clone(), d.ten_khac.clone());
                                    // Đã tick: bên này là tên, ID sẽ áp dụng, bên kia bị thay
                                    let tick = Memo::new(move |_| chon.with(|c| c.contains(&k1)));
                                    view! { <tr>
                                        <td class=TD><Show when=move || admin.get()><input type="checkbox" aria-label=nhan_o.clone() prop:checked=move || tick.get()
                                            on:change={ let k = k2.clone(); move |ev| { let co = event_target_checked(&ev); chon.update(|c| { c.retain(|x| *x != k); if co { c.push(k.clone()); } }) } } /></Show></td>
                                        <td class=move || format!("{TD} {}", if tick.get() { "bg-ui-count-1-bg" } else { "" })>
                                            <div class="font-mono">{d.ma.clone()}</div><div class="font-semibold">{d.ten.clone()}</div>
                                            <Show when=move || tick.get()><span class=format!("{NHAN} {XANH}")>"Sẽ áp dụng"</span></Show>
                                        </td>
                                        <td class=TD>
                                            <div class=move || if tick.get() { "text-ui-muted line-through" } else { "" }>
                                                {khac_id.then(|| view! { <div class="font-mono">{d.khoa.ma_khac.clone()}</div> })}
                                                <div class=if khac_id { "" } else { "font-semibold" }>{d.ten_khac.clone()}</div>
                                            </div>
                                            {if khac_id { view! { <span class=format!("{NHAN} {DO}")>"ID không có trong Danh sách"</span> }.into_any() } else { view! {
                                                <Show when=move || !tick.get()><button type="button" class=NUT_PHU disabled=move || ban.get() on:click={ let v = (tb.clone(), ten_khac.clone()); move |_| { lay.dispatch(v.clone()); } }>"Lấy tên này"</button></Show>
                                            }.into_any() }}
                                        </td>
                                        <td class=TD>{d.noi.iter().map(|(n, s)| view! { <div>{format!("{n}: {s}")}</div> }).collect_view()}</td>
                                    </tr> }
                                }).collect_view()}</tbody>
                            </table></div>
                            <PhanTrang trang=trang.get_untracked() as i64 tong=tong.div_ceil(MOI_TRANG) as i64 on_toi=Callback::new(move |t: i64| trang.set(t.max(1) as usize)) />
                        }.into_any()
                    }
                }}
                <CacLan moi=moi admin=admin xong=xong />
            </Show>
            {move || hoi.get().then(|| view! {
                <Hoi tieu_de="Đổi theo Danh sách thiết bị?" nut="Đổi" on_close=Callback::new(move |_| hoi.set(false)) on_ok=Callback::new(move |_| { hoi.set(false); doi.dispatch(chon.get_untracked()); })>
                    <p class="m-0 text-sm">{format!("{} dòng đã chọn lấy đúng ID, tên trong Danh sách thiết bị ở mọi nơi đang ghi khác. Google Sheet đổi theo. Trả lại được ở phần Các lần đổi.", chon.with_untracked(|c| c.len()))}</p>
                </Hoi>
            })}
        </section>
    }
}

#[component]
fn CacLan(moi: RwSignal<u32>, admin: Signal<bool>, xong: Callback<Result<KetQua, ServerFnError>, bool>) -> impl IntoView {
    let mo = RwSignal::new(false);
    let ds = LocalResource::new(move || { moi.track(); tool_dm_khac_lan() });
    let hoi = RwSignal::new(None::<LanKhac>);
    let tra = Action::new(move |id: &String| { let f = tool_dm_khac_tra_lai(id.clone()); async move { xong.run(f.await); } });
    view! {
        <div class="flex items-center gap-2 border-t border-ui-line-soft pt-2" data-testid="cac-lan-khac-ten"><h3 class="m-0 text-sm font-semibold">"Các lần đổi"</h3><NutAnHien mo=mo /></div>
        <Show when=move || mo.get()>
            {move || match ds.get() {
                None => view! { <TableSkeleton /> }.into_any(),
                Some(Err(e)) => view! { <ErrorNotice title="Không tải được các lần đổi." message=err_text(&e) /> }.into_any(),
                Some(Ok(v)) if v.is_empty() => view! { <p class="m-0 text-[0.8125rem] text-ui-muted">"Chưa đổi lần nào."</p> }.into_any(),
                Some(Ok(v)) => view! {
                    <div class="bang-cuon overflow-x-auto"><table class=BANG>
                        {dau_bang(&["Lúc", "Người đổi", "Đã đổi", "", ""])}
                        <tbody>{v.into_iter().map(|l| {
                            let (l2, da) = (l.clone(), l.da_tra_lai);
                            view! { <tr>
                                <td class=format!("{TD} whitespace-nowrap")>{l.luc}</td><td class=TD>{l.nguoi}</td>
                                <td class=TD><details><summary class="cursor-pointer">{format!("{} chỗ", l.so)}</summary>{l.ke.into_iter().map(|k| view! { <div class="text-xs text-ui-muted">{k}</div> }).collect_view()}</details></td>
                                <td class=TD><span class=format!("{NHAN} {}", if da { XAM } else { XANH })>{if da { "Đã trả lại" } else { "Xong" }}</span></td>
                                <td class=format!("{TD} text-right")><Show when=move || !da && admin.get()>{ let l = l2.clone(); view! { <button type="button" class=NUT_PHU disabled=move || tra.pending().get() on:click=move |_| hoi.set(Some(l.clone()))>"Trả lại như cũ"</button> } }</Show></td>
                            </tr> }
                        }).collect_view()}</tbody>
                    </table></div>
                }.into_any(),
            }}
        </Show>
        {move || hoi.get().map(|l| { let id = l.id.clone(); view! {
            <Hoi tieu_de="Trả lại như cũ?" nut="Trả lại" on_close=Callback::new(move |_| hoi.set(None)) on_ok=Callback::new(move |_| { hoi.set(None); tra.dispatch(id.clone()); })>
                <p class="m-0 text-sm">{format!("{} chỗ đổi lúc {} quay về như trước. Chỗ đã sửa tiếp sau đó thì giữ nguyên.", l.so, l.luc)}</p>
            </Hoi>
        } })}
    }
}
