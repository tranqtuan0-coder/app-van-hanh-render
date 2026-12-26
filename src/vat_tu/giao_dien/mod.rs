//! Giao diện Vật tư: Tổng quan, Danh sách vật tư, Chi tiết, Nhập xuất, Kiểm kê.

mod cach_tinh;
mod chi_tiet;
mod chung;
mod danh_sach;
mod form_phieu;
mod form_vat_tu;
mod kiem_ke;
mod nhap_xuat;
mod sheet_kho;
mod tong_quan;

pub use chi_tiet::ChiTietPage;
pub use danh_sach::DanhSachPage;
pub use kiem_ke::KiemKePage;
pub use nhap_xuat::NhapXuatPage;
pub use tong_quan::TongQuanPage;
