//! KHỐI THẺ (`khoi_the`): Lịch tiệc, Hồ sơ, Năng Lượng, Sửa chữa, Vật tư. Dùng khối nền, không gọi lên khối ứng dụng, không gọi sang khối hỗ trợ.
#![recursion_limit = "256"]

pub use khoi_nen::{api, apps, browser, giao_dien, components, state, the_tu_tao};

pub mod event_visual;
pub mod ho_so;
pub mod nang_luong;
pub mod sua_chua;
pub mod the_moi;
pub mod vat_tu;

#[cfg(feature = "ssr")]
pub mod server {
    pub use khoi_nen::server::*;

    // Test của Chuyển dữ liệu (`databases/transfer.rs`, khối nền) nằm ở đây vì có dùng cả Lịch tiệc
    #[cfg(test)]
    #[path = "databases/transfer_tests.rs"]
    mod transfer_tests;
}
