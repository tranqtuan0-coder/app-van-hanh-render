//! `GET /bao-cao/xuat?id=…`: tải báo cáo dạng PowerPoint. Quyền `baocao.tai` do lớp chặn theo đường dẫn; ai xem được slide nào thì
//! file có slide đó.

use axum::body::Body;
use axum::extract::Query;
use axum::http::{header, HeaderMap, HeaderValue, StatusCode};
use axum::response::Response;
use serde::Deserialize;

use super::viec;
use crate::api::export::ExportParams;
use crate::bao_cao::{pptx, ve};
use crate::server::export::{audit, http as export};

#[derive(Deserialize)]
pub struct Hoi {
    id: String,
}

const LOI: &str = "Lỗi hệ thống, vui lòng thử lại sau.";

pub async fn tai(Query(q): Query<Hoi>, headers: HeaderMap) -> Response {
    let pool = crate::server::db::pool();
    let user = match crate::server::auth::http::session_token(&headers) {
        Some(t) => crate::server::auth::session::lookup(pool, &t).await.ok().flatten().filter(|u| !u.must_change_password),
        None => None,
    };
    let Some(user) = user else { return export::text_error(StatusCode::UNAUTHORIZED, "Bạn cần đăng nhập để tải báo cáo.") };
    match crate::api::auth::feature_allowed(&user, "baocao.xem").await {
        Ok(true) => {}
        Ok(false) => return export::text_error(StatusCode::FORBIDDEN, "Bạn không được xem báo cáo."),
        Err(_) => return export::text_error(StatusCode::INTERNAL_SERVER_ERROR, LOI),
    }
    let b = match viec::mo(&user, &q.id).await {
        Ok(Some(b)) => b,
        Ok(None) => return export::text_error(StatusCode::NOT_FOUND, "Báo cáo này đã bị xóa."),
        Err(_) => return export::text_error(StatusCode::INTERNAL_SERVER_ERROR, LOI),
    };
    let (ten, so_slide) = (b.noi.ten.trim().to_string(), b.noi.slide.len());
    let nhat_ky = ExportParams { status: format!("{ten} · {}", b.noi.ky.ten()), ..Default::default() };
    // Ghi nhật ký trước: không ghi được thì không cho tải
    if audit::record(pool, user.id, audit::DATASET_REPORT, "pptx", so_slide, &nhat_ky).await.is_err() {
        return export::text_error(StatusCode::INTERNAL_SERVER_ERROR, LOI);
    }
    let ids: Vec<String> = b.noi.slide.iter().flat_map(|s| s.anh.iter().map(|a| a.id.clone())).collect();
    let anh = match super::anh::nhieu(pool, &user, &ids).await {
        Ok(a) => a,
        Err(_) => return export::text_error(StatusCode::INTERNAL_SERVER_ERROR, LOI),
    };
    let luc = chrono::Utc::now().format("%Y-%m-%dT%H:%M:%SZ").to_string();
    let tep = tokio::task::spawn_blocking(move || {
        let trang: Vec<_> = b.noi.slide.iter().zip(&b.kq).enumerate().map(|(i, (s, k))| ve::ve(&b.noi, s, k, i + 1)).collect();
        pptx::ghi(&b.noi.ten, &trang, &anh, &luc)
    })
    .await;
    let Ok(Ok(tep)) = tep else { return export::text_error(StatusCode::INTERNAL_SERVER_ERROR, "Không tạo được file PowerPoint, vui lòng thử lại.") };
    let mut r = Response::new(Body::from(tep));
    let h = r.headers_mut();
    h.insert(header::CONTENT_TYPE, HeaderValue::from_static("application/vnd.openxmlformats-officedocument.presentationml.presentation"));
    h.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    h.insert("x-content-type-options", HeaderValue::from_static("nosniff"));
    if let Ok(v) = HeaderValue::from_str(&dat_ten(&ten)) {
        h.insert(header::CONTENT_DISPOSITION, v);
    }
    r
}

/// Tên file giữ dấu tiếng Việt (RFC 5987), kèm tên không dấu cho trình duyệt cũ.
fn dat_ten(ten: &str) -> String {
    let sach: String = ten.chars().map(|c| if c.is_control() || "\\/:*?\"<>|".contains(c) { '-' } else { c }).collect();
    let ma: String = sach.bytes().map(|b| if b.is_ascii_alphanumeric() || b"-._".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") }).collect();
    format!("attachment; filename=\"bao-cao.pptx\"; filename*=UTF-8''{ma}.pptx")
}

#[cfg(test)]
mod tests {
    #[test]
    fn ten_file_co_dau() {
        assert_eq!(super::dat_ten("Điện 12/2026\r\n"), "attachment; filename=\"bao-cao.pptx\"; filename*=UTF-8''%C4%90i%E1%BB%87n%2012-2026--.pptx");
    }
}
