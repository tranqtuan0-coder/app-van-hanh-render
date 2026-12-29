//! Mã chỉ chạy trên server của Hồ sơ kỹ thuật.

pub mod auth;
pub mod ban_sao;
pub mod google;
pub mod hang_cho;
pub mod nguon;
pub mod http;
pub mod service;
pub mod store;
pub mod tong_quan;
#[cfg(test)]
pub(in crate::ho_so) mod fake;
pub mod xuat_file;
