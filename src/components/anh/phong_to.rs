//! Xem ảnh phóng to (cách làm: `docs/giao-dien/sua-chua.md` dòng CHỐT ảnh phóng to; điểm tự chọn `read.md` mục 9n).
//!
//! - Máy tính (`(hover: hover) and (pointer: fine)`): rê chuột vào ảnh nhỏ (giữ 0,25 giây) → ảnh lớn vừa màn hình.
//!   Rời chuột khỏi ảnh lớn, bấm ✕ hoặc Esc → ẩn. Bấm vào ảnh nhỏ (hoặc bấm khi ảnh lớn đang hiện) → ảnh lớn ở lại,
//!   chỉ ẩn khi bấm ✕ / Esc. Ảnh lớn hiện ra mà chuột không nằm trên nó: rời khỏi chỗ ảnh nhỏ cũng ẩn.
//!   Ẩn xong mà chuột còn nằm yên trên ảnh nhỏ thì không tự mở lại (phải di chuột ra rồi vào lại).
//!   Ảnh hiện ra ngay dưới con chuột đứng yên (vừa chọn ảnh xong) cũng không mở.
//! - Điện thoại (cảm ứng): chạm ảnh nhỏ → phóng to; chạm ✕ hoặc chạm ra ngoài ảnh → ẩn; vuốt trái/phải → chuyển ảnh;
//!   chạm hai lần → phóng gấp 2,5 lần, kéo để xem, chạm hai lần nữa → về như cũ.
//! - Nhiều ảnh: nút ‹ › và phím ← → chuyển ảnh.

use std::time::Duration;
use leptos::prelude::*;
use super::khung::{trang_thai, Tai};
use super::{AnhKhung, AnhMuc, CO_ANH};
use crate::components::ui::close_on_escape;

/// Thời gian giữ chuột trên ảnh nhỏ trước khi phóng to (lướt qua thì không mở).
const CHO_RE: Duration = Duration::from_millis(250);
/// Hai lần chạm cách nhau không quá chừng này (mili giây) là chạm hai lần.
const CHAM_HAI: f64 = 300.0;
/// Vuốt ngang từ chừng này (px) thì chuyển ảnh.
const VUOT: i32 = 48;

/// Trạng thái phóng to của một nhóm ảnh nhỏ (một `AnhPhongTo` dùng chung cho cả nhóm).
#[derive(Clone, Copy)]
pub struct PhongTo {
    mo: RwSignal<Option<usize>>,
    giu: RwSignal<bool>,
    da_vao: StoredValue<bool>,
    /// Khung ảnh nhỏ vừa rê chuột vào: trái, trên, phải, dưới
    vung: StoredValue<Option<[f64; 4]>>,
    hen: StoredValue<Option<TimeoutHandle>>,
    /// Chỗ chuột vừa vào ảnh nhỏ, chờ một lần chuột di chuyển thật tại đúng chỗ đó mới hẹn mở
    vao: StoredValue<Option<(i32, i32)>>,
    /// Đang phóng thêm (chạm hai lần): bề ngang ảnh, px
    to: RwSignal<Option<f64>>,
    /// Vị trí chuột gần nhất mà khung này biết
    cuoi: StoredValue<(i32, i32)>,
    /// Vị trí chuột lúc ảnh lớn vừa ẩn: trình duyệt báo "chuột vào ảnh nhỏ" ngay tại đó (chuột không di chuyển)
    /// thì không mở lại
    chan: StoredValue<Option<(i32, i32)>>,
}

impl Default for PhongTo {
    fn default() -> Self {
        Self::new()
    }
}

impl PhongTo {
    pub fn new() -> Self {
        Self {
            mo: RwSignal::new(None),
            giu: RwSignal::new(false),
            da_vao: StoredValue::new(false),
            vung: StoredValue::new(None),
            hen: StoredValue::new(None),
            vao: StoredValue::new(None),
            to: RwSignal::new(None),
            cuoi: StoredValue::new((0, 0)),
            chan: StoredValue::new(None),
        }
    }

    fn huy_hen(self) {
        if let Some(h) = self.hen.try_update_value(|h| h.take()).flatten() {
            h.clear();
        }
    }

    /// Mở ảnh thứ `i` và giữ tới khi người dùng đóng.
    pub fn mo_giu(self, i: usize) {
        self.mo_ra(i, true);
    }

    fn mo_ra(self, i: usize, giu: bool) {
        self.huy_hen();
        let _ = self.da_vao.try_set_value(false);
        let _ = self.chan.try_set_value(None);
        let _ = self.to.try_set(None);
        let _ = self.giu.try_set(giu);
        let _ = self.mo.try_set(Some(i));
    }

    pub fn dong(self) {
        self.huy_hen();
        let _ = self.chan.try_set_value(self.cuoi.try_get_value());
        let _ = self.giu.try_set(false);
        let _ = self.mo.try_set(None);
    }

    /// Vuốt không bị trình duyệt giành làm cuộn trang; đang phóng thêm thì kéo để xem. Đặt ở cả khung cuộn của ảnh.
    fn cham_tay(self) -> &'static str {
        if self.to.get().is_some() { "manipulation" } else { "pinch-zoom" }
    }

    fn chuot(self, e: &leptos::ev::MouseEvent) {
        let _ = self.cuoi.try_set_value((e.client_x(), e.client_y()));
    }

    fn chuot_vao(self, e: &leptos::ev::MouseEvent) {
        let p = (e.client_x(), e.client_y());
        if self.chan.try_get_value().flatten() != Some(p) {
            let _ = self.chan.try_set_value(None);
            let _ = self.vao.try_set_value(Some(p));
        }
    }

    fn chuot_ra(self) {
        self.huy_hen();
        let _ = self.chan.try_set_value(None);
        let _ = self.vao.try_set_value(None);
    }

    /// Chuột đi vào thật thì lần di chuyển đầu trùng chỗ vừa vào. Ảnh hiện ra dưới chuột đứng yên thì lần di chuyển đầu ở
    /// chỗ khác: không mở, đợi chuột ra rồi vào lại.
    fn hen_mo(self, i: usize, e: &leptos::ev::MouseEvent, vung: impl Fn() -> Option<[f64; 4]>) {
        if (e.movement_x(), e.movement_y()) == (0, 0) || self.vao.try_update_value(|v| v.take()).flatten() != Some((e.client_x(), e.client_y())) {
            return;
        }
        self.chuot(e);
        self.huy_hen();
        let _ = self.vung.try_set_value(vung());
        let h = set_timeout_with_handle(
            move || {
                if self.mo.try_get_untracked() == Some(None) {
                    self.mo_ra(i, false);
                }
            },
            CHO_RE,
        )
        .ok();
        let _ = self.hen.try_set_value(h);
    }

    /// Ảnh lớn đang hiện do rê chuột (chưa bấm giữ), chuột chưa vào ảnh lớn và đã rời chỗ ảnh nhỏ.
    fn roi_cho_anh_nho(self, x: f64, y: f64) -> bool {
        !self.giu.get_untracked()
            && !self.da_vao.get_value()
            && self.vung.get_value().map_or(true, |[l, t, r, b]| x < l || x > r || y < t || y > b)
    }
}

/// Thiết bị có chuột (máy tính); điện thoại/máy tính bảng cảm ứng trả `false`.
fn may_tinh() -> bool {
    #[cfg(feature = "hydrate")]
    {
        web_sys::window()
            .and_then(|w| w.match_media("(hover: hover) and (pointer: fine)").ok().flatten())
            .is_some_and(|m| m.matches())
    }
    #[cfg(not(feature = "hydrate"))]
    {
        false
    }
}

#[allow(unused_variables)]
fn khung(nut: NodeRef<leptos::html::Button>) -> Option<[f64; 4]> {
    #[cfg(feature = "hydrate")]
    {
        nut.get_untracked().map(|b| {
            let r = b.get_bounding_client_rect();
            [r.left(), r.top(), r.right(), r.bottom()]
        })
    }
    #[cfg(not(feature = "hydrate"))]
    {
        None
    }
}

/// Một ảnh nhỏ bấm/rê chuột để phóng to (ảnh thứ `i` trong danh sách của `AnhPhongTo` cùng `pt`).
#[component]
pub fn AnhNho(
    pt: PhongTo,
    #[prop(into)] i: Signal<usize>,
    #[prop(into)] src: String,
    #[prop(into)] ten: String,
    #[prop(default = None)] nhan: Option<String>,
    #[prop(default = CO_ANH)] co: &'static str,
) -> impl IntoView {
    let nut = NodeRef::<leptos::html::Button>::new();
    let goi_y = format!("Phóng to ảnh {ten}");
    let tieu_de = ten.clone();
    view! {
        <button
            type="button"
            node_ref=nut
            title=tieu_de
            aria-label=goi_y
            class="relative block shrink-0 cursor-zoom-in rounded-lg focus:outline-none focus-visible:ring-2 focus-visible:ring-ui-accent-2"
            on:mouseenter=move |e| if may_tinh() { pt.chuot_vao(&e) }
            on:mousemove=move |e| if may_tinh() { pt.hen_mo(i.get_untracked(), &e, || khung(nut)) }
            on:mouseleave=move |_| pt.chuot_ra()
            on:click=move |e| { pt.chuot(&e); pt.mo_ra(i.get_untracked(), true) }
        >
            <AnhKhung src alt=ten co />
            <span class="pointer-events-none absolute inset-0 rounded-lg border border-ui-line-strong"></span>
            {nhan.map(|n| view! { <span class="absolute bottom-0 left-0 right-0 rounded-b-lg bg-ui-surface/90 px-1 text-center text-[0.625rem] text-ui-warn-ink">{n}</span> })}
        </button>
    }
}

/// Lớp phóng to của nhóm `pt`; chỉ dựng khi đang mở.
#[component]
pub fn AnhPhongTo(pt: PhongTo, #[prop(into)] anh: Signal<Vec<AnhMuc>>) -> impl IntoView {
    let dang_mo = Memo::new(move |_| pt.mo.get().is_some());
    move || dang_mo.get().then(|| view! { <LopPhongTo pt anh /> })
}

/// Màu viết thẳng mã màu: lớp phủ luôn tối, không theo bảng màu sáng của app (`style/tailwind.css` đổi `white`, `slate-*`).
const NUT: &str = "absolute flex items-center justify-center rounded-full bg-black/60 text-[#fff] transition hover:bg-[#ffffff40]";

/// Nút ‹ ›: điện thoại ở hai góc dưới (không đè lên ảnh), máy tính ở giữa hai mép.
const CHUYEN: &str = "bottom-3 size-11 text-3xl sm:bottom-auto sm:top-1/2 sm:-translate-y-1/2";

/// Ảnh lớn: dấu chờ khi đang tải, câu báo khi lỗi, chạm hai lần để phóng thêm (cảm ứng).
#[component]
fn AnhLon(pt: PhongTo, url: String, ten: String) -> impl IntoView {
    let (img, cuon) = (NodeRef::<leptos::html::Img>::new(), NodeRef::<leptos::html::Div>::new());
    let tt = trang_thai(img);
    let truoc = StoredValue::new(-CHAM_HAI);
    let cham_hai = move |e: &leptos::ev::MouseEvent| {
        if e.time_stamp() - truoc.get_value() > CHAM_HAI {
            truoc.set_value(e.time_stamp());
            return;
        }
        truoc.set_value(-CHAM_HAI);
        if pt.to.get_untracked().is_some() {
            pt.to.set(None);
            return;
        }
        #[cfg(feature = "hydrate")]
        if let (Some(i), Some(c)) = (img.get_untracked(), cuon.get_untracked()) {
            let r = i.get_bounding_client_rect();
            let (tx, ty) = ((e.client_x() as f64 - r.left()) / r.width(), (e.client_y() as f64 - r.top()) / r.height());
            pt.to.set(Some(r.width() * 2.5));
            // Chỗ vừa chạm vào giữa khung nhìn
            request_animation_frame(move || {
                let r = i.get_bounding_client_rect();
                c.set_scroll_left((tx * r.width()) as i32 - c.client_width() / 2);
                c.set_scroll_top((ty * r.height()) as i32 - c.client_height() / 2);
            });
        }
    };
    let khong = move || pt.to.get().map(|_| "none");
    view! {
        <div node_ref=cuon style:touch-action=move || pt.cham_tay() class="max-h-[calc(100dvh-8.5rem)] max-w-[calc(100vw-2rem)] overflow-auto overscroll-contain rounded-lg shadow-2xl sm:max-h-[calc(100dvh-7.5rem)] sm:max-w-[calc(100vw-8rem)]">
            <img
                node_ref=img
                src=url
                alt=ten
                class="block max-h-[calc(100dvh-8.5rem)] max-w-[calc(100vw-2rem)] sm:max-h-[calc(100dvh-7.5rem)] sm:max-w-[calc(100vw-8rem)]"
                class:hidden=move || tt.get() == Tai::Loi
                style:width=move || pt.to.get().map(|w| format!("{w}px"))
                style:max-width=khong
                style:max-height=khong
                on:load=move |_| tt.set(Tai::Duoc)
                on:error=move |_| tt.set(Tai::Loi)
                on:click=move |e| { e.stop_propagation(); if may_tinh() { let _ = pt.giu.try_set(true); } else { cham_hai(&e) } }
                on:mouseenter=move |_| { pt.da_vao.try_set_value(true); }
                on:mouseleave=move |e| { pt.chuot(&e); if !pt.giu.get_untracked() { pt.dong() } }
            />
        </div>
        {move || match tt.get() {
            Tai::Cho => Some(view! { <span class="my-16 size-10 animate-spin rounded-full border-4 border-[#ffffff40] border-t-[#fff]" role="status" aria-label="Đang tải ảnh"></span> }.into_any()),
            Tai::Loi => Some(view! { <p class="m-0 text-sm text-[#e5e7eb]" role="alert">"Không tải được ảnh."</p> }.into_any()),
            Tai::Duoc => None,
        }}
    }
}

#[component]
fn LopPhongTo(pt: PhongTo, anh: Signal<Vec<AnhMuc>>) -> impl IntoView {
    // Esc đóng ảnh trước, hộp thoại bên dưới (nếu có) giữ nguyên
    close_on_escape(Callback::new(move |_| pt.dong()));
    let so = move || anh.with(|v| v.len());
    let chi_so = move || pt.mo.get().unwrap_or(0).min(so().saturating_sub(1));
    let buoc = move |d: isize| {
        let n = so() as isize;
        if n > 1 {
            let i = (pt.mo.get_untracked().unwrap_or(0) as isize + d).rem_euclid(n);
            let _ = pt.to.try_set(None);
            let _ = pt.mo.try_set(Some(i as usize));
        }
    };
    let phim = window_event_listener(leptos::ev::keydown, move |e| match e.key().as_str() {
        "ArrowLeft" => buoc(-1),
        "ArrowRight" => buoc(1),
        _ => {}
    });
    on_cleanup(move || phim.remove());
    // Chỗ ngón tay chạm xuống; hai ngón (thu phóng của máy) thì trình duyệt báo `pointercancel`
    let cham = StoredValue::new(None::<(i32, i32)>);
    let vuot = move |e: &leptos::ev::PointerEvent| {
        let Some((x, y)) = cham.try_update_value(|c| c.take()).flatten() else { return };
        let (dx, dy) = (e.client_x() - x, e.client_y() - y);
        if pt.to.get_untracked().is_none() && dx.abs() >= VUOT && dx.abs() > 2 * dy.abs() {
            buoc(if dx < 0 { 1 } else { -1 });
        }
    };

    view! {
        <div
            class="fixed inset-0 z-[70] flex items-center justify-center bg-black/80 p-4 sm:px-16 sm:py-12"
            role="dialog"
            aria-modal="true"
            aria-label="Ảnh phóng to"
            data-anh-phong-to=""
            style:touch-action=move || pt.cham_tay()
            on:pointerdown=move |e| cham.set_value((e.pointer_type() == "touch" && e.is_primary()).then(|| (e.client_x(), e.client_y())))
            on:pointercancel=move |_| cham.set_value(None)
            on:pointerup=move |e| vuot(&e)
            // Máy tính: bấm = giữ ảnh lại. Cảm ứng: chạm ra ngoài ảnh = đóng.
            on:click=move |_| if may_tinh() { let _ = pt.giu.try_set(true); } else { pt.dong() }
            on:mousemove=move |e| {
                pt.chuot(&e);
                if may_tinh() && pt.roi_cho_anh_nho(e.client_x() as f64, e.client_y() as f64) { pt.dong() }
            }
        >
            {move || anh.with(|v| v.get(chi_so()).cloned()).map(|a| view! {
                <figure class="m-0 flex max-h-full max-w-full flex-col items-center gap-2">
                    <AnhLon pt url=a.url ten=a.ten.clone() />
                    <figcaption class="max-w-full truncate text-center text-xs text-[#e5e7eb]">
                        {a.ten}
                        {a.nhan.map(|n| view! { <span class="text-[#fcd34d]">{format!(" · {n}")}</span> })}
                        {move || (so() > 1).then(|| format!(" · {}/{}", chi_so() + 1, so()))}
                    </figcaption>
                </figure>
            })}
            <button type="button" aria-label="Đóng ảnh" class=format!("{NUT} right-3 top-3 size-10 text-xl") on:click=move |e| { e.stop_propagation(); pt.dong(); }>"✕"</button>
            {move || (so() > 1).then(|| view! {
                <button type="button" aria-label="Ảnh trước" class=format!("{NUT} {CHUYEN} left-3 sm:left-2") on:click=move |e| { e.stop_propagation(); buoc(-1); }>"‹"</button>
                <button type="button" aria-label="Ảnh sau" class=format!("{NUT} {CHUYEN} right-3 sm:right-2") on:click=move |e| { e.stop_propagation(); buoc(1); }>"›"</button>
            })}
        </div>
    }
}
