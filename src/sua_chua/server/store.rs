//! Cài đặt Google Sheet/Drive riêng của mục Sửa chữa (bảng `facility_repair_settings`, một dòng duy nhất).

use chrono::{DateTime, Utc};
use sqlx::types::Json;
use sqlx::{PgPool, Row};

use crate::api::ghep_cot::Ghep;
use crate::server::ghep_cot::Nguon;

pub use crate::server::nguoi_ho_tro::{default_support_department, support_department, tech_department};

#[derive(Debug, Clone, Default)]
pub struct Settings {
    pub nguon: Nguon,
    pub folder_id: String,
    pub interval_minutes: Option<i32>,
    pub last_attempt_at: Option<DateTime<Utc>>,
    pub last_sync_at: Option<DateTime<Utc>>,
    pub last_sync_ok: Option<bool>,
    pub last_sync_message: Option<String>,
    pub last_sync_auto: bool,
    /// Ảnh phiếu nằm trong ô của Sheet thay cho link (Admin bật)
    pub anh_trong_o: bool,
    pub anh_ngay: bool,
    pub anh_luc: Option<DateTime<Utc>>,
    pub anh_ok: Option<bool>,
    pub anh_tin: Option<String>,
}

impl Settings {
    pub fn sheet_configured(&self) -> bool {
        !self.nguon.sheet_id.is_empty() && !self.nguon.tab.trim().is_empty()
    }
    pub fn folder_configured(&self) -> bool {
        !self.folder_id.is_empty()
    }
}

pub async fn load(pool: &PgPool) -> Result<Settings, sqlx::Error> {
    let r = sqlx::query(
        "SELECT sheet_id, tab_name, header_row, ghep_cot, folder_id, sync_interval_minutes AS interval_minutes, last_attempt_at, last_sync_at, last_sync_ok, last_sync_message, \
                last_sync_auto, anh_trong_o, anh_ngay, anh_luc, anh_ok, anh_tin \
         FROM facility_repair_settings WHERE id",
    )
    .fetch_one(pool)
    .await?;
    Ok(Settings {
        nguon: Nguon { sheet_id: r.try_get("sheet_id")?, tab: r.try_get("tab_name")?, hang: r.try_get("header_row")?, ghep: r.try_get::<Json<Ghep>, _>("ghep_cot")?.0 },
        folder_id: r.try_get("folder_id")?,
        interval_minutes: r.try_get("interval_minutes")?,
        last_attempt_at: r.try_get("last_attempt_at")?,
        last_sync_at: r.try_get("last_sync_at")?,
        last_sync_ok: r.try_get("last_sync_ok")?,
        last_sync_message: r.try_get("last_sync_message")?,
        last_sync_auto: r.try_get("last_sync_auto")?,
        anh_trong_o: r.try_get("anh_trong_o")?,
        anh_ngay: r.try_get("anh_ngay")?,
        anh_luc: r.try_get("anh_luc")?,
        anh_ok: r.try_get("anh_ok")?,
        anh_tin: r.try_get("anh_tin")?,
    })
}

pub async fn save(pool: &PgPool, user: sqlx::types::Uuid, n: &Nguon, folder_id: &str, interval: Option<i32>) -> Result<(), sqlx::Error> {
    sqlx::query(
        "UPDATE facility_repair_settings SET sheet_id = $1, tab_name = $2, folder_id = $3, sync_interval_minutes = $4, updated_by = $5, header_row = $6, ghep_cot = $7, updated_at = now() WHERE id",
    )
    .bind(&n.sheet_id)
    .bind(&n.tab)
    .bind(folder_id)
    .bind(interval)
    .bind(user)
    .bind(n.hang.max(1))
    .bind(Json(&n.ghep))
    .execute(pool)
    .await?;
    Ok(())
}

/// Ghi kết quả một lần đồng bộ (thành công hay lỗi) và thời điểm thử.
pub async fn record(pool: &PgPool, ok: bool, message: &str, auto: bool) -> Result<(), sqlx::Error> {
    let message: String = message.chars().take(300).collect();
    sqlx::query(
        "UPDATE facility_repair_settings SET last_attempt_at = now(), last_sync_ok = $1, last_sync_message = $2, last_sync_auto = $3, \
         last_sync_at = CASE WHEN $1 THEN now() ELSE last_sync_at END WHERE id",
    )
    .bind(ok)
    .bind(message)
    .bind(auto)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn save_tech_department(pool: &PgPool, user: sqlx::types::Uuid, id: Option<sqlx::types::Uuid>) -> Result<(), sqlx::Error> {
    sqlx::query("UPDATE facility_repair_settings SET technical_department_id = $1, updated_by = $2, updated_at = now() WHERE id").bind(id).bind(user).execute(pool).await?;
    Ok(())
}

pub async fn save_support_department(pool: &PgPool, user: sqlx::types::Uuid, id: Option<sqlx::types::Uuid>) -> Result<(), sqlx::Error> {
    sqlx::query("UPDATE facility_repair_settings SET support_department_id = $1, updated_by = $2, updated_at = now() WHERE id").bind(id).bind(user).execute(pool).await?;
    Ok(())
}
