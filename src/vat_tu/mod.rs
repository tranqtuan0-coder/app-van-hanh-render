//! GÓI VẬT TƯ: danh sách vật tư, thiết bị dụng cụ; nhập, xuất, chuyển kho, kiểm kê. Dữ liệu ở database (nhóm `vat_tu`);
//! Google Sheet: nguồn đồng bộ theo lịch ở Cài đặt dữ liệu › Vật tư (như các thẻ khác), hoặc đưa vào một lần. App không ghi lên Sheet.
//!
//! Gói đóng kín giống Năng Lượng; ranh giới được canh bằng `tests/vat_tu_isolation.rs`. Phần đã chốt: `docs/giao-dien/vat-tu.md`.
//!
//! | Cửa | Nội dung | Ai dùng |
//! |---|---|---|
//! | `api` | hàm server (`/api/vattu/...`) và kiểu dữ liệu | thẻ Trang chủ, bong bóng, giao diện |
//! | `pages` | các trang `/vat-tu/...` | `src/app.rs` |
//! | `http` | xuất Excel/CSV, gửi và xem ảnh | `src/main.rs` |
//! | `sync` | đồng bộ nguồn Google Sheet | `server/scheduler.rs` |
//! | `bao_cao` | bảng số liệu cho thẻ Báo cáo: nhập xuất, danh sách | `src/bao_cao` |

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

/// Đồng bộ nguồn Google Sheet (bộ lập lịch), chỉ có trên server.
#[cfg(feature = "ssr")]
pub mod sync {
    pub use super::server::dong_bo::chay_nguon;
}

/// Bộ số cho thẻ Báo cáo, chỉ có trên server. Tự kiểm quyền xem của người gọi.
#[cfg(feature = "ssr")]
pub mod bao_cao {
    pub use super::server::xuat_file::{bang_kiem_ke, bao_cao as bang};
}
