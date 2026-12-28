//! Slide đang tinh chỉnh: bấm chọn từng phần, kéo để dời, kéo góc để đổi cỡ. Phím mũi tên dời, Delete xóa.

use leptos::ev::{KeyboardEvent, PointerEvent};
use leptos::html;
use leptos::prelude::*;

use super::trang_thai::{AnhSlide, Soan, CHINH};
use crate::bao_cao::kieu::*;
use crate::bao_cao::ve::hinh::{Khung, CAO, RONG};
use crate::bao_cao::ve::{dat, vung};

/// Đang kéo: phần nào, góc nào (0 = dời cả khung), chỗ bấm, khung lúc bắt đầu.
#[derive(Clone, Copy)]
struct Keo {
    id: u32,
    goc: u8,
    x: f64,
    y: f64,
    dau: Cho,
}

const NHO: f64 = 0.06;
const GOC: [(u8, &str); 4] = [(1, "-left-1.5 -top-1.5 cursor-nwse-resize"), (2, "-right-1.5 -top-1.5 cursor-nesw-resize"), (3, "-bottom-1.5 -left-1.5 cursor-nesw-resize"), (4, "-bottom-1.5 -right-1.5 cursor-nwse-resize")];

/// Chỗ mới sau khi kéo một đoạn; giữ trong slide.
fn keo_toi(k: &Keo, v: Khung, dx: f64, dy: f64) -> Cho {
    let mut c = k.dau;
    // Mép slide tính theo vùng nội dung
    let (trai, tren) = (-v.x / v.w, -v.y / v.h);
    let (phai, duoi) = (trai + RONG / v.w, tren + CAO / v.h);
    if k.goc == 0 {
        c.x = (c.x + dx).clamp(trai, (phai - c.w).max(trai));
        c.y = (c.y + dy).clamp(tren, (duoi - c.h).max(tren));
    } else {
        let (mut x1, mut y1, mut x2, mut y2) = (c.x, c.y, c.x + c.w, c.y + c.h);
        if k.goc % 2 == 1 {
            x1 = (x1 + dx).clamp(trai, x2 - NHO);
        } else {
            x2 = (x2 + dx).clamp(x1 + NHO, phai.max(x1 + NHO));
        }
        if k.goc <= 2 {
            y1 = (y1 + dy).clamp(tren, y2 - NHO);
        } else {
            y2 = (y2 + dy).clamp(y1 + NHO, duoi.max(y1 + NHO));
        }
        c = cho(x1, y1, x2 - x1, y2 - y1);
    }
    let tron = |v: f64| (v * 10000.0).round() / 10000.0;
    cho(tron(c.x), tron(c.y), tron(c.w), tron(c.h))
}

#[component]
pub fn KhungVe(soan: Soan, id: u32) -> impl IntoView {
    let o = NodeRef::<html::Div>::new();
    let keo = StoredValue::new(None::<Keo>);
    // Chỗ tạm trong lúc kéo; thả tay mới ghi vào báo cáo nên slide không phải vẽ lại liên tục
    let tam = RwSignal::new(None::<(u32, Cho)>);
    let v = Memo::new(move |_| soan.noi.with(|n| n.tim(id).map(|s| vung(n, s)).unwrap_or(Khung { x: 0.0, y: 0.0, w: 1.0, h: 1.0 })));
    let cac = Memo::new(move |_| {
        soan.lay(id, |s| {
            let chinh = s.co_noi_dung_chinh().then(|| (CHINH, s.hien.ten()));
            chinh.into_iter().chain(s.phan.iter().map(|p| (p.id, p.ten()))).collect::<Vec<_>>()
        })
    });
    let cho_cua = move |p: u32| if p == CHINH { soan.lay(id, |s| s.khung.unwrap_or_default()) } else { soan.lay_phan(p, |p| p.cho) };
    let ghi = move |p: u32, c: Cho| if p == CHINH { soan.sua(id, |s| s.khung = Some(c)) } else { soan.sua_phan(p, |p| p.cho = c) };
    let bat_dau = move |e: PointerEvent, p: u32, goc: u8| {
        if e.button() != 0 {
            return;
        }
        e.stop_propagation();
        #[cfg(feature = "hydrate")]
        if let Some(t) = e.current_target().and_then(|t| leptos::wasm_bindgen::JsCast::dyn_into::<web_sys::Element>(t).ok()) {
            let _ = t.set_pointer_capture(e.pointer_id());
        }
        soan.phan.set(Some(p));
        keo.set_value(Some(Keo { id: p, goc, x: e.client_x() as f64, y: e.client_y() as f64, dau: untrack(move || cho_cua(p)) }));
    };
    let dang_keo = move |e: PointerEvent| {
        let (Some(k), Some(o)) = (keo.get_value(), o.get_untracked()) else { return };
        let (dx, dy) = (e.client_x() as f64 - k.x, e.client_y() as f64 - k.y);
        // Nhích tay khi bấm chọn thì chưa tính là kéo
        if tam.get_untracked().is_none() && dx.abs().max(dy.abs()) < 4.0 {
            return;
        }
        let v = v.get_untracked();
        tam.set(Some((k.id, keo_toi(&k, v, dx / (o.offset_width().max(1) as f64) * RONG / v.w, dy / (o.offset_height().max(1) as f64) * CAO / v.h))));
    };
    let tha = move |bo: bool| {
        keo.set_value(None);
        if let Some((p, c)) = tam.try_update(Option::take).flatten().filter(|_| !bo) {
            ghi(p, c);
        }
    };
    let phim = move |e: KeyboardEvent, p: u32| {
        let (dx, dy) = match e.key().as_str() {
            "ArrowLeft" => (-0.01, 0.0),
            "ArrowRight" => (0.01, 0.0),
            "ArrowUp" => (0.0, -0.01),
            "ArrowDown" => (0.0, 0.01),
            "Delete" if p != CHINH => {
                e.prevent_default();
                bo_phan(soan, id, p);
                return;
            }
            "Enter" | " " => {
                e.prevent_default();
                soan.phan.set(Some(p));
                return;
            }
            _ => return,
        };
        e.prevent_default();
        let k = Keo { id: p, goc: 0, x: 0.0, y: 0.0, dau: untrack(move || cho_cua(p)) };
        ghi(p, keo_toi(&k, v.get_untracked(), dx, dy));
    };
    view! {
        <div node_ref=o class="relative touch-none select-none overflow-hidden rounded-xl border border-ui-line" data-testid="khung-ve" on:pointerdown=move |_| soan.phan.set(None)>
            <AnhSlide soan id />
            <For each=move || cac.get() key=|p| *p let:p>
                {
                    let (p, ten) = p;
                    let chon = move || soan.phan.get() == Some(p);
                    let vi_tri = move || {
                        let c = tam.get().filter(|t| t.0 == p).map_or_else(|| cho_cua(p), |t| t.1);
                        let k = dat(v.get(), &c);
                        format!("left:{:.3}%;top:{:.3}%;width:{:.3}%;height:{:.3}%", k.x / RONG * 100.0, k.y / CAO * 100.0, k.w / RONG * 100.0, k.h / CAO * 100.0)
                    };
                    view! {
                        <div
                            role="button"
                            tabindex="0"
                            aria-label=ten
                            aria-pressed=move || chon().to_string()
                            data-phan=p
                            class=move || format!("absolute cursor-tay-mo outline-none active:cursor-tay-nam {}", if chon() { "z-10 ring-2 ring-ui-accent-2" } else { "hover:ring-2 hover:ring-ui-accent-2/50 focus-visible:ring-2 focus-visible:ring-ui-accent-2/50" })
                            style=vi_tri
                            on:pointerdown=move |e| bat_dau(e, p, 0)
                            on:pointermove=dang_keo
                            on:pointerup=move |_| tha(false)
                            on:pointercancel=move |_| tha(true)
                            on:keydown=move |e| phim(e, p)
                        >
                            {move || chon().then(|| GOC.map(|(g, lop)| view! {
                                <span class=format!("absolute size-3.5 rounded-full border-2 border-ui-accent-2 bg-ui-surface {lop}") data-goc=g on:pointerdown=move |e| bat_dau(e, p, g)></span>
                            }).collect_view())}
                        </div>
                    }
                }
            </For>
        </div>
    }
}

/// Bỏ một phần; không còn phần nào thì nội dung chính lấy lại cả vùng.
pub fn bo_phan(soan: Soan, slide: u32, p: u32) {
    soan.phan.set(None);
    soan.sua(slide, |s| {
        s.phan.retain(|x| x.id != p);
        if s.phan.is_empty() {
            s.khung = None;
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keo_giu_trong_slide() {
        let v = Khung { x: 0.6, y: 1.4, w: 12.1, h: 5.45 };
        let k = |goc| Keo { id: 1, goc, x: 0.0, y: 0.0, dau: cho(0.5, 0.5, 0.3, 0.3) };
        for goc in 0..=4 {
            for (dx, dy) in [(9.0, 9.0), (-9.0, -9.0), (0.1, -0.1), (-9.0, 9.0)] {
                let o = keo_toi(&k(goc), v, dx, dy);
                let (x, y) = (v.x + o.x * v.w, v.y + o.y * v.h);
                assert!(x >= -0.01 && y >= -0.01 && x + o.w * v.w <= RONG + 0.01 && y + o.h * v.h <= CAO + 0.01 && o.w >= NHO - 0.001 && o.h >= NHO - 0.001, "góc {goc} {dx} {dy}: {o:?}");
            }
        }
        assert_eq!(keo_toi(&k(4), v, 0.1, 0.05), cho(0.5, 0.5, 0.4, 0.35));
        assert_eq!(keo_toi(&k(1), v, 0.1, 0.05), cho(0.6, 0.55, 0.2, 0.25));
    }
}
