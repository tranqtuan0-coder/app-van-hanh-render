//! Nhập, xuất, chuyển kho (`/vat-tu/nhap-xuat`).

use leptos::prelude::*;

use super::chi_tiet::BangPhieu;
use super::chung::*;
use super::form_phieu::{FormPhieu, MoPhieu};
use crate::components::anh::HangGuiAnh;
use crate::components::format::fmt_int;
use crate::components::ui::{err_text, errors_visible, giu_loc, loc_dau, use_period_query, ExportButtons, LoadError, NutAnHien, PeriodSelect, PhanTrang, CHON};
use crate::state::{FeaturesContext, UserContext};
use crate::vat_tu::api::*;

#[component]
pub fn NhapXuatPage() -> impl IntoView {
    let user = expect_context::<UserContext>();
    let features = expect_context::<FeaturesContext>();
    let hang = expect_context::<HangGuiAnh>();
    let ky = use_period_query();
    let o = |k| RwSignal::new(loc_dau(k));
    let (viec, kho, tim) = (o("viec"), o("kho"), o("tim"));
    let go = RwSignal::new(tim.get_untracked());
    let trang = RwSignal::new(1i64);
    // Bấm vào vật tư rồi Quay lại: bảng đang mở vẫn mở
    let mo = RwSignal::new(!loc_dau("mo").is_empty());
    giu_loc(vec![("mo", Signal::derive(move || if mo.get() { "1".to_string() } else { String::new() })), ("viec", viec.into()), ("kho", kho.into()), ("tim", tim.into())]);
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
    // Đổi kỳ thì về trang đầu
    Effect::new(move |truoc: Option<_>| {
        let k = ky.get();
        if truoc.is_some_and(|t| t != k) {
            trang.set(1);
        }
        k
    });
    let loc = Memo::new(move |_| {
        let k = ky.get();
        LocPhieu { ky: k.ky.map(|k| k.param()), nam: k.nam, viec: viec.get(), kho: kho.get(), tim: tim.get(), trang: trang.get() }
    });
    let moi = RwSignal::new(0u32);
    let data = Resource::new(move || (loc.get(), moi.get(), hang.theo_doi()), |(l, ..)| vattu_phieu(l));
    let xuat = Signal::derive(move || {
        let l = loc.get();
        let ma = crate::components::anh::nen::tham_so;
        let mut s = format!("bang=phieu&viec={}&kho={}&tim={}", ma(&l.viec), ma(&l.kho), ma(&l.tim));
        if let Some(k) = l.ky {
            s.push_str(&format!("&ky={k}"));
        }
        if let Some(n) = l.nam {
            s.push_str(&format!("&nam={n}"));
        }
        s
    });
    let phieu = RwSignal::new(None::<MoPhieu>);
    let xoa = RwSignal::new(None::<Phieu>);
    let tai_lai = move || moi.update(|n| *n += 1);
    let nut = move |v: &'static str, ten: &'static str, lop: &'static str| view! { <button type="button" class=lop on:click=move |_| phieu.set(Some(MoPhieu { viec: v, vat_tu: None, kho: kho.get_untracked(), sua: None }))>{ten}</button> };
    view! {
        <div class="flex flex-col gap-3 px-1 pt-2 text-ui-ink md:gap-4 md:px-0 md:pt-3.5">
            <div class="dau-co-dinh flex flex-col gap-3 md:gap-4">
            <header class="flex flex-wrap items-center gap-2 md:gap-3">
                <h1 class="m-0 mr-auto text-2xl font-bold md:text-[1.75rem]">{crate::giao_dien::ten_muc("/vat-tu/nhap-xuat", "Nhập, xuất")}</h1>
                <ExportButtons query=xuat feature="vattu.export" path="/vat-tu/xuat" />
                <Suspense fallback=|| ()>
                    {move || Suspend::new(async move {
                        co_quyen(features, &["vattu.phieu_ghi", "vattu.view"]).await.then(|| view! { {nut("CHUYEN", "Chuyển kho", NUT_PHU)}{nut("NHAP", "+ Nhập", NUT_CHINH)}{nut("XUAT", "+ Xuất", NUT_CHINH)} })
                    })}
                </Suspense>
            </header>
            <div class="flex flex-col gap-2 md:flex-row md:flex-wrap md:items-center">
                <PeriodSelect app="vattu" compact=true />
                <div class="grid grid-cols-2 gap-2 md:contents">
                    <input type="search" class="col-span-2 h-9 min-w-0 rounded-lg border border-ui-line-strong bg-ui-surface px-3 text-[0.8125rem] text-ui-ink md:w-64" aria-label="Tìm" placeholder="Tìm vật tư, dùng cho" prop:value=move || go.get() on:input=move |e| go.set(event_target_value(&e)) />
                    <Transition fallback=|| ()>
                        {move || Suspend::new(async move {
                            // Bộ lọc có điều kiện (chốt 17/12/2026): chỉ hiện giá trị còn dữ liệu theo các ô kia
                            let c = data.await.map(|t| t.con).unwrap_or_default();
                            let (viec_dang, kho_dang) = (viec.get_untracked(), kho.get_untracked());
                            let mut ds = c.kho;
                            if !kho_dang.is_empty() && !ds.iter().any(|k| k.0 == kho_dang) {
                                let ten = vattu_lua_chon().await.unwrap_or_default().kho.into_iter().find(|k| k.id == kho_dang).map_or("Kho đang chọn".into(), |k| k.ten);
                                ds.push((kho_dang, ten));
                            }
                            let ds_viec = [("NHAP", "Nhập"), ("XUAT", "Xuất"), ("CHUYEN", "Chuyển kho"), ("KIEM", "Kiểm kê")].into_iter().filter(|(k, _)| viec_dang == *k || c.viec.iter().any(|v| v == k)).collect::<Vec<_>>();
                            view! {
                                <select class=format!("{CHON} max-md:w-full max-md:max-w-none") aria-label="Việc" on:change=move |e| { viec.set(event_target_value(&e)); trang.set(1); }>
                                    <option value="" selected=move || viec.with(|v| v.is_empty())>"Mọi việc"</option>
                                    {ds_viec.into_iter().map(|(k, t)| view! { <option value=k selected=move || viec.with(|v| v == k)>{t}</option> }).collect_view()}
                                </select>
                                <select class=format!("{CHON} max-md:w-full max-md:max-w-none") aria-label="Kho" on:change=move |e| { kho.set(event_target_value(&e)); trang.set(1); }>
                                    <option value="" selected=move || kho.with(|v| v.is_empty())>"Mọi kho"</option>
                                    {ds.into_iter().map(|(id, ten)| { let i = id.clone(); view! { <option value=id selected=move || kho.with(|v| *v == i)>{ten}</option> } }).collect_view()}
                                </select>
                            }
                        })}
                    </Transition>
                </div>
            </div>
            </div>
            <Transition fallback=|| view! { <div class="h-[16rem] rounded-xl border border-ui-line bg-ui-surface" aria-busy="true"></div> }>
                {move || Suspend::new(async move {
                    let sua = co_quyen(features, &["vattu.sua"]).await;
                    match data.await {
                        Ok(t) if t.tong == 0 => view! { <p class=TRONG>{format!("{} chưa có lượt nào", t.ky)}</p> }.into_any(),
                        Ok(t) => {
                            let ds = StoredValue::new(t.dong);
                            view! {
                                <section class="rounded-xl border border-ui-line bg-ui-surface">
                                    <div class="flex items-center justify-between gap-2 px-4 py-2 text-sm"><span class="font-semibold">{format!("{} · {} lượt", t.ky, fmt_int(t.tong))}</span><NutAnHien mo/></div>
                                    {move || mo.get().then(|| view! { <BangPhieu ds=ds.get_value() co_ten=true on_sua=Callback::new(move |p| phieu.set(Some(MoPhieu::sua(p)))) on_xoa=sua.then(|| Callback::new(move |p| xoa.set(Some(p)))) /> })}
                                </section>
                                {move || mo.get().then(|| view! { <PhanTrang trang=t.trang tong=t.so_trang on_toi=Callback::new(move |n| trang.set(n)) /> })}
                            }
                            .into_any()
                        }
                        Err(e) => {
                            let show = errors_visible(user).await;
                            view! { <LoadError show=show title="Không tải được số liệu." message=err_text(&e) /> }.into_any()
                        }
                    }
                })}
            </Transition>
            {move || phieu.get().map(|m| view! { <FormPhieu mo=m on_dong=Callback::new(move |_| phieu.set(None)) on_xong=Callback::new(move |_| { phieu.set(None); mo.set(true); tai_lai(); }) /> })}
            {move || xoa.get().map(|p| view! { <XoaPhieu p on_dong=Callback::new(move |_| xoa.set(None)) on_xong=Callback::new(move |_| { xoa.set(None); tai_lai(); }) /> })}
        </div>
    }
}
