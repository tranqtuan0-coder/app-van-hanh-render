//! Ảnh trên slide: ảnh bìa, ảnh trước / sau. Ảnh giữ ở `bao_cao_anh`.
//! - `POST /bao-cao/anh`: thân là ảnh đã nén ở trình duyệt. Quyền tạo, sửa báo cáo.
//! - `GET  /bao-cao/anh/{id}`: xem ảnh. Quyền xem báo cáo; ảnh của phiếu sửa chữa cần thêm quyền xem mọi phiếu.

use axum::body::Bytes;
use axum::extract::Path;
use axum::http::{header, HeaderMap, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::Json;
use leptos::prelude::ServerFnError;
use sqlx::types::Uuid;
use sqlx::PgPool;

use super::{hong, nguon};
use crate::bao_cao::api::PhieuAnh;
use crate::bao_cao::kieu::{AnhChen, KyBaoCao, BO_PHIEU};
use crate::bao_cao::pptx::CacAnh;
use crate::server::auth::users::AuthUser;

/// Loại ảnh và kích thước, đọc từ chính nội dung. `None` = không phải JPEG, PNG.
fn loai(d: &[u8]) -> Option<(&'static str, u32, u32)> {
    let so = |a: &[u8]| a.iter().fold(0u32, |t, b| t << 8 | *b as u32);
    let co = |l, r: u32, c: u32| (r > 0 && c > 0).then_some((l, r, c));
    if d.starts_with(b"\x89PNG\r\n\x1a\n") {
        return co("png", so(d.get(16..20)?), so(d.get(20..24)?));
    }
    if !d.starts_with(&[0xFF, 0xD8]) {
        return None;
    }
    let mut i = 2;
    loop {
        if *d.get(i)? != 0xFF {
            return None;
        }
        match *d.get(i + 1)? {
            0xFF => i += 1,
            0x01 | 0xD0..=0xD8 => i += 2,
            0xC0..=0xCF if !matches!(d[i + 1], 0xC4 | 0xC8 | 0xCC) => return co("jpeg", so(d.get(i + 7..i + 9)?), so(d.get(i + 5..i + 7)?)),
            0xD9 | 0xDA => return None,
            _ => i += 2 + so(d.get(i + 2..i + 4)?) as usize,
        }
    }
}

/// Giữ một ảnh; ảnh quá một tuần không báo cáo, mẫu nào dùng thì dọn luôn.
async fn giu(p: &PgPool, ai: Uuid, d: &[u8], quyen: &str, nguon: &str) -> Result<Option<AnhChen>, sqlx::Error> {
    let Some((l, rong, cao)) = loai(d) else { return Ok(None) };
    sqlx::query(
        "DELETE FROM bao_cao_anh t WHERE luc < now() - interval '7 days'
         AND NOT EXISTS (SELECT 1 FROM (SELECT noi_dung->'slide' AS s FROM bao_cao UNION ALL SELECT noi_dung->'slide' FROM bao_cao_mau) b
             WHERE b.s @> jsonb_build_array(jsonb_build_object('anh', jsonb_build_array(jsonb_build_object('id', t.id::text))))
                OR b.s @> jsonb_build_array(jsonb_build_object('phan', jsonb_build_array(jsonb_build_object('anh', jsonb_build_object('id', t.id::text))))))",
    )
    .execute(p)
    .await?;
    let id: Uuid = sqlx::query_scalar("INSERT INTO bao_cao_anh (du_lieu, mime, rong, cao, quyen, nguon, tao_boi) VALUES ($1, $2, $3, $4, $5, $6, $7) RETURNING id")
        .bind(d)
        .bind(format!("image/{l}"))
        .bind(rong as i32)
        .bind(cao as i32)
        .bind(quyen)
        .bind(nguon)
        .bind(ai)
        .fetch_one(p)
        .await?;
    Ok(Some(AnhChen { id: id.to_string(), rong, cao, chu: String::new() }))
}

/// Phiếu báo trong kỳ có ảnh.
pub async fn phieu(u: &AuthUser, ky: KyBaoCao) -> Result<Vec<PhieuAnh>, ServerFnError> {
    let mut ds = Vec::new();
    for k in ky.tung_thang() {
        ds.extend(crate::sua_chua::bao_cao::phieu_co_anh(u, k).await?.unwrap_or_default());
    }
    Ok(ds.into_iter().map(|(p, truoc, sau)| PhieuAnh { ma: p.code, ten: p.target, vi_tri: p.location, mo_ta: p.description, bao: p.reported_at, xong: p.closed_at.unwrap_or_default(), truoc, sau }).collect())
}

/// Chép ảnh của phiếu vào báo cáo; ảnh đã chép thì dùng lại.
pub async fn lay(p: &PgPool, u: &AuthUser, ids: &[String]) -> Result<Vec<AnhChen>, ServerFnError> {
    if ids.len() > 60 {
        return Err(ServerFnError::new("Mỗi lần tối đa 60 ảnh."));
    }
    if !crate::sua_chua::bao_cao::thay_het(u).await? {
        return Err(ServerFnError::new("Bạn chưa có quyền xem mọi phiếu sửa chữa."));
    }
    let co: Vec<(String, Uuid, i32, i32)> = sqlx::query_as("SELECT nguon, id, rong, cao FROM bao_cao_anh WHERE nguon = ANY($1) AND quyen = $2").bind(ids).bind(BO_PHIEU).fetch_all(p).await.map_err(hong)?;
    let mut ra = Vec::new();
    for i in ids {
        if let Some((_, id, r, c)) = co.iter().find(|c| c.0 == *i) {
            ra.push(AnhChen { id: id.to_string(), rong: *r as u32, cao: *c as u32, chu: String::new() });
            continue;
        }
        let d = crate::sua_chua::bao_cao::anh(u, i).await.map_err(ServerFnError::new)?;
        ra.push(giu(p, u.id, &d, BO_PHIEU, i).await.map_err(hong)?.ok_or_else(|| ServerFnError::new("Có ảnh không phải JPEG, PNG nên không đưa vào PowerPoint được. Bỏ ảnh đó rồi thử lại."))?);
    }
    Ok(ra)
}

/// Các ảnh người này được xem.
pub async fn nhieu(p: &PgPool, u: &AuthUser, ids: &[String]) -> Result<CacAnh, ServerFnError> {
    let ids: Vec<Uuid> = ids.iter().filter_map(|i| Uuid::parse_str(i).ok()).collect();
    if ids.is_empty() {
        return Ok(CacAnh::new());
    }
    let r: Vec<(Uuid, Vec<u8>, String, String)> = sqlx::query_as("SELECT id, du_lieu, mime, quyen FROM bao_cao_anh WHERE id = ANY($1)").bind(&ids).fetch_all(p).await.map_err(hong)?;
    let duoc = if r.iter().any(|x| !x.3.is_empty()) { nguon::khoa_duoc_xem(u).await? } else { vec![] };
    Ok(r.into_iter().filter(|x| x.3.is_empty() || duoc.contains(&x.3)).map(|(id, d, m, _)| (id.to_string(), (d, if m == "image/png" { "png" } else { "jpeg" }))).collect())
}

async fn nguoi_dung(h: &HeaderMap) -> Option<AuthUser> {
    let t = crate::server::auth::http::session_token(h)?;
    crate::server::auth::session::lookup(crate::server::db::pool(), &t).await.ok()?.filter(|u| !u.must_change_password)
}

fn tra(m: StatusCode, chu: &str) -> Response {
    (m, Json(serde_json::json!({ "ok": m == StatusCode::OK, "message": chu }))).into_response()
}

pub async fn gui_len(headers: HeaderMap, than: Bytes) -> Response {
    let Some(u) = nguoi_dung(&headers).await else { return tra(StatusCode::UNAUTHORIZED, "Bạn chưa đăng nhập hoặc phiên đã hết hạn.") };
    if !u.role.can_edit() {
        return tra(StatusCode::FORBIDDEN, "Bạn không được sửa báo cáo.");
    }
    match giu(crate::server::db::pool(), u.id, &than, "", "").await {
        Ok(Some(a)) => tra(StatusCode::OK, &format!("{} {} {}", a.id, a.rong, a.cao)),
        Ok(None) => tra(StatusCode::UNSUPPORTED_MEDIA_TYPE, "Ảnh không đúng định dạng."),
        Err(e) => {
            tracing::error!("Báo cáo: lưu ảnh: {e}");
            tra(StatusCode::INTERNAL_SERVER_ERROR, "Không lưu được ảnh, vui lòng thử lại.")
        }
    }
}

pub async fn xem(Path(id): Path<String>, headers: HeaderMap) -> Response {
    let Some(u) = nguoi_dung(&headers).await else { return StatusCode::UNAUTHORIZED.into_response() };
    match nhieu(crate::server::db::pool(), &u, std::slice::from_ref(&id)).await {
        Ok(a) => match a.into_values().next() {
            Some((d, l)) => {
                let mut r = d.into_response();
                let h = r.headers_mut();
                h.insert(header::CONTENT_TYPE, HeaderValue::from_static(if l == "png" { "image/png" } else { "image/jpeg" }));
                h.insert("x-content-type-options", HeaderValue::from_static("nosniff"));
                h.insert(header::CACHE_CONTROL, HeaderValue::from_static("private, max-age=86400"));
                r
            }
            None => StatusCode::NOT_FOUND.into_response(),
        },
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn doc_kich_thuoc() {
        let jpg = [0xFF, 0xD8, 0xFF, 0xE0, 0, 4, 1, 2, 0xFF, 0xC0, 0, 11, 8, 0x04, 0x38, 0x07, 0x80, 3];
        assert_eq!(super::loai(&jpg), Some(("jpeg", 1920, 1080)));
        let mut png = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR".to_vec();
        png.extend([0, 0, 1, 0, 0, 0, 0, 200]);
        assert_eq!(super::loai(&png), Some(("png", 256, 200)));
        assert_eq!(super::loai(b"RIFFxxxxWEBP"), None);
        assert_eq!(super::loai(&jpg[..10]), None);
    }
}
