//! Phần máy chủ của thẻ Báo cáo: đọc số từ các thẻ, lưu báo cáo, tải file.

pub mod anh;
pub mod ke_hoach;
pub mod kho;
pub mod ngoai;
pub mod nguon;
#[cfg(test)]
mod pg_tests;
pub mod tai;
pub mod viec;

use leptos::prelude::ServerFnError;

pub(super) fn hong(e: impl std::fmt::Display) -> ServerFnError {
    tracing::error!("Báo cáo: {e}");
    ServerFnError::new("Lỗi hệ thống, vui lòng thử lại sau.")
}
