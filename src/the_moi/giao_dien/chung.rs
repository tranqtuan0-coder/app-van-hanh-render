//! Phần dùng chung của các trang thẻ tự tạo.

use leptos::prelude::*;
use leptos_router::hooks::use_params_map;

pub use crate::components::ui::form_chung::*;
use crate::apps::AppDef;
use crate::components::anh::AnhMuc;
use crate::the_moi::api::DongXem;
use crate::the_tu_tao::{so_cua, LoaiO, TheTuTao};

/// Nút chính theo màu riêng của thẻ.
pub const NUT_MAU: &str = "inline-flex h-10 items-center justify-center whitespace-nowrap rounded-lg bg-[var(--app)] px-4 text-sm font-semibold text-ui-surface no-underline disabled:cursor-not-allowed disabled:opacity-60";

/// Thẻ đang mở, theo đường dẫn.
#[derive(Clone, Copy)]
pub struct DangMo {
    pub so: i32,
    pub app: &'static AppDef,
}

impl DangMo {
    pub fn khoa(self) -> &'static str {
        self.app.key
    }
    pub fn duong(self, duoi: &str) -> String {
        format!("/the/{}{duoi}", self.app.key)
    }
    pub fn tinh_nang(self, duoi: &str) -> &'static str {
        crate::giao_dien::giu(&format!("{}.{duoi}", self.app.key))
    }
}

/// Dựng trang theo thẻ trên đường dẫn. Đổi sang thẻ tự tạo khác thì dựng lại cả trang.
pub fn theo_the<V: IntoView + 'static>(trang: fn(DangMo) -> V) -> impl IntoView {
    let q = use_params_map();
    let khoa = Memo::new(move |_| q.with(|q| q.get("khoa").unwrap_or_default()));
    move || {
        let k = khoa.get();
        match so_cua(&k).zip(crate::apps::find(&k)) {
            Some((so, app)) => trang(DangMo { so, app }).into_any(),
            None => view! { <p class=TRONG>"Thẻ này không còn."</p> }.into_any(),
        }
    }
}

/// Màu nhãn của ô Chọn danh sách, đoán theo chữ: xong, đạt = xanh; chưa, hỏng = cam; còn lại trung tính.
fn mau_nhan(v: &str) -> &'static str {
    let v = v.to_lowercase();
    let co = |ds: &[&str]| ds.iter().any(|t| v.contains(t));
    if co(&["chưa", "không", "hỏng", "lỗi", "dở", "trễ", "hủy", "chờ", "hết"]) {
        "bg-ui-warn-bg text-ui-warn-ink"
    } else if co(&["xong", "đạt", "tốt", "hoàn thành", "đã ", "nhập", "ok"]) {
        "bg-ui-beo-bg text-ui-beo-ink"
    } else {
        "bg-ui-due-bg text-ui-ink-3"
    }
}

pub fn nhan(v: String) -> AnyView {
    let mau = mau_nhan(&v);
    view! { <span class=format!("inline-block rounded-full px-2 py-0.5 text-xs font-semibold {mau}")>{v}</span> }.into_any()
}

/// (mã, tên, loại) của mọi cột: ô nhập rồi tới ô tự tính.
pub fn cac_cot(t: &TheTuTao) -> Vec<(String, String, LoaiO)> {
    let tinh = t.tinh_dong.iter().map(|x| (x.ma.clone(), x.ten.clone(), LoaiO::So));
    let mut ra: Vec<_> = t.o.iter().filter(|o| !o.loai.la_tep()).map(|o| (o.ma.clone(), o.ten.clone(), o.loai)).chain(tinh).collect();
    // Ảnh, file đứng cuối, sau các số
    ra.extend(t.o.iter().filter(|o| o.loai.la_tep()).map(|o| (o.ma.clone(), o.ten.clone(), o.loai)));
    ra
}

/// Các file của một ô: (mã, tên).
pub fn cac_tep(d: &DongXem, ma: &str) -> Vec<(String, String)> {
    let ids = d.d.get(ma).map(|v| v.as_str()).unwrap_or_default();
    ids.split(',').filter(|s| !s.is_empty()).map(|id| (id.to_string(), d.tep.get(id).cloned().unwrap_or_default())).collect()
}

pub fn tep_url(m: DangMo, id: &str) -> String {
    m.duong(&format!("/tep/{id}"))
}

pub fn anh_cua(m: DangMo, d: &DongXem, ma: &str) -> Vec<AnhMuc> {
    cac_tep(d, ma).into_iter().map(|(id, _)| AnhMuc { url: tep_url(m, &id), ten: d.ngay.clone(), nhan: None }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mau_theo_chu() {
        assert_eq!(mau_nhan("Chưa xong"), mau_nhan("Hỏng"));
        assert_eq!(mau_nhan("Xong"), mau_nhan("Đạt"));
        assert_ne!(mau_nhan("Xong"), mau_nhan("Chưa xong"));
    }

    #[test]
    fn anh_dung_cuoi() {
        for m in crate::the_tu_tao::mau::MAU {
            let c = cac_cot(&(m.tao)());
            let dau = c.iter().position(|c| c.2.la_tep()).unwrap_or(c.len());
            assert!(c[dau..].iter().all(|c| c.2.la_tep()), "{}", m.ten);
        }
    }
}
