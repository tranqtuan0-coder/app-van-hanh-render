//! GÓI THẺ TỰ TẠO: các trang và số liệu của thẻ Admin thêm ở Cài đặt dữ liệu › Thêm thẻ.
//!
//! Kiểu dữ liệu, mẫu, phép tính nằm ở `the_tu_tao` (khối nền, menu và quyền cũng cần). Gói này dựng trang và lấy số của thẻ khác
//! nên nằm ở khối thẻ. Phần đã chốt: `docs/giao-dien/quan-tri.md` mục "Cài đặt mới".
//!
//! | Cửa | Nội dung | Ai dùng |
//! |---|---|---|
//! | `api` | hàm server và kiểu dữ liệu | Trang chủ, màn Thêm thẻ, giao diện |
//! | `ui` | nút, màn Thêm thẻ và trang quản lý từng thẻ | `settings/nguon_du_lieu` |
//! | `pages` | các trang `/the/<khóa>/...` | `src/app.rs` |
//! | `http` | xuất Excel/CSV, gửi và xem ảnh, file | `src/main.rs` |
//! | `sync` | đọc, ghi Google Sheet theo lịch | `src/server/scheduler.rs` |
//! | `bao_cao` | bảng số liệu cho thẻ Báo cáo: các dòng của thẻ | `src/bao_cao` |

pub mod api;
mod cai_dat;
mod giao_dien;
#[cfg(feature = "ssr")]
mod server;

pub mod pages {
    pub use super::giao_dien::{DanhSachPage, NhapPage, TongQuanPage};
}

pub mod ui {
    pub use super::cai_dat::{the_mo, CaiDatThe, NutThemThe, TheMo};
}

#[cfg(feature = "ssr")]
pub mod http {
    pub use super::server::tep::{gui_len, xem};
    pub use super::server::xuat_file::export_handler;
}

#[cfg(feature = "ssr")]
pub mod sync {
    pub use super::server::sheet::{secs_until_next, tick};
}

/// Bộ số cho thẻ Báo cáo, chỉ có trên server. Tự kiểm quyền xem của người gọi.
#[cfg(feature = "ssr")]
pub mod bao_cao {
    pub use super::server::xuat_file::bao_cao as bang;
}
