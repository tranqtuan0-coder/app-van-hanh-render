//! GÓI VẬT TƯ: danh sách vật tư, thiết bị dụng cụ; nhập, xuất, chuyển kho, kiểm kê. Dữ liệu ở database (nhóm `vat_tu`);
//! Google Sheet cũ chỉ đọc vào một lần, app không ghi lên (người dùng chốt 2a, 26/12/2026).
//!
//! Gói đóng kín giống Năng Lượng; ranh giới được canh bằng `tests/vat_tu_isolation.rs`. Phần đã chốt: `docs/giao-dien/vat-tu.md`.
//!
//! | Cửa | Nội dung | Ai dùng |
//! |---|---|---|
//! | `api` | hàm server (`/api/vattu/...`) và kiểu dữ liệu | thẻ Trang chủ, bong bóng, giao diện |
//! | `pages` | các trang `/vat-tu/...` | `src/app.rs` |
//! | `http` | xuất Excel/CSV, gửi và xem ảnh | `src/main.rs` |

pub mod api;
mod giao_dien;
#[cfg_attr(not(feature = "ssr"), allow(dead_code))]
mod logic;
#[cfg(feature = "ssr")]
mod server;

/// Các trang (gắn vào bảng đường dẫn ở `src/app.rs`).
pub mod pages {
    pub use super::giao_dien::{ChiTietPage, DanhSachPage, KiemKePage, NhapXuatPage, TongQuanPage};
}

/// Đường dẫn thuần HTTP (ngoài Leptos), chỉ có trên server.
#[cfg(feature = "ssr")]
pub mod http {
    pub use super::server::anh::{gui_len, xem};
    pub use super::server::xuat_file::export_handler;
}
