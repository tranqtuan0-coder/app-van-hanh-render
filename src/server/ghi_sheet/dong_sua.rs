//! Lịch sử sửa chữa: đổi ID, tên thiết bị của từng dòng trong app thì Sheet đổi theo sau khi Admin duyệt.
//!
//! Dòng Sheet nhận ra bằng dấu vân tay (ngày ghi nhận, ID, tên, tình trạng). Ghi ID, tên mới lên Sheet thì dấu đổi, nên app
//! phải đổi dấu theo cùng lúc, nếu không lượt đồng bộ sau sẽ thêm dòng lặp. Dự định đổi dấu lưu ở `sheet_doi_dau` TRƯỚC khi
//! gửi lệnh; lần đọc Sheet kế tiếp (ngay sau khi ghi, hoặc lượt đồng bộ) nhìn Sheet để biết đã ghi hay chưa (`khop_dau`).

use std::collections::{HashMap, HashSet};

use serde_json::json;
use sqlx::types::{Json, Uuid};
use sqlx::{PgConnection, PgPool};

use super::ghi::LoiGhi;
use super::hang_cho::Viec;
use super::logic::DONG;
use super::SUA_CHUA;
use crate::server::databases::{lookup, routing};

/// Một dòng lịch sử sửa chữa vừa đổi trong app.
#[derive(Debug, Clone)]
pub struct DongSua {
    pub id: Uuid,
    pub ma_cu: String,
    pub ma_moi: String,
    pub ten_cu: String,
    pub ten_moi: String,
}

const DANG_CHO: &str = "('CHO_DUYET', 'XUNG_DOT')";

fn chu(v: &serde_json::Value, k: &str) -> String {
    v[k].as_str().unwrap_or_default().to_string()
}

/// Đưa các dòng có trên Sheet vào Chờ duyệt. Dòng thêm tay trong app không có trên Sheet nên bỏ qua.
/// Admin đã đồng ý ở Tool hỗ trợ nên không chờ duyệt lần nữa (2a, 28/12/2026). Trả về số dòng sẽ ghi. Người gọi đang giữ `super::khoa()`.
pub async fn cho_duyet(main: &PgPool, tx: &mut PgConnection, nguoi: Uuid, ds: &[DongSua]) -> Result<usize, sqlx::Error> {
    let nguon: Vec<(Uuid, bool)> = sqlx::query_as("SELECT id, is_active FROM sheet_sources WHERE kind = $1").bind(SUA_CHUA).fetch_all(&mut *tx).await?;
    if nguon.is_empty() || ds.is_empty() {
        return Ok(0);
    }
    let bat: Vec<Uuid> = nguon.iter().filter(|n| n.1).map(|n| n.0).collect();
    let id: Vec<Uuid> = ds.iter().map(|d| d.id).collect();
    let dau: HashMap<Uuid, (String, Option<Uuid>)> =
        sqlx::query_as::<_, (Uuid, String, Option<Uuid>)>("SELECT id, fingerprint, source_id FROM repair_log_entries WHERE id = ANY($1) AND origin = 'sheet'")
            .bind(&id)
            .fetch_all(&routing::pool_or(lookup::SUA_CHUA, main))
            .await?
            .into_iter()
            .map(|(id, f, s)| (id, (format!("{DONG}{f}"), s)))
            .collect();
    let khoa: Vec<&str> = dau.values().map(|d| d.0.as_str()).collect();
    // Đổi tiếp trên dòng đang chờ: chữ cũ vẫn là chữ đang có trên Sheet
    let dang_cho: HashMap<String, serde_json::Value> = sqlx::query_as::<_, (String, Json<serde_json::Value>)>(&format!(
        "UPDATE sheet_cho_ghi SET trang_thai = 'BO', nguoi_duyet = $3, xong_luc = now() WHERE kind = $1 AND khoa = ANY($2) AND trang_thai IN {DANG_CHO} RETURNING khoa, du_lieu"
    ))
    .bind(SUA_CHUA)
    .bind(&khoa)
    .bind(nguoi)
    .fetch_all(&mut *tx)
    .await?
    .into_iter()
    .map(|(k, d)| (k, d.0))
    .collect();

    let (mut o_nguon, mut o_ma, mut o_khoa, mut o_cu, mut o_moi, mut o_dl) = (vec![], vec![], vec![], vec![], vec![], vec![]);
    for d in ds {
        let Some((khoa, s)) = dau.get(&d.id) else { continue };
        let (ma_cu, ten_cu) = dang_cho.get(khoa).map_or_else(|| (d.ma_cu.clone(), d.ten_cu.clone()), |x| (chu(x, "ma_cu"), chu(x, "ten_cu")));
        let (doi_ma, doi_ten) = (ma_cu != d.ma_moi, ten_cu != d.ten_moi);
        if !doi_ma && !doi_ten {
            continue; // đổi về đúng như Sheet
        }
        o_nguon.push(s.filter(|s| nguon.iter().any(|n| n.0 == *s)).or_else(|| (bat.len() == 1).then(|| bat[0])));
        o_ma.push(d.ma_moi.clone());
        o_khoa.push(khoa.clone());
        o_cu.push(if doi_ma { format!("{ma_cu} · {ten_cu}") } else { ten_cu.clone() });
        o_moi.push(if doi_ma { format!("{} · {}", d.ma_moi, d.ten_moi) } else { d.ten_moi.clone() });
        o_dl.push(json!({ "ma_cu": ma_cu, "ma_moi": d.ma_moi, "ten_cu": ten_cu, "ten_moi": d.ten_moi }));
    }
    sqlx::query(
        "INSERT INTO sheet_cho_ghi (source_id, kind, viec, ma, khoa, cu, moi, du_lieu, trang_thai, nguoi, da_duyet_boi) \
         SELECT s, $7, 'SUA', ma, khoa, cu, moi, dl, 'CHO_DUYET', $8, $8 FROM UNNEST($1::uuid[], $2::text[], $3::text[], $4::text[], $5::text[], $6::jsonb[]) AS t(s, ma, khoa, cu, moi, dl)",
    )
    .bind(&o_nguon)
    .bind(&o_ma)
    .bind(&o_khoa)
    .bind(&o_cu)
    .bind(&o_moi)
    .bind(&o_dl)
    .bind(SUA_CHUA)
    .bind(nguoi)
    .execute(&mut *tx)
    .await?;
    Ok(o_ma.len())
}

/// Ghi lại dự định đổi dấu, trước khi gửi lệnh lên Google.
pub(super) async fn du_dinh(pool: &PgPool, nguon: Uuid, doi: &[(String, String)]) -> Result<(), sqlx::Error> {
    let (cu, moi): (Vec<&str>, Vec<&str>) = doi.iter().map(|d| (d.0.as_str(), d.1.as_str())).unzip();
    let mut tx = pool.begin().await?;
    sqlx::query("DELETE FROM sheet_doi_dau WHERE source_id = $1").bind(nguon).execute(&mut *tx).await?;
    sqlx::query("INSERT INTO sheet_doi_dau (source_id, cu, moi) SELECT $1, * FROM UNNEST($2::text[], $3::text[])").bind(nguon).bind(&cu).bind(&moi).execute(&mut *tx).await?;
    tx.commit().await
}

/// Lệnh trước đã tới Sheet chưa: một lô được ghi trọn hoặc không ghi gì, nên đếm bên nào đang có trên Sheet nhiều hơn.
fn da_ghi(doi: &[(String, String)], sheet: &HashSet<&str>) -> bool {
    let cu: HashSet<&str> = doi.iter().map(|d| d.0.as_str()).collect();
    let moi: HashSet<&str> = doi.iter().map(|d| d.1.as_str()).collect();
    moi.difference(&cu).filter(|f| sheet.contains(*f)).count() > cu.difference(&moi).filter(|f| sheet.contains(*f)).count()
}

/// Nhìn Sheet vừa đọc: dự định đổi dấu nào đã thành thì đổi dấu trong app và trong hàng chờ. `true` = vừa đổi.
/// Người gọi đang giữ `super::khoa()`.
pub async fn khop_dau(pool: &PgPool, nguon: Uuid, sheet: &HashSet<&str>) -> Result<bool, LoiGhi> {
    let doi: Vec<(String, String)> = sqlx::query_as("SELECT cu, moi FROM sheet_doi_dau WHERE source_id = $1").bind(nguon).fetch_all(pool).await?;
    if doi.is_empty() {
        return Ok(false);
    }
    let thanh = da_ghi(&doi, sheet);
    if thanh {
        let (cu, moi): (Vec<&str>, Vec<&str>) = doi.iter().map(|d| (d.0.as_str(), d.1.as_str())).unzip();
        // Hai bước vì dấu mới của dòng này có thể đang là dấu cũ của dòng kia (các dòng giống hệt nhau)
        let w = routing::writer_with(lookup::SUA_CHUA, pool).map_err(LoiGhi::Dung)?;
        let mut tx = w.pool.begin().await?;
        sqlx::query(
            "UPDATE repair_log_entries r SET fingerprint = 'tam|' || t.moi FROM UNNEST($1::text[], $2::text[]) AS t(cu, moi) \
             WHERE r.fingerprint = t.cu AND NOT EXISTS (SELECT 1 FROM repair_log_entries x WHERE x.fingerprint = t.moi AND x.fingerprint <> ALL($1))",
        )
        .bind(&cu)
        .bind(&moi)
        .execute(&mut *tx)
        .await?;
        sqlx::query("UPDATE repair_log_entries SET fingerprint = substr(fingerprint, 5) WHERE fingerprint LIKE 'tam|%'").execute(&mut *tx).await?;
        tx.commit().await?;
    }
    let mut tx = pool.begin().await?;
    if thanh {
        for sql in [
            "UPDATE sheet_cho_ghi c SET khoa = 'tam|' || t.moi FROM sheet_doi_dau t WHERE t.source_id = $1 AND c.kind = 'repair_log' AND c.khoa = 'dong|' || t.cu AND c.trang_thai IN ('CHO_DUYET', 'XUNG_DOT')",
            "UPDATE sheet_cho_ghi SET khoa = 'dong|' || substr(khoa, 5) WHERE $1::uuid IS NOT NULL AND kind = 'repair_log' AND khoa LIKE 'tam|%'",
        ] {
            sqlx::query(sql).bind(nguon).execute(&mut *tx).await?;
        }
    }
    sqlx::query("DELETE FROM sheet_doi_dau WHERE source_id = $1").bind(nguon).execute(&mut *tx).await?;
    tx.commit().await?;
    Ok(thanh)
}

/// Đặt ID, tên của dòng trong app: `ve_cu` = quay về chữ của Sheet (Admin bỏ thay đổi, chỉ khi app còn giữ đúng chữ mới).
pub(super) async fn dat_app(pool: &PgPool, v: &Viec, ve_cu: bool) -> Result<(), LoiGhi> {
    let Some(d) = &v.du_lieu else { return Ok(()) };
    // Dấu có thể vừa đổi sau khi ghi Sheet: đọc lại từ hàng chờ
    let khoa: Option<String> = sqlx::query_scalar("SELECT khoa FROM sheet_cho_ghi WHERE id = $1").bind(v.id).fetch_optional(pool).await?;
    let Some(dau) = khoa.as_deref().and_then(|k| k.strip_prefix(DONG)) else { return Ok(()) };
    let doi_ma = chu(d, "ma_cu") != chu(d, "ma_moi");
    // Thiết bị đổi ID trong lúc chờ duyệt thì `v.ma` là ID đang dùng
    let ma = if ve_cu && doi_ma { chu(d, "ma_cu") } else { v.ma.clone() };
    let ten = chu(d, if ve_cu { "ten_cu" } else { "ten_moi" });
    let w = routing::writer_with(lookup::SUA_CHUA, pool).map_err(LoiGhi::Dung)?;
    sqlx::query("UPDATE repair_log_entries SET equipment_code = $2, title = $3 WHERE fingerprint = $1 AND (NOT $4 OR (title = $5 AND upper(equipment_code) = upper($6)))")
        .bind(dau)
        .bind(&ma)
        .bind(&ten)
        .bind(ve_cu)
        .bind(chu(d, "ten_moi"))
        .bind(&v.ma)
        .execute(&w.pool)
        .await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nhin_sheet_biet_da_ghi_chua() {
        let d = |v: &[(&str, &str)]| v.iter().map(|x| (x.0.to_string(), x.1.to_string())).collect::<Vec<_>>();
        // Dòng g#1 có sẵn lùi thành g#2 vì dòng phía trên vừa đổi thành g
        let doi = d(&[("f#1", "g#1"), ("g#1", "g#2")]);
        assert!(!da_ghi(&doi, &HashSet::from(["f#1", "g#1", "x#1"])));
        assert!(da_ghi(&doi, &HashSet::from(["g#1", "g#2", "x#1"])));
        assert!(!da_ghi(&doi, &HashSet::new()));
    }
}
