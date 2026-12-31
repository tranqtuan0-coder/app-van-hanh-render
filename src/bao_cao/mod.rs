//! GÓI BÁO CÁO: báo cáo tháng, quý, năm dạng PowerPoint. Phần đã chốt: `docs/giao-dien/bao-cao.md`.
//!
//! Báo cáo lưu cách dựng (`kieu::NoiDung`) và số đã tính (`kieu::KetQua`). Số lấy từ cửa `bao_cao` của từng thẻ.
//! `ve` xếp hình một slide; ảnh xem trước và file `.pptx` cùng vẽ từ đó.

pub mod api;
mod diem;
mod giao_dien;
#[cfg(feature = "ssr")]
mod goi_y;
#[cfg(feature = "ssr")]
mod ghep;
pub mod ket_hop;
pub mod kieu;
mod phan;
#[cfg(feature = "ssr")]
mod pptx;
mod so;
#[cfg(feature = "ssr")]
mod server;
#[cfg(feature = "ssr")]
mod tinh;
mod ve;

/// Đường dẫn thuần HTTP (ngoài Leptos), chỉ có trên server.
#[cfg(feature = "ssr")]
pub mod http {
    pub use super::server::anh::{gui_len, xem};
    pub use super::server::tai::tai;
}

/// Bảng số liệu cho bot Zalo, chỉ có trên server.
#[cfg(feature = "ssr")]
pub mod bot {
    pub use super::server::kho::bang_ds;
    pub use super::server::nguon::bang_thang;
}

pub mod pages {
    pub use super::giao_dien::danh_sach::DanhSachPage;
    pub use super::giao_dien::soan::SoanPage;
    pub use super::giao_dien::xem::XemPage;
}
