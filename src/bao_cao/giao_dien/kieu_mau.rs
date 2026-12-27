//! Bước 4 (và hai mục Kiểu, Màu của bước 5): 26 kiểu, bảng màu, màu từng phần; đặt cho cả báo cáo, một loại slide hoặc riêng một slide.

use leptos::prelude::*;

use super::chung::*;
use super::sua_phan::OMau;
use super::trang_thai::{AnhSlide, Soan};
use crate::bao_cao::api::{baocao_luu_bang_mau, baocao_xoa_bang_mau, BangMauLuu};
use crate::bao_cao::kieu::*;
use crate::bao_cao::ve;
use crate::bao_cao::ve::kieu_slide::{mau_goc, Kieu, BANG_MAU, KIEU};
use crate::components::ui::{err_text, Dialog, DialogActions};

#[derive(Clone, Copy, PartialEq)]
enum Pham {
    CaBaoCao,
    Loai,
    MotSlide,
}

/// Các slide thuộc phạm vi đang chọn.
fn trong_pham(p: Pham, id: u32, hien: Hien) -> impl Fn(&Slide) -> bool {
    move |s| match p {
        Pham::CaBaoCao => true,
        Pham::Loai => s.hien == hien,
        Pham::MotSlide => s.id == id,
    }
}

#[derive(Clone, Copy)]
struct Chon {
    soan: Soan,
    pham: RwSignal<Pham>,
    id: Memo<u32>,
    hien: Memo<Hien>,
}

impl Chon {
    fn moi(soan: Soan, pham: RwSignal<Pham>) -> Self {
        let id = Memo::new(move |_| soan.noi.with(|n| n.slide.iter().find(|s| s.id == soan.chon.get()).or(n.slide.first()).map_or(0, |s| s.id)));
        let hien = Memo::new(move |_| soan.noi.with(|n| n.slide.iter().find(|s| s.id == id.get()).map_or(Hien::Bia, |s| s.hien)));
        Self { soan, pham, id, hien }
    }
}

#[component]
pub fn BuocKieuMau(soan: Soan) -> impl IntoView {
    let c = Chon::moi(soan, RwSignal::new(Pham::CaBaoCao));
    let id = c.id;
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
                <section class=KHOI><ChonPham c /></section>
                <section class=KHOI><BangMauChon c /></section>
                <section class=KHOI><DsKieu c hep=false /></section>
            </div>
        </div>
    }
}

/// Kiểu của slide đang tinh chỉnh.
#[component]
pub fn ChonKieu(soan: Soan, hep: bool) -> impl IntoView {
    let c = Chon::moi(soan, RwSignal::new(Pham::MotSlide));
    view! { <ChonPham c /><DsKieu c hep /> }
}

/// Màu của slide đang tinh chỉnh: bảng màu, rồi từng phần.
#[component]
pub fn ChonMau(soan: Soan) -> impl IntoView {
    let c = Chon::moi(soan, RwSignal::new(Pham::MotSlide));
    view! { <ChonPham c /><MauTungPhan c /><BangMauChon c /> }
}

#[component]
fn ChonPham(c: Chon) -> impl IntoView {
    let Chon { pham, hien, .. } = c;
    let nut = move |p: Pham, t: Signal<String>| view! { <button type="button" class=move || lop_chon(pham.get() == p) aria-pressed=move || (pham.get() == p).to_string() on:click=move |_| pham.set(p)>{move || t.get()}</button> };
    view! {
        <div>
            <h2 class=format!("{TEN_KHOI} mb-2")>"Áp dụng cho"</h2>
            <div class="flex flex-wrap gap-2">
                {nut(Pham::MotSlide, Signal::derive(|| "Chỉ slide này".into()))}
                {nut(Pham::Loai, Signal::derive(move || format!("Mọi slide {}", hien.get().ten())))}
                {nut(Pham::CaBaoCao, Signal::derive(|| "Cả báo cáo".into()))}
            </div>
        </div>
    }
}

#[component]
fn DsKieu(c: Chon, hep: bool) -> impl IntoView {
    let Chon { soan, pham, id, hien } = c;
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
    view! {
        <div>
            <h2 class=format!("{TEN_KHOI} mb-3")>"Kiểu"</h2>
            <div class=if hep { "grid grid-cols-2 gap-2" } else { "grid grid-cols-2 gap-3 xl:grid-cols-3" }>
                {KIEU.into_iter().map(|(so, ten, hop)| view! {
                    <button type="button" class=move || format!("cursor-pointer rounded-lg border-2 p-1 text-left {}", if kieu.get() == so { "border-ui-accent-2" } else { "border-ui-line" }) aria-pressed=move || (kieu.get() == so).to_string() data-kieu=so on:click=move |_| dat_kieu(so)>
                        {move || view! { <AnhSlide soan id=id.get() kieu=so /> }}
                        <span class="mt-1 block px-1 text-xs font-semibold">{format!("{so}. {ten}")}</span>
                        {(!hop.is_empty()).then(|| view! { <span class="block px-1 text-xs text-ui-ink-3">{hop}</span> })}
                    </button>
                }).collect_view()}
            </div>
        </div>
    }
}

const MAU_PHAN: [(&str, fn(&mut MauRieng) -> &mut Option<String>, fn(&Kieu) -> &String); 10] = [
    ("Nền", |r| &mut r.nen, |k| &k.bg),
    ("Tiêu đề", |r| &mut r.tieu_de, |k| &k.td_mau),
    ("Chữ", |r| &mut r.chu, |k| &k.ink),
    ("Khối", |r| &mut r.khoi, |k| &k.the_nen),
    ("Đầu bảng", |r| &mut r.dau_bang, |k| &k.hb),
    ("Chuỗi số 1", |r| &mut r.chuoi[0], |k| &k.m[0]),
    ("Chuỗi số 2", |r| &mut r.chuoi[1], |k| &k.m[1]),
    ("Chuỗi số 3", |r| &mut r.chuoi[2], |k| &k.m[2]),
    ("Chuỗi số 4", |r| &mut r.chuoi[3], |k| &k.m[3]),
    ("Chuỗi số 5", |r| &mut r.chuoi[4], |k| &k.m[4]),
];

/// Đổi màu từng phần của slide.
#[component]
fn MauTungPhan(c: Chon) -> impl IntoView {
    let Chon { soan, pham, id, hien } = c;
    let luu = RwSignal::new(None::<BangMau>);
    let kieu = Memo::new(move |_| soan.noi.with(|n| n.tim(id.get()).map(|s| ve::kieu_cua(n, s))));
    let rieng = Memo::new(move |_| soan.lay(id.get(), |s| s.mau_rieng.clone()));
    let sua = move |f: &dyn Fn(&mut MauRieng)| {
        let trong = trong_pham(pham.get_untracked(), id.get_untracked(), hien.get_untracked());
        soan.noi.update(|n| n.slide.iter_mut().filter(|s| trong(s)).for_each(|s| f(&mut s.mau_rieng)));
    };
    let nam_mau = move || kieu.with_untracked(|k| k.as_ref().map(|k| BangMau::tu([&k.m[0], &k.m[1], &k.m[2], &k.m[3], &k.m[4]])));
    view! {
        <div data-testid="mau-tung-phan">
            <h2 class=format!("{TEN_KHOI} mb-2")>"Màu từng phần"</h2>
            <div class="flex flex-col gap-1.5">
                {MAU_PHAN.into_iter().map(|(ten, lay, goc)| view! {
                    <OMau nhan=ten mau=Signal::derive(move || lay(&mut rieng.get()).clone()) goc=Signal::derive(move || kieu.with(|k| k.as_ref().map(|k| goc(k).clone()).unwrap_or_default())) on=Callback::new(move |m: Option<String>| sua(&|r| lay(r).clone_from(&m))) />
                }).collect_view()}
            </div>
            <div class="mt-3 flex flex-wrap gap-2">
                <button type="button" class=NUT_NHO on:click=move |_| luu.set(nam_mau())>"Lưu thành bảng màu"</button>
                {move || (rieng.get() != MauRieng::default()).then(|| view! { <button type="button" class=NUT_NHO data-testid="tra-mau" on:click=move |_| sua(&|r| *r = MauRieng::default())>"Trả màu theo kiểu"</button> })}
            </div>
            {move || luu.get().map(|goc| view! { <TaoBangMau soan goc on_dong=Callback::new(move |_| luu.set(None)) /> })}
        </div>
    }
}

fn dai_mau(m: &[&str; 5]) -> impl IntoView + use<> {
    view! { <span class="flex h-5 w-full overflow-hidden rounded">{m.map(|c| view! { <i class="flex-1" style=format!("background:#{c}")></i> }).collect_view()}</span> }
}

#[component]
fn BangMauChon(c: Chon) -> impl IntoView {
    let Chon { soan, pham, id, hien } = c;
    let kieu = Memo::new(move |_| soan.noi.with(|n| if pham.get() == Pham::CaBaoCao { n.kieu } else { n.tim(id.get()).map_or(n.kieu, |s| n.kieu_cua(s)) }));
    let mau = Memo::new(move |_| {
        soan.noi.with(|n| match pham.get() {
            Pham::CaBaoCao => n.mau.clone(),
            _ => n.tim(id.get()).and_then(|s| n.mau_cua(s).cloned()),
        })
    });
    // Chọn bảng màu thì bỏ màu chỉnh riêng từng phần của các slide đó
    let dat = Callback::new(move |m: Option<BangMau>| {
        let p = pham.get_untracked();
        let trong = trong_pham(p, id.get_untracked(), hien.get_untracked());
        soan.noi.update(|n| {
            if p == Pham::CaBaoCao {
                n.mau.clone_from(&m);
            }
            for i in 0..n.slide.len() {
                if trong(&n.slide[i]) {
                    // "Theo kiểu" cho riêng slide này khi cả báo cáo đang có bảng màu: lấy màu gốc của kiểu slide
                    let k = n.kieu_cua(&n.slide[i]);
                    let rieng = if p == Pham::CaBaoCao { None } else { m.clone().or_else(|| n.mau.is_some().then(|| BangMau::tu(mau_goc(k)))) };
                    (n.slide[i].mau, n.slide[i].mau_rieng) = (rieng, MauRieng::default());
                }
            }
        })
    });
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
        <div>
            <div class="mb-3 flex items-center"><h2 class=format!("{TEN_KHOI} mr-auto")>"Bảng màu"</h2><button type="button" class=NUT_NHO on:click=move |_| tao.set(true)>"+ Tạo bảng màu"</button></div>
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
        </div>
    }
}

#[component]
fn TaoBangMau(soan: Soan, goc: BangMau, /// Có thì dùng luôn bảng màu vừa lưu
    #[prop(optional)] dat: Option<Callback<Option<BangMau>>>, on_dong: Callback<()>) -> impl IntoView {
    let mau = RwSignal::new(goc);
    let ten = RwSignal::new(String::new());
    let luu = Action::new(move |_: &()| baocao_luu_bang_mau(ten.get_untracked(), mau.get_untracked()));
    Effect::new(move |_| {
        if let Some(Ok(v)) = luu.value().get() {
            soan.bang_mau.set(v);
            if let Some(d) = dat {
                d.run(Some(mau.get_untracked()));
            }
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
                    <button type="button" data-main="" class=NUT_CHINH disabled=move || luu.pending().get() on:click=move |_| { luu.dispatch(()); }>{if dat.is_some() { "Lưu và dùng" } else { "Lưu" }}</button>
                </DialogActions>
            </div>
        </Dialog>
    }
}
