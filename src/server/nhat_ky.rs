//! Nhật ký hoạt động: một nguồn đọc chung cho bốn bảng, xóa theo khoảng ngày, tự xóa nhật ký cũ, tải Excel.

use std::sync::Mutex;
use std::time::{Duration, Instant};

use axum::extract::Query;
use axum::http::{HeaderMap, StatusCode};
use axum::response::Response;
use chrono::NaiveDate;
use serde::Deserialize;
use sqlx::types::Uuid;
use sqlx::{PgPool, Postgres, QueryBuilder};

use crate::api::nhat_ky::{tach_loai, SeXoa, LOAI, THANG_MAC_DINH};
use crate::server::auto_plan::today_vn;

/// Bốn bảng nhật ký dưới cùng một dạng cột, bí danh `h`. Tên đăng nhập không có trong app thì không trả ra: người dùng có thể
/// gõ nhầm mật khẩu vào ô tên.
pub const NGUON: &str = " (\
    SELECT id::text AS id, user_id, entity_type, action, summary, before_data, after_data, created_at, 'thao_tac' AS loai \
      FROM maintenance_history \
    UNION ALL \
    SELECT 'n' || a.id, u.id, 'dang_nhap', CASE WHEN a.success THEN 'LOGIN' ELSE 'LOGIN_FAIL' END, \
           concat_ws(' · ', CASE WHEN a.success THEN 'Đăng nhập thành công' WHEN u.id IS NULL THEN 'Tên đăng nhập không có trong app' \
                                 ELSE 'Nhập sai mật khẩu' END, nullif(a.thiet_bi, ''), 'IP ' || a.ip), \
           NULL, NULL, a.created_at, 'dang_nhap' \
      FROM login_attempts a LEFT JOIN LATERAL (SELECT id FROM users WHERE username = a.username OR deleted_username = a.username \
                                               ORDER BY deleted_at NULLS FIRST, deleted_at DESC LIMIT 1) u ON TRUE \
    UNION ALL \
    SELECT 'x' || id, user_id, 'dang_nhap', 'LOGOUT', concat_ws(' · ', 'Đăng xuất', nullif(thiet_bi, ''), 'IP ' || ip), \
           NULL, NULL, created_at, 'dang_nhap' FROM dang_xuat \
    UNION ALL \
    SELECT id::text, user_id, 'tai', 'EXPORT', dataset, \
           jsonb_build_object('dang', format, 'dong', row_count, 'loc', params::text), NULL, created_at, 'tai' FROM export_logs\
    ) h";

/// Câu mô tả một lần tải file từ mã bộ dữ liệu và chi tiết trong `NGUON`.
pub fn cau_tai(bo: &str, ct: Option<&serde_json::Value>) -> String {
    use crate::server::export::audit::{dataset_label, params_label};
    let chu = |k: &str| ct.and_then(|v| v[k].as_str()).unwrap_or_default();
    let dong = ct.and_then(|v| v["dong"].as_i64()).unwrap_or_default();
    let dang = match chu("dang") { "xlsx" => "Excel", "pdf" => "PDF", _ => "CSV" };
    format!("{} · {dang} · {dong} dòng · {}", dataset_label(bo), params_label(chu("loc")))
}

/// Loại máy theo tiêu đề User-Agent của trình duyệt.
pub fn loai_may(h: &HeaderMap) -> &'static str {
    let ua = h.get("user-agent").and_then(|v| v.to_str().ok()).unwrap_or_default();
    if ua.is_empty() {
        ""
    } else if ua.contains("iPad") || ua.contains("Tablet") || (ua.contains("Android") && !ua.contains("Mobile")) {
        "máy tính bảng"
    } else if ua.contains("Mobi") {
        "điện thoại"
    } else {
        "máy tính"
    }
}

pub struct Khoang {
    tu: Option<NaiveDate>,
    den: NaiveDate,
    loai: Vec<String>,
}

impl Khoang {
    pub fn doc(tu: &str, den: &str, loai: &str) -> Result<Self, String> {
        let ngay = |s: &str| NaiveDate::parse_from_str(s.trim(), "%Y-%m-%d").map_err(|_| "Chọn ngày hợp lệ.".to_string());
        let tu = if tu.trim().is_empty() { None } else { Some(ngay(tu)?) };
        let den = ngay(den)?;
        if den >= today_vn() {
            return Err("Ngày kết thúc phải trước hôm nay.".into());
        }
        if tu.is_some_and(|t| t > den) {
            return Err("Ngày bắt đầu phải trước hoặc bằng ngày kết thúc.".into());
        }
        let loai = tach_loai(loai)?;
        if loai.is_empty() {
            return Err("Chọn ít nhất một loại nhật ký.".into());
        }
        Ok(Self { tu, den, loai })
    }
}

/// Bảng và loại của nó; dòng ghi lại lần xóa thì luôn giữ.
const BANG: [(&str, &str, &str); 4] = [
    ("maintenance_history", "thao_tac", " AND t.entity_type <> 'nhat_ky'"),
    ("login_attempts", "dang_nhap", ""),
    ("dang_xuat", "dang_nhap", ""),
    ("export_logs", "tai", ""),
];

fn dieu_kien(qb: &mut QueryBuilder<'_, Postgres>, k: &Khoang, them: &str) {
    qb.push(" WHERE t.created_at < ((").push_bind(k.den).push("::date + 1)::timestamp AT TIME ZONE 'Asia/Ho_Chi_Minh')");
    if let Some(tu) = k.tu {
        qb.push(" AND t.created_at >= (").push_bind(tu).push("::date::timestamp AT TIME ZONE 'Asia/Ho_Chi_Minh')");
    }
    qb.push(them);
}

pub async fn dem(pool: &PgPool, k: &Khoang) -> Result<SeXoa, sqlx::Error> {
    let mut ra = SeXoa::default();
    for (bang, _, them) in BANG.iter().filter(|b| k.loai.iter().any(|l| l == b.1)) {
        let mut qb = QueryBuilder::new(format!("SELECT count(*), coalesce(sum(pg_column_size(t.*)), 0)::bigint FROM {bang} t"));
        dieu_kien(&mut qb, k, them);
        let (n, b): (i64, i64) = qb.build_query_as().fetch_one(pool).await?;
        ra.dong += n;
        ra.byte += b;
    }
    Ok(ra)
}

async fn xoa_bang(tx: &mut sqlx::Transaction<'_, Postgres>, k: &Khoang) -> Result<u64, sqlx::Error> {
    sqlx::query("SELECT set_config('app.xoa_nhat_ky', 'co', true)").execute(&mut **tx).await?;
    let mut n = 0;
    for (bang, _, them) in BANG.iter().filter(|b| k.loai.iter().any(|l| l == b.1)) {
        let mut qb = QueryBuilder::new(format!("DELETE FROM {bang} t"));
        dieu_kien(&mut qb, k, them);
        n += qb.build().execute(&mut **tx).await?.rows_affected();
    }
    Ok(n)
}

async fn ghi(tx: &mut sqlx::Transaction<'_, Postgres>, ai: Uuid, viec: &str, cau: &str) -> Result<(), sqlx::Error> {
    sqlx::query("INSERT INTO maintenance_history (user_id, entity_type, action, summary) VALUES ($1, 'nhat_ky', $2, $3)")
        .bind(ai)
        .bind(viec)
        .bind(cau)
        .execute(&mut **tx)
        .await?;
    Ok(())
}

/// Xóa và ghi lại ai xóa, khoảng nào, mấy dòng trong cùng một giao dịch.
pub async fn xoa(pool: &PgPool, ai: Uuid, k: &Khoang) -> Result<u64, sqlx::Error> {
    let mut tx = pool.begin().await?;
    let n = xoa_bang(&mut tx, k).await?;
    if n > 0 {
        let ten: Vec<&str> = LOAI.iter().filter(|(m, _)| k.loai.iter().any(|l| l == m)).map(|l| l.1).collect();
        let tu = k.tu.map(|d| format!("từ {} ", d.format("%d/%m/%Y"))).unwrap_or_default();
        ghi(&mut tx, ai, "DELETE", &format!("Xóa nhật ký {tu}đến {}: {n} dòng ({})", k.den.format("%d/%m/%Y"), ten.join(", "))).await?;
    }
    tx.commit().await?;
    Ok(n)
}

pub async fn thang(pool: &PgPool) -> Result<i32, sqlx::Error> {
    let v: Option<Option<i32>> =
        sqlx::query_scalar("SELECT (config->>'thang')::int FROM server_settings WHERE kind = 'nhat_ky'").fetch_optional(pool).await?;
    Ok(v.flatten().unwrap_or(THANG_MAC_DINH))
}

pub async fn luu_thang(pool: &PgPool, ai: Uuid, thang: i32) -> Result<(), sqlx::Error> {
    let mut tx = pool.begin().await?;
    sqlx::query(
        "INSERT INTO server_settings (kind, config, updated_by) VALUES ('nhat_ky', jsonb_build_object('thang', $1::int), $2) \
         ON CONFLICT (kind) DO UPDATE SET config = EXCLUDED.config, updated_by = $2, updated_at = now()",
    )
    .bind(thang)
    .bind(ai)
    .execute(&mut *tx)
    .await?;
    let cau = if thang == 0 { "Tắt tự xóa nhật ký".to_string() } else { format!("Đặt tự xóa nhật ký cũ hơn {thang} tháng") };
    ghi(&mut tx, ai, "UPDATE", &cau).await?;
    tx.commit().await
}

/// Xóa nhật ký cũ hơn số tháng đã đặt. Chỉ ghi vào log máy chủ, không thêm dòng nhật ký mỗi ngày.
pub async fn tu_xoa(pool: &PgPool) -> Result<u64, sqlx::Error> {
    let thang = thang(pool).await?;
    if thang <= 0 {
        return Ok(0);
    }
    let Some(den) = today_vn().checked_sub_months(chrono::Months::new(thang as u32)).and_then(|d| d.pred_opt()) else { return Ok(0) };
    let k = Khoang { tu: None, den, loai: LOAI.iter().map(|l| l.0.to_string()).collect() };
    let mut tx = pool.begin().await?;
    let n = xoa_bang(&mut tx, &k).await?;
    tx.commit().await?;
    Ok(n)
}

/// Bộ lập lịch gọi mỗi lượt; thật sự chạy một lần mỗi ngày và lúc khởi động.
pub async fn tick(pool: &PgPool) {
    static LAN_CUOI: Mutex<Option<Instant>> = Mutex::new(None);
    {
        let mut l = LAN_CUOI.lock().unwrap_or_else(|e| e.into_inner());
        if l.is_some_and(|t| t.elapsed() < Duration::from_secs(24 * 3600)) {
            return;
        }
        *l = Some(Instant::now());
    }
    match tu_xoa(pool).await {
        Ok(0) => {}
        Ok(n) => tracing::info!("tự xóa nhật ký cũ: {n} dòng"),
        Err(e) => tracing::warn!("tự xóa nhật ký cũ: {e}"),
    }
}

#[derive(Deserialize)]
pub struct ThamSo {
    #[serde(default)]
    tu: String,
    #[serde(default)]
    den: String,
    #[serde(default)]
    loai: String,
}

/// `/nhat-ky/tai`: file Excel của khoảng ngày, để giữ lại trước khi xóa. Chỉ Admin.
pub async fn tai(headers: HeaderMap, Query(p): Query<ThamSo>) -> Response {
    use crate::api::settings::{action_label, dong_nhat_ky, entity_label, parse_audit_filter, AuditFilter};
    use crate::server::auth::{http as auth_http, session};
    use crate::server::export::{data, http, Table};

    let pool = crate::server::db::pool();
    let user = match auth_http::session_token(&headers) {
        Some(t) => session::lookup(pool, &t).await,
        None => Ok(None),
    };
    let user = match user {
        Ok(Some(u)) if u.role == crate::server::auth::users::Role::Admin && !u.must_change_password => u,
        Ok(_) => return http::text_error(StatusCode::FORBIDDEN, "Chỉ Admin tải được nhật ký."),
        Err(e) => return http::error_response(e.into()),
    };
    let loc = AuditFilter { from: p.tu.clone(), to: p.den.clone(), loai: p.loai.clone(), ..Default::default() };
    let loc = match parse_audit_filter(&loc) {
        Ok(l) => l,
        Err(m) => return http::text_error(StatusCode::BAD_REQUEST, &m),
    };
    let ds = match dong_nhat_ky(pool, &loc, data::MAX_ROWS + 1, 0).await {
        Ok(d) if d.len() as i64 > data::MAX_ROWS => return http::error_response(data::ExportError::TooMany),
        Ok(d) => d,
        Err(e) => return http::error_response(e.into()),
    };
    let bang = Table {
        sheet_name: "Nhật ký hoạt động".into(),
        preamble: Vec::new(),
        headers: ["THỜI GIAN", "NGƯỜI", "VIỆC", "Ở ĐÂU", "NỘI DUNG", "TRƯỚC", "SAU"].map(String::from).to_vec(),
        rows: ds
            .into_iter()
            .map(|d| vec![d.time, d.who, action_label(&d.action).into(), entity_label(&d.entity).into(), d.summary, d.before, d.after])
            .collect(),
        widths: vec![18.0, 24.0, 14.0, 20.0, 60.0, 40.0, 40.0],
        centered_from: None,
        number_cols: Vec::new(),
    };
    let ghi = crate::api::export::ExportParams { search: format!("{} – {}", p.tu, p.den), ..Default::default() };
    http::send(pool, user.id, &user.username, "nhatky", "nhat-ky-hoat-dong", bang, true, &ghi).await
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::api::settings::{dong_nhat_ky, parse_audit_filter, AuditFilter};

    async fn fresh_pool() -> Option<PgPool> {
        let Ok(url) = std::env::var("TEST_DATABASE_URL") else {
            eprintln!("Bỏ qua: chưa đặt TEST_DATABASE_URL");
            return None;
        };
        let pool = sqlx::postgres::PgPoolOptions::new().max_connections(6).connect(&url).await.expect("connect test database");
        sqlx::raw_sql("DROP SCHEMA public CASCADE; CREATE SCHEMA public;").execute(&pool).await.unwrap();
        crate::server::db::run_migrations(&pool).await.expect("run migrations");
        Some(pool)
    }

    async fn loc(p: &PgPool, f: AuditFilter) -> Vec<(String, String, String)> {
        let l = parse_audit_filter(&f).unwrap();
        dong_nhat_ky(p, &l, 100, 0).await.unwrap().into_iter().map(|d| (d.action, d.who, d.summary)).collect()
    }

    async fn dem_bang(p: &PgPool, bang: &str) -> i64 {
        sqlx::query_scalar(&format!("SELECT count(*) FROM {bang}")).fetch_one(p).await.unwrap()
    }

    #[test]
    fn khoang_ngay_va_loai_may() {
        let nay = today_vn().to_string();
        assert!(Khoang::doc("", &nay, "dang_nhap").is_err(), "không xóa nhật ký của hôm nay");
        assert!(Khoang::doc("2026-02-02", "2026-02-01", "tai").is_err());
        assert!(Khoang::doc("", "2026-02-01", "").is_err());
        assert!(Khoang::doc("", "2026-02-01", "la").is_err());
        assert!(Khoang::doc("2026-02-01", "2026-02-01", "tai,thao_tac").is_ok());
        let may = |ua: &str| {
            let mut h = HeaderMap::new();
            h.insert("user-agent", ua.parse().unwrap());
            loai_may(&h)
        };
        assert_eq!(may("Mozilla/5.0 (iPhone) Mobile/15E Safari"), "điện thoại");
        assert_eq!(may("Mozilla/5.0 (Linux; Android 14) Mobile"), "điện thoại");
        assert_eq!(may("Mozilla/5.0 (iPad)"), "máy tính bảng");
        assert_eq!(may("Mozilla/5.0 (Windows NT 10.0)"), "máy tính");
        assert_eq!(loai_may(&HeaderMap::new()), "");
    }

    #[tokio::test]
    async fn gop_bon_bang_xoa_theo_khoang_va_tu_xoa() {
        let Some(p) = fresh_pool().await else { return };
        let a: Uuid = sqlx::query_scalar("INSERT INTO users (username, full_name, password_hash, role) VALUES ('nguoi_a', 'Người A', 'x', 'ADMIN') RETURNING id")
            .fetch_one(&p).await.unwrap();
        for (ten, dung, luc) in [("nguoi_a", true, "2026-03-31 16:59+00"), ("nguoi_a", false, "2026-03-31 17:01+00"), ("mat-khau-go-nham", false, "2026-03-05 03:00+00")] {
            sqlx::query("INSERT INTO login_attempts (username, ip, success, thiet_bi, created_at) VALUES ($1, '1.2.3.4', $2, 'điện thoại', $3::timestamptz)")
                .bind(ten).bind(dung).bind(luc).execute(&p).await.unwrap();
        }
        sqlx::query("INSERT INTO dang_xuat (user_id, created_at) VALUES ($1, '2026-03-10 03:00+00')").bind(a).execute(&p).await.unwrap();
        sqlx::query("INSERT INTO export_logs (user_id, dataset, format, row_count, params, created_at) VALUES ($1, 'equipment', 'xlsx', 12, '{\"year\": 2026}', '2026-03-11 03:00+00')")
            .bind(a).execute(&p).await.unwrap();
        for (ai, cau) in [(Some(a), "Sửa máy"), (None, "Đồng bộ")] {
            sqlx::query("INSERT INTO maintenance_history (user_id, entity_type, action, summary, created_at) VALUES ($1, 'equipment', 'UPDATE', $2, '2026-03-12 03:00+00')")
                .bind(ai).bind(cau).execute(&p).await.unwrap();
        }

        let het = loc(&p, AuditFilter::default()).await;
        assert_eq!(het.len(), 7);
        assert!(!format!("{het:?}").contains("mat-khau-go-nham"), "không để lộ chữ gõ nhầm vào ô tên");
        assert!(het.iter().any(|d| d.0 == "LOGIN_FAIL" && d.1 == "Không rõ"));
        let tai = loc(&p, AuditFilter { loai: "tai".into(), ..Default::default() }).await;
        assert_eq!(tai.len(), 1);
        assert!(tai[0].2.contains("Excel · 12 dòng · Năm 2026"), "{tai:?}");
        assert_eq!(loc(&p, AuditFilter { loai: "dang_nhap".into(), user_id: a.to_string(), ..Default::default() }).await.len(), 3);
        assert_eq!(loc(&p, AuditFilter { user_id: "SYSTEM".into(), ..Default::default() }).await.len(), 1);

        // Bảng nhật ký vẫn chỉ được thêm khi không đi qua chức năng xóa
        assert!(sqlx::query("DELETE FROM maintenance_history").execute(&p).await.is_err());
        assert!(sqlx::query("DELETE FROM export_logs").execute(&p).await.is_err());

        // Hết ngày 31/03 giờ Việt Nam là 17:00 UTC: lượt 17:01 UTC thuộc ngày 01/04
        let k = Khoang::doc("2026-03-06", "2026-03-31", "dang_nhap,tai").unwrap();
        let s = dem(&p, &k).await.unwrap();
        assert_eq!(s.dong, 3);
        assert!(s.byte > 0);
        assert_eq!(xoa(&p, a, &k).await.unwrap(), 3);
        assert_eq!((dem_bang(&p, "login_attempts").await, dem_bang(&p, "dang_xuat").await, dem_bang(&p, "export_logs").await), (2, 0, 0));
        assert_eq!(dem_bang(&p, "maintenance_history").await, 3, "thao tác không chọn thì giữ, thêm một dòng ghi lần xóa");
        assert!(sqlx::query("DELETE FROM maintenance_history").execute(&p).await.is_err(), "quyền xóa chỉ có trong giao dịch vừa rồi");
        assert_eq!(loc(&p, AuditFilter { entity: "settings".into(), ..Default::default() }).await[0].2, "Xóa nhật ký từ 06/03/2026 đến 31/03/2026: 3 dòng (Đăng nhập, Tải file)");

        // Tự xóa: mặc định 12 tháng, 0 = tắt, dòng ghi lần xóa thì giữ
        assert_eq!(thang(&p).await.unwrap(), 12);
        for (loai, cau) in [("equipment", "cũ"), ("nhat_ky", "lần xóa cũ")] {
            sqlx::query("INSERT INTO maintenance_history (entity_type, action, summary, created_at) VALUES ($1, 'DELETE', $2, now() - interval '3 years')")
                .bind(loai).bind(cau).execute(&p).await.unwrap();
        }
        luu_thang(&p, a, 0).await.unwrap();
        assert_eq!(tu_xoa(&p).await.unwrap(), 0);
        luu_thang(&p, a, 24).await.unwrap();
        assert_eq!(tu_xoa(&p).await.unwrap(), 1);
        assert!(loc(&p, AuditFilter { search: "lần xóa cũ".into(), ..Default::default() }).await.len() == 1);
    }
}
