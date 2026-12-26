//! Hộp "Tự tạo phép tính": ô tự tính trên từng dòng, hoặc một số ở Tổng quan; có dòng Thử ngay.

use leptos::prelude::*;

use super::chung::Tao;
use super::sua_o::{o_dieu_kien, ChonDieuKien};
use crate::components::ui::{Dialog, DialogActions};
use crate::the_moi::giao_dien::chung::*;
use crate::the_tu_tao::tinh::{tinh_dong, tinh_so, viet_ket_qua, viet_so, DongNgay};
use crate::the_tu_tao::{Cach, Khi, Ky, LoaiO, Phep, TinhDong, TinhSo, TEN_DAI};

fn chon_ds(nhan: &'static str, ds: Vec<(String, String)>, v: RwSignal<String>) -> impl IntoView {
    view! {
        <label class="min-w-0 flex-1"><span class=NHAN>{nhan}</span>
            <select class=O on:change=move |e| v.set(event_target_value(&e))>
                <option value="" selected=move || v.with(|v| v.is_empty())>"Chọn"</option>
                {ds.into_iter().map(|(k, ten)| { let k2 = k.clone(); view! { <option value=k selected=move || v.with(|v| *v == k2)>{ten}</option> } }).collect_view()}
            </select>
        </label>
    }
}

#[component]
pub fn TuTinh(t: Tao, on_dong: Callback<()>) -> impl IntoView {
    let tren_dong = RwSignal::new(false);
    let ten = RwSignal::new(String::new());
    let (a, b, o) = (RwSignal::new(String::new()), RwSignal::new(String::new()), RwSignal::new(String::new()));
    let phep = RwSignal::new(Phep::Tru);
    let (cach, ky, khi) = (RwSignal::new(Cach::Dem), RwSignal::new(Ky::Thang), RwSignal::new(None::<Khi>));
    let loi = RwSignal::new(None::<String>);
    let the = t.d.with_untracked(|d| d.l.the.clone());
    let o_tinh: Vec<_> = the.o.iter().filter(|o| matches!(o.loai, LoaiO::So | LoaiO::Gio | LoaiO::Ngay)).map(|o| (o.ma.clone(), format!("{} ({})", o.ten, o.loai.ten().to_lowercase()))).collect();
    let (o_so, dk) = (the.o_so(), o_dieu_kien(&the, None));
    let the = StoredValue::new(the);
    let dong = StoredValue::new(untrack(|| t.dong_xem()));
    let lay_dong = move || TinhDong { ma: "thu".into(), ten: ten.get(), a: a.get(), phep: phep.get(), b: b.get() };
    let lay_so = move || TinhSo { ten: ten.get(), cach: cach.get(), o: if cach.get().can_o_so() { o.get() } else { String::new() }, khi: khi.get(), ky: ky.get(), ..Default::default() };
    // Tính ngay trên dòng mẫu đầu tiên (hoặc cả 3 dòng) để thấy đúng ý chưa
    let thu = move || the.with_value(|the| dong.with_value(|ds| {
        if tren_dong.get() {
            let x = lay_dong();
            let d = ds.first()?;
            let v = tinh_dong(the, &x, d)?;
            return Some(format!("Thử: {} {} {} = {}", the.hien(&x.a, d), x.phep.dau(), the.hien(&x.b, d), viet_so(v)));
        }
        let s = lay_so();
        if s.cach.can_o_so() && s.o.is_empty() || s.cach == Cach::TyLe && s.khi.is_none() {
            return None;
        }
        let dn: Vec<DongNgay> = ds.iter().map(|d| DongNgay { ngay: "2026-12-20", d }).collect();
        Some(format!("Thử với {} dòng mẫu: {}", ds.len(), viet_ket_qua(&s, tinh_so(the, &s, dn.iter(), ("2026-12-01", "2026-12-31"), "2026-12-20"))))
    }));
    let xong = move || {
        let mut moi = t.d.with_untracked(|d| d.l.the.clone());
        if tren_dong.get_untracked() {
            let ma = moi.ma_moi("t", &[]);
            moi.tinh_dong.push(TinhDong { ma, ..untrack(lay_dong) });
        } else {
            moi.so.push(untrack(lay_so));
        }
        let mut kiem = moi.clone();
        kiem.noi = Default::default();
        match kiem.sach() {
            Ok(_) => {
                t.sua(|t| *t = moi);
                on_dong.run(());
            }
            Err(c) => loi.set(Some(c)),
        }
    };
    let loai = move |v: bool, chu: &'static str| view! {
        <button type="button" role="radio" aria-checked=move || (tren_dong.get() == v).to_string() on:click=move |_| tren_dong.set(v)
            class=move || format!("h-9 rounded-full px-3.5 text-[0.8125rem] font-medium {}", if tren_dong.get() == v { "bg-ui-accent-2 text-ui-surface" } else { "bg-ui-due-bg text-ui-ink" })>{chu}</button>
    };
    let (o_tinh, o_so, dk) = (StoredValue::new(o_tinh), StoredValue::new(o_so), StoredValue::new(dk));
    view! {
        <Dialog title="Tự tạo phép tính" on_close=on_dong>
            <form class="flex flex-col gap-3 p-3 md:p-5" data-testid="form-tinh" on:submit=move |e| { e.prevent_default(); xong(); }>
                <div class="flex flex-wrap gap-1.5" role="radiogroup">{loai(false, "Số ở trang Tổng quan")}{loai(true, "Ô tự tính trên từng dòng")}</div>
                <label><span class=NHAN>"Tên"</span><input type="text" class=O maxlength=TEN_DAI data-testid="ten-tinh" placeholder=move || if tren_dong.get() { "Số giờ làm" } else { "Tổng giờ làm" } prop:value=move || ten.get() on:input=move |e| ten.set(event_target_value(&e)) /></label>
                {move || if tren_dong.get() {
                    view! {
                        <div class="flex items-end gap-2">
                            {chon_ds("Ô thứ nhất", o_tinh.get_value(), a)}
                            <label class="w-20 shrink-0"><span class=NHAN>"Phép"</span>
                                <select class=O on:change=move |e| { let v = event_target_value(&e); phep.set(Phep::HET.into_iter().find(|p| p.dau() == v).unwrap_or_default()) }>
                                    {Phep::HET.map(|p| view! { <option value=p.dau() selected=phep.get_untracked() == p>{p.dau()}</option> }).collect_view()}
                                </select>
                            </label>
                            {chon_ds("Ô thứ hai", o_tinh.get_value(), b)}
                        </div>
                        <p class="m-0 text-[0.8125rem] text-ui-muted">"Hai ô Số: cộng, trừ, nhân, chia. Hai ô Giờ hoặc hai ô Ngày: chỉ trừ, ô sau trừ ô trước."</p>
                    }.into_any()
                } else {
                    view! {
                        <div class="flex items-end gap-2">
                            <label class="min-w-0 flex-1"><span class=NHAN>"Cách tính"</span>
                                <select class=O data-testid="cach-tinh" on:change=move |e| { let v = event_target_value(&e); cach.set(Cach::HET.into_iter().find(|c| c.ten() == v).unwrap_or_default()) }>
                                    {Cach::HET.map(|c| view! { <option value=c.ten() selected=cach.get_untracked() == c>{c.ten()}</option> }).collect_view()}
                                </select>
                            </label>
                            {move || cach.get().can_o_so().then(|| chon_ds("Của ô", o_so.get_value(), o))}
                        </div>
                        {(!dk.with_value(|d| d.is_empty())).then(|| view! { <div><span class=NHAN>"Chỉ tính dòng có"</span><ChonDieuKien ds=dk.get_value() khi khong="Mọi dòng" /></div> })}
                        <label><span class=NHAN>"Theo"</span>
                            <select class=O on:change=move |e| { let v = event_target_value(&e); ky.set(Ky::HET.into_iter().find(|k| k.ten() == v).unwrap_or_default()) }>
                                {Ky::HET.map(|k| view! { <option value=k.ten() selected=ky.get_untracked() == k>{k.ten()}</option> }).collect_view()}
                            </select>
                        </label>
                    }.into_any()
                }}
                <p class="m-0 rounded-lg bg-ui-chip-soft px-3 py-2 text-sm" data-testid="thu">{move || thu().unwrap_or_else(|| "Chọn đủ ô để xem thử.".into())}</p>
                <CauLoi loi />
                <DialogActions>
                    <button type="button" class=NUT_PHU on:click=move |_| on_dong.run(())>"Hủy"</button>
                    <button type="submit" data-main="" class=NUT_CHINH>"Thêm"</button>
                </DialogActions>
            </form>
        </Dialog>
    }
}
