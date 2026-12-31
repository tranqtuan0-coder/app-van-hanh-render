//! Admin gốc chọn nội dung và từng chi tiết bot trả lời, gửi (người dùng 31/12/2026: "chọn từng chi tiết tính năng để bot có thể trả lời").

use sqlx::types::Uuid;
use sqlx::PgPool;

use super::{ghi_nhat_ky, loi_db};
use crate::api::zalo::{ZaloNoiDung, BOT_CO};

pub(super) async fn doc(p: &PgPool) -> Result<Vec<ZaloNoiDung>, sqlx::Error> {
    let ds: Vec<(String, bool, Vec<String>)> = sqlx::query_as("SELECT ma, bat, tat FROM zalo_noi_dung").fetch_all(p).await?;
    Ok(ds.into_iter().map(|(ma, bat, tat)| ZaloNoiDung { ma, bat, tat }).collect())
}

/// Những chi tiết được gửi của một nội dung.
#[derive(Default)]
pub(super) struct Chon(Vec<String>);

impl Chon {
    pub fn co(&self, chi_tiet: &str) -> bool {
        !self.0.iter().any(|t| t == chi_tiet)
    }

    /// Giữ `chu` nếu chi tiết này được gửi.
    pub fn neu<'a>(&self, chi_tiet: &str, chu: &'a str) -> &'a str {
        if self.co(chi_tiet) { chu } else { "" }
    }
}

pub(super) fn cua(ds: &[ZaloNoiDung], ma: &str) -> (bool, Chon) {
    ds.iter().find(|n| n.ma == ma).map_or((true, Chon::default()), |n| (n.bat, Chon(n.tat.clone())))
}

pub async fn luu(p: &PgPool, ai: Uuid, n: &ZaloNoiDung) -> Result<(), String> {
    let muc = BOT_CO.iter().find(|b| b.ma == n.ma).ok_or("Yêu cầu không hợp lệ.")?;
    let tat: Vec<&str> = muc.chi_tiet.iter().map(|c| c.0).filter(|c| n.tat.iter().any(|t| t == c)).collect();
    if !muc.chi_tiet.is_empty() && tat.len() == muc.chi_tiet.len() {
        return Err("Chọn ít nhất một chi tiết.".into());
    }
    let mut tx = p.begin().await.map_err(loi_db)?;
    sqlx::query("INSERT INTO zalo_noi_dung (ma, bat, tat) VALUES ($1, $2, $3) ON CONFLICT (ma) DO UPDATE SET bat = EXCLUDED.bat, tat = EXCLUDED.tat")
        .bind(muc.ma)
        .bind(n.bat)
        .bind(&tat)
        .execute(&mut *tx)
        .await
        .map_err(loi_db)?;
    let cau = if n.bat { format!("gửi {}/{} chi tiết", muc.chi_tiet.len() - tat.len(), muc.chi_tiet.len()) } else { "không trả lời".into() };
    ghi_nhat_ky(&mut tx, ai, "UPDATE", format!("Chọn nội dung bot Zalo: {}, {cau}", muc.ten)).await?;
    tx.commit().await.map_err(loi_db)
}
