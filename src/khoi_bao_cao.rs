//! KHỐI BÁO CÁO (`khoi_bao_cao`): thẻ Báo cáo (PowerPoint). Dùng khối nền và khối thẻ (đọc số liệu qua cửa `bao_cao` của từng thẻ),
//! không gọi lên khối ứng dụng, không gọi sang khối hỗ trợ. Tách riêng để mỗi khối dựng dưới 4 GB RAM.
#![recursion_limit = "256"]

pub use khoi_nen::{api, apps, browser, components, giao_dien, state, the_tu_tao};
pub use khoi_the::{event_visual, ho_so, nang_luong};
pub use khoi_the_hai::{sua_chua, the_moi, vat_tu};

#[cfg(feature = "ssr")]
pub use khoi_nen::server;

pub mod bao_cao;
