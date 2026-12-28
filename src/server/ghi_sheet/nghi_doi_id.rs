//! ID thiết bị bị sửa thẳng trên Google Sheet (người dùng chốt 1a 19/12/2026, 4a 28/12/2026): app không có cột ẩn trên Sheet nên
//! không tự biết, chỉ nghi: file này mất một ID đã từng thấy và có một ID lạ cùng tên, cùng nhóm. ID lạ đó chưa được thêm vào app,
//! chờ Admin chọn "Đổi ID thiết bị cũ" hoặc "Thiết bị mới".

use std::collections::HashSet;

use sqlx::types::Uuid;
use sqlx::{PgConnection, PgPool};

use crate::api::ghi_sheet::NghiDoi;
use crate::server::import::text::key;
use crate::server::ma_thiet_bi::BangMa;
use crate::server::sheet_sources::SheetSourceRow;
use crate::server::sheet_sync::parse::{EquipmentRow, ExistingEquipment};

/// Những gì đã biết về file này trước lượt đồng bộ.
pub struct DaBiet {
    /// key(ID đang dùng) từng thấy trên file. `None` = chưa có mốc và còn file khác cùng loại, không đủ căn cứ để nghi.
    tung_thay: Option<HashSet<String>>,
    /// key(ID mới) Admin đã trả lời là thiết bị mới
    la_moi: HashSet<String>,
    /// Thiết bị thêm trong app, chưa kịp ghi lên Sheet
    cho_ghi: HashSet<String>,
}

pub async fn da_biet(main: &PgPool, src: &SheetSourceRow, ma: &BangMa, dang_co: &[ExistingEquipment]) -> Result<DaBiet, sqlx::Error> {
    let thay = sqlx::query_scalar::<_, String>("SELECT ma FROM thiet_bi_tren_sheet WHERE source_id = $1").bind(src.id).fetch_all(main);
    let moi = sqlx::query_scalar::<_, String>("SELECT ma_moi FROM thiet_bi_nghi_doi WHERE source_id = $1 AND trang_thai = 'MOI'").bind(src.id).fetch_all(main);
    let cho = sqlx::query_scalar::<_, String>("SELECT ma FROM sheet_cho_ghi WHERE kind = 'equipment' AND viec = 'THEM' AND trang_thai IN ('CHO_GHI', 'XUNG_DOT')").fetch_all(main);
    // Chưa có mốc: lần đồng bộ đầu của nguồn mới thì mọi ID đều lạ, không nghi. Nguồn đã đồng bộ từ trước bản này và là file duy nhất
    // thì coi thiết bị trong app là đã từng có trên file.
    let cu = sqlx::query_scalar::<_, bool>("SELECT count(*) = 1 AND bool_and(id = $1 AND last_sync_at IS NOT NULL) FROM sheet_sources WHERE kind = 'equipment'").bind(src.id).fetch_one(main);
    let (thay, moi, cho, cu) = tokio::try_join!(thay, moi, cho, cu)?;
    let tung_thay = match (thay.is_empty(), cu) {
        (false, _) => Some(thay.iter().map(|m| key(&ma.nay(m))).collect()),
        (true, true) => Some(dang_co.iter().map(|e| key(&e.code)).collect()),
        _ => None,
    };
    let bo = |v: Vec<String>| v.iter().map(|m| key(m)).collect();
    Ok(DaBiet { tung_thay, la_moi: bo(moi), cho_ghi: bo(cho) })
}

/// Dòng mới nào nghi là thiết bị cũ đổi ID: (chỉ số trong `rows`, các ID cũ có thể). Cùng vị trí xếp trước.
pub fn xet(b: &DaBiet, dang_co: &[ExistingEquipment], khong_thay: &[String], rows: &[EquipmentRow], moi: &[usize]) -> Vec<(usize, Vec<String>)> {
    let Some(thay) = &b.tung_thay else { return vec![] };
    let mat: HashSet<String> = khong_thay.iter().map(|m| key(m)).filter(|k| thay.contains(k) && !b.cho_ghi.contains(k)).collect();
    let mat: Vec<&ExistingEquipment> = dang_co.iter().filter(|e| mat.contains(&key(&e.code))).collect();
    moi.iter()
        .filter(|&&i| !b.la_moi.contains(&key(&rows[i].code)))
        .filter_map(|&i| {
            let r = &rows[i];
            let mut uv: Vec<&ExistingEquipment> = mat.iter().copied().filter(|e| key(&e.name) == key(&r.name) && key(&e.group) == key(&r.group)).collect();
            let vi_tri = |s: &Option<String>| key(s.as_deref().unwrap_or_default());
            uv.sort_by_key(|e| vi_tri(&e.location) != vi_tri(&r.location));
            (!uv.is_empty()).then(|| (i, uv.into_iter().map(|e| e.code.clone()).collect()))
        })
        .collect()
}

/// Ghi lại sau một lượt đồng bộ: các ID vừa thấy (chỉ thêm), các ID đang nghi. ID không còn nghi thì bỏ.
pub async fn luu(tx: &mut PgConnection, source: Uuid, thay: &[String], nghi: &[(String, String, Vec<String>)]) -> Result<(), sqlx::Error> {
    sqlx::query("INSERT INTO thiet_bi_tren_sheet (source_id, ma) SELECT $1, * FROM UNNEST($2::text[]) ON CONFLICT DO NOTHING").bind(source).bind(thay).execute(&mut *tx).await?;
    let ma: Vec<&str> = nghi.iter().map(|n| n.0.as_str()).collect();
    sqlx::query("DELETE FROM thiet_bi_nghi_doi WHERE source_id = $1 AND trang_thai = 'CHO' AND ma_moi <> ALL($2)").bind(source).bind(&ma).execute(&mut *tx).await?;
    for (ma, ten, uv) in nghi {
        sqlx::query(
            "INSERT INTO thiet_bi_nghi_doi (source_id, ma_moi, ten, ung_vien) VALUES ($1, $2, $3, $4) \
             ON CONFLICT (source_id, ma_moi) DO UPDATE SET ten = EXCLUDED.ten, ung_vien = EXCLUDED.ung_vien, trang_thai = 'CHO', nguoi = NULL, xong_luc = NULL \
             WHERE (thiet_bi_nghi_doi.ten, thiet_bi_nghi_doi.ung_vien, thiet_bi_nghi_doi.trang_thai) IS DISTINCT FROM (EXCLUDED.ten, EXCLUDED.ung_vien, 'CHO')",
        )
        .bind(source)
        .bind(ma)
        .bind(ten)
        .bind(uv)
        .execute(&mut *tx)
        .await?;
    }
    Ok(())
}

pub async fn dang_cho(pool: &PgPool) -> Result<Vec<NghiDoi>, sqlx::Error> {
    let ds: Vec<(Uuid, String, String, Vec<String>, String)> = sqlx::query_as(
        "SELECT n.id, n.ma_moi, n.ten, n.ung_vien, s.label FROM thiet_bi_nghi_doi n JOIN sheet_sources s ON s.id = n.source_id WHERE n.trang_thai = 'CHO' ORDER BY n.luc, n.ma_moi",
    )
    .fetch_all(pool)
    .await?;
    Ok(ds.into_iter().map(|(id, ma_moi, ten, ung_vien, nguon)| NghiDoi { id: id.to_string(), ma_moi, ten, ung_vien, nguon }).collect())
}

/// Việc đang chờ trả lời: (nguồn, ID mới, các ID cũ có thể).
pub async fn mot(pool: &PgPool, id: Uuid) -> Result<Option<(Uuid, String, Vec<String>)>, sqlx::Error> {
    sqlx::query_as("SELECT source_id, ma_moi, ung_vien FROM thiet_bi_nghi_doi WHERE id = $1 AND trang_thai = 'CHO'").bind(id).fetch_optional(pool).await
}

pub async fn xong(pool: &PgPool, id: Uuid, nguoi: Uuid, trang_thai: &str) -> Result<(), sqlx::Error> {
    sqlx::query("UPDATE thiet_bi_nghi_doi SET trang_thai = $2, nguoi = $3, xong_luc = now() WHERE id = $1").bind(id).bind(trang_thai).bind(nguoi).execute(pool).await.map(|_| ())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn co(code: &str, name: &str, vi_tri: &str) -> ExistingEquipment {
        ExistingEquipment { code: code.into(), name: name.into(), group: "Điện".into(), type_label: None, device_code: None, location: Some(vi_tri.into()), model_code: None, frequency_label: String::new() }
    }

    #[test]
    fn chi_nghi_khi_mat_id_cu_va_cung_ten() {
        let dang_co = [co("A1", "Bơm", "Tầng 2"), co("A2", "Bơm", "Tầng 1"), co("A3", "Quạt", "Tầng 1"), co("A4", "Bơm", "Tầng 1")];
        let hang = |m: &str, t: &str| vec![m.to_string(), t.to_string(), "Điện".into(), "Tầng 1".into()];
        let mut luoi = vec![["ID THIẾT BỊ", "TÊN THIẾT BỊ", "NHÓM THIẾT BỊ", "VỊ TRÍ"].map(String::from).to_vec()];
        luoi.extend([hang("B1", "bơm"), hang("B2", "Tủ điện")]);
        let rows = match crate::server::sheet_sync::parse::parse_equipment(&luoi, 1, &BangMa::default()) {
            Ok(p) => p.rows,
            Err(m) => panic!("{m}"),
        };
        let mat: Vec<String> = ["A1", "A2", "A3", "A4"].map(String::from).to_vec();
        let bo = |v: &[&str]| v.iter().map(|m| key(m)).collect::<HashSet<_>>();
        let mut b = DaBiet { tung_thay: Some(bo(&["A1", "A2", "A3", "A4"])), la_moi: bo(&[]), cho_ghi: bo(&["A4"]) };
        // A4 thêm trong app chưa kịp ghi: không tính là mất; cùng vị trí đứng trước
        assert_eq!(xet(&b, &dang_co, &mat, &rows, &[0, 1]), [(0, vec!["A2".to_string(), "A1".into()])]);
        assert!(xet(&b, &dang_co, &[], &rows, &[0, 1]).is_empty(), "không mất ID nào thì là thiết bị mới");
        b.la_moi = bo(&["B1"]);
        assert!(xet(&b, &dang_co, &mat, &rows, &[0, 1]).is_empty(), "đã trả lời thì không hỏi lại");
        b.tung_thay = None;
        assert!(xet(&b, &dang_co, &mat, &rows, &[0, 1]).is_empty());
    }
}
