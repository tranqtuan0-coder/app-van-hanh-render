//! Bước 5: tinh chỉnh từng slide. Trái là danh sách slide, giữa là slide, phải là phần chỉnh.

use leptos::prelude::*;

use super::anh::NutAnh;
use super::chung::*;
use super::khung_ve::KhungVe;
use super::kieu_mau::{ChonKieu, ChonMau};
use super::noi_dung::DsSlide;
use super::sua_phan::SuaPhan;
use super::sua_slide::SuaSlide;
use super::trang_thai::{Soan, CHINH};
use crate::bao_cao::kieu::*;

#[component]
pub fn BuocTinhChinh(soan: Soan) -> impl IntoView {
    let co = Memo::new(move |_| Some(soan.chon.get()).filter(|id| soan.noi.with(|n| n.slide.iter().any(|s| s.id == *id))));
    // Sang slide khác thì bỏ chọn phần
    Effect::new(move |cu: Option<Option<u32>>| {
        let id = co.get();
        if cu.is_some_and(|c| c != id) {
            soan.phan.set(None);
        }
        id
    });
    view! {
        <div class="grid grid-cols-[13rem_minmax(0,1fr)] items-start gap-4 xl:grid-cols-[13rem_minmax(0,1fr)_21rem]">
            <DsSlide soan />
            {move || co.get().map(|id| view! { <MotSlide soan id /> })}
        </div>
    }
}

#[component]
fn MotSlide(soan: Soan, id: u32) -> impl IntoView {
    let them = move |p: PhanThem| {
        soan.sua(id, |s| s.them_phan(p));
        soan.phan.set(soan.noi.with_untracked(|n| n.tim(id).and_then(|s| s.phan.last()).map(|p| p.id)));
    };
    let day = Memo::new(move |_| soan.lay(id, |s| s.phan.len()) >= PHAN_THEM_TOI_DA);
    let them_so = move |bang: bool| {
        let mut s = Slide::default();
        if let Some(b) = soan.bo_hop(bang) {
            s.dung_bo(&b, soan.noi.with_untracked(|n| n.ky.la_thang()));
        }
        s.hien = if bang { Hien::Bang } else { Hien::Cot };
        them(PhanThem { so: Some(Box::new(s)), ..Default::default() });
    };
    let an = Memo::new(move |_| soan.lay(id, |s| s.an));
    let mot = Memo::new(move |_| soan.noi.with(|n| n.slide.len()) == 1);
    view! {
        <section class="flex min-w-0 flex-col gap-3">
            <div class="flex flex-wrap items-center gap-2">
                <button type="button" class=NUT_NHO disabled=day data-testid="them-chu" on:click=move |_| them(PhanThem { chu: "Nhập chữ".into(), ..Default::default() })>"+ Chữ"</button>
                {move || (!day.get()).then(|| view! { <NutAnh chu="+ Ảnh" ma="them-phan-anh" on=Callback::new(move |a| them(PhanThem { anh: Some(a), ..Default::default() })) /> })}
                <button type="button" class=NUT_NHO disabled=day data-testid="them-bang" on:click=move |_| them_so(true)>"+ Bảng"</button>
                <button type="button" class=NUT_NHO disabled=day data-testid="them-bd" on:click=move |_| them_so(false)>"+ Biểu đồ"</button>
                <span class="ml-auto text-xs text-ui-ink-3">"Slide:"</span>
                <button type="button" class=NUT_NHO disabled=move || { soan.noi.with(|n| n.slide.len()) >= SLIDE_TOI_DA } data-testid="nhan-doi" on:click=move |_| soan.nhan_doi(id)>"Nhân đôi"</button>
                <button type="button" class=NUT_NHO aria-pressed=move || an.get().to_string() data-testid="an-slide" on:click=move |_| soan.sua(id, |s| s.an = !s.an)>{move || if an.get() { "Hiện" } else { "Ẩn" }}</button>
                <button type="button" class=format!("{NUT_NHO} text-ui-count-3-ink disabled:opacity-40") disabled=mot data-testid="xoa-slide" on:click=move |_| soan.bo_slide(id)>"Xóa"</button>
            </div>
            <KhungVe soan id />
            <label class="block">
                <span class=NHAN>"Ghi chú người trình bày"</span>
                <textarea class="min-h-20 w-full rounded-lg border border-ui-line-strong bg-ui-surface p-2.5 text-sm text-ui-ink" maxlength="3000" data-testid="ghi-chu" prop:value=move || soan.lay(id, |s| s.ghi_chu.clone()) on:input=move |e| { let v = event_target_value(&e); soan.sua(id, |s| s.ghi_chu = v) }></textarea>
            </label>
        </section>
        <BangChinh soan id />
    }
}

/// Bảng bên phải: Nội dung, Kiểu, Màu.
#[component]
fn BangChinh(soan: Soan, id: u32) -> impl IntoView {
    let muc = RwSignal::new(0u8);
    // Bấm vào một phần trên slide thì mở phần chỉnh của nó
    Effect::new(move |_| {
        if soan.phan.get().is_some() {
            muc.set(0);
        }
    });
    let phan = Memo::new(move |_| soan.phan.get().filter(|p| *p != CHINH && soan.lay(id, |s| s.phan.iter().any(|x| x.id == *p))));
    view! {
        <section class=format!("{KHOI} flex max-h-[calc(100dvh-7rem)] min-w-0 flex-col gap-3 overflow-y-auto max-xl:col-start-2")>
            <div class="grid grid-cols-3 gap-1.5">
                {["Nội dung", "Kiểu", "Màu"].into_iter().enumerate().map(|(i, t)| view! { <button type="button" class=move || lop_chon(muc.get() == i as u8) aria-pressed=move || (muc.get() == i as u8).to_string() data-muc=i on:click=move |_| muc.set(i as u8)>{t}</button> }).collect_view()}
            </div>
            {move || match (muc.get(), phan.get()) {
                (0, Some(p)) => view! { <SuaPhan soan slide=id id=p /> }.into_any(),
                (0, None) => view! {
                    {move || soan.lay(id, |s| s.khung.is_some()).then(|| view! { <div><button type="button" class=NUT_NHO on:click=move |_| soan.sua(id, |s| s.khung = None)>"Nội dung chính lấy cả slide"</button></div> })}
                    <SuaSlide soan id />
                }.into_any(),
                (1, _) => view! { <ChonKieu soan hep=true /> }.into_any(),
                _ => view! { <ChonMau soan /> }.into_any(),
            }}
        </section>
    }
}
