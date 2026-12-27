//! KHỐI THẺ HAI (`khoi_the_hai`): Sửa chữa, Vật tư, thẻ tự tạo. Dùng khối nền và khối thẻ, không gọi lên khối ứng dụng, không gọi sang khối hỗ trợ.
//! Tách khỏi khối thẻ 27/12/2026 vì khối đó dựng tốn 3,6 GB RAM.
#![recursion_limit = "256"]

pub use khoi_nen::{api, apps, browser, components, giao_dien, state, the_tu_tao};
pub use khoi_the::{event_visual, ho_so, nang_luong};

#[cfg(feature = "ssr")]
pub use khoi_nen::server;

pub mod sua_chua;
pub mod the_moi;
pub mod vat_tu;
