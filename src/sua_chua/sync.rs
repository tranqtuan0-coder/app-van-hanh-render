//! Cửa của bộ lập lịch (`src/server/scheduler.rs`) vào việc nền của Sửa chữa: ghi thay đổi lên Google Sheet, nhập dòng mới
//! trong Sheet, tải ảnh đang chờ lên Drive.
pub use super::server::sync::{secs_until_next, tick};
/// Đặt ảnh phiếu vào ô của Sheet (`src/server/anh_trong_o.rs`).
pub use super::server::{anh_trong_o, google::{GErr, Google}, store, sync::KHOA_SHEET};
