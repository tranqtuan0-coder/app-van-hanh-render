//! Ảnh trong danh sách, dùng chung cho mọi thẻ: ảnh cao bằng dòng (`AnhDong`), rê chuột vào dòng thì hiện ảnh lớn cạnh con trỏ,
//! bấm hoặc chạm vào ảnh thì phóng to. Dòng chưa có ảnh thì không hiện gì. Mỗi trang một `XemNhanh` và một `KhungXemNhanh`.

use std::time::Duration;

use leptos::{ev::MouseEvent, prelude::*, wasm_bindgen::JsValue};

use super::{AnhKhung, AnhMuc, AnhPhongTo, PhongTo};

/// Lướt qua nhanh thì không tải ảnh.
const CHO: Duration = Duration::from_millis(150);
/// Cỡ khung (px): dùng để không tràn mép màn hình.
const RONG: i32 = 288;
const CAO: i32 = 264;

type Anh = (String, String);

#[derive(Clone, Copy)]
pub struct XemNhanh {
    anh: RwSignal<Option<Anh>>,
    cho: RwSignal<(i32, i32)>,
    hen: StoredValue<Option<TimeoutHandle>>,
    /// Các ảnh của dòng vừa bấm
    nhom: RwSignal<Vec<AnhMuc>>,
    pt: PhongTo,
}

impl XemNhanh {
    pub fn new() -> Self {
        let x = Self { anh: RwSignal::new(None), cho: RwSignal::new((0, 0)), hen: StoredValue::new(None), nhom: RwSignal::new(vec![]), pt: PhongTo::new() };
        on_cleanup(move || x.huy());
        x
    }

    fn huy(self) {
        if let Some(h) = self.hen.try_update_value(|h| h.take()).flatten() {
            h.clear();
        }
    }

    /// Dòng đang chờ tải lại vẫn nhận chuột sau khi dữ liệu của nó đã hủy (L067) nên đọc bằng `try_`.
    pub fn vao(self, anh: StoredValue<Option<Anh>>, e: &MouseEvent) {
        self.huy();
        self.di(e);
        let Some(anh) = anh.try_get_value().flatten() else { return };
        let h = set_timeout_with_handle(
            move || {
                let _ = self.anh.try_set(Some(anh));
            },
            CHO,
        );
        self.hen.set_value(h.ok());
    }

    pub fn di(self, e: &MouseEvent) {
        self.cho.set((e.client_x(), e.client_y()));
    }

    pub fn ra(self) {
        self.huy();
        self.anh.set(None);
    }

    pub fn phong_to(self, anh: Vec<AnhMuc>) {
        self.ra();
        self.nhom.set(anh);
        self.pt.mo_giu(0);
    }
}

/// Ảnh đầu tiên của dòng, bấm thì xem mọi ảnh. `lop`: cỡ và chỗ đặt; trong bảng dùng `ANH_KIN_O`.
#[component]
pub fn AnhDong(anh: Vec<AnhMuc>, xem: XemNhanh, lop: &'static str) -> impl IntoView {
    let n = anh.len();
    anh.first().cloned().map(|dau| {
        view! {
            <button type="button" class=format!("block shrink-0 cursor-zoom-in overflow-hidden rounded-lg border border-ui-line-strong focus-visible:ring-2 focus-visible:ring-ui-accent-2 {lop}")
                data-anh-dong="" aria-label=format!("Phóng to ảnh {}", dau.ten)
                on:click=move |e| { e.stop_propagation(); xem.phong_to(anh.clone()) }>
                <AnhKhung src=dau.url alt="" co="size-full" day=true />
                {(n > 1).then(|| view! { <span class="absolute bottom-1 right-1 rounded-full bg-black/65 px-1.5 text-[0.6875rem] font-semibold leading-4 text-[#fff]">{n}</span> })}
            </button>
        }
    })
}

/// Ô ảnh của bảng: lớp của `<td>`, và lớp của ảnh nằm kín ô đó (ảnh không làm dòng cao thêm).
pub const TD_ANH: &str = "relative w-16 min-w-16 p-0";
pub const ANH_KIN_O: &str = "absolute inset-x-1 inset-y-0.5";

/// Góc trái trên của khung: bên phải, dưới con trỏ; hết chỗ thì lật sang trái, đẩy lên.
fn vi_tri((x, y): (i32, i32), (w, h): (i32, i32)) -> (i32, i32) {
    let trai = if x + 20 + RONG + 8 > w { x - 20 - RONG } else { x + 20 };
    (trai.max(8), (y + 16).min(h - CAO - 8).max(8))
}

fn man_hinh() -> (i32, i32) {
    let so = |v: Result<JsValue, JsValue>| v.ok().and_then(|v| v.as_f64()).unwrap_or(0.0) as i32;
    let w = window();
    (so(w.inner_width()), so(w.inner_height()))
}

#[component]
pub fn KhungXemNhanh(xem: XemNhanh) -> impl IntoView {
    let lon = move || {
        xem.anh.get().map(|(url, ten)| {
            let cho = move || {
                let (l, t) = vi_tri(xem.cho.get(), man_hinh());
                format!("left:{l}px;top:{t}px;width:{RONG}px")
            };
            view! {
                <figure
                    class="pointer-events-none fixed z-[60] m-0 rounded-xl border border-ui-line bg-ui-surface p-2 shadow-2xl"
                    data-xem-nhanh=""
                    style=cho
                >
                    <AnhKhung src=url alt=ten.clone() co="h-52 w-full" />
                    <figcaption class="truncate px-1 pt-1.5 text-xs font-semibold text-ui-ink">{ten}</figcaption>
                </figure>
            }
        })
    };
    view! { {lon} <AnhPhongTo pt=xem.pt anh=xem.nhom /> }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn khung_khong_tran_man_hinh() {
        let m = (1366, 768);
        assert_eq!(vi_tri((300, 200), m), (320, 216));
        for p in [(1300, 200), (1300, 760), (5, 760), (0, 0)] {
            let (l, t) = vi_tri(p, m);
            assert!(l >= 8 && l + RONG <= m.0 && t >= 8 && t + CAO <= m.1, "{p:?}");
        }
    }
}
