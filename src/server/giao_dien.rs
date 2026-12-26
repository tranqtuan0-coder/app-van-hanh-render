//! Cài đặt giao diện trong database (bảng `giao_dien`, một dòng) và logo `GET /logo`.

use axum::http::{header, StatusCode};
use axum::response::{IntoResponse, Response};
use sqlx::types::{Json, Uuid};
use sqlx::PgPool;

use crate::giao_dien::{dat, GiaoDien, TheMoi};

/// Đọc vào bộ nhớ: lúc khởi động và sau mỗi lần lưu.
pub async fn nap(pool: &PgPool) -> Result<(), sqlx::Error> {
    let (Json(v), logo): (Json<serde_json::Value>, i64) = sqlx::query_as(
        "SELECT cau_hinh, CASE WHEN logo IS NULL THEN 0 ELSE coalesce(extract(epoch FROM logo_luc)::bigint, 1) END FROM giao_dien",
    )
    .fetch_one(pool)
    .await?;
    let the_moi: Vec<(i32, String, String)> = sqlx::query_as("SELECT so, cau_hinh->>'ten', coalesce(cau_hinh->>'goi', '') FROM the_tu_tao ORDER BY so").fetch_all(pool).await?;
    let the_moi = the_moi.into_iter().map(|(so, ten, goi)| TheMoi { khoa: crate::the_tu_tao::khoa(so), ten, goi }).collect();
    dat(GiaoDien { logo, the_moi, ..serde_json::from_value(v).unwrap_or_default() });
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

        dat_logo(&p, a, Some(vec![1, 2, 3])).await.unwrap();
        assert!(crate::giao_dien::dang().logo > 0);
        assert_eq!(crate::components::nav::card_name("hoso"), "Tài liệu", "đổi logo không mất tên đã đặt");
        dat_logo(&p, a, None).await.unwrap();
        assert_eq!(crate::giao_dien::dang().logo, 0);
        assert_eq!(so().await, 3);
        dat(GiaoDien::default());
    }
}
