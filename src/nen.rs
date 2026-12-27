//! KHỐI NỀN (`khoi_nen`): phần dùng chung và phần máy chủ của Bảo trì. Không được gọi lên khối thẻ, khối hỗ trợ hay khối ứng dụng.
//!
//! App dựng thành 5 khối, lần lượt từng khối, để mỗi lần dựng cần ít RAM (người dùng chốt tối đa 4 GB, 23/12/2026):
//! `src/nen.rs` (khối nền) → `src/the.rs` (các thẻ), `src/ho_tro.rs` (Tool hỗ trợ) → `src/khoi_bao_cao.rs` (Báo cáo) → `src/lib.rs` (ứng dụng). Cách thêm tool, thẻ mới: `docs/quy-trinh-repo.md` mục 5.1.
#![recursion_limit = "256"]

pub mod api;
pub mod apps;
pub mod browser;
pub mod components;
pub mod giao_dien;
pub mod state;
pub mod the_tu_tao;

/// Danh sách file Sheet và cột của Năng Lượng: Cài đặt dữ liệu và Khóa Google cũng cần.
pub mod nang_luong {
    pub mod cot;
}

/// Tên app.
pub mod home {
    pub mod config;
}

#[cfg(feature = "ssr")]
pub mod server;
