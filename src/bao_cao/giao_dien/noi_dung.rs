//! Bước 3: thứ tự slide, thêm, bỏ, đổi nội dung từng slide.

use leptos::{ev::PointerEvent, prelude::*};

use super::anh::HopAnh;
use super::chung::*;
use super::ke_hoach::HopKeHoach;
use super::mau_slide::HopMau;
use super::sua_slide::SuaSlide;
use super::trang_thai::{AnhSlide, Soan};
use crate::bao_cao::kieu::con_tu;
use crate::bao_cao::kieu::*;

#[derive(Clone, Copy)]
enum Hop {
    Mau,
    Anh,
    KeHoach,
}

#[component]
pub fn BuocNoiDung(soan: Soan) -> impl IntoView {
    let co = Memo::new(move |_| Some(soan.chon.get()).filter(|id| soan.noi.with(|n| n.slide.iter().any(|s| s.id == *id))));
    view! {
        <div class="grid grid-cols-[15rem_minmax(0,1fr)] items-start gap-4 xl:grid-cols-[17rem_minmax(0,1fr)_22rem]">
            <DsSlide soan />
            {move || co.get().map(|id| view! {
                <section class="flex min-w-0 flex-col gap-3">
                    <div class="overflow-hidden rounded-xl border border-ui-line"><AnhSlide soan id /></div>
                </section>
                <section class=format!("{KHOI} max-xl:col-start-2")><SuaSlide soan id /></section>
            })}
        </div>
    }
}

/// Danh sách slide bên trái: thêm, kéo đổi chỗ, bỏ.
#[component]
pub fn DsSlide(soan: Soan) -> impl IntoView {
    let ids = Memo::new(move |_| soan.noi.with(|n| n.slide.iter().map(|s| s.id).collect::<Vec<_>>()));
    let keo = RwSignal::new(None::<(u32, Option<u32>)>);
    let them = move |hien: Hien, kieu: Option<u8>| {
        let chon = soan.chon.get_untracked();
        // Slide theo nhóm cần bộ số có cột chữ gộp được; slide theo ngày cần cột ngày
        let nhom = matches!(hien, Hien::Tron | Hien::ThanhNgang | Hien::BangBieuDo);
        let bo = soan.bo_hop(nhom);
        let mut moi = 0;
        soan.noi.update(|n| {
            moi = n.id_moi();
            let mut s = Slide { id: moi, hien, kieu, ..Default::default() };
            if hien == Hien::Bia {
                (s.tieu_de, s.phu) = ("Tên phần".into(), n.ky.ten());
            } else if hien == Hien::Nhieu {
                // Lấy sẵn bốn biểu đồ đầu của báo cáo
                s.tieu_de = "Trang tổng hợp".into();
                s.o = n.slide.iter().find(|s| s.hien == Hien::OSo).map(|s| s.o.iter().take(5).cloned().collect()).unwrap_or_default();
                s.con = con_tu(&n.slide, 4);
            } else if hien == Hien::Trong {
                s.tieu_de = "Tiêu đề".into();
            } else if hien == Hien::TruocSau {
                s.tieu_de = "Hình ảnh".into();
            } else if hien == Hien::OSo {
                s.tieu_de = "Tổng quan".into();
                s.o = n.slide.iter().find(|s| s.hien == Hien::OSo).map(|s| s.o.clone()).unwrap_or_default();
                if s.o.is_empty() {
                    // Báo cáo chưa có ô số: mỗi nguồn đã chọn một ô
                    s.o = soan.bo.with_untracked(|ds| {
                        n.nguon.iter().filter_map(|k| ds.iter().find(|b| b.khoa == *k && b.so_dong > 0)).take(4).map(|b| {
                            let mut m = Slide::default();
                            m.dung_bo(b, true);
                            let ten = if m.so.is_empty() || !m.don_vi.is_empty() { b.ten.clone() } else { format!("{}: {}", b.ten, m.so.to_lowercase()) };
                            OChon { ten, bo: b.khoa.clone(), so: m.so, tinh: m.tinh, don_vi: m.don_vi, ..Default::default() }
                        }).collect()
                    });
                }
            } else if let Some(b) = &bo {
                s.dung_bo(b, n.ky.la_thang());
                if let Some(c) = b.gia_tri.keys().next().filter(|_| nhom) {
                    (s.gop, s.so, s.tinh, s.don_vi) = (Gop::Cot(c.clone()), String::new(), Tinh::Dem, "dòng".into());
                }
                s.so_sanh = matches!(hien, Hien::Duong | Hien::BangBieuDo) && n.so_voi != SoVoi::Khong;
            }
            let i = n.slide.iter().position(|s| s.id == chon).map_or(n.slide.len(), |i| i + 1);
            n.slide.insert(i, s);
            n.danh_so();
        });
        soan.chon.set(moi);
    };
    let day = move || ids.with(Vec::len) >= SLIDE_TOI_DA;
    let hop = RwSignal::new(None::<Hop>);
    let dong = Callback::new(move |_| hop.set(None));
    let them_mau = Callback::new(move |(h, kieu): (Hien, Option<u8>)| {
        if h == Hien::KeHoach {
            return hop.set(Some(Hop::KeHoach));
        }
        them(h, kieu);
    });
    view! {
        {move || hop.get().map(|h| match h {
            Hop::Mau => view! { <HopMau soan on_dong=dong chon=them_mau /> }.into_any(),
            Hop::Anh => view! { <HopAnh soan on_dong=dong /> }.into_any(),
            Hop::KeHoach => view! { <HopKeHoach soan on_dong=dong /> }.into_any(),
        })}
        <section class=format!("{KHOI} max-h-[calc(100dvh-13rem)] overflow-y-auto")>
                <div class="mb-2 flex flex-wrap gap-2">
                    <button type="button" class=NUT_NHO disabled=day data-testid="them-mau" on:click=move |_| hop.set(Some(Hop::Mau))>"+ Slide mẫu"</button>
                    <button type="button" class=NUT_NHO disabled=day data-testid="them-anh" on:click=move |_| hop.set(Some(Hop::Anh))>"+ Ảnh"</button>
                    <button type="button" class=NUT_NHO disabled=day data-testid="them-ke-hoach" on:click=move |_| hop.set(Some(Hop::KeHoach))>"+ Kế hoạch kỳ tiếp"</button>
                </div>
                <ol class="m-0 flex list-none flex-col gap-2 p-0" data-testid="ds-slide">
                    <For each=move || ids.get() key=|id| *id let:id>
                        <MotSlide soan id ids keo />
                    </For>
                </ol>
        </section>
    }
}

/// Giữ con trỏ trong lúc kéo, để bàn tay nắm không đổi khi đi qua slide khác.
fn giu(_e: &PointerEvent) {
    #[cfg(feature = "hydrate")]
    if let Some(t) = _e.current_target().and_then(|t| leptos::wasm_bindgen::JsCast::dyn_into::<web_sys::Element>(t).ok()) {
        let _ = t.set_pointer_capture(_e.pointer_id());
    }
}

/// Slide đang nằm dưới con trỏ; cuộn theo để kéo được tới slide ngoài khung.
fn slide_o(_e: &PointerEvent) -> Option<u32> {
    #[cfg(feature = "hydrate")]
    {
        let o = document().element_from_point(_e.client_x() as f32, _e.client_y() as f32)?.closest("[data-slide]").ok()??;
        if let Some(khung) = o.closest("section").ok().flatten() {
            let (r, y) = (khung.get_bounding_client_rect(), _e.client_y() as f64);
            if y > r.bottom() - 48.0 {
                khung.set_scroll_top(khung.scroll_top() + 16);
            } else if y < r.top() + 48.0 {
                khung.set_scroll_top(khung.scroll_top() - 16);
            }
        }
        return o.get_attribute("data-slide")?.parse().ok();
    }
    #[cfg(not(feature = "hydrate"))]
    None
}

#[component]
fn MotSlide(soan: Soan, id: u32, ids: Memo<Vec<u32>>, keo: RwSignal<Option<(u32, Option<u32>)>>) -> impl IntoView {
    // Chỗ nhấn chuột; đi quá 6 px mới là kéo, dưới đó vẫn là bấm chọn slide
    let tu = StoredValue::new(None::<i32>);
    let vi_tri = Memo::new(move |_| ids.with(|v| v.iter().position(|x| *x == id).unwrap_or(0)));
    let nut = "flex size-7 items-center justify-center rounded-md border border-ui-line-strong bg-ui-surface text-xs disabled:opacity-40";
    view! {
        <li
            data-slide=id
            class=move || format!("cursor-tay-mo rounded-lg border-2 p-1 active:cursor-tay-nam [&_img]:pointer-events-none {} {}", if soan.chon.get() == id { "border-ui-accent-2" } else { "border-ui-line" }, match keo.get() {
                Some((k, _)) if k == id => "opacity-50",
                Some((k, Some(d))) if k != id && d == id => "ring-2 ring-ui-accent-2",
                _ => "",
            })
            on:pointerdown=move |e| if e.button() == 0 && e.pointer_type() == "mouse" { tu.set_value(Some(e.client_y())) }
            on:pointermove=move |e| {
                // Nhả chuột ở ngoài thẻ thì không nhận được pointerup
                if e.buttons() & 1 == 0 {
                    tu.set_value(None);
                }
                let Some(y) = tu.get_value() else { return };
                if keo.get_untracked().is_none() {
                    if (e.client_y() - y).abs() < 6 {
                        return;
                    }
                    giu(&e);
                }
                let moi = Some((id, slide_o(&e)));
                if keo.get_untracked() != moi {
                    keo.set(moi);
                }
            }
            on:pointerup=move |_| {
                tu.set_value(None);
                if let Some((k, Some(d))) = keo.try_update(Option::take).flatten() {
                    if let Some(toi) = ids.get_untracked().iter().position(|x| *x == d).filter(|_| d != k) {
                        soan.doi_cho(k, toi);
                    }
                }
            }
            on:pointercancel=move |_| { tu.set_value(None); keo.set(None) }
            on:dragstart=move |e| e.prevent_default()
        >
            <button type="button" class="block w-full cursor-[inherit] text-left" on:click=move |_| soan.chon.set(id)>
                <div class=move || if soan.lay(id, |s| s.an) { "relative opacity-40" } else { "relative" }><AnhSlide soan id /></div>
                <span class="mt-1 block truncate px-0.5 text-xs">{move || format!("{}. {}{}", vi_tri.get() + 1, if soan.lay(id, |s| s.an) { "(Ẩn) " } else { "" }, soan.lay(id, |s| s.tieu_de.clone()))}</span>
            </button>
            <div class="mt-1 flex gap-1">
                <button type="button" class=nut aria-label="Đưa lên" disabled=move || vi_tri.get() == 0 on:click=move |_| soan.doi_cho(id, vi_tri.get_untracked() - 1)>"↑"</button>
                <button type="button" class=nut aria-label="Đưa xuống" disabled={move || vi_tri.get() + 1 >= ids.with(Vec::len)} on:click=move |_| soan.doi_cho(id, vi_tri.get_untracked() + 1)>"↓"</button>
                {move || soan.lay(id, |s| s.xem_lai).then(|| view! { <button type="button" class="self-center rounded-full bg-ui-warn-bg px-2 text-xs font-semibold text-ui-warn-ink" title="Bấm khi đã xem lại" on:click=move |_| soan.sua(id, |s| s.xem_lai = false)>"Cần xem lại"</button> })}
                <button type="button" class=format!("{nut} ml-auto text-ui-count-3-ink") aria-label="Bỏ slide" disabled=move || ids.with(Vec::len) == 1 on:click=move |_| soan.bo_slide(id)>"×"</button>
            </div>
        </li>
    }
}
