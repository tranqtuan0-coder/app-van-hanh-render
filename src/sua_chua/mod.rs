//! GÓI SỬA CHỮA: yêu cầu sửa chữa thiết bị và cơ sở vật chất (cửa, bàn, ...), từ lúc báo đến lúc có kết quả. Lưu trong database
//! và ghi ra Google Sheet riêng (theo mẫu tiêu đề của bộ phận); ảnh lưu trong thư mục Google Drive riêng.
//!
//! Gói đóng kín giống Hồ sơ kỹ thuật: phần còn lại của ứng dụng chỉ dùng qua các "cửa" dưới đây. Ranh giới được canh bằng
//! `tests/sua_chua_isolation.rs`.
//!
//! | Cửa | Nội dung | Ai dùng |
//! |---|---|---|
//! | `api` | hàm server (`/api/suachua/...`) và kiểu dữ liệu | `src/apps.rs` (đối chiếu tên hàm), giao diện, danh sách thiết bị |
//! | `pages` | trang `/sua-chua` | `src/app.rs` (bảng đường dẫn) |
//! | `ui` | panel Cài đặt → Cài đặt dữ liệu → Sửa chữa, ô Bộ phận kỹ thuật ở Cài đặt giao diện, khối Sửa chữa ở Chi tiết thiết bị | trang Cài đặt, Chi tiết thiết bị |
//! | `http` | `POST /sua-chua/anh` (gửi ảnh) và `GET /sua-chua/anh/{id}` (xem ảnh) | `src/main.rs` |
//! | `sync` | việc nền: ghi Sheet, nhập dòng mới, tải ảnh lên Drive | `src/server/scheduler.rs` |
//! | `bao_cao` | bảng số liệu cho thẻ Báo cáo: phiếu báo trong kỳ, ảnh của phiếu | `src/bao_cao` |

pub mod api;
#[cfg_attr(not(feature = "ssr"), allow(dead_code))] // phần tính cho server không dùng trên trình duyệt
mod logic;
mod giao_dien;
mod settings;
#[cfg(feature = "ssr")]
mod server;
#[cfg(feature = "ssr")]
mod sheet_map;
#[cfg(feature = "ssr")]
pub mod sync;

/// Đường dẫn thuần HTTP (ngoài Leptos), chỉ có trên server.
#[cfg(feature = "ssr")]
pub mod http {
    pub use super::server::http::{photo_handler, upload_handler};
    pub use super::server::xuat_file::export_handler;
}

/// Các trang (gắn vào bảng đường dẫn ở `src/app.rs`).
pub mod pages {
    pub use super::giao_dien::{SuaChuaPage, TongQuanPage};
}

/// Thành phần giao diện đặt vào trang của module khác.
pub mod ui {
    pub use super::giao_dien::{DeviceRepairLinks, SupportDepartmentBox, TechDepartmentBox};
    pub use super::settings::SuaChuaSourcePanel;
}

/// Bộ số cho thẻ Báo cáo, chỉ có trên server. Tự kiểm quyền xem của người gọi.
#[cfg(feature = "ssr")]
pub mod bao_cao {
    pub use super::server::http::anh;
    pub use super::server::xuat_file::{bao_cao as bang, phieu_bao, phieu_co_anh, phieu_theo_ma, thay_het};
}
