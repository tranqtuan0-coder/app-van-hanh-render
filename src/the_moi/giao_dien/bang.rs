//! Bảng dòng của thẻ, và các hộp mở từ bảng: xem chi tiết, sửa, xóa. Dùng ở Tổng quan và Danh sách.

use leptos::prelude::*;

use super::chung::*;
use super::form::FormDong;
use crate::components::anh::{AnhDong, DaiAnh, HangGuiAnh, KhungXemNhanh, XemNhanh, ANH_KIN_O, TD_ANH};
use crate::components::toast::Toasts;
use crate::components::ui::{err_text, Dialog, DialogActions};
use crate::the_moi::api::*;
use crate::the_tu_tao::{LoaiO, TheTuTao};

#[derive(Clone)]
enum Hop {
    Xem(Box<TheTuTao>, DongXem),
    Sua(DongXem),
    Xoa(DongXem),
}

/// Trạng thái của các hộp; tạo ở thân trang để đổi kỳ, tải lại bảng không làm hộp đang gõ bị đóng.
#[derive(Clone, Copy)]
pub struct MoDong {
    m: DangMo,
    hop: RwSignal<Option<Hop>>,
    xem: XemNhanh,
}

impl MoDong {
    pub fn new(m: DangMo) -> Self {
        Self { m, hop: RwSignal::new(None), xem: XemNhanh::new() }
    }
}

fn o_bang(m: DangMo, t: &TheTuTao, d: &DongXem, ma: &str, loai: LoaiO) -> AnyView {
    let v = t.hien(ma, &d.d);
    match loai {
        _ if v.is_empty() => view! { <span class="text-ui-muted">{if loai.la_tep() { "—" } else { "" }}</span> }.into_any(),
        LoaiO::Chon => nhan(v),
        LoaiO::Tep => {
            let ds = cac_tep(d, ma);
            view! { <span class="flex flex-col gap-0.5">{ds.into_iter().map(|(id, ten)| view! { <a href=tep_url(m, &id) target="_blank" rel="external noopener" class="text-ui-accent" on:click=|e| e.stop_propagation()>{ten}</a> }).collect_view()}</span> }.into_any()
        }
        _ => v.into_any(),
    }
}

/// Bảng trên máy tính, thẻ trên điện thoại. Bấm cả dòng để mở chi tiết; rê chuột hiện ảnh đầu tiên.
pub fn bang_dong(mo: MoDong, t: &TheTuTao, ds: Vec<DongXem>) -> impl IntoView {
    let m = mo.m;
    let cot = cac_cot(t);
    let (t, ds) = (StoredValue::new(t.clone()), StoredValue::new(ds));
    let (cot_may, cot_dt) = (cot.clone(), cot);
    let hang = move |d: DongXem| {
        let anh = StoredValue::new(cot_may.iter().filter(|c| c.2 == LoaiO::Anh).flat_map(|c| anh_cua(m, &d, &c.0)).next().map(|a| (a.url, a.ten)));
        let o = t.with_value(|t| cot_may.iter().map(|(ma, _, loai)| {
            if *loai == LoaiO::Anh {
                return view! { <td class=TD_ANH><AnhDong anh=anh_cua(m, &d, ma) xem=mo.xem lop=ANH_KIN_O /></td> }.into_any();
            }
            let c = if *loai == LoaiO::So { "text-right tabular-nums" } else if matches!(loai, LoaiO::Ngay | LoaiO::Gio) { "whitespace-nowrap" } else { "" };
            view! { <td class=format!("{O_BANG} {c}")>{o_bang(m, t, &d, ma, *loai)}</td> }.into_any()
        }).collect_view());
        let (nguoi, d) = (d.nguoi.clone(), StoredValue::new(d));
        view! {
            <tr class="cursor-pointer border-t border-ui-line-soft hover:bg-ui-chip-soft" tabindex="0" data-testid="dong"
                on:click=move |_| { mo.xem.ra(); mo.hop.set(Some(Hop::Xem(Box::new(t.get_value()), d.get_value()))) }
                on:keydown=move |e| if e.key() == "Enter" { mo.hop.set(Some(Hop::Xem(Box::new(t.get_value()), d.get_value()))) }
                on:mouseenter=move |e| mo.xem.vao(anh, &e) on:mousemove=move |e| mo.xem.di(&e) on:mouseleave=move |_| mo.xem.ra()>
                {o}
                <td class=format!("{O_BANG} text-ui-muted")>{nguoi}</td>
            </tr>
        }
    };
    let dau = cot_dt.iter().map(|(_, ten, loai)| (ten.clone(), if *loai == LoaiO::So { "text-right" } else { "" })).chain([("Người nhập".to_string(), "")]);
    let dau = dau.map(|(ten, c)| view! { <th scope="col" class=format!("{DAU_COT} {c}")>{ten}</th> }).collect_view();
    let the = move |d: DongXem| {
        let anh: Vec<_> = cot_dt.iter().filter(|c| c.2 == LoaiO::Anh).flat_map(|c| anh_cua(m, &d, &c.0)).collect();
        // Hai chữ đầu làm tiêu đề, phần còn lại ghi "Tên: giá trị"
        let (chinh, phu) = t.with_value(|t| {
            let co: Vec<_> = cot_dt.iter().filter(|c| c.2 != LoaiO::Anh && !t.hien(&c.0, &d.d).is_empty()).collect();
            let chinh = co.iter().find(|c| matches!(c.2, LoaiO::Chu | LoaiO::ThietBi)).or(co.first()).map(|c| c.0.clone()).unwrap_or_default();
            let phu = co.iter().filter(|c| c.0 != chinh).map(|(ma, ten, loai)| {
                let v = if *loai == LoaiO::Chon { nhan(t.hien(ma, &d.d)) } else { t.hien(ma, &d.d).into_any() };
                view! { <span class="text-xs text-ui-ink-3"><span class="text-ui-muted">{format!("{ten}: ")}</span>{v}</span> }
            }).collect_view();
            (t.hien(&chinh, &d.d), phu)
        });
        let d = StoredValue::new(d);
        view! {
            <div class="the-noi flex w-full items-stretch gap-3 rounded-xl border border-ui-line bg-ui-surface px-3 py-3">
                <AnhDong anh xem=mo.xem lop="relative min-h-16 w-20" />
                <button type="button" class="flex min-w-0 flex-1 flex-col gap-1.5 text-left" on:click=move |_| mo.hop.set(Some(Hop::Xem(Box::new(t.get_value()), d.get_value())))>
                    <b class="text-[0.9375rem] [overflow-wrap:anywhere]">{chinh}</b>
                    <span class="flex flex-wrap gap-x-3 gap-y-1">{phu}</span>
                </button>
            </div>
        }
    };
    view! {
        <div class="hidden overflow-x-auto md:block" tabindex="0" role="region" aria-label="Bảng dữ liệu">
            <table class="w-full border-collapse text-[0.8125rem]">
                <thead class="text-xs text-ui-muted"><tr>{dau}</tr></thead>
                <tbody>{ds.get_value().into_iter().map(hang).collect_view()}</tbody>
            </table>
        </div>
        <div class="flex flex-col gap-2.5 md:hidden">{ds.get_value().into_iter().map(the).collect_view()}</div>
    }
}

/// Các hộp của `bang_dong`. `on_doi`: dữ liệu vừa thay đổi, trang tải lại.
#[component]
pub fn HopDong(mo: MoDong, on_doi: Callback<()>) -> impl IntoView {
    let dong = Callback::new(move |_: ()| mo.hop.set(None));
    let xong = Callback::new(move |_: ()| {
        mo.hop.set(None);
        on_doi.run(());
    });
    view! {
        <KhungXemNhanh xem=mo.xem />
        {move || mo.hop.get().map(|h| match h {
            Hop::Xem(t, d) => view! { <ChiTiet mo t=*t d on_dong=dong /> }.into_any(),
            Hop::Sua(d) => view! { <SuaDong m=mo.m d on_dong=dong on_xong=xong /> }.into_any(),
            Hop::Xoa(d) => view! { <XoaDong m=mo.m d on_dong=dong on_xong=xong /> }.into_any(),
        })}
    }
}

#[component]
fn ChiTiet(mo: MoDong, t: TheTuTao, d: DongXem, on_dong: Callback<()>) -> impl IntoView {
    let m = mo.m;
    let d = StoredValue::new(d);
    let noi_dung = d.with_value(|d| cac_cot(&t).into_iter().map(|(ma, ten, loai)| {
        let gt = match loai {
            LoaiO::Anh => {
                let anh = anh_cua(m, d, &ma);
                if anh.is_empty() { "—".into_any() } else { view! { <DaiAnh anh /> }.into_any() }
            }
            _ => o_bang(m, &t, d, &ma, loai),
        };
        view! { <div class="grid grid-cols-[7.5rem_minmax(0,1fr)] gap-2 border-t border-ui-line-soft py-2 text-sm first:border-0"><dt class="text-ui-muted">{ten}</dt><dd class="m-0 whitespace-pre-line font-medium [overflow-wrap:anywhere]">{gt}</dd></div> }
    }).collect_view());
    let (nguoi, sua) = d.with_value(|d| (d.nguoi.clone(), d.sua));
    view! {
        <Dialog title="Chi tiết" on_close=on_dong>
            <div class="flex flex-col gap-3 p-3 md:p-5" data-testid="chi-tiet">
                <dl class="m-0">
                    {noi_dung}
                    <div class="grid grid-cols-[7.5rem_minmax(0,1fr)] gap-2 border-t border-ui-line-soft py-2 text-sm"><dt class="text-ui-muted">"Người nhập"</dt><dd class="m-0">{nguoi}</dd></div>
                </dl>
                <DialogActions>
                    {sua.then(|| view! {
                        <button type="button" class=NUT_XOA data-testid="nut-xoa" on:click=move |_| mo.hop.set(Some(Hop::Xoa(d.get_value())))>"Xóa"</button>
                        <button type="button" class=NUT_CHINH data-testid="nut-sua" on:click=move |_| mo.hop.set(Some(Hop::Sua(d.get_value())))>"Sửa"</button>
                    })}
                    {(!sua).then(|| view! { <button type="button" class=NUT_PHU on:click=move |_| on_dong.run(())>"Đóng"</button> })}
                </DialogActions>
            </div>
        </Dialog>
    }
}

#[component]
fn SuaDong(m: DangMo, d: DongXem, on_dong: Callback<()>, on_xong: Callback<()>) -> impl IntoView {
    let mau = LocalResource::new(move || the_moi_mau_nhap(m.so));
    let d = StoredValue::new(d);
    view! {
        <Dialog title="Sửa" on_close=on_dong>
            <div class="p-3 md:p-5">
                {move || mau.get().map(|r| match r {
                    Ok(Some(x)) => view! { <FormDong m mau=x dong=Some(d.get_value()) on_xong on_dong /> }.into_any(),
                    Ok(None) => view! { <p class="text-sm text-ui-muted">"Bạn không được sửa ở thẻ này."</p> }.into_any(),
                    Err(e) => view! { <p class="text-sm text-ui-late-ink">{err_text(&e)}</p> }.into_any(),
                })}
            </div>
        </Dialog>
    }
}

#[component]
fn XoaDong(m: DangMo, d: DongXem, on_dong: Callback<()>, on_xong: Callback<()>) -> impl IntoView {
    let toasts = expect_context::<Toasts>();
    let loi = RwSignal::new(None::<String>);
    let (id, ban) = (d.id, d.ban);
    let xoa = Action::new(move |_: &()| the_moi_xoa_dong(m.so, id, ban));
    Effect::new(move |_| match xoa.value().get() {
        Some(Ok(r)) if r.ok => {
            toasts.push(true, r.message);
            on_xong.run(());
        }
        Some(Ok(r)) => loi.set(Some(r.message)),
        Some(Err(e)) => loi.set(Some(err_text(&e))),
        None => {}
    });
    let tep = if d.tep.is_empty() { String::new() } else { format!(" và {} ảnh, file", d.tep.len()) };
    let noi_dung = format!("Xóa 1 dòng{tep}, ngày {}, {} nhập. Xóa thật, không lấy lại được.", d.ngay, d.nguoi);
    view! { <HoiXoa tieu_de="Xóa dòng này?" noi_dung ban=xoa.pending() loi on_dong on_xoa=Callback::new(move |_| { loi.set(None); xoa.dispatch(()); }) /> }
}

/// Đọc trong nguồn của Resource: ảnh gửi ngầm xong thì tải lại.
pub fn theo_doi_anh() -> impl Fn() -> u32 + Copy {
    let h = expect_context::<HangGuiAnh>();
    move || h.theo_doi()
}
