//! Tải bảng đang soạn và một lần đổi. Quyền `tool.doi_ma` do lớp `guard` kiểm theo đường dẫn.

use axum::extract::Query;
use axum::http::{HeaderMap, StatusCode};
use axum::response::Response;
use serde::Deserialize;

use super::{chay, soan};
use crate::api::export::ExportParams;
use crate::server::chuyen_doi::nguon;
use crate::server::chuyen_doi::xuat::{bang, nguoi};
use crate::server::db::pool;
use crate::server::export::{audit::DATASET_TOOL, http as export};

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct Loc {
    format: String,
    /// Rỗng = bảng đang soạn
    lan: String,
}

/// `GET /tool/doi-ma/xuat?format=xlsx|csv[&lan=…]`
pub async fn xuat(headers: HeaderMap, Query(q): Query<Loc>) -> Response {
    let Some(me) = nguoi(&headers).await else { return export::text_error(StatusCode::UNAUTHORIZED, "Bạn cần đăng nhập.") };
    let dau = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    let t = if q.lan.is_empty() {
        soan::het_dong(pool(), me.id).await.map(|ds| {
            let dong = ds.into_iter().map(|d| vec![d.ma, d.ma_moi, d.ten_moi, d.ten, d.nhom, d.vi_tri, d.loi, d.nhac]).collect();
            ("bang-doi-id", bang("Đổi ID", dau(&["ID cũ", "ID mới", "Tên mới", "Tên đang dùng", "Nhóm", "Vị trí", "Lỗi", "Nhắc"]), dong))
        })
    } else {
        chay::mot_lan(pool(), &q.lan).await.map(|ds| {
            let dong = ds.into_iter().map(|d| vec![d.ma_cu, d.ma_moi, d.ten_cu, d.ten_moi]).collect();
            ("lan-doi-id", bang("Lần đổi ID", dau(&["ID cũ", "ID mới", "Tên cũ", "Tên mới"]), dong))
        })
    };
    let (ten, t) = match t {
        Ok(t) => t,
        Err(e) => return export::text_error(StatusCode::INTERNAL_SERVER_ERROR, &nguon::loi_db(e)),
    };
    let log = ExportParams { search: q.lan, status: "doi-ma".into(), ..Default::default() };
    export::send(pool(), me.id, &me.username, DATASET_TOOL, ten, t, q.format != "csv", &log).await
}
