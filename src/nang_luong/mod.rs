//! GÓI NĂNG LƯỢNG: số điện, nước theo ngày đọc từ Google Sheet và nhập ngay trong app. Sheet là bản gốc:
//! app ghi các ô gõ tay lên Sheet, công thức của Sheet tính tổng, rồi app đọc lại.
//!
//! Gói đóng kín giống Hồ sơ, Sửa chữa: phần còn lại của ứng dụng chỉ dùng qua các "cửa" dưới đây; ranh giới được canh
//! bằng `tests/nang_luong_isolation.rs`. Giao diện và phần đã chốt: `docs/giao-dien/nang-luong.md`.
//!
//! | Cửa | Nội dung | Ai dùng |
//! |---|---|---|
//! | `api` | hàm server (`/api/nangluong/...`) và kiểu dữ liệu | thẻ Trang chủ, hộp thoại đồng bộ, giao diện |
//! | `cot` | danh sách 4 file Sheet và cột của từng file (một chỗ duy nhất) | Cài đặt dữ liệu, kiểm tra kết nối |
//! | `pages` | các trang `/nang-luong/...` | `src/app.rs` |
//! | `ui` | 2 dòng so sánh với kỳ trước, cùng kỳ năm trước; khung Điều kiện kiểm tra | thẻ Trang chủ, Cài đặt dữ liệu |
//! | `http` | `GET /nang-luong/xuat` (Excel, CSV) | `src/main.rs` |
//! | `sync` | đồng bộ một nguồn, so tiêu đề cột, ghi lên Sheet | bộ lập lịch, Kiểm tra kết nối, hàng chờ ghi Sheet (nối ở `main.rs`) |
//! | `bao_cao` | bảng số liệu cho thẻ Báo cáo: số theo ngày của một file | `src/bao_cao` |
//!
//! Chờ bổ sung (người dùng chưa chốt, G5): tên cột Chỉ số điện tòa nhà.

pub mod api;
#[cfg(feature = "ssr")]
mod tin;
pub mod cot {
    pub use khoi_nen::nang_luong::cot::*;
}
#[cfg_attr(not(feature = "ssr"), allow(dead_code))] // phần tính ở máy chủ không dùng trên trình duyệt
mod kiem;
#[cfg_attr(not(feature = "ssr"), allow(dead_code))]
mod logic;
mod giao_dien;
#[cfg(feature = "ssr")]
mod server;

/// Các trang (gắn vào bảng đường dẫn ở `src/app.rs`).
pub mod pages {
    pub use super::giao_dien::{ChiSoToaNhaPage, DienPage, DienWCafePage, NuocThaiPage, NuocThuyCucPage, TongQuanPage};
}

/// Thành phần giao diện đặt vào trang của module khác.
pub mod ui {
    pub use super::giao_dien::{DieuKienKiem, SoSanhText};

    /// Số lượng kiểu Việt Nam ("46.675", "12,5").
    pub fn so_luong(v: f64) -> String {
        super::logic::viet_so(v, super::cot::So::Luong)
    }
}

/// Đường dẫn thuần HTTP (ngoài Leptos), chỉ có trên server.
#[cfg(feature = "ssr")]
pub mod http {
    pub use super::server::xuat_file::export_handler;
}

/// Đồng bộ một nguồn Google Sheet, chỉ có trên server.
#[cfg(feature = "ssr")]
pub mod sync {
    pub use super::server::doc_sheet::bang_chu;
    pub use super::server::dong_bo::chay_nguon;
    pub use super::server::ghi::ghi_sheet;
}

/// Bộ số cho thẻ Báo cáo, chỉ có trên server. Tự kiểm quyền xem của người gọi.
#[cfg(feature = "ssr")]
pub mod bao_cao {
    pub use super::server::xuat_file::bao_cao as bang;
}
