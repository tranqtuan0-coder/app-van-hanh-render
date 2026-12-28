//! Chi tiết một vật tư (`/vat-tu/<id>`): ảnh, thông tin, số còn từng kho, lịch sử.

use leptos::prelude::*;
use leptos_router::components::A;
use leptos_router::hooks::{use_navigate, use_params_map};

use super::chung::*;
use super::form_phieu::{FormPhieu, MoPhieu};
use super::form_vat_tu::FormVatTu;
use crate::components::anh::{AnhMuc, DaiAnh, HangGuiAnh};
use crate::components::format::fmt_int;
use crate::components::toast::Toasts;
use crate::components::ui::{err_text, errors_visible, LoadError, NutAnHien, SectionCard};
use crate::state::{FeaturesContext, UserContext};
use crate::vat_tu::api::*;
use crate::vat_tu::logic::viet_so;

#[derive(Clone)]
enum Mo {
    Phieu(MoPhieu),
    Sua(VatTu, bool),
    Xoa(ChiTiet),
    XoaPhieu(Phieu),
}

#[component]
pub fn ChiTietPage() -> impl IntoView {
    let user = expect_context::<UserContext>();
    let features = expect_context::<FeaturesContext>();
    let hang = expect_context::<HangGuiAnh>();
    let params = use_params_map();
    let id = Memo::new(move |_| params.with(|p| p.get("id").unwrap_or_default()));
    let moi = RwSignal::new(0u32);
    let data = Resource::new(move || (id.get(), moi.get(), hang.theo_doi()), |(id, ..)| vattu_chi_tiet(id));
    let mo = RwSignal::new(None::<Mo>);
    let mo_ls = RwSignal::new(false);
    let dong = Callback::new(move |_: ()| mo.set(None));
    let xong = Callback::new(move |_: ()| {
        mo.set(None);
        moi.update(|n| *n += 1);
    });
    view! {
        <div class="flex flex-col gap-3 px-1 pt-2 text-ui-ink md:gap-4 md:px-0 md:pt-3.5">
            <A href="/vat-tu" attr:class="text-sm font-semibold text-ui-accent no-underline">"‹ Danh sách vật tư"</A>
            <Transition fallback=|| view! { <div class="h-[20rem] rounded-xl border border-ui-line bg-ui-surface" aria-busy="true"></div> }>
                {move || Suspend::new(async move {
                    let (ghi, kiem, sua) = (co_quyen(features, &["vattu.phieu_ghi"]).await, co_quyen(features, &["vattu.kiem_ghi"]).await, co_quyen(features, &["vattu.sua"]).await);
                    match data.await {
                        Ok(Some(c)) => than(c, ghi, kiem, sua, mo, mo_ls).into_any(),
                        Ok(None) => view! { <p class=TRONG>"Không tìm thấy vật tư này"</p> }.into_any(),
                        Err(e) => {
                            let show = errors_visible(user).await;
                            view! { <LoadError show=show title="Không tải được vật tư." message=err_text(&e) /> }.into_any()
                        }
                    }
                })}
            </Transition>
            {move || mo.get().map(|m| match m {
                Mo::Phieu(m) => view! { <FormPhieu mo=m on_dong=dong on_xong=xong /> }.into_any(),
                Mo::Sua(v, du) => view! { <FormVatTu sua=Some(v) du on_dong=dong on_xong=Callback::new(move |_| xong.run(())) /> }.into_any(),
                Mo::Xoa(c) => view! { <XoaVatTu c on_dong=dong /> }.into_any(),
                Mo::XoaPhieu(p) => view! { <XoaPhieu p on_dong=dong on_xong=xong /> }.into_any(),
            })}
        </div>
    }
}

fn than(c: ChiTiet, ghi: bool, kiem: bool, sua: bool, mo: RwSignal<Option<Mo>>, mo_ls: RwSignal<bool>) -> impl IntoView {
    let v = c.vat_tu.clone();
    let sv = StoredValue::new(c.clone());
    let nut = move |viec: &'static str, ten: &'static str, lop: &'static str| {
        view! {
            <button type="button" class=lop on:click=move |_| mo.set(Some(Mo::Phieu(sv.with_value(|c| MoPhieu { viec, vat_tu: Some(c.vat_tu.clone()), kho: if c.vat_tu.kho.len() == 1 { c.vat_tu.kho[0].kho_id.clone() } else { String::new() }, sua: None }))))>{ten}</button>
        }
    };
    let thong_tin = [("Loại", ten_loai(&v.loai).to_string()), (crate::giao_dien::cot_vt("QUY CÁCH", "Quy cách"), v.quy_cach.clone()), (crate::giao_dien::cot_vt("NHÓM", "Nhóm"), v.nhom.clone()), (crate::giao_dien::cot_vt("DVT", "Đơn vị tính"), v.dvt.clone()), ("Mức tối thiểu", v.toi_thieu.map(viet_so).unwrap_or_default()), ("Cách tính tồn", ten_cach(&v.cach_dung).to_string()), (crate::giao_dien::cot_vt("GHI CHÚ", "Ghi chú"), v.ghi_chu.clone())];
    let con = match v.con {
        Some(n) => format!("Còn {} {}", viet_so(n), v.dvt).trim_end().to_string(),
        None => "Chưa kiểm kê".into(),
    };
    let anh = match &v.anh {
        Some(a) => view! { <DaiAnh anh=vec![AnhMuc { url: anh_url(a), ten: v.ten.clone(), nhan: None }] co="h-44 w-full" /> }.into_any(),
        None => view! { <div class="flex h-24 items-center justify-center rounded-lg bg-ui-chip-soft text-sm text-ui-muted md:h-44">"Chưa có ảnh"</div> }.into_any(),
    };
    let kho = v.kho.clone();
    let co_lech = kho.iter().any(|k| k.lech != 0.0);
    view! {
        <header class="flex flex-wrap items-center gap-2">
            <h1 class="m-0 mr-auto text-xl font-bold [overflow-wrap:anywhere] md:text-[1.75rem]">{format!("{} · {}", v.ma, v.ten)}</h1>
            {ghi.then(|| view! { {nut("NHAP", "+ Nhập", NUT_CHINH)}{nut("XUAT", "+ Xuất", NUT_CHINH)}{nut("CHUYEN", "Chuyển kho", NUT_PHU)} })}
            {kiem.then(|| nut("KIEM", "Kiểm kê", NUT_PHU))}
            {c.editable.then(|| view! { <button type="button" class=NUT_PHU data-testid="sua" on:click=move |_| mo.set(Some(Mo::Sua(sv.with_value(|c| c.vat_tu.clone()), sua)))>"Sửa"</button> })}
            {sua.then(|| view! { <button type="button" class=NUT_XOA data-testid="xoa" on:click=move |_| mo.set(Some(Mo::Xoa(sv.get_value())))>"Xóa"</button> })}
        </header>
        <div class="grid grid-cols-1 gap-3 md:grid-cols-[17rem_minmax(0,1fr)] md:items-start md:gap-4">
            <section class="rounded-xl border border-ui-line bg-ui-surface p-3.5 [&_button]:w-full">
                {anh}
                <dl class="m-0 mt-3 text-sm">{thong_tin.into_iter().filter(|(_, v)| !v.is_empty()).map(|(t, v)| view! { <div class="flex justify-between gap-3 border-t border-ui-line-soft py-1.5 first:border-t-0"><dt class="shrink-0 text-ui-muted">{t}</dt><dd class="m-0 text-right font-semibold [overflow-wrap:anywhere]">{v}</dd></div> }).collect_view()}</dl>
            </section>
            <div class="flex min-w-0 flex-col gap-3 md:gap-4">
                <section class="rounded-xl border border-ui-line bg-ui-surface px-4 py-3" data-testid="con">
                    <div class="flex items-center gap-2"><h2 class="m-0 text-base font-bold">{con}</h2>{nhan_muc(v.con, v.toi_thieu)}{nhan_lech(&v)}</div>
                    {(!kho.is_empty()).then(|| view! {
                        <table class="mt-2 w-full border-collapse text-sm">
                            <thead class="text-xs text-ui-muted"><tr>{["Kho", "Còn", "Kiểm kê gần nhất"].into_iter().chain(co_lech.then_some("Cần tìm lại")).map(|t| view! { <th scope="col" class="border-b border-ui-line py-2 pr-3 text-left font-semibold">{t}</th> }).collect_view()}</tr></thead>
                            <tbody>{kho.into_iter().map(|k| view! { <tr class="border-t border-ui-line-soft"><td class="py-2 pr-3 [overflow-wrap:anywhere]">{k.kho}</td><td class="py-2 pr-3 font-semibold tabular-nums">{viet_so(k.con)}</td><td class="py-2 text-ui-ink-2">{if k.kiem.is_empty() { "Chưa kiểm".to_string() } else { k.kiem }}</td>{co_lech.then(|| view! { <td class="py-2 font-semibold tabular-nums text-ui-late-ink">{(k.lech != 0.0).then(|| chu_lech(Some(0.0), k.lech))}</td> })}</tr> }).collect_view()}</tbody>
                        </table>
                    })}
                </section>
                <SectionCard title="Lịch sử" scope=format!("{} lượt", fmt_int(c.so_phieu)) action=view! { <NutAnHien mo=mo_ls/> }.into_any()>
                    {move || mo_ls.get().then(|| {
                        let (ls, tong) = sv.with_value(|c| (c.lich_su.clone(), c.so_phieu));
                        if ls.is_empty() {
                            return view! { <p class="m-0 p-5 text-center text-sm text-ui-muted">"Chưa có lượt nào"</p> }.into_any();
                        }
                        let n = ls.len() as i64;
                        view! {
                            <BangPhieu ds=ls co_ten=false on_sua=Callback::new(move |p| mo.set(Some(Mo::Phieu(MoPhieu::sua(p))))) on_xoa=sua.then(|| Callback::new(move |p| mo.set(Some(Mo::XoaPhieu(p))))) />
                            {(tong > n).then(|| view! { <p class="m-0 px-4 pb-3 text-xs text-ui-muted">{format!("Hiện {n} lượt gần nhất")}</p> })}
                        }.into_any()
                    })}
                </SectionCard>
            </div>
        </div>
    }
}

/// Các lần nhập, xuất, chuyển, kiểm. `co_ten`: có cột vật tư.
#[component]
pub fn BangPhieu(ds: Vec<Phieu>, co_ten: bool, on_sua: Callback<Phieu>, on_xoa: Option<Callback<Phieu>>) -> impl IntoView {
    let nut = move |p: &Phieu| {
        let (sua, p) = (p.editable, StoredValue::new(p.clone()));
        view! {
            <span class="inline-flex gap-1.5">
                {sua.then(|| view! { <button type="button" class=NUT_NHO aria-label="Sửa lượt này" on:click=move |_| on_sua.run(p.get_value())>"Sửa"</button> })}
                {on_xoa.map(|x| view! { <button type="button" class=NUT_NHO aria-label="Xóa lượt này" on:click=move |_| x.run(p.get_value())>"Xóa"</button> })}
            </span>
        }
    };
    let ten = |p: &Phieu| {
        let (href, ten) = (format!("/vat-tu/{}", p.vat_tu_id), p.ten.clone());
        view! { <A href=href attr:class="font-semibold text-ui-accent no-underline">{ten}</A> }
    };
    let anh = |p: &Phieu| (!p.anh.is_empty()).then(|| view! { <DaiAnh anh=anh_phieu(p) co="size-12" /> });
    let mut dau = vec!["Lúc", "Việc", "Số lượng", "Kho", "Dùng cho", "Ảnh", "Người làm", ""];
    if co_ten {
        dau.insert(2, crate::giao_dien::cot_vt("TÊN VẬT TƯ", "Vật tư"));
    }
    view! {
        <div class="hidden overflow-x-auto px-1.5 pb-1.5 md:block" tabindex="0" role="region" aria-label="Các lần nhập, xuất, kiểm kê">
            <table class="w-full min-w-[46rem] border-collapse text-[0.8125rem]">
                <thead class="text-xs text-ui-muted"><tr>{dau.into_iter().map(|t| view! { <th scope="col" class=format!("{DAU_COT} whitespace-nowrap")>{t}</th> }).collect_view()}</tr></thead>
                <tbody>{ds.iter().map(|p| view! {
                    <tr class="border-t border-ui-line-soft">
                        <td class="whitespace-nowrap px-2.5 py-2">{p.luc.clone()}</td>
                        <td class="px-2.5 py-2">{nhan_viec(&p.viec)}</td>
                        {co_ten.then(|| view! { <td class=O_BANG>{ten(p)}</td> })}
                        <td class="whitespace-nowrap px-2.5 py-2 font-semibold tabular-nums">{so_phieu(p)}</td>
                        <td class=O_BANG>{kho_phieu(p)}</td>
                        <td class=O_BANG>{noi_dung_phieu(p)}</td>
                        <td class="px-2.5 py-1.5">{anh(p)}</td>
                        <td class=O_BANG>{p.nguoi.clone()}</td>
                        <td class="px-2.5 py-1.5 text-right">{nut(p)}</td>
                    </tr>
                }).collect_view()}</tbody>
            </table>
        </div>
        <ul class="m-0 list-none p-0 md:hidden">{ds.iter().map(|p| view! {
            <li class="flex flex-col gap-1.5 border-t border-ui-line-soft px-4 py-3 text-sm first:border-t-0">
                <div class="flex items-center gap-2">{nhan_viec(&p.viec)}<b class="tabular-nums">{so_phieu(p)}</b><span class="ml-auto text-xs text-ui-muted">{p.luc.clone()}</span></div>
                {co_ten.then(|| ten(p))}
                <span class="text-ui-ink-2 [overflow-wrap:anywhere]">{[kho_phieu(p), noi_dung_phieu(p)].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(" · ")}</span>
                {anh(p)}
                <div class="flex items-center justify-between gap-2 text-xs text-ui-muted"><span>{p.nguoi.clone()}</span>{nut(p)}</div>
            </li>
        }).collect_view()}</ul>
    }
}

#[component]
fn XoaVatTu(c: ChiTiet, on_dong: Callback<()>) -> impl IntoView {
    let toasts = expect_context::<Toasts>();
    let navigate = use_navigate();
    let loi = RwSignal::new(None::<String>);
    let id = c.vat_tu.id.clone();
    let xoa = Action::new(move |_: &()| vattu_xoa(id.clone()));
    Effect::new(move |_| match xoa.value().get() {
        Some(Ok(r)) if r.ok => {
            toasts.push(true, r.message);
            navigate("/vat-tu", Default::default());
        }
        Some(Ok(r)) => loi.set(Some(r.message)),
        Some(Err(e)) => loi.set(Some(err_text(&e))),
        None => {}
    });
    let noi_dung = format!("Xóa {} · {}, cùng {} lượt nhập, xuất, kiểm kê và {} ảnh. Không lấy lại được.", c.vat_tu.ma, c.vat_tu.ten, fmt_int(c.so_phieu), fmt_int(c.so_anh));
    view! { <HoiXoa tieu_de="Xóa vật tư" noi_dung ban=xoa.pending() loi on_dong on_xoa=Callback::new(move |_| { loi.set(None); xoa.dispatch(()); }) /> }
}
