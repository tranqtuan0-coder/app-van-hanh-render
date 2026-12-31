//! Admin gốc chọn nội dung và từng chi tiết bot trả lời, gửi (người dùng 31/12/2026: "chọn từng chi tiết tính năng để bot có thể trả lời").

use sqlx::PgPool;

use super::bang::{self, BangCo};
use super::{ghi_nhat_ky, loi_db};
use crate::api::zalo::{ZaloCo, ZaloNoiDung, BOT_CO};
use crate::server::auth::users::AuthUser;

pub(super) async fn doc(p: &PgPool) -> Result<Vec<ZaloNoiDung>, sqlx::Error> {
    let ds: Vec<(String, bool, Vec<String>)> = sqlx::query_as("SELECT ma, bat, tat FROM zalo_noi_dung").fetch_all(p).await?;
    Ok(ds.into_iter().map(|(ma, bat, tat)| ZaloNoiDung { ma, bat, tat }).collect())
}

/// Những chi tiết được gửi của một nội dung.
#[derive(Default)]
pub(super) struct Chon(Vec<String>);

impl Chon {
    #[cfg(test)]
    pub fn bo(ds: &[&str]) -> Self {
        Chon(ds.iter().map(|c| c.to_string()).collect())
    }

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

pub async fn luu(p: &PgPool, u: &AuthUser, n: &ZaloNoiDung) -> Result<(), String> {
    let (ten, co) = match BOT_CO.iter().find(|b| b.ma == n.ma) {
        Some(b) => (b.ten.to_string(), b.chi_tiet.iter().map(|c| c.0.to_string()).collect()),
        None => {
            let b = mot_bang(p, &n.ma).await?;
            // Bật, tắt cả bảng thì không phải đọc lại các cột
            let cot = if n.tat.is_empty() {
                Vec::new()
            } else if !n.bat {
                // Thẻ đang lỗi không đọc được cột vẫn phải tắt được
                n.tat.iter().take(200).cloned().collect()
            } else { bang::cot(u, p, &b).await.map_err(|e| crate::components::ui::err_text(&e))? };
            (b.ten, cot)
        }
    };
    let tat: Vec<&String> = co.iter().filter(|c| n.tat.contains(c)).collect();
    if n.bat && !co.is_empty() && tat.len() == co.len() {
        return Err("Chọn ít nhất một chi tiết.".into());
    }
    let mut tx = p.begin().await.map_err(loi_db)?;
    sqlx::query("INSERT INTO zalo_noi_dung (ma, bat, tat) VALUES ($1, $2, $3) ON CONFLICT (ma) DO UPDATE SET bat = EXCLUDED.bat, tat = EXCLUDED.tat")
        .bind(&n.ma)
        .bind(n.bat)
        .bind(&tat)
        .execute(&mut *tx)
        .await
        .map_err(loi_db)?;
    let cau = match (n.bat, tat.len()) {
        (false, _) => "không trả lời".to_string(),
        (true, 0) => "gửi mọi chi tiết".into(),
        (true, _) => format!("gửi {}/{} chi tiết", co.len() - tat.len(), co.len()),
    };
    ghi_nhat_ky(&mut tx, u.id, "UPDATE", format!("Chọn nội dung bot Zalo: {ten}, {cau}")).await?;
    tx.commit().await.map_err(loi_db)
}

async fn mot_bang(p: &PgPool, ma: &str) -> Result<BangCo, String> {
    bang::doc_ds(p).await.map_err(loi_db)?.into_iter().find(|b| b.ma == ma).ok_or("Nội dung này không còn. Tải lại trang.".into())
}

/// Các cột của một bảng, để chọn chi tiết.
pub async fn cot(p: &PgPool, u: &AuthUser, ma: &str) -> Result<Vec<String>, String> {
    let b = mot_bang(p, ma).await?;
    bang::cot(u, p, &b).await.map_err(|e| crate::components::ui::err_text(&e))
}

/// Mọi nội dung bot có: câu hỏi mẫu rồi tới các bảng tra cứu.
pub(super) fn moi_noi_dung(bang: &[BangCo]) -> Vec<ZaloCo> {
    let chu = |ds: &[&str]| ds.iter().map(|c| c.to_string()).collect::<Vec<_>>();
    BOT_CO
        .iter()
        .map(|b| ZaloCo {
            ma: b.ma.into(),
            ten: b.ten.into(),
            cau: chu(b.cau),
            nguon: b.nguon.into(),
            chi_tiet: b.chi_tiet.iter().map(|c| (c.0.to_string(), c.1.to_string())).collect(),
            bang: false,
        })
        .chain(bang.iter().map(BangCo::co))
        .collect()
}
