//! Nội dung phiếu BEO cho bot Zalo, cùng các phiếu và thứ tự với Lịch tuần.

use chrono::NaiveDate;
use leptos::prelude::ServerFnError;

use super::{internal, pool, stage_info};

#[derive(Clone, Debug, sqlx::FromRow)]
pub struct BeoBot {
    pub id: i64,
    pub ngay: NaiveDate,
    pub loai: String,
    pub ten: String,
    pub vi_tri: String,
    pub gio: String,
    pub setup: String,
    pub khach: Option<i32>,
    pub khach_du_phong: Option<i32>,
    pub cu_the: String,
    pub thuc_don: String,
    pub thuc_uong: String,
    pub sap_xep: String,
    pub phuc_vu: String,
    pub ky_thuat: String,
    pub bieu_ngu: String,
    pub huong_dan: String,
    pub hop_dong: String,
    pub lan: i32,
    /// "Sân khấu ... tấm", mỗi hạng mục một dòng
    #[sqlx(default)]
    pub so_tam: String,
}

pub async fn beo_cho_bot(tu: NaiveDate, den: NaiveDate) -> Result<Vec<BeoBot>, ServerFnError> {
    let mut ds: Vec<BeoBot> = sqlx::query_as(
        "SELECT id, event_date AS ngay, event_type AS loai, event_name AS ten, location AS vi_tri, event_time AS gio, setup_time AS setup, \
         guests_guaranteed AS khach, guests_reserve AS khach_du_phong, COALESCE(specifics_text, '') AS cu_the, COALESCE(menu_text, '') AS thuc_don, \
         COALESCE(drinks_text, '') AS thuc_uong, COALESCE(arrangement_text, '') AS sap_xep, COALESCE(service_text, '') AS phuc_vu, technical AS ky_thuat, \
         banner AS bieu_ngu, guide_info AS huong_dan, COALESCE(contract_no, '') AS hop_dong, revision AS lan \
         FROM events WHERE event_date BETWEEN $1 AND $2 ORDER BY event_date, slot, event_start NULLS LAST, id",
    )
    .bind(tu)
    .bind(den)
    .fetch_all(&pool())
    .await
    .map_err(internal)?;
    let tam = stage_info::load(&ds.iter().map(|b| b.id).collect::<Vec<_>>()).await?;
    for b in &mut ds {
        if let Some(i) = tam.get(&b.id) {
            b.so_tam = i.tech_notes().iter().map(|n| n.text.trim_start_matches("→ ").to_string()).collect::<Vec<_>>().join("\n");
        }
    }
    Ok(ds)
}
