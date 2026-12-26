//! Ảnh vật tư (mỗi vật tư một ảnh) và ảnh kèm phiếu (tối đa 4), lưu trong database nhóm `vat_tu`.
//! - `POST /vat-tu/anh?vat_tu=<id>`: đặt ảnh vật tư. Quyền sửa vật tư đó (`ghi::duoc_sua_vat_tu`).
//! - `POST /vat-tu/anh?phieu=<id>&lan=<mã lần gửi>`: thêm ảnh vào phiếu của chính mình. Quyền ghi phiếu đó.
//! - `GET  /vat-tu/anh/{id}`: xem.

use axum::body::Bytes;
use axum::extract::{Path, Query};
use axum::http::{header, HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::Json;
use leptos::prelude::ServerFnError;
use serde::Deserialize;
use serde_json::json;
use sqlx::types::Uuid;
use sqlx::PgPool;

use super::{du_lieu, nhat_ky, NHOM};
use crate::api::auth::feature_allowed;
use crate::api::equipment::MutationResult;
use crate::server::auth::users::AuthUser;
use crate::server::databases::routing;

const TOI_DA: usize = 2 * 1024 * 1024;
const ANH_PHIEU: i64 = 4;

pub(super) async fn nguoi_dung(headers: &HeaderMap) -> Option<AuthUser> {
    let token = crate::server::auth::http::session_token(headers)?;
    let user = crate::server::auth::session::lookup(crate::server::db::pool(), &token).await.ok()??;
    (!user.must_change_password).then_some(user)
}

fn tra(status: StatusCode, message: &str) -> Response {
    (status, Json(json!({ "ok": status == StatusCode::OK, "message": message }))).into_response()
}

#[derive(Deserialize, Default)]
#[serde(default)]
pub struct Hoi {
    vat_tu: String,
    phieu: String,
    lan: String,
}

pub async fn gui_len(Query(q): Query<Hoi>, headers: HeaderMap, than: Bytes) -> Response {
    let Some(user) = nguoi_dung(&headers).await else {
        return tra(StatusCode::UNAUTHORIZED, "Bạn chưa đăng nhập hoặc phiên đã hết hạn.");
    };
    if than.len() > TOI_DA {
        return tra(StatusCode::PAYLOAD_TOO_LARGE, "Ảnh quá lớn.");
    }
    // Trình duyệt luôn nén thành JPEG; không tin tiêu đề gửi kèm, xem byte đầu
    if !than.starts_with(&[0xFF, 0xD8, 0xFF]) {
        return tra(StatusCode::UNSUPPORTED_MEDIA_TYPE, "Ảnh không đúng định dạng.");
    }
    let w = match routing::writer(NHOM) {
        Ok(w) => w,
        Err(m) => return tra(StatusCode::SERVICE_UNAVAILABLE, &m),
    };
    let hong = |e: &dyn std::fmt::Display| {
        tracing::error!("Vật tư: lưu ảnh: {e}");
        tra(StatusCode::INTERNAL_SERVER_ERROR, "Không lưu được ảnh, vui lòng thử lại.")
    };
    if q.phieu.is_empty() {
        match super::ghi::duoc_sua_vat_tu(&user, &q.vat_tu).await {
            Ok(true) => {}
            Ok(_) => return tra(StatusCode::FORBIDDEN, "Bạn không được sửa vật tư."),
            Err(e) => return hong(&e),
        }
        let Ok(id) = Uuid::parse_str(&q.vat_tu) else { return tra(StatusCode::NOT_FOUND, "Không tìm thấy vật tư.") };
        return match dat(&w.pool, id, Some(&than)).await {
            Ok(Some(ten)) => {
                drop(w);
                nhat_ky(user.id, Some(id), "UPDATE", format!("Đặt ảnh vật tư {ten}"), None).await;
                tra(StatusCode::OK, "Đã lưu ảnh.")
            }
            Ok(None) => tra(StatusCode::NOT_FOUND, "Không tìm thấy vật tư."),
            Err(e) => hong(&e),
        };
    }
    let Ok(phieu) = Uuid::parse_str(&q.phieu) else { return tra(StatusCode::NOT_FOUND, "Không tìm thấy phiếu.") };
    let chu: Result<Option<(String, Option<Uuid>, chrono::DateTime<chrono::Utc>)>, _> = sqlx::query_as("SELECT viec, nguoi_id, tao_luc FROM vat_tu_phieu WHERE id = $1").bind(phieu).fetch_optional(&w.pool).await;
    let (viec, cua, luc) = match chu {
        Ok(Some(c)) => c,
        Ok(None) => return tra(StatusCode::NOT_FOUND, "Không tìm thấy phiếu."),
        Err(e) => return hong(&e),
    };
    let quyen = if viec == "KIEM" { "vattu.kiem_ghi" } else { "vattu.phieu_ghi" };
    match feature_allowed(&user, quyen).await {
        Ok(true) if cua == Some(user.id) && crate::server::han_sua::duoc_sua(&user, cua, luc) => {}
        Ok(_) => return tra(StatusCode::FORBIDDEN, "Chỉ người ghi phiếu thêm được ảnh."),
        Err(e) => return hong(&e),
    }
    match them_vao_phieu(&w.pool, phieu, &q.lan, &than).await {
        Ok(true) => tra(StatusCode::OK, "Đã lưu ảnh."),
        Ok(false) => tra(StatusCode::CONFLICT, "Mỗi phiếu tối đa 4 ảnh."),
        Err(e) => hong(&e),
    }
}

pub async fn xoa(user: &AuthUser, id: &str) -> Result<MutationResult, ServerFnError> {
    let khong = || Ok(MutationResult::failure("Vật tư này không còn trong danh sách."));
    let Ok(id) = Uuid::parse_str(id) else { return khong() };
    let w = routing::writer(NHOM).map_err(ServerFnError::new)?;
    let Some(ten) = dat(&w.pool, id, None).await.map_err(super::loi_he_thong)? else { return khong() };
    drop(w);
    nhat_ky(user.id, Some(id), "UPDATE", format!("Xóa ảnh vật tư {ten}"), None).await;
    Ok(MutationResult { ok: true, message: "Đã xóa ảnh.".into(), code: String::new() })
}

/// Đổi hoặc xóa ảnh của vật tư (ảnh cũ xóa thật). `None` = không có vật tư này.
pub async fn dat(p: &PgPool, id: Uuid, anh: Option<&[u8]>) -> Result<Option<String>, sqlx::Error> {
    let mut tx = p.begin().await?;
    let ten: Option<String> = sqlx::query_scalar("SELECT ma || ' · ' || ten FROM vat_tu WHERE id = $1 FOR UPDATE").bind(id).fetch_optional(&mut *tx).await?;
    let Some(ten) = ten else { return Ok(None) };
    sqlx::query("DELETE FROM vat_tu_anh WHERE vat_tu_id = $1 AND phieu_id IS NULL").bind(id).execute(&mut *tx).await?;
    if let Some(d) = anh {
        sqlx::query("INSERT INTO vat_tu_anh (vat_tu_id, du_lieu) VALUES ($1, $2)").bind(id).bind(d).execute(&mut *tx).await?;
    }
    tx.commit().await?;
    Ok(Some(ten))
}

/// `false` = phiếu đã đủ ảnh.
pub async fn them_vao_phieu(p: &PgPool, phieu: Uuid, lan: &str, anh: &[u8]) -> Result<bool, sqlx::Error> {
    let mut tx = p.begin().await?;
    let vt: Uuid = sqlx::query_scalar("SELECT vat_tu_id FROM vat_tu_phieu WHERE id = $1 FOR UPDATE").bind(phieu).fetch_one(&mut *tx).await?;
    let (dem, co): (i64, bool) = sqlx::query_as("SELECT count(*), coalesce(bool_or(lan = $2), false) FROM vat_tu_anh WHERE phieu_id = $1").bind(phieu).bind(lan).fetch_one(&mut *tx).await?;
    if co {
        return Ok(true);
    }
    if dem >= ANH_PHIEU {
        return Ok(false);
    }
    sqlx::query("INSERT INTO vat_tu_anh (vat_tu_id, phieu_id, lan, du_lieu) VALUES ($1, $2, nullif($3, ''), $4)").bind(vt).bind(phieu).bind(lan).bind(anh).execute(&mut *tx).await?;
    tx.commit().await?;
    Ok(true)
}

pub async fn xem(Path(id): Path<String>, headers: HeaderMap) -> Response {
    if nguoi_dung(&headers).await.is_none() {
        return StatusCode::UNAUTHORIZED.into_response();
    }
    let Ok(id) = id.parse::<Uuid>() else { return StatusCode::NOT_FOUND.into_response() };
    match sqlx::query_scalar::<_, Vec<u8>>("SELECT du_lieu FROM vat_tu_anh WHERE id = $1").bind(id).fetch_optional(&du_lieu()).await {
        // Đổi ảnh là đổi id, nên trình duyệt giữ lại được
        Ok(Some(d)) => ([(header::CONTENT_TYPE, "image/jpeg"), (header::CACHE_CONTROL, "private, max-age=604800, immutable"), (header::X_CONTENT_TYPE_OPTIONS, "nosniff")], d).into_response(),
        Ok(None) => StatusCode::NOT_FOUND.into_response(),
        Err(e) => {
            tracing::error!("Vật tư: đọc ảnh: {e}");
            StatusCode::INTERNAL_SERVER_ERROR.into_response()
        }
    }
}
