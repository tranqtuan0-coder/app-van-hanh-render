//! Bot Zalo (`server/zalo`): admin gốc gắn bot và thêm người. Không hàm nào trả ra token, mã bí mật.

use leptos::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ZaloNguoi {
    pub zalo_id: String,
    /// Tên trên Zalo
    pub ten: String,
    /// Mã bot đã báo cho người đó
    pub ma: String,
    /// Rỗng = chờ thêm
    pub user_id: String,
    pub tai_khoan: String,
    /// Tài khoản app đang bị khóa hoặc đã xóa
    pub khoa: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ZaloCaiDat {
    pub co_bot: bool,
    pub ten: String,
    /// Địa chỉ đã báo cho Zalo; rỗng = chưa báo được, bot chưa trả lời
    pub dia_chi: String,
    pub loi: String,
    /// Người chờ thêm đứng trước
    pub nguoi: Vec<ZaloNguoi>,
    /// Tài khoản đang dùng app: (id, tên)
    pub tai_khoan: Vec<(String, String)>,
}

#[cfg(feature = "ssr")]
fn ma(id: &str) -> Result<sqlx::types::Uuid, ServerFnError> {
    id.parse().map_err(|_| ServerFnError::new("Chọn tài khoản trước."))
}

#[server]
pub async fn zalo_xem() -> Result<ZaloCaiDat, ServerFnError> {
    crate::api::auth::require_root_admin().await?;
    crate::server::zalo::xem(crate::server::db::pool()).await.map_err(ServerFnError::new)
}

/// `token` rỗng = kiểm tra lại bot đang gắn.
#[server]
pub async fn zalo_luu(token: String) -> Result<(), ServerFnError> {
    let u = crate::api::auth::require_root_admin().await?;
    let h: axum::http::HeaderMap = leptos_axum::extract().await?;
    let goc = crate::server::dia_chi::dia_chi(&h).ok_or_else(|| ServerFnError::new("Yêu cầu không hợp lệ."))?;
    crate::server::zalo::luu(crate::server::db::pool(), u.id, &token, &goc).await.map_err(ServerFnError::new)
}

#[server]
pub async fn zalo_xoa() -> Result<(), ServerFnError> {
    let u = crate::api::auth::require_root_admin().await?;
    crate::server::zalo::xoa(crate::server::db::pool(), u.id).await.map_err(ServerFnError::new)
}

#[server]
pub async fn zalo_them(zalo_id: String, user_id: String) -> Result<(), ServerFnError> {
    let u = crate::api::auth::require_root_admin().await?;
    crate::server::zalo::them(crate::server::db::pool(), u.id, &zalo_id, ma(&user_id)?).await.map_err(ServerFnError::new)
}

#[server]
pub async fn zalo_bo(zalo_id: String) -> Result<(), ServerFnError> {
    let u = crate::api::auth::require_root_admin().await?;
    crate::server::zalo::bo(crate::server::db::pool(), u.id, &zalo_id).await.map_err(ServerFnError::new)
}
