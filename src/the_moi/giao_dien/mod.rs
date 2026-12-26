//! Giao diện thẻ tự tạo: Tổng quan, Danh sách, Nhập. Cả ba trang dựng theo cấu hình của thẻ nên thẻ nào cũng dùng chung.

mod bang;
pub(super) mod chung;
mod danh_sach;
mod form;
mod nhap;
mod tong_quan;

pub use danh_sach::DanhSachPage;
pub use nhap::NhapPage;
pub use tong_quan::TongQuanPage;
