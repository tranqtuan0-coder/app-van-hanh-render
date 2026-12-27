//! Bước 4: 26 kiểu và bảng màu, đặt cho cả báo cáo, cho một loại slide hoặc riêng một slide.

use leptos::prelude::*;

use super::chung::*;
use super::trang_thai::{AnhSlide, Soan};
use crate::bao_cao::api::{baocao_luu_bang_mau, baocao_xoa_bang_mau, BangMauLuu};
use crate::bao_cao::kieu::*;
use crate::bao_cao::ve::kieu_slide::{mau_goc, BANG_MAU, KIEU};
use crate::components::ui::{err_text, Dialog, DialogActions};

#[derive(Clone, Copy, PartialEq)]
enum Pham {
    CaBaoCao,
    Loai,
    MotSlide,
}

#[component]
pub fn BuocKieuMau(soan: Soan) -> impl IntoView {
    let pham = RwSignal::new(Pham::CaBaoCao);
    let id = Memo::new(move |_| soan.noi.with(|n| n.slide.iter().find(|s| s.id == soan.chon.get()).or(n.slide.first()).map_or(0, |s| s.id)));
    let hien = Memo::new(move |_| soan.noi.with(|n| n.slide.iter().find(|s| s.id == id.get()).map_or(Hien::Bia, |s| s.hien)));
    let kieu = Memo::new(move |_| {
        soan.noi.with(|n| match pham.get() {
            Pham::CaBaoCao => n.kieu,
            _ => n.slide.iter().find(|s| s.id == id.get()).map_or(n.kieu, |s| n.kieu_cua(s)),
        })
    });
    let dat_kieu = move |k: u8| {
        let (id, hien) = (id.get_untracked(), hien.get_untracked());
        soan.noi.update(|n| match pham.get_untracked() {
            // Cả báo cáo: bỏ các kiểu đặt riêng để mọi slide cùng một kiểu
            Pham::CaBaoCao => {
                n.kieu = k;
                n.kieu_loai.clear();
                n.slide.iter_mut().for_each(|s| s.kieu = None);
            }
            Pham::Loai => {
                n.kieu_loai.insert(hien, k);
                n.slide.iter_mut().filter(|s| s.hien == hien).for_each(|s| s.kieu = None);
            }
            Pham::MotSlide => n.slide.iter_mut().filter(|s| s.id == id).for_each(|s| s.kieu = Some(k)),
        })
    };
    let mau = Memo::new(move |_| {
        soan.noi.with(|n| match pham.get() {
            Pham::CaBaoCao => n.mau.clone(),
            _ => n.slide.iter().find(|s| s.id == id.get()).and_then(|s| n.mau_cua(s).cloned()),
        })
    });
    let dat_mau = Callback::new(move |m: Option<BangMau>| {
        let (id, hien) = (id.get_untracked(), hien.get_untracked());
        soan.noi.update(|n| {
            if pham.get_untracked() == Pham::CaBaoCao {
                n.mau = m;
                n.slide.iter_mut().for_each(|s| s.mau = None);
                return;
            }
            let mot = pham.get_untracked() == Pham::MotSlide;
            for i in 0..n.slide.len() {
                let s = &n.slide[i];
                if if mot { s.id == id } else { s.hien == hien } {
                    // "Theo kiểu" cho riêng slide này khi cả báo cáo đang có bảng màu: lấy màu gốc của kiểu slide
                    let k = n.kieu_cua(s);
                    n.slide[i].mau = m.clone().or_else(|| n.mau.is_some().then(|| BangMau::tu(mau_goc(k))));
                }
            }
        })
    });
    let nut = move |p: Pham, t: Signal<String>| view! { <button type="button" class=move || lop_chon(pham.get() == p) aria-pressed=move || (pham.get() == p).to_string() on:click=move |_| pham.set(p)>{move || t.get()}</button> };
    let ids = Memo::new(move |_| soan.noi.with(|n| n.slide.iter().map(|s| s.id).collect::<Vec<_>>()));
    view! {
        <div class="grid grid-cols-[minmax(0,1fr)_minmax(0,1fr)] items-start gap-4">
            <div class="sticky top-4 flex min-w-0 flex-col gap-3">
                {move || view! { <div class="overflow-hidden rounded-xl border border-ui-line"><AnhSlide soan id=id.get() /></div> }}
                <div class="flex gap-2 overflow-x-auto pb-2">
                    <For each=move || ids.get() key=|i| *i let:i>
                        <button type="button" class=move || format!("w-32 shrink-0 cursor-pointer rounded-lg border-2 p-0.5 {}", if id.get() == i { "border-ui-accent-2" } else { "border-ui-line" }) aria-label=move || soan.lay(i, |s| s.tieu_de.clone()) on:click=move |_| soan.chon.set(i)><AnhSlide soan id=i /></button>
                    </For>
                </div>
            </div>
            <div class="flex min-w-0 flex-col gap-4">
                <section class=KHOI>
                    <h2 class=format!("{TEN_KHOI} mb-2")>"Áp dụng cho"</h2>
                    <div class="flex flex-wrap gap-2">
                        {nut(Pham::CaBaoCao, Signal::derive(|| "Cả báo cáo".into()))}
                        {nut(Pham::Loai, Signal::derive(move || format!("Mọi slide {}", hien.get().ten())))}
                        {nut(Pham::MotSlide, Signal::derive(|| "Chỉ slide này".into()))}
                    </div>
                </section>
                <BangMauChon soan mau dat=dat_mau kieu />
                <section class=KHOI>
                    <h2 class=format!("{TEN_KHOI} mb-3")>"Kiểu"</h2>
                    <div class="grid grid-cols-2 gap-3 xl:grid-cols-3">
                        {KIEU.into_iter().map(|(so, ten, hop)| view! {
                            <button type="button" class=move || format!("cursor-pointer rounded-lg border-2 p-1 text-left {}", if kieu.get() == so { "border-ui-accent-2" } else { "border-ui-line" }) aria-pressed=move || (kieu.get() == so).to_string() data-kieu=so on:click=move |_| dat_kieu(so)>
                                {move || view! { <AnhSlide soan id=id.get() kieu=so /> }}
                                <span class="mt-1 block px-1 text-xs font-semibold">{format!("{so}. {ten}")}</span>
                                {(!hop.is_empty()).then(|| view! { <span class="block px-1 text-xs text-ui-ink-3">{hop}</span> })}
                            </button>
                        }).collect_view()}
                    </div>
                </section>
            </div>
        </div>
    }
}

fn dai_mau(m: &[&str; 5]) -> impl IntoView + use<> {
    view! { <span class="flex h-5 w-full overflow-hidden rounded">{m.map(|c| view! { <i class="flex-1" style=format!("background:#{c}")></i> }).collect_view()}</span> }
}

#[component]
fn BangMauChon(soan: Soan, mau: Memo<Option<BangMau>>, dat: Callback<Option<BangMau>>, kieu: Memo<u8>) -> impl IntoView {
    let tao = RwSignal::new(false);
    let xoa = RwSignal::new(None::<BangMauLuu>);
    let bo = Action::new(|id: &String| baocao_xoa_bang_mau(id.clone()));
    Effect::new(move |_| {
        if let Some(Ok(v)) = bo.value().get() {
            xoa.set(None);
            soan.bang_mau.set(v);
        }
    });
    let loi = Signal::derive(move || bo.value().get().and_then(Result::err).map(|e| err_text(&e)));
    let lop = |c: bool| format!("flex w-full cursor-pointer flex-col gap-1.5 rounded-lg border-2 p-2 text-left text-xs font-semibold {}", if c { "border-ui-accent-2" } else { "border-ui-line" });
    view! {
        <section class=KHOI>
            <div class="mb-3 flex items-center"><h2 class=format!("{TEN_KHOI} mr-auto")>"Màu"</h2><button type="button" class=NUT_NHO on:click=move |_| tao.set(true)>"+ Tạo bảng màu"</button></div>
            <div class="grid grid-cols-3 gap-2 xl:grid-cols-4">
                <button type="button" class=move || lop(mau.get().is_none()) on:click=move |_| dat.run(None)>{move || dai_mau(&mau_goc(kieu.get()))}"Theo kiểu"</button>
                {BANG_MAU.into_iter().map(|(ten, m)| view! { <button type="button" class=move || lop(mau.get() == Some(BangMau::tu(m))) on:click=move |_| dat.run(Some(BangMau::tu(m)))>{dai_mau(&m)}{ten}</button> }).collect_view()}
                {move || soan.bang_mau.get().into_iter().map(|b| {
                    let (m1, m2, b1) = (b.mau.clone(), b.mau.clone(), b.clone());
                    view! {
                        <div class="relative">
                            <button type="button" class=move || lop(mau.get().as_ref() == Some(&m1)) on:click=move |_| dat.run(Some(m2.clone()))>{dai_mau(&b.mau.mau())}<span class="truncate pr-6">{b.ten.clone()}</span></button>
                            <button type="button" class="absolute bottom-0.5 right-0.5 size-7 text-ui-count-3-ink" aria-label=format!("Xóa bảng màu {}", b.ten) on:click=move |_| xoa.set(Some(b1.clone()))>"×"</button>
                        </div>
                    }
                }).collect_view()}
            </div>
            {move || tao.get().then(|| view! { <TaoBangMau soan goc=mau.get_untracked().unwrap_or_else(|| BangMau::tu(mau_goc(kieu.get_untracked()))) dat on_dong=Callback::new(move |_| tao.set(false)) /> })}
            {move || xoa.get().map(|b| view! { <HoiXoa tieu_de="Xóa bảng màu" noi_dung=format!("Xóa 1 bảng màu “{}”? Báo cáo đang dùng màu này vẫn giữ màu.", b.ten) ban=bo.pending() loi on_dong=Callback::new(move |_| xoa.set(None)) on_xoa=Callback::new(move |_| { bo.dispatch(b.id.clone()); }) /> })}
        </section>
    }
}

#[component]
fn TaoBangMau(soan: Soan, goc: BangMau, dat: Callback<Option<BangMau>>, on_dong: Callback<()>) -> impl IntoView {
    let mau = RwSignal::new(goc);
    let ten = RwSignal::new(String::new());
    let luu = Action::new(move |_: &()| baocao_luu_bang_mau(ten.get_untracked(), mau.get_untracked()));
    Effect::new(move |_| {
        if let Some(Ok(v)) = luu.value().get() {
            soan.bang_mau.set(v);
            dat.run(Some(mau.get_untracked()));
            on_dong.run(());
        }
    });
    let loi = Signal::derive(move || luu.value().get().and_then(Result::err).map(|e| err_text(&e)));
    let o = move |t: &'static str, lay: fn(&mut BangMau) -> &mut String| {
        view! {
            <label class="flex flex-col items-center gap-1 text-xs">
                <input type="color" class="h-12 w-full cursor-pointer rounded-lg border border-ui-line-strong" prop:value=move || format!("#{}", lay(&mut mau.get())) on:input=move |e| mau.update(|m| *lay(m) = event_target_value(&e).trim_start_matches('#').to_uppercase()) />
                {t}
            </label>
        }
    };
    view! {
        <Dialog title="Tạo bảng màu" on_close=on_dong>
            <div class="flex flex-col gap-4 p-4 md:p-5">
                <label class="block"><span class=NHAN>"Tên bảng màu"</span><input class=O maxlength="40" prop:value=ten on:input=move |e| ten.set(event_target_value(&e)) /></label>
                <div class="grid grid-cols-5 gap-3">
                    {o("Màu chính", |m| &mut m.chinh)}{o("Màu nhấn", |m| &mut m.nhan)}{o("Màu nhạt", |m| &mut m.nhat)}{o("Nhạt hơn", |m| &mut m.nhat_hon)}{o("Màu đậm", |m| &mut m.dam)}
                </div>
                <CauLoi loi />
                <DialogActions>
                    <button type="button" class=NUT_PHU on:click=move |_| on_dong.run(())>"Hủy"</button>
                    <button type="button" data-main="" class=NUT_CHINH disabled=move || luu.pending().get() on:click=move |_| { luu.dispatch(()); }>"Lưu và dùng"</button>
                </DialogActions>
            </div>
        </Dialog>
    }
}
