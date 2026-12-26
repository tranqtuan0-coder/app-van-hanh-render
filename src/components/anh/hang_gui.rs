//! Gửi ảnh ngầm: form lưu xong phần chữ là đóng ngay, ảnh gửi tiếp phía sau, có dòng "Đang gửi ảnh 1/3…" góc màn hình.
//! Mất mạng thì tự gửi lại; máy chủ từ chối thì báo câu lỗi. Đang gửi mà đóng trang thì trình duyệt hỏi lại (`ket-noi.js`).

use leptos::prelude::*;
use leptos::task::spawn_local;

use super::nen::{cho, gui, tham_so, Picked, MAT_MANG, MAY_CHU_BAN};
use crate::components::toast::Toasts;

/// Số lần gửi mỗi ảnh khi mất mạng, máy chủ lỗi tạm, và số giây chờ trước lần sau.
const CHO: [i32; 4] = [2, 5, 10, 20];

/// Gửi một ảnh, mất mạng hoặc máy chủ lỗi tạm thì chờ rồi gửi lại. `url` phải giúp máy chủ nhận ra lần gửi lại (không lưu ảnh 2 lần).
pub async fn gui_ben(url: &str, p: &Picked) -> Result<String, String> {
    let mut kq = gui(url, p).await;
    for giay in CHO {
        if !matches!(&kq, Err(m) if m == MAT_MANG || m == MAY_CHU_BAN) {
            break;
        }
        cho(giay * 1000).await;
        kq = gui(url, p).await;
    }
    kq
}

#[derive(Clone, Copy)]
pub struct HangGuiAnh {
    /// Số lượt form đang gửi ảnh
    dang: RwSignal<usize>,
    /// Tăng mỗi khi một lượt gửi xong: trang đang hiện ảnh đọc lại
    xong: RwSignal<u32>,
}

impl HangGuiAnh {
    #[allow(clippy::new_without_default)]
    pub fn new() -> Self {
        Self { dang: RwSignal::new(0), xong: RwSignal::new(0) }
    }

    /// Đọc trong nguồn của Resource để tải lại khi có ảnh mới gửi xong.
    pub fn theo_doi(&self) -> u32 {
        self.xong.get()
    }

    /// Đang gửi ảnh (trình duyệt hỏi trước khi đóng trang); mỗi lần `true` phải có một lần `false`.
    pub fn danh_dau(&self, them: bool) {
        self.dang.update(|n| *n = if them { *n + 1 } else { n.saturating_sub(1) });
        #[cfg(feature = "hydrate")]
        if let Some(goc) = document().document_element() {
            let _ = if self.dang.get_untracked() > 0 { goc.set_attribute("data-dang-gui", "1") } else { goc.remove_attribute("data-dang-gui") };
        }
    }

    /// Gửi `picks` tới `url` (đã có `?`). `ten`: tên phiếu/mục để báo khi có ảnh không gửi được;
    /// `goi_y`: cách gửi lại (trống = không có chỗ gửi lại); `khi_xong`: gọi ngay trước khi báo trang đọc lại.
    pub fn gui(&self, url: String, picks: Vec<Picked>, ten: String, goi_y: &'static str, toasts: Toasts, khi_xong: impl FnOnce() + 'static) {
        if picks.is_empty() {
            return;
        }
        let hang = *self;
        hang.danh_dau(true);
        spawn_local(async move {
            let tong = picks.len();
            let vat = if picks[0].xem().is_empty() { "file" } else { "ảnh" };
            let (mut hong, mut loi) = (0, None::<String>);
            for (i, p) in picks.iter().enumerate() {
                let dong = toasts.giu(format!("Đang gửi {vat} {}/{tong}…", i + 1));
                // Cùng một mã cho mọi lần gửi lại: máy chủ nhận rồi mà trả lời bị mất thì không lưu ảnh 2 lần
                let kq = gui_ben(&format!("{url}&lan={}", tham_so(&ma_lan())), p).await;
                toasts.bo(dong);
                if let Err(m) = kq {
                    hong += 1;
                    loi.get_or_insert(m);
                }
            }
            hang.danh_dau(false);
            khi_xong();
            hang.xong.update(|n| *n += 1);
            if hong > 0 {
                toasts.push(false, format!("{}: {hong} {vat} chưa gửi được ({}). {goi_y}", ten.trim_end_matches('.'), loi.unwrap_or_default().trim_end_matches('.')));
            } else {
                toasts.push(true, format!("Đã gửi {tong} {vat}."));
            }
        });
    }
}

fn ma_lan() -> String {
    #[cfg(feature = "hydrate")]
    {
        use web_sys::js_sys::{Date, Math};
        format!("{:x}{:x}", Date::now() as u64, (Math::random() * 1e15) as u64)
    }
    #[cfg(not(feature = "hydrate"))]
    String::new()
}
