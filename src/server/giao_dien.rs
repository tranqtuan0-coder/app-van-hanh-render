//! Cài đặt giao diện trong database (bảng `giao_dien`, một dòng) và logo `GET /logo`.

use std::collections::BTreeMap;

use axum::http::{header, StatusCode};
use axum::response::{IntoResponse, Response};
use sqlx::types::{Json, Uuid};
use sqlx::PgPool;

use super::sheet_sync::parse::norm_header;
use crate::api::ghep_cot::{la_cot, Ghep};
use crate::giao_dien::{dat, GiaoDien, TheMoi};

/// Đọc vào bộ nhớ: lúc khởi động và sau mỗi lần lưu.
pub async fn nap(pool: &PgPool) -> Result<(), sqlx::Error> {
    let chinh = sqlx::query_as::<_, (Json<serde_json::Value>, i64, i64)>(
        "SELECT cau_hinh, CASE WHEN logo IS NULL THEN 0 ELSE coalesce(extract(epoch FROM logo_luc)::bigint, 1) END, \
         CASE WHEN bieu_tuong IS NULL THEN 0 ELSE coalesce(extract(epoch FROM bieu_tuong_luc)::bigint, 1) END FROM giao_dien",
    )
    .fetch_one(pool);
    let the_moi = sqlx::query_as::<_, (i32, String, String)>("SELECT so, cau_hinh->>'ten', coalesce(cau_hinh->>'goi', '') FROM the_tu_tao ORDER BY so").fetch_all(pool);
    let ((Json(v), logo, bieu_tuong), the_moi, cot) = tokio::try_join!(chinh, the_moi, ten_cot(pool))?;
    let the_moi = the_moi.into_iter().map(|(so, ten, goi)| TheMoi { khoa: crate::the_tu_tao::khoa(so), ten, goi }).collect();
    dat(GiaoDien { logo, bieu_tuong, the_moi, cot, ..serde_json::from_value(v).unwrap_or_default() });
    Ok(())
}

async fn ghi(tx: &mut sqlx::Transaction<'_, sqlx::Postgres>, ai: Uuid, cau: &str, truoc: Option<serde_json::Value>, sau: Option<serde_json::Value>) -> Result<(), sqlx::Error> {
    sqlx::query("INSERT INTO maintenance_history (user_id, entity_type, action, summary, before_data, after_data) VALUES ($1, 'giao_dien', 'UPDATE', $2, $3, $4)")
        .bind(ai)
        .bind(cau)
        .bind(truoc)
        .bind(sau)
        .execute(&mut **tx)
        .await?;
    Ok(())
}

/// Tên cột trong file của người dùng, cho nhãn bộ lọc. Nhiều file cùng loại đặt tên khác nhau thì ghi cả hai.
async fn ten_cot(pool: &PgPool) -> Result<BTreeMap<String, String>, sqlx::Error> {
    let ds: Vec<(String, Json<Ghep>)> = sqlx::query_as(
        "SELECT kind, ghep FROM (SELECT 1 AS thu, created_at AS luc, kind, ghep_cot AS ghep FROM sheet_sources WHERE is_active AND kind IN ('equipment', 'vat_tu') \
         UNION ALL SELECT 2, updated_at, 'hoso', ghep_cot FROM ho_so_settings UNION ALL SELECT 3, updated_at, 'huongdan', hd_ghep_cot FROM ho_so_settings) t ORDER BY thu, luc",
    )
    .fetch_all(pool)
    .await?;
    let mut ra: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for (loai, Json(ghep)) in ds {
        for (khoa, cot) in ghep.iter().filter(|g| la_cot(g.1)) {
            // "Nhóm (cột H)": phần app thêm để phân biệt hai cột trùng tên
            let ten = cot.rsplit_once(" (cột ").map_or(cot.as_str(), |t| t.0);
            let ds = ra.entry(format!("{loai}:{khoa}")).or_default();
            if !ds.iter().any(|d| norm_header(d) == norm_header(ten)) {
                ds.push(ten.to_string());
            }
        }
    }
    Ok(ra.into_iter().filter(|(k, ds)| k.split_once(':').is_some_and(|k| ds.iter().any(|d| norm_header(d) != norm_header(k.1)))).map(|(k, ds)| (k, ds.join(" / "))).collect())
}

/// `moi` đã qua `GiaoDien::sach`.
pub async fn luu(pool: &PgPool, ai: Uuid, moi: GiaoDien) -> Result<(), sqlx::Error> {
    let sau = serde_json::to_value(&moi).unwrap_or_default();
    let mut tx = pool.begin().await?;
    let truoc: serde_json::Value = sqlx::query_scalar("SELECT cau_hinh FROM giao_dien FOR UPDATE").fetch_one(&mut *tx).await?;
    if truoc != sau {
        sqlx::query("UPDATE giao_dien SET cau_hinh = $1, updated_at = now()").bind(&sau).execute(&mut *tx).await?;
        ghi(&mut tx, ai, "Sửa cài đặt giao diện", Some(truoc), Some(sau)).await?;
    }
    tx.commit().await?;
    nap(pool).await
}

pub async fn dat_logo(pool: &PgPool, ai: Uuid, anh: Option<Vec<u8>>) -> Result<(), sqlx::Error> {
    let cau = if anh.is_some() { "Đổi logo" } else { "Về logo mặc định" };
    let mut tx = pool.begin().await?;
    sqlx::query("UPDATE giao_dien SET logo = $1, logo_luc = now()").bind(anh).execute(&mut *tx).await?;
    ghi(&mut tx, ai, cau, None, None).await?;
    tx.commit().await?;
    nap(pool).await
}

/// Biểu tượng của app trên màn hình điện thoại; `None` = bỏ biểu tượng riêng, dùng lại logo.
pub async fn dat_bieu_tuong(pool: &PgPool, ai: Uuid, anh: Option<Vec<u8>>) -> Result<(), sqlx::Error> {
    let cau = if anh.is_some() { "Đổi biểu tượng app trên điện thoại" } else { "Bỏ biểu tượng app trên điện thoại" };
    let mut tx = pool.begin().await?;
    sqlx::query("UPDATE giao_dien SET bieu_tuong = $1, bieu_tuong_luc = now()").bind(anh).execute(&mut *tx).await?;
    ghi(&mut tx, ai, cau, None, None).await?;
    tx.commit().await?;
    nap(pool).await
}

/// Ảnh có sẵn khi Admin chưa đặt biểu tượng lẫn logo: hình logo mặc định trên nền màu gốc.
const BIEU_TUONG_GOC: &[u8] = include_bytes!("bieu_tuong.png");

/// Biểu tượng đang dùng: ảnh đặt riêng, không có thì logo, không có nữa thì ảnh có sẵn. Mở được khi chưa đăng nhập, vì điện thoại tự lấy.
pub async fn bieu_tuong() -> Response {
    let anh: Result<Option<Vec<u8>>, _> = sqlx::query_scalar("SELECT coalesce(bieu_tuong, logo) FROM giao_dien").fetch_one(crate::server::db::pool()).await;
    let anh = match anh {
        Ok(a) => a.unwrap_or_else(|| BIEU_TUONG_GOC.to_vec()),
        Err(e) => {
            eprintln!("Lỗi database khi đọc biểu tượng: {e}");
            return StatusCode::INTERNAL_SERVER_ERROR.into_response();
        }
    };
    ([(header::CONTENT_TYPE, "image/png"), (header::CACHE_CONTROL, "public, max-age=3600"), (header::X_CONTENT_TYPE_OPTIONS, "nosniff")], anh).into_response()
}

/// Logo đang dùng, mở được khi chưa đăng nhập (trang đăng nhập cũng hiện). Địa chỉ có `?v=` đổi theo mỗi lần đổi logo.
pub async fn logo() -> Response {
    let anh: Result<Option<Vec<u8>>, _> = sqlx::query_scalar("SELECT logo FROM giao_dien").fetch_one(crate::server::db::pool()).await;
    match anh {
        Ok(Some(d)) => (
            [(header::CONTENT_TYPE, "image/png"), (header::CACHE_CONTROL, "public, max-age=31536000, immutable"), (header::X_CONTENT_TYPE_OPTIONS, "nosniff")],
            d,
        )
            .into_response(),
        Ok(None) => StatusCode::NOT_FOUND.into_response(),
        Err(e) => {
            eprintln!("Lỗi database khi đọc logo: {e}");
            StatusCode::INTERNAL_SERVER_ERROR.into_response()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn luu_nap_lai_va_ghi_nhat_ky() {
        let Ok(url) = std::env::var("TEST_DATABASE_URL") else {
            eprintln!("Bỏ qua: chưa đặt TEST_DATABASE_URL");
            return;
        };
        let p = sqlx::postgres::PgPoolOptions::new().max_connections(4).connect(&url).await.expect("connect test database");
        sqlx::raw_sql("DROP SCHEMA public CASCADE; CREATE SCHEMA public;").execute(&p).await.unwrap();
        crate::server::db::run_migrations(&p).await.expect("run migrations");
        let a: Uuid = sqlx::query_scalar("INSERT INTO users (username, full_name, password_hash, role) VALUES ('admin_a', 'A', 'x', 'ADMIN') RETURNING id").fetch_one(&p).await.unwrap();
        let so = || async { sqlx::query_scalar::<_, i64>("SELECT count(*) FROM maintenance_history WHERE entity_type = 'giao_dien'").fetch_one(&p).await.unwrap() };

        nap(&p).await.unwrap();
        assert_eq!(*crate::giao_dien::dang(), GiaoDien::default());
        let moi = GiaoDien { ten: [("hoso".to_string(), "Tài liệu".to_string())].into(), ..Default::default() };
        luu(&p, a, moi.clone()).await.unwrap();
        luu(&p, a, moi).await.unwrap();
        assert_eq!(so().await, 1, "lưu lại y như cũ thì không thêm dòng nhật ký");
        assert_eq!(crate::components::nav::card_name("hoso"), "Tài liệu");
        assert_eq!(crate::api::settings::entity_label("hoso"), "Tài liệu");

        // Nhãn bộ lọc theo tên cột trong file: tên giống tên app thì thôi, nguồn đã tắt không tính
        for (nhan, bat, ghep) in [("a", true, r#"{"NHÓM THIẾT BỊ":"Bộ phận","LOẠI":"Loại","VỊ TRÍ":""}"#), ("b", true, r#"{"NHÓM THIẾT BỊ":"Tổ","LOẠI":"LOẠI"}"#), ("c", false, r#"{"NHÓM THIẾT BỊ":"Khác"}"#)] {
            sqlx::query("INSERT INTO sheet_sources (kind, label, sheet_id, sheet_range, header_row, is_active, ghep_cot) VALUES ('equipment', $1, 'TEST_sheet_id_0123456789abcdef' || $1, 'A:Z', 1, $2, $3::jsonb)")
                .bind(nhan).bind(bat).bind(ghep).execute(&p).await.unwrap();
        }
        sqlx::query("UPDATE ho_so_settings SET hd_ghep_cot = '{\"Nhóm\": \"Hệ thống\"}'").execute(&p).await.unwrap();
        nap(&p).await.unwrap();
        assert_eq!(crate::giao_dien::dang().cot, [("equipment:NHÓM THIẾT BỊ", "Bộ phận / Tổ"), ("huongdan:Nhóm", "Hệ thống")].map(|(a, b)| (a.to_string(), b.to_string())).into());

        dat_logo(&p, a, Some(vec![1, 2, 3])).await.unwrap();
        assert!(crate::giao_dien::dang().logo > 0);
        assert_eq!(crate::components::nav::card_name("hoso"), "Tài liệu", "đổi logo không mất tên đã đặt");
        dat_logo(&p, a, None).await.unwrap();
        assert_eq!(crate::giao_dien::dang().logo, 0);
        assert_eq!(so().await, 3);

        // Biểu tượng trên điện thoại: đổi riêng, không đụng logo; đổi xong địa chỉ khác đi để điện thoại lấy ảnh mới
        let cu = crate::giao_dien::dia_chi_bieu_tuong();
        dat_bieu_tuong(&p, a, Some(vec![4, 5])).await.unwrap();
        assert!(crate::giao_dien::dang().bieu_tuong > 0 && crate::giao_dien::dang().logo == 0);
        assert_ne!(crate::giao_dien::dia_chi_bieu_tuong(), cu);
        dat_bieu_tuong(&p, a, None).await.unwrap();
        assert_eq!((crate::giao_dien::dia_chi_bieu_tuong(), so().await), (cu, 5));
        dat(GiaoDien::default());
    }
}
