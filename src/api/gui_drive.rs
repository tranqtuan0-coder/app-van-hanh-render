//! Kết nối Google Drive của người gửi ảnh, hồ sơ (`server/gui_drive.rs`). Không hàm nào trả ra client_secret hay token.

use leptos::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct DriveCuaToi {
    /// Admin gốc đã cài mã kết nối
    pub co_ma: bool,
    /// Rỗng = chưa kết nối
    pub email: String,
    pub loi: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DriveNguoi {
    pub ten: String,
    pub email: String,
    pub luc: String,
    pub loi: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DriveCaiDat {
    pub co_ma: bool,
    /// Địa chỉ phải khai ở Google Cloud (Authorized redirect URIs)
    pub tra_ve: String,
    pub nguoi: Vec<DriveNguoi>,
}

/// Câu báo của kết quả Google trả về (`/settings?tab=account&drive=…`).
pub fn cau_ket_qua(kq: &str) -> Option<(bool, &'static str)> {
    Some(match kq {
        "xong" => (true, "Đã kết nối Google Drive."),
        "chua-cai" => (false, "Admin gốc chưa cài mã kết nối Google Drive."),
        "huy" => (false, "Chưa kết nối: bạn đã bấm hủy ở màn hình của Google."),
        "thieu-quyen" => (false, "Chưa kết nối: cần tick ô quyền Google Drive ở màn hình của Google."),
        "het-luot" => (false, "Lượt kết nối đã hết hạn. Bấm Kết nối lần nữa."),
        "loi" => (false, "Google chưa cho kết nối. Thử lại sau ít phút."),
        _ => return None,
    })
}

#[cfg(feature = "ssr")]
fn loi_db(e: sqlx::Error) -> ServerFnError {
    tracing::error!("gui_drive: {e}");
    ServerFnError::new("Lỗi hệ thống, vui lòng thử lại.")
}

#[cfg(feature = "ssr")]
async fn goc() -> Result<String, ServerFnError> {
    let h: axum::http::HeaderMap = leptos_axum::extract().await?;
    crate::server::dia_chi::dia_chi(&h).ok_or_else(|| ServerFnError::new("Yêu cầu không hợp lệ."))
}

#[server]
pub async fn gui_drive_cua_toi() -> Result<DriveCuaToi, ServerFnError> {
    let u = crate::api::auth::require_user().await?;
    crate::server::gui_drive::cua_toi(crate::server::db::pool(), u.id).await.map_err(loi_db)
}

#[server]
pub async fn gui_drive_ngat() -> Result<(), ServerFnError> {
    let u = crate::api::auth::require_user().await?;
    crate::server::gui_drive::ngat(crate::server::db::pool(), u.id).await.map_err(ServerFnError::new)
}

#[server]
pub async fn gui_drive_cai_dat() -> Result<DriveCaiDat, ServerFnError> {
    crate::api::auth::require_root_admin().await?;
    let (co_ma, nguoi) = crate::server::gui_drive::cac_nguoi(crate::server::db::pool()).await.map_err(loi_db)?;
    Ok(DriveCaiDat { co_ma, tra_ve: format!("{}{}", goc().await?, crate::server::gui_drive::TRA_VE), nguoi })
}

/// Lưu mã kết nối (JSON của OAuth client). Trả số người phải kết nối lại.
#[server]
pub async fn gui_drive_luu_ma(raw: String) -> Result<u64, ServerFnError> {
    let u = crate::api::auth::require_root_admin().await?;
    crate::server::gui_drive::luu_ma(crate::server::db::pool(), u.id, &raw, &goc().await?).await.map_err(ServerFnError::new)
}
