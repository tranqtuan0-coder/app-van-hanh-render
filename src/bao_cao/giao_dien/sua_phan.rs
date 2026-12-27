//! Chỉnh phần đang chọn trên slide: chữ, ảnh, bảng, biểu đồ tự thêm, hoặc khung nội dung chính.

use leptos::prelude::*;

use super::anh::NutAnh;
use super::chung::*;
use super::khung_ve::bo_phan;
use super::sua_slide::{CachHien, SoLieu, O_NHO};
use super::trang_thai::Soan;
use crate::bao_cao::kieu::*;
use crate::bao_cao::ve;

/// Ô chọn màu; `None` = theo kiểu. `goc` = màu đang thấy khi chưa chọn riêng.
#[component]
pub fn OMau(nhan: &'static str, #[prop(into)] mau: Signal<Option<String>>, #[prop(into)] goc: Signal<String>, on: Callback<Option<String>>, #[prop(default = "Theo kiểu")] bo: &'static str) -> impl IntoView {
    view! {
        <div class="flex items-center gap-2">
            <input type="color" class="h-9 w-12 shrink-0 cursor-pointer rounded-lg border border-ui-line-strong" aria-label=nhan prop:value=move || format!("#{}", mau.get().unwrap_or_else(|| goc.get())) on:change=move |e| on.run(Some(event_target_value(&e).trim_start_matches('#').to_uppercase())) />
            <span class="mr-auto text-sm">{nhan}</span>
            {move || mau.get().is_some().then(|| view! { <button type="button" class=NUT_NHO on:click=move |_| on.run(None)>{bo}</button> })}
        </div>
    }
}

#[component]
pub fn SuaPhan(soan: Soan, slide: u32, id: u32) -> impl IntoView {
    let loai = Memo::new(move |_| soan.lay_phan(id, |p| if p.so.is_some() { 2u8 } else { p.anh.is_some() as u8 }));
    let ten = Memo::new(move |_| soan.lay_phan(id, |p| p.ten()));
    let nhan_doi = move |_| {
        let mut moi = 0;
        soan.noi.update(|n| {
            let Some(s) = n.slide.iter_mut().find(|s| s.id == slide) else { return };
            let Some(p) = s.phan.iter().find(|p| p.id == id).filter(|_| s.phan.len() < PHAN_THEM_TOI_DA) else { return };
            let mut p = PhanThem { id: 0, ..p.clone() };
            (p.cho.x, p.cho.y) = (p.cho.x + 0.03, p.cho.y + 0.05);
            s.phan.push(p);
            n.danh_so();
            moi = n.slide.iter().find(|s| s.id == slide).and_then(|s| s.phan.last()).map_or(0, |p| p.id);
        });
        if moi > 0 {
            soan.phan.set(Some(moi));
        }
    };
    // Đưa lên trên hoặc xuống dưới các phần khác
    let lop = move |tren: bool| {
        soan.sua(slide, |s| {
            if let Some(i) = s.phan.iter().position(|p| p.id == id) {
                let p = s.phan.remove(i);
                let toi = if tren { s.phan.len() } else { 0 };
                s.phan.insert(toi, p);
            }
        })
    };
    view! {
        <div class="flex flex-col gap-3" data-testid="sua-phan">
            <div class="flex flex-wrap items-center gap-1.5">
                <h2 class=format!("{TEN_KHOI} w-full")>{move || ten.get()}</h2>
                <button type="button" class=NUT_NHO on:click=move |_| lop(true)>"Lên trên"</button>
                <button type="button" class=NUT_NHO on:click=move |_| lop(false)>"Xuống dưới"</button>
                <button type="button" class=NUT_NHO on:click=nhan_doi>"Nhân đôi"</button>
                <button type="button" class=format!("{NUT_NHO} text-ui-count-3-ink") data-testid="xoa-phan" on:click=move |_| bo_phan(soan, slide, id)>"Xóa"</button>
            </div>
            {move || match loai.get() {
                0 => view! { <SuaChu soan slide id /> }.into_any(),
                1 => view! { <div><NutAnh chu="Đổi ảnh" on=Callback::new(move |a: AnhChen| soan.sua_phan(id, |p| p.anh = Some(a))) /></div> }.into_any(),
                _ => view! { <SuaSo soan id /> }.into_any(),
            }}
        </div>
    }
}

#[component]
fn SuaChu(soan: Soan, slide: u32, id: u32) -> impl IntoView {
    let nut = move |can: u8, t: &'static str| view! { <button type="button" class=move || lop_chon(soan.lay_phan(id, |p| p.can) == can) on:click=move |_| soan.sua_phan(id, |p| p.can = can)>{t}</button> };
    let dat_co = move |e| {
        if let Ok(v) = event_target_value(&e).parse::<f64>() {
            soan.sua_phan(id, |p| p.co = v.clamp(10.0, 80.0));
        }
    };
    let kieu = Memo::new(move |_| soan.noi.with(|n| n.tim(slide).map(|s| { let k = ve::kieu_cua(n, s); (k.ink, k.the_nen) }).unwrap_or_default()));
    view! {
        <textarea class="min-h-32 w-full rounded-lg border border-ui-line-strong bg-ui-surface p-2.5 text-sm text-ui-ink" aria-label="Chữ" data-testid="chu-phan" maxlength=CHU_TOI_DA prop:value=move || soan.lay_phan(id, |p| p.chu.clone()) on:input=move |e| { let v = event_target_value(&e); soan.sua_phan(id, |p| p.chu = v) }></textarea>
        <p class="m-0 text-xs text-ui-muted">"Đầu dòng gõ “- ” để có dấu chấm."</p>
        <div class="flex flex-wrap items-end gap-2">
            <label class="block w-20"><span class=NHAN>"Cỡ chữ"</span><input type="number" min="10" max="80" class=O_NHO prop:value=move || soan.lay_phan(id, |p| p.co.to_string()) on:change=dat_co /></label>
            <button type="button" class=move || format!("{} font-bold", lop_chon(soan.lay_phan(id, |p| p.dam))) on:click=move |_| soan.sua_phan(id, |p| p.dam = !p.dam)>"Đậm"</button>
            {nut(0, "Trái")}{nut(1, "Giữa")}{nut(2, "Phải")}
        </div>
        <OMau nhan="Màu chữ" mau=Signal::derive(move || soan.lay_phan(id, |p| p.mau.clone())) goc=Signal::derive(move || kieu.get().0) on=Callback::new(move |m| soan.sua_phan(id, |p| p.mau = m)) />
        <OMau nhan="Màu nền" bo="Không nền" mau=Signal::derive(move || soan.lay_phan(id, |p| p.nen.clone())) goc=Signal::derive(move || kieu.get().1) on=Callback::new(move |m| soan.sua_phan(id, |p| p.nen = m)) />
    }
}

#[component]
fn SuaSo(soan: Soan, id: u32) -> impl IntoView {
    let hien = Memo::new(move |_| soan.lay(id, |s| Some(s.hien)).unwrap_or(Hien::Cot));
    view! {
        <label class="block"><span class=NHAN>"Tên"</span><input class=O_NHO maxlength="120" prop:value=move || soan.lay(id, |s| s.tieu_de.clone()) on:input=move |e| soan.sua(id, |s| s.tieu_de = event_target_value(&e)) /></label>
        <CachHien soan id hien con=true />
        {move || { let h = hien.get(); view! { <SoLieu soan id h /> } }}
    }
}
