//! Google Sheet mà mã QR, form, báo cáo dùng: xem lần đồng bộ, đồng bộ tay, đặt chu kỳ (chỉ Admin). Máy chủ: `server/ban_sao.rs`.

use leptos::prelude::*;
use serde::{Deserialize, Serialize};

use crate::api::equipment::MutationResult;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct BanSaoDong {
    pub sheet_id: String,
    pub tab: String,
    pub ten: String,
    pub so_dong: i32,
    /// Lần đồng bộ được gần nhất (giờ Việt Nam)
    pub luc: String,
    pub loi: String,
    /// Phút; `None` = chỉ khi bấm
    pub chu_ky: Option<i32>,
    pub dung_o: Vec<String>,
}

#[cfg(feature = "ssr")]
fn he_thong(e: sqlx::Error) -> ServerFnError {
    tracing::error!("Google Sheet của mã QR, báo cáo: {e}");
    ServerFnError::new("Lỗi hệ thống, vui lòng thử lại.")
}

#[server]
pub async fn ban_sao_ds() -> Result<Vec<BanSaoDong>, ServerFnError> {
    crate::api::auth::require_admin().await?;
    crate::server::ban_sao::ds(crate::server::db::pool()).await.map_err(he_thong)
}

/// Kết quả của nút "Kiểm tra dữ liệu": `code` có chữ = có nội dung mới, nút Đồng bộ sáng.
pub const CO_MOI: &str = "CO_MOI";

#[cfg(feature = "ssr")]
pub fn ket_qua_kiem(khac: Option<String>) -> MutationResult {
    match khac {
        Some(c) => MutationResult { ok: true, message: format!("Có nội dung mới: {c}."), code: CO_MOI.into() },
        None => MutationResult { ok: true, message: "Không có gì mới.".into(), code: String::new() },
    }
}

#[server]
pub async fn ban_sao_kiem_tra(sheet_id: String, tab: String) -> Result<MutationResult, ServerFnError> {
    crate::api::auth::require_admin().await?;
    Ok(match crate::server::ban_sao::kiem_tra(crate::server::db::pool(), &sheet_id, &tab).await {
        Ok(k) => ket_qua_kiem(k),
        Err(m) => MutationResult::failure(m),
    })
}

#[server]
pub async fn ban_sao_dong_bo(sheet_id: String, tab: String) -> Result<MutationResult, ServerFnError> {
    crate::api::auth::require_admin().await?;
    Ok(match crate::server::ban_sao::dong_bo(crate::server::db::pool(), &sheet_id, &tab, false).await {
        Ok(()) => MutationResult { ok: true, message: "Đã đồng bộ.".into(), code: String::new() },
        Err(m) => MutationResult::failure(m),
    })
}

#[server]
pub async fn ban_sao_chu_ky(sheet_id: String, tab: String, phut: Option<i32>) -> Result<MutationResult, ServerFnError> {
    crate::api::auth::require_admin().await?;
    let phut = match crate::server::sync_schedule::validate_interval(phut) {
        Ok(p) => p,
        Err(m) => return Ok(MutationResult::failure(m)),
    };
    if let Err(m) = crate::server::ban_sao::dat_chu_ky(crate::server::db::pool(), &sheet_id, &tab, phut).await {
        return Ok(MutationResult::failure(m));
    }
    crate::server::sync_schedule::wake();
    Ok(MutationResult { ok: true, message: format!("Đã đặt chu kỳ tự đồng bộ: {}", crate::server::sync_schedule::describe(phut)), code: String::new() })
}
