//! Đường nhận file, ảnh và trả ảnh, file của Chèn ảnh vào ô. Quyền `tool.anh` do lớp `guard` kiểm theo đường dẫn;
//! mỗi file, ảnh tạm chỉ người đưa lên dùng được.

use axum::body::Bytes;
use axum::extract::{FromRequest, Query, Request};
use axum::http::{header, HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use serde::Deserialize;

use super::{drive, viec};
use crate::components::gui_tep::qua_lon;
use crate::server::auth::users::AuthUser;
use crate::server::chuyen_doi::xuat::nguoi;
use crate::server::db::pool;
use crate::server::export::http as export;
use crate::tool::kieu::KetQua;
use crate::tool::kieu_chen_anh::MB_TOI_DA;

#[derive(Deserialize)]
pub struct Meta {
    meta: String,
}

/// `key` = nội dung kèm theo, phía trình duyệt đọc ok, message, key.
fn tra(k: KetQua) -> Response {
    let key = (!k.tab.is_empty()).then(|| k.tab.join("\n"));
    axum::Json(serde_json::json!({ "ok": k.ok, "message": k.message, "key": key })).into_response()
}

fn loi_db(e: sqlx::Error) -> KetQua {
    tracing::error!("chèn ảnh: {e}");
    KetQua::loi("Lỗi hệ thống, vui lòng thử lại.")
}

async fn nguoi_sua(h: &HeaderMap) -> Result<AuthUser, Response> {
    let me = nguoi(h).await.ok_or_else(|| export::text_error(StatusCode::UNAUTHORIZED, "Bạn cần đăng nhập."))?;
    if me.role.can_edit() { Ok(me) } else { Err(export::text_error(StatusCode::FORBIDDEN, "Bạn không có quyền sửa.")) }
}

#[derive(Deserialize)]
struct TepMeta {
    file_name: String,
}

/// `POST /tool/chen-anh/tep?meta={file_name}`, thân là file Excel. `key` = JSON của `TepMo`.
pub async fn tep(Query(q): Query<Meta>, headers: HeaderMap, yc: Request) -> Response {
    let me = match nguoi_sua(&headers).await {
        Ok(m) => m,
        Err(r) => return r,
    };
    let Ok(m) = serde_json::from_str::<TepMeta>(&q.meta) else { return export::text_error(StatusCode::BAD_REQUEST, "Yêu cầu không hợp lệ.") };
    // Xin chỗ trước khi nhận file, nếu không nhiều file lớn cùng nằm trong bộ nhớ
    let dai = headers.get(header::CONTENT_LENGTH).and_then(|v| v.to_str().ok()?.parse().ok()).unwrap_or(u64::MAX);
    let _cho = viec::xin_cho(dai).await;
    // Mạng đứng giữa chừng thì không giữ chỗ mãi
    let than = match tokio::time::timeout(std::time::Duration::from_secs(300), Bytes::from_request(yc, &())).await {
        Ok(Ok(b)) => b,
        Ok(Err(e)) => return e.into_response(),
        Err(_) => return tra(KetQua::loi("Gửi file quá lâu. Hãy thử lại.")),
    };
    if than.len() > MB_TOI_DA * 1024 * 1024 {
        return tra(KetQua::loi(qua_lon(MB_TOI_DA)));
    }
    match viec::nhan(pool(), me.id, &m.file_name, than.into(), None).await {
        Ok(Ok(t)) => tra(KetQua { ok: true, tab: vec![serde_json::to_string(&t).unwrap_or_default()], ..Default::default() }),
        Ok(Err(e)) => tra(KetQua::loi(e)),
        Err(e) => tra(loi_db(e)),
    }
}

/// `POST /tool/chen-anh/anh`, thân là ảnh JPEG đã nén ở trình duyệt. `message` = mã ảnh.
pub async fn anh_len(headers: HeaderMap, than: Bytes) -> Response {
    let me = match nguoi_sua(&headers).await {
        Ok(m) => m,
        Err(r) => return r,
    };
    match viec::nhan_anh(pool(), me.id, &than).await {
        Ok(Ok(id)) => tra(KetQua::xong(id, "")),
        Ok(Err(e)) => tra(KetQua::loi(e)),
        Err(e) => tra(loi_db(e)),
    }
}

#[derive(Default, Deserialize)]
#[serde(default)]
pub struct LayAnh {
    /// Ảnh trên Google Drive
    drive: String,
    /// Ảnh theo link có trong bảng
    link: String,
    /// Ảnh trong file Excel đang giữ
    tep: String,
    phan: String,
}

/// `GET /tool/chen-anh/anh?drive=<ID>`, `?link=<link>` hoặc `?tep=<mã>&phan=<tên phần>`: ảnh gốc, để trình duyệt nén lại.
pub async fn anh_goc(Query(q): Query<LayAnh>, headers: HeaderMap) -> Response {
    let me = match nguoi_sua(&headers).await {
        Ok(m) => m,
        Err(r) => return r,
    };
    let r = if !q.link.is_empty() {
        super::link::tai(&q.link).await
    } else if q.drive.is_empty() {
        viec::anh_trong_tep(pool(), me.id, &q.tep, q.phan).await.unwrap_or_else(|e| Err(loi_db(e).message))
    } else {
        async { drive::Drive::noi().await?.anh(&drive::doc_link(&q.drive)?).await }.await
    };
    let kieu = |b: &[u8]| match b {
        _ if b.starts_with(&[0xFF, 0xD8, 0xFF]) => Some("image/jpeg"),
        _ if b.starts_with(b"\x89PNG") => Some("image/png"),
        _ if b.starts_with(b"GIF8") => Some("image/gif"),
        _ if b.starts_with(b"BM") => Some("image/bmp"),
        _ if b.starts_with(b"RIFF") && b.get(8..12) == Some(b"WEBP") => Some("image/webp"),
        _ => None,
    };
    match r {
        Ok(b) => match kieu(&b) {
            Some(k) => ([(header::CONTENT_TYPE, k), (header::CACHE_CONTROL, "private, no-store"), (header::X_CONTENT_TYPE_OPTIONS, "nosniff")], b).into_response(),
            None => export::text_error(StatusCode::UNSUPPORTED_MEDIA_TYPE, "Dạng ảnh này không mở được. Hãy đổi sang JPG hoặc PNG."),
        },
        Err(e) => export::text_error(StatusCode::BAD_REQUEST, &e),
    }
}

#[derive(Deserialize)]
pub struct Tai {
    lan: String,
    #[serde(default)]
    goc: bool,
}

/// `GET /tool/chen-anh/tai?lan=<mã>[&goc=true]`: file sau (hoặc trước) khi chèn.
pub async fn tai(Query(q): Query<Tai>, headers: HeaderMap) -> Response {
    let me = match nguoi_sua(&headers).await {
        Ok(m) => m,
        Err(r) => return r,
    };
    let Ok(id) = q.lan.parse() else { return export::text_error(StatusCode::BAD_REQUEST, "Yêu cầu không hợp lệ.") };
    match viec::tep_cua_lan(pool(), &me, id, q.goc).await {
        Ok(Some((ten, b))) => {
            let co_duoi = [".xlsx", ".xlsm"].iter().any(|d| ten.to_lowercase().ends_with(d));
            let ten = if co_duoi { ten } else { format!("{ten}.xlsx") };
            crate::server::ma_qr::tai::tra_file(viec::mime(&ten), &ten, b)
        }
        Ok(None) => export::text_error(StatusCode::NOT_FOUND, "Không còn giữ file này."),
        Err(e) => export::text_error(StatusCode::INTERNAL_SERVER_ERROR, &loi_db(e).message),
    }
}
