//! Giao diện theo mùa: đọc, lưu cài đặt. Trang nào cũng hỏi mùa hiện tại nên cài đặt được nhớ trong bộ nhớ vài phút,
//! không đọc database mỗi lần mở trang; lưu xong thì đọc lại ngay.

use std::sync::RwLock;
use std::time::{Duration, Instant};

use leptos::prelude::ServerFnError;
use serde_json::json;
use sqlx::types::Uuid;
use sqlx::PgPool;

use crate::api::mua::{clean, SeasonNow, SeasonSetting, SeasonSettings, OWN};
use crate::server::auth::users::AuthUser;
use crate::server::{auto_plan, db};

const KEEP: Duration = Duration::from_secs(300);
/// Số ngày lễ tự thêm tối đa
const OWN_MAX: usize = 50;
const MASTER: &str = "chung";
static CACHE: RwLock<Option<(Instant, SeasonSettings)>> = RwLock::new(None);

fn db_error(e: sqlx::Error) -> ServerFnError {
    eprintln!("Lỗi database: {e}");
    ServerFnError::new("Lỗi hệ thống, vui lòng thử lại sau.")
}

fn forget() {
    *CACHE.write().unwrap_or_else(|e| e.into_inner()) = None;
}

pub async fn now() -> Option<SeasonNow> {
    let today = auto_plan::today_vn().to_string();
    let kept = CACHE.read().unwrap_or_else(|e| e.into_inner()).as_ref().filter(|(at, _)| at.elapsed() < KEEP).map(|(_, s)| s.at(&today));
    if let Some(now) = kept {
        return now;
    }
    match read(db::pool()).await {
        Ok(s) => {
            let now = s.at(&today);
            *CACHE.write().unwrap_or_else(|e| e.into_inner()) = Some((Instant::now(), s));
            now
        }
        Err(e) => {
            tracing::warn!("giao diện theo mùa: {e}");
            None
        }
    }
}

pub async fn settings() -> Result<SeasonSettings, ServerFnError> {
    read(db::pool()).await.map_err(db_error)
}

type Row = (String, String, bool, String, bool, String, String, String, String);

async fn read(pool: &PgPool) -> Result<SeasonSettings, sqlx::Error> {
    let rows: Vec<Row> = sqlx::query_as("SELECT khoa, ten, hang_nam, hinh, bat, tu, den, cau, canh FROM mua_trang_tri ORDER BY tu, khoa").fetch_all(pool).await?;
    let mut s = SeasonSettings::default();
    for (key, name, yearly, shape, on, from, to, text, scene) in rows {
        if key == MASTER {
            s.on = on;
        } else if let Some(item) = s.list.iter_mut().find(|i| i.key == key) {
            // Tên và kiểu lặp của mùa có sẵn lấy theo code
            *item = SeasonSetting { shape, on, from, to, text, scene, ..item.clone() };
        } else if key.starts_with(OWN) {
            s.list.push(SeasonSetting { key, name, yearly, shape, on, from, to, text, scene });
        }
    }
    Ok(s)
}

pub async fn save_master(user: &AuthUser, on: bool) -> Result<(), ServerFnError> {
    let row = SeasonSetting { key: MASTER.into(), name: String::new(), yearly: true, shape: String::new(), on, from: String::new(), to: String::new(), text: String::new(), scene: String::new() };
    let summary = if on { "Bật giao diện theo mùa" } else { "Tắt giao diện theo mùa" };
    write(db::pool(), user.id, &row, summary).await.map_err(db_error)?;
    forget();
    Ok(())
}

pub async fn save(user: &AuthUser, row: SeasonSetting) -> Result<(), ServerFnError> {
    let mut row = clean(&row).map_err(ServerFnError::new)?;
    let list = read(db::pool()).await.map_err(db_error)?.list;
    let verb = if row.key.is_empty() {
        if list.iter().filter(|s| s.is_own()).count() >= OWN_MAX {
            return Err(ServerFnError::new(format!("Chỉ thêm được {OWN_MAX} ngày lễ. Hãy xóa bớt ngày không dùng.")));
        }
        row.key = format!("{OWN}{}", chrono::Utc::now().timestamp_micros());
        "Thêm"
    } else if list.iter().any(|s| s.key == row.key) {
        "Sửa"
    } else {
        return Err(ServerFnError::new("Ngày lễ này đã bị xóa. Hãy tải lại trang."));
    };
    write(db::pool(), user.id, &row, &format!("{verb} giao diện theo mùa: {}", row.name)).await.map_err(db_error)?;
    forget();
    Ok(())
}

pub async fn bat_loai(user: &AuthUser, khoa: &[String], bat: bool) -> Result<(), ServerFnError> {
    ghi_bat(db::pool(), user.id, khoa, bat).await.map_err(db_error)?;
    forget();
    Ok(())
}

/// Một câu lệnh cho mọi loại. Mùa có sẵn chưa có dòng trong bảng thì thêm dòng với cài đặt mặc định.
async fn ghi_bat(pool: &PgPool, actor: Uuid, khoa: &[String], bat: bool) -> Result<(), sqlx::Error> {
    let doi: Vec<SeasonSetting> = read(pool).await?.list.into_iter().filter(|s| s.on != bat && khoa.contains(&s.key)).collect();
    if doi.is_empty() {
        return Ok(());
    }
    let cot = |f: fn(&SeasonSetting) -> &String| doi.iter().map(|s| f(s).clone()).collect::<Vec<_>>();
    let mut tx = pool.begin().await?;
    sqlx::query(
        "INSERT INTO mua_trang_tri (khoa, tu, den, cau, ten, hinh, canh, hang_nam, bat, nguoi_sua) \
         SELECT u.*, $9, $10 FROM UNNEST($1::text[], $2::text[], $3::text[], $4::text[], $5::text[], $6::text[], $7::text[], $8::bool[]) u \
         ON CONFLICT (khoa) DO UPDATE SET bat = EXCLUDED.bat, nguoi_sua = EXCLUDED.nguoi_sua, sua_luc = now()",
    )
    .bind(cot(|s| &s.key))
    .bind(cot(|s| &s.from))
    .bind(cot(|s| &s.to))
    .bind(cot(|s| &s.text))
    .bind(cot(|s| &s.name))
    .bind(cot(|s| &s.shape))
    .bind(cot(|s| &s.scene))
    .bind(doi.iter().map(|s| s.yearly).collect::<Vec<_>>())
    .bind(bat)
    .bind(actor)
    .execute(&mut *tx)
    .await?;
    let ten = cot(|s| &s.name).join(", ");
    log(&mut tx, actor, "UPDATE", &format!("{} giao diện theo mùa: {ten}", if bat { "Bật" } else { "Tắt" }), json!({ "on": !bat }), json!({ "on": bat })).await?;
    tx.commit().await
}

pub async fn delete(user: &AuthUser, key: &str) -> Result<(), ServerFnError> {
    if !key.starts_with(OWN) {
        return Err(ServerFnError::new("Mùa có sẵn chỉ tắt được, không xóa."));
    }
    remove(db::pool(), user.id, key).await.map_err(db_error)?;
    forget();
    Ok(())
}

async fn remove(pool: &PgPool, actor: Uuid, key: &str) -> Result<(), sqlx::Error> {
    let before = read(pool).await?.list.into_iter().find(|s| s.key == key);
    let Some(before) = before else { return Ok(()) };
    let mut tx = pool.begin().await?;
    sqlx::query("DELETE FROM mua_trang_tri WHERE khoa = $1").bind(key).execute(&mut *tx).await?;
    log(&mut tx, actor, "DELETE", &format!("Xóa giao diện theo mùa: {}", before.name), json!(before), serde_json::Value::Null).await?;
    tx.commit().await
}

pub async fn save_personal(id: Uuid, off: bool) -> Result<(), ServerFnError> {
    sqlx::query("UPDATE users SET tat_mua = $2 WHERE id = $1").bind(id).bind(off).execute(db::pool()).await.map_err(db_error)?;
    crate::server::auth::users::quen_hien_thi();
    Ok(())
}

async fn write(pool: &PgPool, actor: Uuid, row: &SeasonSetting, summary: &str) -> Result<(), sqlx::Error> {
    let before = read(pool).await?;
    let mut tx = pool.begin().await?;
    sqlx::query(
        "INSERT INTO mua_trang_tri (khoa, bat, tu, den, cau, nguoi_sua, ten, hang_nam, hinh, canh) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10) \
         ON CONFLICT (khoa) DO UPDATE SET bat = EXCLUDED.bat, tu = EXCLUDED.tu, den = EXCLUDED.den, cau = EXCLUDED.cau, \
             ten = EXCLUDED.ten, hang_nam = EXCLUDED.hang_nam, hinh = EXCLUDED.hinh, canh = EXCLUDED.canh, nguoi_sua = EXCLUDED.nguoi_sua, sua_luc = now()",
    )
    .bind(&row.key)
    .bind(row.on)
    .bind(&row.from)
    .bind(&row.to)
    .bind(&row.text)
    .bind(actor)
    .bind(&row.name)
    .bind(row.yearly)
    .bind(&row.shape)
    .bind(&row.scene)
    .execute(&mut *tx)
    .await?;
    let old = if row.key == MASTER { json!({ "on": before.on }) } else { json!(before.list.iter().find(|i| i.key == row.key)) };
    let new = if row.key == MASTER { json!({ "on": row.on }) } else { json!(row) };
    log(&mut tx, actor, "UPDATE", summary, old, new).await?;
    tx.commit().await
}

async fn log(tx: &mut sqlx::PgConnection, actor: Uuid, action: &str, summary: &str, before: serde_json::Value, after: serde_json::Value) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO maintenance_history (user_id, entity_type, entity_id, action, summary, before_data, after_data) \
         VALUES ($1, 'app', NULL, $2, $3, $4, $5)",
    )
    .bind(actor)
    .bind(action)
    .bind(summary)
    .bind(before)
    .bind((!after.is_null()).then_some(after))
    .execute(tx)
    .await
    .map(|_| ())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn them_sua_xoa_ngay_le() {
        // Postgres thật (TEST_DATABASE_URL; database thử, bị xóa sạch)
        let Ok(url) = std::env::var("TEST_DATABASE_URL") else { return };
        let pool = sqlx::postgres::PgPoolOptions::new().max_connections(2).connect(&url).await.unwrap();
        sqlx::raw_sql("DROP SCHEMA public CASCADE; CREATE SCHEMA public;").execute(&pool).await.unwrap();
        db::run_migrations(&pool).await.unwrap();
        let user: Uuid = sqlx::query_scalar("INSERT INTO users (username, full_name, password_hash, role) VALUES ('thu', 'Thử', 'x', 'ADMIN') RETURNING id").fetch_one(&pool).await.unwrap();
        assert_eq!(read(&pool).await.unwrap(), SeasonSettings::default());
        let own = SeasonSetting { key: "rieng_x".into(), name: "8/3".into(), yearly: true, shape: "hoa".into(), on: true, from: "03-08".into(), to: "03-08".into(), text: "Chúc mừng 8/3".into(), scene: "phu_nu".into() };
        write(&pool, user, &own, "Thêm").await.unwrap();
        let mut noel = SeasonSettings::default().list[0].clone();
        noel.text = "Noel vui".into();
        write(&pool, user, &noel, "Sửa").await.unwrap();
        let s = read(&pool).await.unwrap();
        assert_eq!((&s.list[0], s.list.last().unwrap()), (&noel, &own));
        assert_eq!(s.at("2027-03-08").unwrap().text, "Chúc mừng 8/3");
        // Tắt tất cả rồi bật lại một loại: giữ nguyên ngày, câu chúc, ảnh đã sửa
        let moi: Vec<String> = s.list.iter().map(|i| i.key.clone()).collect();
        ghi_bat(&pool, user, &moi, false).await.unwrap();
        let t = read(&pool).await.unwrap();
        assert!(t.on && t.list.iter().all(|i| !i.on) && t.at("2027-03-08").is_none());
        ghi_bat(&pool, user, &["rieng_x".into(), "khong_co".into()], true).await.unwrap();
        let t = read(&pool).await.unwrap();
        assert_eq!(t.list.iter().filter(|i| i.on).collect::<Vec<_>>(), [&own]);
        assert_eq!(t.list[0], SeasonSetting { on: false, ..noel.clone() });
        ghi_bat(&pool, user, &moi, true).await.unwrap();
        assert_eq!(read(&pool).await.unwrap().list.len(), s.list.len());
        remove(&pool, user, "rieng_x").await.unwrap();
        assert_eq!(read(&pool).await.unwrap().list.len(), crate::api::mua::SEASONS.len());
    }
}
