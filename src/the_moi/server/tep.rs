//! Ảnh, file của dòng.
//! - `POST /the/<khóa>/tep?dong=<id>&o=<mã ô>&ten=<tên>&lan=<mã lần gửi>`: thân là nội dung file.
//! - `GET  /the/<khóa>/tep/<id>`: xem ảnh, PDF; tải các loại khác.

use axum::body::Bytes;
use axum::extract::{Path, Query};
use axum::http::{header, HeaderMap, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde::Deserialize;
use serde_json::json;
use sqlx::types::Uuid;

use super::{duoc, ghi, p};
use crate::server::auth::users::AuthUser;
use crate::server::the_tu_tao::{self as kho, Loi, TepMoi};
use crate::the_tu_tao::{so_cua, LoaiO, TheTuTao};

/// Bằng giới hạn của cột `du_lieu`.
pub const MB_TOI_DA: usize = 10;

/// (đuôi file, kiểu, mở ngay trong trình duyệt)
const LOAI_FILE: [(&str, &str, bool); 11] = [
    ("pdf", "application/pdf", true),
    ("jpg", "image/jpeg", true),
    ("jpeg", "image/jpeg", true),
    ("png", "image/png", true),
    ("doc", "application/msword", false),
    ("docx", "application/vnd.openxmlformats-officedocument.wordprocessingml.document", false),
    ("xls", "application/vnd.ms-excel", false),
    ("xlsx", "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet", false),
    ("pptx", "application/vnd.openxmlformats-officedocument.presentationml.presentation", false),
    ("csv", "text/csv; charset=utf-8", false),
    ("txt", "text/plain; charset=utf-8", false),
];

pub(super) async fn nguoi_dung(headers: &HeaderMap) -> Option<AuthUser> {
    let token = crate::server::auth::http::session_token(headers)?;
    let user = crate::server::auth::session::lookup(p(), &token).await.ok()??;
    (!user.must_change_password).then_some(user)
}

#[derive(Deserialize, Default)]
#[serde(default)]
pub struct Hoi {
    dong: i64,
    o: String,
    ten: String,
    lan: String,
}

fn tra(ma: StatusCode, cau: &str) -> Response {
    (ma, Json(json!({ "ok": ma == StatusCode::OK, "message": cau }))).into_response()
}

/// Kiểu file theo đuôi, đối chiếu mấy byte đầu của PDF và ảnh: tên file do người gửi đặt.
fn kieu(the: &TheTuTao, o: &str, ten: &str, nd: &[u8]) -> Result<&'static str, String> {
    let jpg = nd.starts_with(&[0xFF, 0xD8, 0xFF]);
    if the.o(o).is_some_and(|o| o.loai == LoaiO::Anh) {
        return if jpg { Ok("image/jpeg") } else { Err("Ảnh không đúng định dạng.".into()) };
    }
    let duoi = ten.rsplit('.').next().unwrap_or_default().to_lowercase();
    let Some(k) = LOAI_FILE.iter().find(|l| l.0 == duoi) else {
        return Err("Chỉ nhận PDF, Word, Excel, PowerPoint, CSV, TXT và ảnh.".into());
    };
    let dung = match k.1 {
        "application/pdf" => nd.starts_with(b"%PDF"),
        "image/jpeg" => jpg,
        "image/png" => nd.starts_with(b"\x89PNG"),
        _ => true,
    };
    if dung { Ok(k.1) } else { Err(format!("Nội dung không phải file .{duoi}.")) }
}

pub async fn gui_len(Path(khoa): Path<String>, Query(q): Query<Hoi>, headers: HeaderMap, than: Bytes) -> Response {
    let Some(u) = nguoi_dung(&headers).await else { return tra(StatusCode::UNAUTHORIZED, "Bạn chưa đăng nhập hoặc phiên đã hết hạn.") };
    let Some(so) = so_cua(&khoa).filter(|_| q.dong > 0) else { return tra(StatusCode::NOT_FOUND, "Không tìm thấy thẻ.") };
    if u.xem_thu {
        return tra(StatusCode::FORBIDDEN, "Đang xem thử, không gửi được.");
    }
    if than.is_empty() || than.len() > MB_TOI_DA * 1024 * 1024 {
        return tra(StatusCode::PAYLOAD_TOO_LARGE, &format!("File trống hoặc quá {MB_TOI_DA} MB."));
    }
    let hong = |e: &dyn std::fmt::Display| {
        tracing::error!("Thẻ tự tạo, lưu file: {e}");
        tra(StatusCode::INTERNAL_SERVER_ERROR, "Không lưu được, vui lòng thử lại.")
    };
    let the = match ghi::duoc_sua(&u, so, q.dong).await {
        Ok(t) => t,
        Err(Ok(c)) => return tra(StatusCode::FORBIDDEN, &c),
        Err(Err(e)) => return hong(&e),
    };
    let ten: String = q.ten.chars().filter(|c| !c.is_control() && !matches!(c, '/' | '\\' | '"')).take(120).collect();
    let ten = if ten.trim().is_empty() { "anh.jpg".to_string() } else { ten.trim().to_string() };
    let kieu = match kieu(&the, &q.o, &ten, &than) {
        Ok(k) => k,
        Err(c) => return tra(StatusCode::UNSUPPORTED_MEDIA_TYPE, &c),
    };
    match kho::them_tep(p(), u.id, so, q.dong, &q.o, TepMoi { ten: &ten, kieu, lan: &q.lan, nd: &than }).await {
        Ok(_) => tra(StatusCode::OK, "Đã lưu."),
        Err(Loi::Bao(c)) => tra(StatusCode::CONFLICT, &c),
        Err(Loi::Db(e)) => hong(&e),
    }
}

pub async fn xem(Path((khoa, id)): Path<(String, String)>, headers: HeaderMap) -> Response {
    let Some(u) = nguoi_dung(&headers).await else { return StatusCode::UNAUTHORIZED.into_response() };
    let (Some(so), Ok(id)) = (so_cua(&khoa), id.parse::<Uuid>()) else { return StatusCode::NOT_FOUND.into_response() };
    // Lớp chặn theo đường dẫn đã kiểm; kiểm lại ở đây vì ảnh là dữ liệu của thẻ
    if !duoc(&u, so, "view").await.unwrap_or(false) {
        return StatusCode::FORBIDDEN.into_response();
    }
    match kho::tep(p(), so, id).await {
        Ok(Some((ten, kieu, nd))) => {
            let mo = LOAI_FILE.iter().any(|l| l.1 == kieu && l.2);
            let cach = crate::ho_so::http::disposition(mo, &ten);
            let mut r = ([(header::CACHE_CONTROL, "private, max-age=604800, immutable"), (header::X_CONTENT_TYPE_OPTIONS, "nosniff")], nd).into_response();
            for (k, v) in [(header::CONTENT_TYPE, kieu), (header::CONTENT_DISPOSITION, cach)] {
                if let Ok(v) = HeaderValue::from_str(&v) {
                    r.headers_mut().insert(k, v);
                }
            }
            r
        }
        Ok(None) => StatusCode::NOT_FOUND.into_response(),
        Err(e) => {
            tracing::error!("Thẻ tự tạo, đọc file: {e}");
            StatusCode::INTERNAL_SERVER_ERROR.into_response()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kieu_file_theo_duoi_va_noi_dung() {
        let mut t = (crate::the_tu_tao::mau::MAU[0].tao)();
        t.them_o(crate::the_tu_tao::O { ten: "File".into(), loai: LoaiO::Tep, ..Default::default() });
        let (anh, tep) = (t.o[6].ma.clone(), t.o[7].ma.clone());
        assert_eq!(kieu(&t, &anh, "a.png", &[0xFF, 0xD8, 0xFF, 0]).unwrap(), "image/jpeg");
        assert!(kieu(&t, &anh, "a.jpg", b"<html>").is_err());
        assert_eq!(kieu(&t, &tep, "Bao cao.PDF", b"%PDF-1.7").unwrap(), "application/pdf");
        assert!(kieu(&t, &tep, "a.pdf", b"<script>").is_err());
        assert!(kieu(&t, &tep, "a.html", b"<script>").is_err() && kieu(&t, &tep, "a.svg", b"<svg>").is_err());
    }
}
