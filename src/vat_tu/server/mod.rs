//! Phần máy chủ của Vật tư.

pub mod anh;
pub mod doc;
pub mod dong_bo;
pub mod ghi;
pub mod nhap_sheet;
#[cfg(test)]
mod pg_tests;
pub mod xuat_file;

use chrono::{DateTime, Utc};
use leptos::prelude::ServerFnError;
use sqlx::types::Uuid;
use sqlx::PgPool;

/// Nhóm dữ liệu (Cài đặt › Database).
pub const NHOM: &str = "vat_tu";

fn loi_he_thong(e: sqlx::Error) -> ServerFnError {
    tracing::error!("Vật tư: lỗi database: {e}");
    ServerFnError::new("Lỗi hệ thống, vui lòng thử lại sau.")
}

fn du_lieu() -> PgPool {
    crate::server::databases::routing::pool(NHOM)
}

/// Việc mới của người khác (không đếm dòng đưa từ Sheet vào).
pub async fn bong_bong(user: Uuid, tu: DateTime<Utc>) -> Result<i64, ServerFnError> {
    sqlx::query_scalar("SELECT count(*) FROM vat_tu_phieu WHERE tao_luc > $1 AND khoa_nhap IS NULL AND nguoi_id IS DISTINCT FROM $2")
        .bind(tu)
        .bind(user)
        .fetch_one(&du_lieu())
        .await
        .map_err(loi_he_thong)
}

/// Nhật ký hoạt động (database chính). Lỗi ghi nhật ký không làm hỏng việc đã lưu.
async fn nhat_ky(nguoi: Uuid, id: Option<Uuid>, viec: &str, tom_tat: String, cu: Option<serde_json::Value>) {
    let kq = sqlx::query("INSERT INTO maintenance_history (user_id, entity_type, entity_id, action, summary, before_data) VALUES ($1, 'vat_tu', $2, $3, $4, $5)")
        .bind(nguoi)
        .bind(id)
        .bind(viec)
        .bind(tom_tat)
        .bind(cu)
        .execute(crate::server::db::pool())
        .await;
    if let Err(e) = kq {
        tracing::error!("Vật tư: không ghi được nhật ký: {e}");
    }
}
