//! Kết nối Google Drive. Hai cách chạy song song, admin gốc chọn chung và chọn riêng từng người (người dùng chốt 27/12/2026):
//! CHUNG = mọi file gửi bằng tài khoản Google của admin gốc (`google_drive_app.nguoi_id`); RIENG = tài khoản Google của người gửi.
//! - Admin gốc dán mã kết nối (OAuth client, loại Web application) một lần ở Cài đặt dữ liệu › Kết nối, mục F.
//! - Admin gốc, và người theo cách RIENG, bấm Kết nối ở Tài khoản của tôi: `GET /google-drive/ket-noi` → Google → `GET /google-drive/xong`.
//! - Lúc tải file lên Drive: `token_cho(người gửi)` rồi `NguoiGui::gui`. Tìm, tạo thư mục, đọc file vẫn dùng khóa Service Account.
//! client_secret, refresh_token, token không bao giờ trả ra trình duyệt, không ghi log.

use std::collections::HashMap;
use std::sync::{LazyLock, Mutex};
use std::time::{Duration, Instant};

use axum::extract::Query;
use axum::http::{header, HeaderMap, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Redirect, Response};
use axum::Extension;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use serde::Deserialize;
use serde_json::Value;
use sha2::{Digest, Sha256};
use sqlx::types::Uuid;
use sqlx::PgPool;

use super::auth::session::{new_token, RequestUser};
use super::google_keys::audit;
use super::{db, dia_chi::dia_chi};
use crate::api::gui_drive::{DriveCuaToi, DriveNguoi, CHUNG, RIENG};

const DRIVE: &str = "https://www.googleapis.com/auth/drive";
pub const TRA_VE: &str = "/google-drive/xong";
/// Trang mở được khi chưa đăng nhập: Google cần link quyền riêng tư mới cho Publish app.
pub const RIENG_TU: &str = "/quyen-rieng-tu";
const CHU_RIENG_TU: &str = "<!DOCTYPE html><html lang=\"vi\"><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width,initial-scale=1\">\
<title>Quyền riêng tư</title></head><body style=\"font:1rem/1.6 sans-serif;max-width:42rem;margin:0 auto;padding:2rem 1.25rem;color:#1b2330\">\
<h1>Quyền riêng tư</h1>\
<p>Ứng dụng nội bộ để quản lý thiết bị, bảo trì, sửa chữa và hồ sơ. Chỉ người có tài khoản do quản trị viên cấp mới dùng được.</p>\
<h2>Dữ liệu Google được dùng</h2>\
<ul><li>Địa chỉ email: để hiện tài khoản Google đang kết nối.</li>\
<li>Google Drive: để tải ảnh, hồ sơ bạn gửi lên thư mục lưu trữ chung bằng tài khoản của bạn. Ứng dụng không đọc, sửa, xóa file khác trên Drive của bạn.</li></ul>\
<h2>Lưu trữ và chia sẻ</h2>\
<p>Mã kết nối và email được lưu trong cơ sở dữ liệu của ứng dụng, không hiển thị lại, không bán, không dùng cho quảng cáo, không chuyển cho bên khác.</p>\
<h2>Ngắt kết nối</h2>\
<p>Vào Cài đặt › Tài khoản của tôi, bấm Ngắt kết nối: mã kết nối và email bị xóa khỏi ứng dụng. Bạn cũng có thể thu lại quyền ở trang quản lý Tài khoản Google. File đã gửi vẫn ở trên Drive.</p>\
<h2>Liên hệ</h2><p>Quản trị viên của ứng dụng.</p></body></html>";

pub async fn rieng_tu() -> axum::response::Html<&'static str> {
    axum::response::Html(CHU_RIENG_TU)
}

const CHUA_CAI: &str = "Admin gốc chưa cài mã kết nối Google Drive.";

/// Địa chỉ của Google; đổi được bằng `GOOGLE_OAUTH_BASE` CHỈ để kiểm thử với máy giả.
fn noi(duong: &str) -> String {
    match std::env::var("GOOGLE_OAUTH_BASE").ok().filter(|s| !s.trim().is_empty()) {
        Some(b) => format!("{}/{duong}", b.trim_end_matches('/')),
        None if duong == "auth" => "https://accounts.google.com/o/oauth2/v2/auth".into(),
        None => format!("https://oauth2.googleapis.com/{duong}"),
    }
}

fn may() -> Option<&'static reqwest::Client> {
    static MAY: LazyLock<Option<reqwest::Client>> =
        LazyLock::new(|| reqwest::Client::builder().redirect(reqwest::redirect::Policy::none()).timeout(Duration::from_secs(20)).build().ok());
    MAY.as_ref()
}

fn loi_db(e: sqlx::Error) -> String {
    tracing::error!("gui_drive: {e}");
    "Lỗi hệ thống, vui lòng thử lại.".into()
}

// ---------------------------------------------------------------- mã kết nối (admin gốc)

/// Đọc file JSON tải từ Google Cloud (OAuth client loại Web application). Trả (client_id, client_secret).
fn doc_ma(raw: &str, tra_ve: &str) -> Result<(String, String), String> {
    let v: Value = serde_json::from_str(raw.trim()).map_err(|_| "Nội dung không phải JSON hợp lệ.")?;
    if v["type"] == "service_account" {
        return Err("Đây là khóa Service Account (mục A). Ở đây cần file của OAuth client.".into());
    }
    if v.get("installed").is_some() {
        return Err("Mã này là loại Desktop app. Tạo lại với loại Web application.".into());
    }
    let w = &v["web"];
    let lay = |k: &str| w[k].as_str().map(|s| s.trim().to_string()).filter(|s| !s.is_empty());
    let (Some(id), Some(bi_mat)) = (lay("client_id"), lay("client_secret")) else {
        return Err("Thiếu client_id hoặc client_secret. Tải lại file JSON của OAuth client loại Web application.".into());
    };
    if !id.ends_with(".apps.googleusercontent.com") {
        return Err("client_id không đúng dạng của Google.".into());
    }
    if !w["redirect_uris"].as_array().is_some_and(|a| a.iter().any(|u| u == tra_ve)) {
        return Err(format!("Mã này chưa khai địa chỉ {tra_ve}. Thêm vào Authorized redirect URIs, lưu, rồi tải lại file JSON."));
    }
    Ok((id, bi_mat))
}

async fn ma_app(pool: &PgPool) -> Result<Option<(String, String)>, sqlx::Error> {
    sqlx::query_as("SELECT client_id, client_secret FROM google_drive_app").fetch_optional(pool).await
}

/// Lưu mã kết nối. Mã khác mã cũ thì kết nối cũ của mọi người hết dùng được nên xóa luôn. Trả số người phải kết nối lại.
pub async fn luu_ma(pool: &PgPool, ai: Uuid, raw: &str, goc: &str) -> Result<u64, String> {
    let (id, bi_mat) = doc_ma(raw, &format!("{goc}{TRA_VE}"))?;
    let mut tx = pool.begin().await.map_err(loi_db)?;
    let cu: Option<String> = sqlx::query_scalar("SELECT client_id FROM google_drive_app FOR UPDATE").fetch_optional(&mut *tx).await.map_err(loi_db)?;
    sqlx::query(
        "INSERT INTO google_drive_app (client_id, client_secret, nguoi_id) VALUES ($1, $2, $3) \
         ON CONFLICT (mot) DO UPDATE SET client_id = EXCLUDED.client_id, client_secret = EXCLUDED.client_secret, luc = now(), \
         nguoi_id = CASE WHEN google_drive_app.client_id = EXCLUDED.client_id THEN coalesce(google_drive_app.nguoi_id, EXCLUDED.nguoi_id) ELSE EXCLUDED.nguoi_id END",

    )
    .bind(&id)
    .bind(&bi_mat)
    .bind(ai)
    .execute(&mut *tx)
    .await
    .map_err(loi_db)?;
    let mut bo = 0;
    if cu.as_ref().is_some_and(|c| *c != id) {
        bo = sqlx::query("DELETE FROM google_drive_nguoi").execute(&mut *tx).await.map_err(loi_db)?.rows_affected();
    }
    let viec = if cu.is_some() { "UPDATE" } else { "CREATE" };
    audit(&mut tx, Some(ai), "google_key", None, viec, "Lưu mã kết nối Google Drive".into(), None, None).await.map_err(loi_db)?;
    tx.commit().await.map_err(loi_db)?;
    nho().clear();
    Ok(bo)
}

/// Cho admin gốc xem: (đã cài mã, cách chung, email tài khoản chung, lỗi của nó, mọi người đang dùng app).
pub async fn cai_dat(pool: &PgPool) -> Result<(bool, String, String, String, Vec<DriveNguoi>), sqlx::Error> {
    let app: Option<(String, Option<String>, Option<String>)> =
        sqlx::query_as("SELECT a.cach, d.email, d.loi FROM google_drive_app a LEFT JOIN google_drive_nguoi d ON d.user_id = a.nguoi_id").fetch_optional(pool).await?;
    let r: Vec<(Uuid, String, Option<String>, Option<String>, Option<String>)> = sqlx::query_as(
        "SELECT u.id, u.full_name, c.cach, d.email, d.loi FROM users u LEFT JOIN google_drive_cach c ON c.user_id = u.id \
         LEFT JOIN google_drive_nguoi d ON d.user_id = u.id WHERE u.is_active AND u.deleted_at IS NULL ORDER BY u.full_name, u.id",
    )
    .fetch_all(pool)
    .await?;
    let co_ma = app.is_some();
    let (cach, email, loi) = app.unwrap_or_else(|| (CHUNG.into(), None, None));
    let nguoi = r.into_iter().map(|(id, ten, cach, email, loi)| DriveNguoi { id: id.to_string(), ten, cach: cach.unwrap_or_default(), email: email.unwrap_or_default(), loi: loi.unwrap_or_default() }).collect();
    Ok((co_ma, cach, email.unwrap_or_default(), loi.unwrap_or_default(), nguoi))
}

// ---------------------------------------------------------------- từng người

pub async fn cua_toi(pool: &PgPool, user: Uuid, goc: bool) -> Result<DriveCuaToi, sqlx::Error> {
    let (co_ma, rieng, email, loi): (bool, bool, Option<String>, Option<String>) = sqlx::query_as(
        "SELECT a.mot IS NOT NULL, coalesce(c.cach, a.cach, 'CHUNG') = 'RIENG', d.email, d.loi FROM (SELECT $1::uuid AS id) u \
         LEFT JOIN google_drive_app a ON true LEFT JOIN google_drive_cach c ON c.user_id = u.id LEFT JOIN google_drive_nguoi d ON d.user_id = u.id",
    )
    .bind(user)
    .fetch_one(pool)
    .await?;
    Ok(DriveCuaToi { co_ma, goc, rieng, email: email.unwrap_or_default(), loi: loi.unwrap_or_default() })
}

/// Ngắt kết nối: thu lại quyền ở Google rồi xóa. File đã gửi vẫn ở Drive.
pub async fn ngat(pool: &PgPool, user: Uuid) -> Result<(), String> {
    let mut tx = pool.begin().await.map_err(loi_db)?;
    let r: Option<(String, String)> = sqlx::query_as("DELETE FROM google_drive_nguoi WHERE user_id = $1 RETURNING email, refresh_token").bind(user).fetch_optional(&mut *tx).await.map_err(loi_db)?;
    let Some((email, rt)) = r else { return Ok(()) };
    audit(&mut tx, Some(user), "google_key", None, "DELETE", format!("Ngắt kết nối Google Drive {email}"), None, None).await.map_err(loi_db)?;
    tx.commit().await.map_err(loi_db)?;
    nho().remove(&user);
    if let Some(m) = may() {
        if let Err(e) = m.post(noi("revoke")).form(&[("token", rt.as_str())]).send().await {
            tracing::warn!("gui_drive: thu quyền: {}", e.without_url());
        }
    }
    Ok(())
}

/// Token đang còn hạn của từng người.
static NHO: LazyLock<Mutex<HashMap<Uuid, (NguoiGui, Instant)>>> = LazyLock::new(Default::default);
const GIU_TOKEN: Duration = Duration::from_secs(3000);

fn nho() -> std::sync::MutexGuard<'static, HashMap<Uuid, (NguoiGui, Instant)>> {
    NHO.lock().unwrap_or_else(|e| e.into_inner())
}

/// Tài khoản Google dùng để tải file lên.
#[derive(Clone)]
pub struct NguoiGui {
    user: Uuid,
    email: String,
    token: String,
}

impl NguoiGui {
    /// Gửi yêu cầu tải file bằng tài khoản này. Lỗi = câu báo có cách sửa.
    pub async fn gui(&self, rb: reqwest::RequestBuilder) -> Result<Value, String> {
        let r = rb.bearer_auth(&self.token).send().await.map_err(|e| {
            tracing::warn!("gui_drive: tải file: {}", e.without_url());
            "Không kết nối được Google. Sẽ tự thử lại.".to_string()
        })?;
        let status = r.status().as_u16();
        if r.status().is_success() {
            return r.json().await.map_err(|_| "Google trả lời không đọc được. Sẽ tự thử lại.".to_string());
        }
        let than: String = r.text().await.unwrap_or_default().chars().take(600).collect();
        tracing::warn!("gui_drive: Google trả {status}");
        if status == 401 {
            nho().remove(&self.user);
        }
        Err(cau_loi(status, &than, &self.email))
    }
}

fn cau_loi(status: u16, than: &str, email: &str) -> String {
    let co = |s: &str| than.contains(s);
    if co("SERVICE_DISABLED") || co("accessNotConfigured") || co("has not been used in project") {
        "Dự án Google Cloud của mã kết nối chưa bật Google Drive API.".into()
    } else if co("torageQuota") {
        format!("Google Drive của {email} đã hết dung lượng. Dọn bớt rồi app tự gửi lại.")
    } else if status == 429 || than.to_lowercase().contains("ratelimitexceeded") {
        "Google đang giới hạn tần suất gọi. Sẽ tự thử lại.".into()
    } else if status == 403 || status == 404 {
        format!("Tài khoản Google {email} chưa có quyền với thư mục trên Drive. Mở thư mục → Chia sẻ → thêm {email} với quyền Người chỉnh sửa.")
    } else {
        format!("Google trả lỗi {status} khi gửi bằng {email}. Sẽ tự thử lại.")
    }
}

/// Tài khoản để gửi file của `nguoi` theo cách admin gốc chọn; tài khoản đó chưa kết nối trả `None`. `Err` = có kết nối nhưng đang không dùng được.
pub async fn token_cho(pool: &PgPool, nguoi: Option<Uuid>) -> Result<Option<NguoiGui>, String> {
    // Chưa cài mã, hoặc không còn tài khoản nhận: không có ai để gửi
    let user: Option<Option<Uuid>> = sqlx::query_scalar(
        "SELECT CASE WHEN coalesce(c.cach, a.cach) = 'CHUNG' THEN a.nguoi_id ELSE $1 END \
         FROM google_drive_app a LEFT JOIN google_drive_cach c ON c.user_id = $1",
    )
    .bind(nguoi)
    .fetch_optional(pool)
    .await
    .map_err(loi_db)?;
    let Some(user) = user.flatten() else { return Ok(None) };
    if let Some((n, _)) = nho().get(&user).filter(|(_, luc)| luc.elapsed() < GIU_TOKEN) {
        return Ok(Some(n.clone()));
    }
    let r: Option<(String, String, String)> = sqlx::query_as("SELECT email, refresh_token, loi FROM google_drive_nguoi WHERE user_id = $1").bind(user).fetch_optional(pool).await.map_err(loi_db)?;
    let Some((email, rt, loi)) = r else { return Ok(None) };
    if !loi.is_empty() {
        return Err(loi);
    }
    let (id, bi_mat) = ma_app(pool).await.map_err(loi_db)?.ok_or(CHUA_CAI)?;
    match xin(&[("grant_type", "refresh_token"), ("refresh_token", &rt), ("client_id", &id), ("client_secret", &bi_mat)]).await {
        Ok(v) => {
            let n = NguoiGui { user, email, token: v["access_token"].as_str().ok_or("Google trả lời không đọc được.")?.to_string() };
            nho().insert(user, (n.clone(), Instant::now()));
            Ok(Some(n))
        }
        Err(XinLoi::HetQuyen) => {
            let m = format!("Kết nối Google Drive của {email} đã hết hiệu lực. Chủ tài khoản vào Cài đặt › Tài khoản của tôi bấm Kết nối lại.");
            // Chỉ đánh dấu đúng kết nối vừa thử: trong lúc chờ có thể họ đã kết nối lại
            sqlx::query("UPDATE google_drive_nguoi SET loi = $3 WHERE user_id = $1 AND refresh_token = $2").bind(user).bind(&rt).bind(&m).execute(pool).await.map_err(loi_db)?;
            Err(m)
        }
        Err(XinLoi::Khac(m)) => Err(m),
    }
}

/// Ai đang có tài khoản gửi file dùng được (theo cách đã chọn).
pub async fn gui_duoc(pool: &PgPool) -> Result<Vec<Uuid>, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT u.id FROM users u CROSS JOIN google_drive_app a LEFT JOIN google_drive_cach c ON c.user_id = u.id \
         JOIN google_drive_nguoi d ON d.user_id = CASE WHEN coalesce(c.cach, a.cach) = 'CHUNG' THEN a.nguoi_id ELSE u.id END WHERE d.loi = ''",
    )
    .fetch_all(pool)
    .await
}

/// File đang kẹt trong hàng chờ của những người giờ gửi được: gửi lại ngay.
async fn gui_lai(pool: &PgPool) -> Result<(), sqlx::Error> {
    let ai = gui_duoc(pool).await?;
    sqlx::query("UPDATE ho_so_cho_ghi SET so_lan = 0, lan_sau = now(), loi = '' WHERE trang_thai = 'CHO' AND loi <> '' AND nguoi = ANY($1)").bind(&ai).execute(pool).await?;
    super::sync_schedule::wake();
    Ok(())
}

/// Chọn cách gửi: `nguoi` = `None` đặt cách chung; có người thì đặt riêng cho người đó (`cach` rỗng = theo cách chung).
pub async fn chon(pool: &PgPool, ai: Uuid, nguoi: Option<Uuid>, cach: &str) -> Result<(), String> {
    let ten = match cach {
        CHUNG => "tài khoản chung",
        RIENG => "tài khoản riêng",
        "" if nguoi.is_some() => "theo cách chung",
        _ => return Err("Yêu cầu không hợp lệ.".into()),
    };
    let mut tx = pool.begin().await.map_err(loi_db)?;
    let cua = match nguoi {
        None => {
            if sqlx::query("UPDATE google_drive_app SET cach = $1").bind(cach).execute(&mut *tx).await.map_err(loi_db)?.rows_affected() == 0 {
                return Err(CHUA_CAI.into());
            }
            "mọi người".to_string()
        }
        Some(u) => {
            let ten: Option<String> = sqlx::query_scalar("SELECT full_name FROM users WHERE id = $1 AND deleted_at IS NULL").bind(u).fetch_optional(&mut *tx).await.map_err(loi_db)?;
            let ten = ten.ok_or("Không tìm thấy người này. Tải lại trang.")?;
            if cach.is_empty() {
                sqlx::query("DELETE FROM google_drive_cach WHERE user_id = $1").bind(u).execute(&mut *tx).await.map_err(loi_db)?;
            } else {
                sqlx::query("INSERT INTO google_drive_cach (user_id, cach) VALUES ($1, $2) ON CONFLICT (user_id) DO UPDATE SET cach = EXCLUDED.cach").bind(u).bind(cach).execute(&mut *tx).await.map_err(loi_db)?;
            }
            ten
        }
    };
    audit(&mut tx, Some(ai), "google_key", None, "UPDATE", format!("Cách gửi file lên Google Drive của {cua}: {ten}"), None, None).await.map_err(loi_db)?;
    tx.commit().await.map_err(loi_db)?;
    gui_lai(pool).await.map_err(loi_db)
}

enum XinLoi {
    /// Google không nhận refresh token (hoặc mã đăng nhập) nữa
    HetQuyen,
    Khac(String),
}

async fn xin(o: &[(&str, &str)]) -> Result<Value, XinLoi> {
    let mang = || XinLoi::Khac("Không kết nối được Google. Thử lại sau.".into());
    let r = may().ok_or_else(mang)?.post(noi("token")).form(o).send().await.map_err(|e| {
        tracing::warn!("gui_drive: xin token: {}", e.without_url());
        mang()
    })?;
    let ok = r.status().is_success();
    let status = r.status().as_u16();
    let v: Value = r.json().await.unwrap_or_default();
    if ok {
        return Ok(v);
    }
    let ma = v["error"].as_str().unwrap_or("");
    tracing::warn!("gui_drive: Google từ chối cấp token: {status} {ma}");
    Err(match ma {
        "invalid_grant" => XinLoi::HetQuyen,
        "invalid_client" | "unauthorized_client" => XinLoi::Khac("Google không nhận mã kết nối. Admin gốc dán lại mã ở Cài đặt dữ liệu › Kết nối, mục F.".into()),
        _ => XinLoi::Khac(format!("Google trả lỗi {status}. Thử lại sau.")),
    })
}

// ---------------------------------------------------------------- đăng nhập Google

/// Lượt đăng nhập đang chờ Google trả về: mã lượt → (người, chuỗi bí mật PKCE, lúc bắt đầu).
static LUOT: LazyLock<Mutex<HashMap<String, (Uuid, String, Instant)>>> = LazyLock::new(Default::default);
const HAN_LUOT: Duration = Duration::from_secs(600);

fn ve(kq: &str) -> Response {
    let mut r = Redirect::to(&format!("/settings?tab=account&drive={kq}")).into_response();
    r.headers_mut().insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    r
}

fn mo_luot(user: Uuid) -> (String, String) {
    let (luot, bi_mat) = (new_token(), new_token());
    let mut g = LUOT.lock().unwrap_or_else(|e| e.into_inner());
    // Mỗi người một lượt; bỏ lượt quá hạn
    g.retain(|_, (u, _, luc)| *u != user && luc.elapsed() < HAN_LUOT);
    g.insert(luot.clone(), (user, bi_mat.clone(), Instant::now()));
    (luot, bi_mat)
}

/// Lượt dùng một lần, đúng người đã bấm Kết nối.
fn lay_luot(luot: &str, user: Uuid) -> Option<String> {
    let mut g = LUOT.lock().unwrap_or_else(|e| e.into_inner());
    if !g.get(luot).is_some_and(|(u, _, luc)| *u == user && luc.elapsed() < HAN_LUOT) {
        return None;
    }
    g.remove(luot).map(|(_, b, _)| b)
}

pub async fn ket_noi(Extension(RequestUser(u)): Extension<RequestUser>, h: HeaderMap) -> Response {
    let Some(goc) = dia_chi(&h) else { return StatusCode::BAD_REQUEST.into_response() };
    let id = match ma_app(db::pool()).await {
        Ok(Some((id, _))) => id,
        Ok(None) => return ve("chua-cai"),
        Err(e) => {
            loi_db(e);
            return ve("loi");
        }
    };
    let (luot, bi_mat) = mo_luot(u.id);
    let kiem = URL_SAFE_NO_PAD.encode(Sha256::digest(bi_mat.as_bytes()));
    let Ok(url) = reqwest::Url::parse_with_params(
        &noi("auth"),
        &[
            ("client_id", id.as_str()),
            ("redirect_uri", &format!("{goc}{TRA_VE}")),
            ("response_type", "code"),
            ("scope", &format!("openid email {DRIVE}")),
            ("access_type", "offline"),
            ("prompt", "consent select_account"),
            ("state", &luot),
            ("code_challenge", &kiem),
            ("code_challenge_method", "S256"),
        ],
    ) else {
        return ve("loi");
    };
    let mut r = Redirect::to(url.as_str()).into_response();
    r.headers_mut().insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    r
}

#[derive(Deserialize)]
pub struct TraVe {
    #[serde(default)]
    code: String,
    #[serde(default)]
    state: String,
}

pub async fn xong(Extension(RequestUser(u)): Extension<RequestUser>, h: HeaderMap, Query(q): Query<TraVe>) -> Response {
    let Some(goc) = dia_chi(&h) else { return StatusCode::BAD_REQUEST.into_response() };
    let Some(bi_mat) = lay_luot(&q.state, u.id) else { return ve("het-luot") };
    if q.code.is_empty() {
        return ve("huy");
    }
    ve(match doi_ma(db::pool(), u.id, crate::api::auth::is_root_admin(&u), &q.code, &bi_mat, &format!("{goc}{TRA_VE}")).await {
        Ok(()) => "xong",
        Err(k) => k,
    })
}

/// Email trong `id_token`. Token nhận thẳng từ Google qua TLS nên không cần kiểm chữ ký.
fn email_trong(id_token: &str) -> Option<String> {
    let than = URL_SAFE_NO_PAD.decode(id_token.split('.').nth(1)?).ok()?;
    serde_json::from_slice::<Value>(&than).ok()?["email"].as_str().map(String::from).filter(|s| !s.is_empty())
}

/// `goc`: người kết nối là admin gốc, tài khoản này thành tài khoản chung.
async fn doi_ma(pool: &PgPool, user: Uuid, goc: bool, code: &str, bi_mat: &str, tra_ve: &str) -> Result<(), &'static str> {
    let db = |e| {
        loi_db(e);
        "loi"
    };
    let (id, secret) = ma_app(pool).await.map_err(db)?.ok_or("chua-cai")?;
    let v = xin(&[("grant_type", "authorization_code"), ("code", code), ("code_verifier", bi_mat), ("redirect_uri", tra_ve), ("client_id", &id), ("client_secret", &secret)]).await.map_err(|_| "loi")?;
    // Người dùng có thể bỏ tick quyền Drive ở màn hình của Google
    if !v["scope"].as_str().unwrap_or("").split(' ').any(|s| s == DRIVE) {
        return Err("thieu-quyen");
    }
    let (Some(rt), Some(email)) = (v["refresh_token"].as_str(), v["id_token"].as_str().and_then(email_trong)) else { return Err("loi") };
    let mut tx = pool.begin().await.map_err(db)?;
    sqlx::query(
        "INSERT INTO google_drive_nguoi (user_id, email, refresh_token) VALUES ($1, $2, $3) \
         ON CONFLICT (user_id) DO UPDATE SET email = EXCLUDED.email, refresh_token = EXCLUDED.refresh_token, loi = '', luc = now()",
    )
    .bind(user)
    .bind(&email)
    .bind(rt)
    .execute(&mut *tx)
    .await
    .map_err(db)?;
    if goc {
        sqlx::query("UPDATE google_drive_app SET nguoi_id = $1").bind(user).execute(&mut *tx).await.map_err(db)?;
    }
    audit(&mut tx, Some(user), "google_key", None, "UPDATE", format!("Kết nối Google Drive {email}"), None, None).await.map_err(db)?;
    tx.commit().await.map_err(db)?;
    nho().remove(&user);
    gui_lai(pool).await.map_err(db)
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::routing::post;
    use axum::Json;
    use serde_json::json;

    #[test]
    fn doc_file_ma_ket_noi() {
        let f = |loai: &str, id: &str, uri: &str| json!({ loai: { "client_id": id, "client_secret": "bi-mat", "redirect_uris": [uri] } }).to_string();
        let (id, uri) = ("1-a.apps.googleusercontent.com", "https://app.vn/google-drive/xong");
        assert_eq!(doc_ma(&f("web", id, uri), uri), Ok((id.into(), "bi-mat".into())));
        for (raw, co) in [
            ("x".to_string(), "JSON"),
            (json!({ "type": "service_account" }).to_string(), "Service Account"),
            (f("installed", id, uri), "Desktop"),
            (f("web", "", uri), "Thiếu"),
            (f("web", "abc", uri), "client_id"),
            (f("web", id, "https://khac.vn/google-drive/xong"), uri),
        ] {
            let e = doc_ma(&raw, uri).unwrap_err();
            assert!(e.contains(co) && !e.contains("bi-mat"), "{e}");
        }
    }

    #[test]
    fn cau_bao_loi_chi_dung_cach_sua() {
        for (s, than, co) in [(403, "storageQuotaExceeded", "hết dung lượng"), (404, "", "Chia sẻ"), (403, "", "Chia sẻ"), (403, "accessNotConfigured", "chưa bật"), (403, "userRateLimitExceeded", "giới hạn"), (500, "", "500")] {
            assert!(cau_loi(s, than, "a@b.vn").contains(co), "{s} {than}");
        }
    }

    #[test]
    fn luot_dang_nhap_dung_mot_lan_dung_nguoi() {
        let (a, b) = (Uuid::from_u128(1), Uuid::from_u128(2));
        let (l, bi) = mo_luot(a);
        assert_eq!(lay_luot(&l, b), None, "người khác không dùng được");
        assert_eq!(lay_luot(&l, a), Some(bi));
        assert_eq!(lay_luot(&l, a), None, "chỉ một lần");
        assert_eq!(lay_luot("", a), None);
    }

    fn the(email: &str) -> String {
        format!("x.{}.y", URL_SAFE_NO_PAD.encode(json!({ "email": email }).to_string()))
    }

    #[tokio::test]
    async fn ket_noi_lam_moi_va_ngat() {
        let Ok(url) = std::env::var("TEST_DATABASE_URL") else {
            eprintln!("Bỏ qua: chưa đặt TEST_DATABASE_URL");
            return;
        };
        let pool = sqlx::postgres::PgPoolOptions::new().max_connections(4).connect(&url).await.unwrap();
        sqlx::raw_sql("DROP SCHEMA public CASCADE; CREATE SCHEMA public;").execute(&pool).await.unwrap();
        db::run_migrations(&pool).await.unwrap();
        let u: Uuid = sqlx::query_scalar("INSERT INTO users (username, full_name, password_hash, role) VALUES ('gui', 'Người gửi', 'x', 'VIEWER') RETURNING id").fetch_one(&pool).await.unwrap();
        // Google giả: mã "thieu" = bỏ tick quyền Drive, refresh token "rt-hong" = đã bị thu
        let r = axum::Router::new()
            .route(
                "/token",
                post(|axum::Form(f): axum::Form<HashMap<String, String>>| async move {
                    let o = |k: &str| f.get(k).cloned().unwrap_or_default();
                    if o("grant_type") == "refresh_token" {
                        return if o("refresh_token") == "rt-hong" { (StatusCode::BAD_REQUEST, Json(json!({ "error": "invalid_grant" }))) } else { (StatusCode::OK, Json(json!({ "access_token": "tk" }))) };
                    }
                    assert_eq!(o("code_verifier"), "bi-mat-luot");
                    let scope = if o("code") == "thieu" { "openid email".to_string() } else { format!("openid email {DRIVE}") };
                    let rt = if o("code") == "hong" { "rt-hong" } else { "rt" };
                    (StatusCode::OK, Json(json!({ "access_token": "tk", "refresh_token": rt, "scope": scope, "id_token": the("gui@vi-du.vn") })))
                }),
            )
            .route("/revoke", post(|| async { StatusCode::OK }));
        let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        std::env::set_var("GOOGLE_OAUTH_BASE", format!("http://{}", l.local_addr().unwrap()));
        tokio::spawn(async move { axum::serve(l, r).await.unwrap() });

        let goc = "https://app.vn";
        let ma = |id: &str| json!({ "web": { "client_id": format!("{id}.apps.googleusercontent.com"), "client_secret": "s", "redirect_uris": [format!("{goc}{TRA_VE}")] } }).to_string();
        assert_eq!(doi_ma(&pool, u, false, "c", "bi-mat-luot", "x").await, Err("chua-cai"));
        assert_eq!(luu_ma(&pool, u, &ma("1"), goc).await, Ok(0));
        chon(&pool, u, None, RIENG).await.unwrap();
        assert!(token_cho(&pool, Some(u)).await.unwrap().is_none(), "chưa kết nối");
        assert_eq!(doi_ma(&pool, u, false, "thieu", "bi-mat-luot", "x").await, Err("thieu-quyen"));
        assert_eq!(cua_toi(&pool, u, false).await.unwrap().email, "");

        // File đã dừng thử trong hàng chờ được gửi lại ngay khi kết nối
        sqlx::query("INSERT INTO ho_so_cho_ghi (phan, yeu_cau, ten, ten_file, tep, nguoi, ten_dang_nhap, lan_sau, so_lan, loi) VALUES ('HO_SO', '{}', 'a', 'a', 'x', $1, 'gui', NULL, 9, 'cũ')").bind(u).execute(&pool).await.unwrap();
        assert_eq!(doi_ma(&pool, u, false, "c", "bi-mat-luot", "x").await, Ok(()));
        assert!(sqlx::query_scalar::<_, bool>("SELECT lan_sau IS NOT NULL AND so_lan = 0 FROM ho_so_cho_ghi").fetch_one(&pool).await.unwrap());
        let n = token_cho(&pool, Some(u)).await.unwrap().unwrap();
        assert_eq!((n.email.as_str(), n.token.as_str()), ("gui@vi-du.vn", "tk"));
        assert_eq!(gui_duoc(&pool).await.unwrap(), vec![u]);

        // Google thu quyền: báo kết nối lại, không dùng nhầm tài khoản khác
        assert_eq!(doi_ma(&pool, u, false, "hong", "bi-mat-luot", "x").await, Ok(()));
        assert!(token_cho(&pool, Some(u)).await.err().unwrap().contains("Kết nối lại"));
        assert!(cua_toi(&pool, u, false).await.unwrap().loi.contains("hết hiệu lực"));
        assert!(gui_duoc(&pool).await.unwrap().is_empty());

        // Ngắt, rồi đổi mã kết nối
        ngat(&pool, u).await.unwrap();
        assert!(token_cho(&pool, Some(u)).await.unwrap().is_none());
        assert_eq!(doi_ma(&pool, u, false, "c", "bi-mat-luot", "x").await, Ok(()));
        assert_eq!(luu_ma(&pool, u, &ma("1"), goc).await, Ok(0), "cùng mã: giữ kết nối");
        assert_eq!(luu_ma(&pool, u, &ma("2"), goc).await, Ok(1), "mã khác: phải kết nối lại");

        // Tài khoản chung: chỉ của admin gốc; ai theo cách chung thì gửi bằng nó, ai được chọn riêng thì không
        let g: Uuid = sqlx::query_scalar("INSERT INTO users (username, full_name, password_hash, role) VALUES ('goc', 'Admin gốc', 'x', 'ADMIN') RETURNING id").fetch_one(&pool).await.unwrap();
        chon(&pool, g, None, CHUNG).await.unwrap();
        assert!(token_cho(&pool, Some(u)).await.unwrap().is_none(), "chưa có tài khoản chung");
        assert!(gui_duoc(&pool).await.unwrap().is_empty());
        assert_eq!(doi_ma(&pool, g, true, "c", "bi-mat-luot", "x").await, Ok(()));
        for ai in [Some(u), Some(g), None] {
            assert_eq!(token_cho(&pool, ai).await.unwrap().unwrap().user, g);
        }
        assert_eq!(gui_duoc(&pool).await.unwrap().len(), 2);
        assert_eq!(luu_ma(&pool, u, &ma("2"), goc).await, Ok(0));
        assert_eq!(token_cho(&pool, Some(u)).await.unwrap().unwrap().user, g, "dán lại cùng mã: giữ tài khoản chung");
        sqlx::query("UPDATE ho_so_cho_ghi SET lan_sau = NULL, so_lan = 9, loi = 'cũ'").execute(&pool).await.unwrap();
        chon(&pool, g, Some(u), RIENG).await.unwrap();
        assert!(token_cho(&pool, Some(u)).await.unwrap().is_none(), "chọn riêng mà chưa kết nối: không mượn tài khoản chung");
        assert_eq!(gui_duoc(&pool).await.unwrap(), vec![g]);
        assert!(sqlx::query_scalar::<_, bool>("SELECT lan_sau IS NULL FROM ho_so_cho_ghi").fetch_one(&pool).await.unwrap());
        assert_eq!(doi_ma(&pool, u, false, "c", "bi-mat-luot", "x").await, Ok(()));
        assert_eq!(token_cho(&pool, Some(u)).await.unwrap().unwrap().user, u);
        assert_eq!(token_cho(&pool, Some(g)).await.unwrap().unwrap().user, g, "người thường kết nối không đổi tài khoản chung");
        ngat(&pool, u).await.unwrap();
        sqlx::query("UPDATE ho_so_cho_ghi SET lan_sau = NULL, so_lan = 9, loi = 'cũ'").execute(&pool).await.unwrap();
        chon(&pool, g, Some(u), "").await.unwrap();
        assert_eq!(token_cho(&pool, Some(u)).await.unwrap().unwrap().user, g);
        assert!(sqlx::query_scalar::<_, bool>("SELECT lan_sau IS NOT NULL FROM ho_so_cho_ghi").fetch_one(&pool).await.unwrap(), "đổi cách xong file kẹt được gửi lại");
        assert!(chon(&pool, g, None, "").await.is_err() && chon(&pool, g, None, "x").await.is_err());
        // Nhật ký không có bí mật
        let log: Vec<String> = sqlx::query_scalar("SELECT summary || coalesce(before_data::text, '') || coalesce(after_data::text, '') FROM maintenance_history").fetch_all(&pool).await.unwrap();
        assert!(log.len() >= 5 && log.iter().all(|s| !s.contains("rt") && !s.contains("client_secret")), "{log:?}");
        std::env::remove_var("GOOGLE_OAUTH_BASE");
    }
}
