//! Trang "Hướng dẫn vận hành" của Hồ sơ (chốt 22/12/2026, `docs/giao-dien/ho-so.md`):
//! file, tab, cột do Admin chọn ở Cài đặt dữ liệu; file tải lên nằm ở thư mục Drive Admin chọn, không chọn thì "Huong dan van hanh"
//! trong thư mục gốc Hồ sơ. Nhóm và nhãn bộ lọc đúng chữ trong file.
//!
//! | File | Nội dung |
//! |---|---|
//! | `api.rs` | kiểu dữ liệu, hàm server (lộ ra qua `ho_so::api`) |
//! | `logic.rs` | đọc cột, lọc, đếm nhóm, kế hoạch ghi ô (hàm thuần, có test) |
//! | `server.rs` | đọc Sheet/Drive/database, thêm hướng dẫn, `POST /ho-so/huong-dan/them` (chỉ server) |
//! | `giao_dien/` | trang danh sách (`trang.rs`), một dòng/thẻ (`hang.rs`), cửa sổ thêm (`them.rs`), xem file (`xem.rs`) |

pub mod api;
#[cfg_attr(not(feature = "ssr"), allow(dead_code))]
mod logic;
pub(super) mod giao_dien;
#[cfg(feature = "ssr")]
pub(super) mod server;
#[cfg(feature = "ssr")]
pub(super) use logic::cot_can;
