//! Danh sách vật tư (`/vat-tu`).

use leptos::prelude::*;
use leptos_router::components::A;
use leptos_router::hooks::use_navigate;

use super::cach_tinh::CachTinh;
use super::chung::*;
use super::form_phieu::{FormPhieu, MoPhieu};
use super::form_vat_tu::FormVatTu;
use super::sheet_kho::{CacKho, TuSheet};
use crate::components::anh::{AnhDong, AnhMuc, HangGuiAnh, KhungXemNhanh, XemNhanh, ANH_KIN_O, TD_ANH};
use crate::components::format::fmt_int;
use crate::components::ui::{err_text, errors_visible, giu_loc, loc_dau, ExportButtons, LoadError, NutAnHien, PhanTrang, TheoQuyen, CHON};
use crate::state::{FeaturesContext, UserContext};
use crate::vat_tu::api::*;
use crate::vat_tu::logic::{viet_so, Muc};

#[component]
pub fn DanhSachPage() -> impl IntoView {
    let user = expect_context::<UserContext>();
    let features = expect_context::<FeaturesContext>();
    let hang = expect_context::<HangGuiAnh>();
    let o = |k| RwSignal::new(loc_dau(k));
    let (tim, loai, nhom, kho, muc) = (o("tim"), o("loai"), o("nhom"), o("kho"), o("muc"));
    let trang = RwSignal::new(loc_dau("trang").parse::<usize>().unwrap_or(1));
    let go = RwSignal::new(tim.get_untracked());
    // Mở trang thì thu gọn; lọc sẵn từ địa chỉ hoặc bấm Quay lại từ trang chi tiết thì bảng đang mở vẫn mở
    let mo = RwSignal::new(!loc_dau("mo").is_empty() || [tim, loai, nhom, kho, muc].iter().any(|s| s.with_untracked(|v| !v.is_empty())) || trang.get_untracked() > 1);
    giu_loc(vec![
        ("mo", Signal::derive(move || if mo.get() { "1".to_string() } else { String::new() })),
        ("tim", tim.into()),
        ("loai", loai.into()),
        ("nhom", nhom.into()),
        ("kho", kho.into()),
        ("muc", muc.into()),
        ("trang", Signal::derive(move || if trang.get() > 1 { trang.get().to_string() } else { String::new() })),
    ]);
    // Đợi gõ xong mới tìm
    Effect::new(move |_| {
        let v = go.get();
        if let Ok(h) = set_timeout_with_handle(
            move || {
                if tim.try_get_untracked().is_some_and(|t| t != v) {
                    tim.set(v);
                    trang.set(1);
                }
            },
            std::time::Duration::from_millis(300),
        ) {
            on_cleanup(move || h.clear());
        }
    });
    let moi = RwSignal::new(0u32);
    let loc = Memo::new(move |_| Loc { tim: tim.get(), loai: loai.get(), nhom: nhom.get(), kho: kho.get(), muc: muc.get(), trang: trang.get() });
    let data = Resource::new(move || (loc.get(), moi.get(), hang.theo_doi()), |(l, ..)| vattu_danh_sach(l));
    let phieu = RwSignal::new(None::<MoPhieu>);
    let them = RwSignal::new(None::<bool>);
    let (mo_kho, mo_sheet, mo_cach) = ( RwSignal::new(false), RwSignal::new(false), RwSignal::new(false));
    let tai_lai = Callback::new(move |_: ()| moi.update(|n| *n += 1));
    let xuat = Signal::derive(move || {
        let l = loc.get();
        let ma = crate::components::anh::nen::tham_so;
        format!("bang=danh-sach&tim={}&loai={}&nhom={}&kho={}&muc={}", ma(&l.tim), ma(&l.loai), ma(&l.nhom), ma(&l.kho), ma(&l.muc))
    });
    // Người dùng tìm hoặc lọc là muốn xem bảng
    Effect::new(move |truoc: Option<Loc>| {
        let l = loc.get();
        if truoc.is_some_and(|t| t != l) {
            mo.set(true);
        }
        l
    });
    let xem = XemNhanh::new();
    let navigate = StoredValue::new(use_navigate());
    let chon = move |nhan: &'static str, v: RwSignal<String>, ds: Vec<(String, String)>| {
        // Đang chọn mà không còn dữ liệu thì vẫn hiện để bỏ chọn được
        let dang = v.get_untracked();
        let ds = if dang.is_empty() || ds.iter().any(|d| d.0 == dang) { ds } else { ds.into_iter().chain([(dang.clone(), dang)]).collect() };
        view! {
            <select class=format!("{CHON} max-md:max-w-none max-md:w-full") aria-label=nhan on:change=move |e| { v.set(event_target_value(&e)); trang.set(1); }>
                <option value="" selected=move || v.with(|v| v.is_empty())>{nhan}</option>
                {ds.into_iter().map(|(k, t)| { let k2 = k.clone(); view! { <option value=k selected=move || v.with(|v| *v == k2)>{t}</option> } }).collect_view()}
            </select>
        }
    };
    let co_dinh = |ds: &[(&str, &str)]| ds.iter().map(|(k, t)| (k.to_string(), t.to_string())).collect::<Vec<_>>();
    let ds_loai = StoredValue::new(co_dinh(&LOAI));
    let ds_muc = Muc::ALL.iter().map(|m| (m.ma(), m.ten())).chain([("lech", "Kiểm kê lệch")]).map(|(k, t)| (k.to_string(), t.to_string())).collect::<Vec<_>>();
    let ds_muc = StoredValue::new(ds_muc);
    view! {
        <div class="flex flex-col gap-3 px-1 pt-2 text-ui-ink md:gap-4 md:px-0 md:pt-3.5">
            <div class="dau-co-dinh flex flex-col gap-3 md:gap-4">
            <header class="flex flex-wrap items-center gap-2 md:gap-3">
                <h1 class="m-0 mr-auto text-2xl font-bold md:text-[1.75rem]">{crate::giao_dien::ten_muc("/vat-tu", "Danh sách vật tư")}</h1>
                <ExportButtons query=xuat feature="vattu.export" path="/vat-tu/xuat" />
                <TheoQuyen feature="tool.qr"><A href="/tool/ma-qr" attr:class=format!("{NUT_PHU} hidden items-center no-underline md:inline-flex")>"In tem QR"</A></TheoQuyen>
                <TheoQuyen feature="vattu.doc_sheet"><button type="button" class=NUT_PHU data-testid="tu-sheet" on:click=move |_| mo_sheet.set(true)>"Từ Google Sheet, Excel"</button></TheoQuyen>
                <TheoQuyen feature="vattu.sua">
                    <button type="button" class=NUT_PHU data-testid="nut-cach" on:click=move |_| mo_cach.set(true)>"Cách tính tồn"</button>
                    <button type="button" class=NUT_PHU data-testid="cac-kho" on:click=move |_| mo_kho.set(true)>"Kho"</button>
                </TheoQuyen>
                <Suspense fallback=|| ()>
                    {move || Suspend::new(async move {
                        let du = co_quyen(features, &["vattu.sua"]).await;
                        (du || co_quyen(features, &["vattu.them"]).await).then(|| view! { <button type="button" class=NUT_CHINH data-testid="them-vat-tu" on:click=move |_| them.set(Some(du))>"+ Thêm vật tư"</button> })
                    })}
                </Suspense>
            </header>
            <div class="grid grid-cols-2 gap-2 md:flex md:flex-wrap md:items-center">
                <input type="search" class="col-span-2 h-9 min-w-0 rounded-lg border border-ui-line-strong bg-ui-surface px-3 text-[0.8125rem] text-ui-ink md:w-72" aria-label="Tìm" placeholder="Tìm mã, tên, quy cách" prop:value=move || go.get() on:input=move |e| go.set(event_target_value(&e)) />
                <Transition fallback=|| ()>
                    {move || Suspend::new(async move {
                        // Bộ lọc có điều kiện (chốt 17/12/2026): chỉ hiện giá trị còn dữ liệu theo các ô kia
                        let c = data.await.map(|t| t.con).unwrap_or_default();
                        let con = |tat_ca: StoredValue<Vec<(String, String)>>, co: &[String], dang: RwSignal<String>| tat_ca.with_value(|d| d.iter().filter(|x| co.contains(&x.0) || dang.with_untracked(|v| *v == x.0)).cloned().collect::<Vec<_>>());
                        view! {
                            {chon("Mọi loại", loai, con(ds_loai, &c.loai, loai))}
                            {chon("Mọi tình trạng", muc, con(ds_muc, &c.muc, muc))}
                            {chon(crate::giao_dien::tat_ca(crate::giao_dien::NHOM_VAT_TU, "Mọi nhóm"), nhom, c.nhom.into_iter().map(|n| (n.clone(), n)).collect())}
                            {chon("Mọi kho", kho, c.kho)}
                        }
                    })}
                </Transition>
            </div>
            </div>
            <Transition fallback=|| view! { <div class="h-[20rem] rounded-xl border border-ui-line bg-ui-surface" aria-busy="true"></div> }>
                {move || Suspend::new(async move {
                    let ghi = co_quyen(features, &["vattu.phieu_ghi"]).await;
                    match data.await {
                        Ok(t) if t.dong.is_empty() => view! { <p class=TRONG>{if t.tat_ca == 0 { "Chưa có vật tư" } else { "Không tìm thấy vật tư" }}</p> }.into_any(),
                        Ok(t) => {
                            let dau = if t.so_trang > 1 { format!("{} vật tư · Trang {}/{}", fmt_int(t.tong as i64), t.trang, t.so_trang) } else { format!("{} vật tư", fmt_int(t.tong as i64)) };
                            let ds = StoredValue::new(t.dong);
                            let nut = move |v: &VatTu| {
                                let v = StoredValue::new(v.clone());
                                let kho_dau = move || { let k = kho.get_untracked(); if k.is_empty() { v.with_value(|v| if v.kho.len() == 1 { v.kho[0].kho_id.clone() } else { String::new() }) } else { k } };
                                let mot = move |viec: &'static str, ten: &'static str| view! { <button type="button" class=NUT_NHO on:click=move |e| { e.stop_propagation(); xem.ra(); phieu.set(Some(MoPhieu { viec, vat_tu: Some(v.get_value()), kho: kho_dau(), sua: None })); }>{ten}</button> };
                                ghi.then(|| view! { <span class="inline-flex gap-1.5">{mot("XUAT", "Xuất")}{mot("NHAP", "Nhập")}</span> })
                            };
                            let hang = move |v: VatTu| {
                                let href = format!("/vat-tu/{}", v.id);
                                let (di, anh) = (href.clone(), StoredValue::new(v.anh.as_ref().map(|a| (anh_url(a), v.ten.clone()))));
                                view! {
                                    <tr class="cursor-pointer border-t border-ui-line-soft hover:bg-ui-chip-soft" on:click=move |_| { xem.ra(); navigate.with_value(|n| n(&di, Default::default())) }
                                        on:mouseenter=move |e| xem.vao(anh, &e) on:mousemove=move |e| xem.di(&e) on:mouseleave=move |_| xem.ra()>
                                        <td class=TD_ANH>{hinh(&v, xem, ANH_KIN_O)}</td>
                                        <td class=format!("{O_BANG} whitespace-nowrap")><a href=href class="font-semibold text-ui-accent no-underline" on:click=|e| e.stop_propagation()>{v.ma.clone()}</a></td>
                                        <td class=O_BANG>{v.ten.clone()}</td>
                                        <td class=O_BANG>{v.quy_cach.clone()}</td>
                                        <td class=O_BANG>{v.nhom.clone()}</td>
                                        <td class=format!("{O_BANG} whitespace-nowrap")>{v.dvt.clone()}</td>
                                        <td class=format!("{O_BANG} text-right font-bold tabular-nums")>{v.con.map(viet_so)}</td>
                                        <td class=format!("{O_BANG} text-right tabular-nums")>{v.toi_thieu.map(viet_so)}</td>
                                        <td class=O_BANG><span class="inline-flex flex-wrap gap-1">{nhan_muc(v.con, v.toi_thieu)}{nhan_lech(&v)}</span></td>
                                        <td class="whitespace-nowrap px-2.5 py-1.5 text-right">{nut(&v)}</td>
                                    </tr>
                                }
                            };
                            let the = move |v: VatTu| {
                                let phu = [v.quy_cach.clone(), v.nhom.clone()].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(" · ");
                                let con = format!("Còn {} {}", so_con(v.con), if v.con.is_some() { v.dvt.as_str() } else { "" });
                                let (href, anh, nut) = (format!("/vat-tu/{}", v.id), hinh(&v, xem, "relative min-h-14 w-20 self-stretch"), nut(&v));
                                let (ten, ma) = (v.ten.clone(), v.ma.clone());
                                view! {
                                    <article class="the-noi flex flex-col gap-2 rounded-xl border border-ui-line bg-ui-surface px-3 py-3">
                                        <div class="flex gap-3">
                                        {anh}
                                        <A href=href attr:class="min-w-0 flex-1 text-ui-ink no-underline">
                                                <b class="block text-[0.9375rem] [overflow-wrap:anywhere]">{ten}</b>
                                                <span class="block text-xs text-ui-muted [overflow-wrap:anywhere]">{ma}{(!phu.is_empty()).then(|| format!(" · {phu}"))}</span>
                                        </A>
                                        </div>
                                        <div class="flex items-center gap-2 text-sm">{nhan_muc(v.con, v.toi_thieu)}{nhan_lech(&v)}{v.con.is_some().then_some(view! { <b>{con}</b> })}<span class="ml-auto">{nut}</span></div>
                                    </article>
                                }
                            };
                            view! {
                                <div class="flex items-center justify-between gap-2 rounded-xl border border-ui-line bg-ui-surface px-4 py-2 text-sm"><span class="font-semibold">{dau}</span><NutAnHien mo/></div>
                                {move || mo.get().then(|| view! {
                                    <div class="bang-cuon hidden rounded-xl border border-ui-line bg-ui-surface px-1.5 pb-1.5 md:block" tabindex="0" role="region" aria-label="Bảng vật tư">
                                        <table class="w-full min-w-[62rem] border-collapse text-[0.8125rem]">
                                            <thead class="text-xs text-ui-muted"><tr>
                                                {[("Ảnh", ""), (crate::giao_dien::cot_vt("ID HANG", "Mã"), ""), (crate::giao_dien::cot_vt("TÊN VẬT TƯ", "Tên vật tư"), "w-[24%]"), (crate::giao_dien::cot_vt("QUY CÁCH", "Quy cách"), "w-[20%]"), (crate::giao_dien::ten_cot(crate::giao_dien::NHOM_VAT_TU, "Nhóm"), ""), (crate::giao_dien::cot_vt("DVT", "ĐVT"), ""), ("Còn", "text-right"), ("Tối thiểu", "text-right"), ("Tình trạng", ""), ("", "")].map(|(t, c)| view! { <th scope="col" class=format!("{DAU_COT} whitespace-nowrap {c}")>{t}</th> }).collect_view()}
                                            </tr></thead>
                                            <tbody>{ds.get_value().into_iter().map(hang).collect_view()}</tbody>
                                        </table>
                                    </div>
                                    <div class="flex flex-col gap-2.5 md:hidden">{ds.get_value().into_iter().map(the).collect_view()}</div>
                                    <PhanTrang trang=t.trang as i64 tong=t.so_trang as i64 on_toi=Callback::new(move |n: i64| trang.set(n.max(1) as usize)) />
                                })}
                            }
                            .into_any()
                        }
                        Err(e) => {
                            let show = errors_visible(user).await;
                            view! { <LoadError show=show title="Không tải được danh sách." message=err_text(&e) /> }.into_any()
                        }
                    }
                })}
            </Transition>
            <KhungXemNhanh xem />
            {move || phieu.get().map(|m| view! { <FormPhieu mo=m on_dong=Callback::new(move |_| phieu.set(None)) on_xong=Callback::new(move |_| { phieu.set(None); tai_lai.run(()); }) /> })}
            {move || them.get().map(|du| view! { <FormVatTu sua=None du on_dong=Callback::new(move |_| them.set(None)) on_xong=Callback::new(move |_| { them.set(None); tai_lai.run(()); }) /> })}
            {move || mo_cach.get().then(|| view! { <CachTinh on_dong=Callback::new(move |_| mo_cach.set(false)) on_doi=tai_lai /> })}
            {move || mo_kho.get().then(|| view! { <CacKho on_dong=Callback::new(move |_| mo_kho.set(false)) on_doi=tai_lai /> })}
            {move || mo_sheet.get().then(|| view! { <TuSheet on_dong=Callback::new(move |_| mo_sheet.set(false)) on_doi=tai_lai /> })}
        </div>
    }
}

/// Ảnh của vật tư, cao bằng dòng; chưa có ảnh thì ô xám.
pub fn hinh(v: &VatTu, xem: XemNhanh, lop: &'static str) -> AnyView {
    match &v.anh {
        Some(a) => view! { <AnhDong anh=vec![AnhMuc { url: anh_url(a), ten: v.ten.clone(), nhan: None }] xem lop /> }.into_any(),
        None => view! { <span class=format!("{lop} block shrink-0 rounded-lg bg-ui-chip-soft") aria-hidden="true"></span> }.into_any(),
    }
}
