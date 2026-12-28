//! LOGIC: L025, L064. Bản cập nhật 0001 của nhóm `kho_cc_dc` tạo sẵn 4 dòng tấm sân khấu / catwalk với mã bộ phận
//! "KT" viết cứng. App nhận 4 dòng này theo `nguon_so` (app tự tính số tấm), không theo ID.
//! - Mã bộ phận đang ghi là của một bộ phận đang dùng, tên gì cũng được: giữ nguyên.
//! - Không phải, mà có đúng một bộ phận tên "Kỹ thuật" (bỏ dấu, không phân biệt hoa thường): tự chuyển sang bộ phận đó
//!   (người dùng chọn a, 21/12/2026).
//! - Còn lại: Admin chọn bộ phận ở Danh mục thiết bị (28/12/2026), câu báo ở Nhóm dữ liệu chỉ tới đó và mất ngay khi chọn.
//!
//! Là code Rust chứ không phải file SQL vì bảng `departments` ở database chính, nhóm `kho_cc_dc` có thể ở database riêng.
//! Chạy lúc khởi động (`main.rs`) và sau mỗi lần lưu Danh mục thiết bị.

use std::collections::BTreeSet;

use sqlx::types::Uuid;
use sqlx::PgPool;

use super::super::matching::fold;
use super::du_lieu::NHOM;
use super::ma::ma_theo_bo_phan;
use crate::server::databases::{checks, routing};

pub const CHUA_CHON: &str = "CHECKS-CC-DC: 4 dòng tấm sân khấu / catwalk chưa có bộ phận. Chọn ở LỊCH TIỆC › Cài đặt CHECKS-CC-DC › Danh mục thiết bị, cột Bộ phận.";

/// Bộ phận duy nhất tên "Kỹ thuật" trong `(mã, tên)`; không có hoặc có nhiều thì `None`.
pub fn chon_ky_thuat(ds: &[(String, String)]) -> Option<String> {
    let dich = fold("Kỹ thuật");
    let mut khop = ds.iter().filter(|(_, ten)| fold(ten) == dich);
    let mot = khop.next()?;
    khop.next().is_none().then(|| mot.0.clone())
}

/// Chạy bước sửa trên database đang giữ nhóm. Ok = số dòng đã đổi.
pub async fn sua(main: &PgPool) -> Result<u64, String> {
    if routing::blocked(NHOM).is_some() {
        return Ok(0); // bản cập nhật nhóm lỗi: mục D đã báo dòng lỗi riêng
    }
    let kho = routing::pool_or(NHOM, main);
    let dong = sqlx::query_as::<_, (Uuid, String)>("SELECT an_id, bo_phan FROM ccdc_thiet_bi WHERE nguon_so <> 'tieu_chuan' ORDER BY stt").fetch_all(&kho);
    let ds = sqlx::query_as::<_, (String, String)>("SELECT code, name FROM departments WHERE is_active").fetch_all(main);
    let (dong, ds) = tokio::try_join!(dong, ds).map_err(|e| format!("đọc danh mục CC-DC, bộ phận: {e}"))?;
    let la: Vec<(Uuid, String)> = dong.into_iter().filter(|(_, bp)| !ds.iter().any(|(ma, _)| ma == bp)).collect();
    if la.is_empty() {
        checks::set_note(NHOM, None);
        return Ok(0);
    }
    let Some(ma) = chon_ky_thuat(&ds) else {
        checks::set_note(NHOM, Some(CHUA_CHON.to_string()));
        return Ok(0);
    };
    let w = routing::writer_with(NHOM, main)?;
    let loi = |e: sqlx::Error| format!("đổi mã bộ phận: {e}");
    let mut tx = w.pool.begin().await.map_err(loi)?;
    sqlx::query("LOCK TABLE ccdc_thiet_bi IN SHARE ROW EXCLUSIVE MODE").execute(&mut *tx).await.map_err(loi)?;
    let mut da_co: Vec<String> = sqlx::query_scalar("SELECT ma FROM ccdc_thiet_bi").fetch_all(&mut *tx).await.map_err(loi)?;
    let mut n = 0;
    for (id, cu) in &la {
        n += doi_bo_phan(&mut tx, *id, cu, &ma, &mut da_co).await.map_err(loi)?;
    }
    tx.commit().await.map_err(loi)?;
    drop(w);
    checks::set_note(NHOM, None);
    if n > 0 {
        let cu: BTreeSet<&str> = la.iter().map(|x| x.1.as_str()).collect();
        let _ = sqlx::query(
            "INSERT INTO maintenance_history (user_id, entity_type, entity_id, action, summary, after_data) VALUES (NULL, 'event', NULL, 'UPDATE', $1, $2)",
        )
        .bind(format!("CHECKS-CC-DC: app tự chuyển {n} dòng tấm sân khấu / catwalk sang bộ phận Kỹ thuật (L025)"))
        .bind(serde_json::json!({ "bo_phan": [cu, ma] }))
        .execute(main)
        .await;
    }
    Ok(n)
}

/// Chuyển một dòng app tự tính sang bộ phận `moi`, đầu ID đổi theo. `da_co` = mọi ID đang có, được cập nhật luôn.
pub async fn doi_bo_phan(tx: &mut sqlx::PgConnection, id: Uuid, cu: &str, moi: &str, da_co: &mut Vec<String>) -> Result<u64, sqlx::Error> {
    let ma: Option<String> = sqlx::query_scalar("SELECT ma FROM ccdc_thiet_bi WHERE an_id = $1 AND bo_phan = $2 AND nguon_so <> 'tieu_chuan'").bind(id).bind(cu).fetch_optional(&mut *tx).await?;
    let Some(ma) = ma else { return Ok(0) };
    da_co.retain(|m| *m != ma);
    let ma = ma_theo_bo_phan(&ma, moi, da_co);
    let n = sqlx::query("UPDATE ccdc_thiet_bi SET bo_phan = $2, ma = $3, updated_at = now() WHERE an_id = $1").bind(id).bind(moi).bind(&ma).execute(&mut *tx).await?.rows_affected();
    da_co.push(ma);
    Ok(n)
}

/// Khởi động, và sau khi lưu Danh mục thiết bị: chạy `sua`, lỗi chỉ ghi log (không dừng app).
pub async fn chay_khi_khoi_dong(main: &PgPool) {
    match sua(main).await {
        Ok(n) if n > 0 => tracing::info!("CHECKS-CC-DC: đã chuyển {n} dòng tấm sân khấu / catwalk sang bộ phận Kỹ thuật (L025)."),
        Ok(_) => {}
        Err(e) => tracing::error!("CHECKS-CC-DC: bước đổi mã bộ phận lỗi: {e}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chon_dung_mot_bo_phan_ky_thuat() {
        let chon = |v: &[(&str, &str)]| chon_ky_thuat(&v.iter().map(|(m, t)| (m.to_string(), t.to_string())).collect::<Vec<_>>());
        assert_eq!(chon(&[("FB", "F&B"), ("TECH", "KỸ THUẬT")]).as_deref(), Some("TECH"));
        assert_eq!(chon(&[("kt2", "  kỹ   Thuật ")]).as_deref(), Some("kt2"));
        assert_eq!(chon(&[("FB", "F&B"), ("KTT", "Kỹ thuật điện")]), None);
        assert_eq!(chon(&[("A", "Ky thuat"), ("B", "Kỹ Thuật")]), None);
    }
}
