//! Trả file tải về của Chuyển đổi dữ liệu. Quyền `tool.cd` do lớp `guard` kiểm theo đường dẫn.

use axum::extract::Query;
use axum::http::{HeaderMap, StatusCode};
use axum::response::Response;
use serde::Deserialize;

use super::{lich_su, phien, tinh};
use crate::api::export::ExportParams;
use crate::server::auth::{http as auth_http, session, users::AuthUser};
use crate::server::export::data::{ExportError, MAX_ROWS};
use crate::server::export::{audit::DATASET_TOOL, http as export, Table};
use crate::tool::kieu::{ten_viec, LocLichSu};

pub async fn nguoi(headers: &HeaderMap) -> Option<AuthUser> {
    let t = auth_http::session_token(headers)?;
    session::lookup(crate::server::db::pool(), &t).await.ok().flatten().filter(|u| !u.must_change_password)
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct Loc {
    format: String,
    /// Rỗng = danh sách các lần
    lan: String,
    /// "ket-qua" = nội dung bảng sau khi điền; "phu" = bảng dữ liệu tên `bang`; rỗng = từng ô đã đổi
    loai: String,
    viec: String,
    nguoi: String,
    bang: String,
    tu: String,
    den: String,
}

pub fn bang(ten: &str, headers: Vec<String>, rows: Vec<Vec<String>>) -> Table {
    Table { sheet_name: ten.into(), widths: headers.iter().map(|_| 22.0).collect(), headers, rows, ..Default::default() }
}

/// `GET /tool/chuyen-doi/xuat`
pub async fn xuat(Query(q): Query<Loc>, headers: HeaderMap) -> Response {
    let pool = crate::server::db::pool();
    let Some(me) = nguoi(&headers).await else { return export::text_error(StatusCode::UNAUTHORIZED, "Bạn cần đăng nhập để tải dữ liệu.") };
    let xlsx = match q.format.as_str() {
        "xlsx" => true,
        "csv" => false,
        _ => return export::text_error(StatusCode::BAD_REQUEST, "Định dạng không hợp lệ (chọn csv hoặc xlsx)."),
    };
    let toi_da = MAX_ROWS as usize;
    let khong_co = || export::text_error(StatusCode::NOT_FOUND, "Không tìm thấy lần chạy này.");
    let loi = |e| export::error_response(ExportError::Db(e));
    let (ten, t) = if q.lan.is_empty() {
        let l = LocLichSu { viec: q.viec, nguoi: q.nguoi, bang: q.bang, tu: q.tu, den: q.den, trang: 1 };
        let r = match lich_su::cac_lan(pool, &me, &l, toi_da + 1).await {
            Ok(r) => r,
            Err(e) => return loi(e),
        };
        let dong = r.lan.into_iter().map(|l| vec![l.luc, l.nguoi, ten_viec(&l.viec).into(), l.bang.join(", "), l.them.to_string(), l.sua_chinh.to_string(), l.sua_phu.to_string(), l.chua_duoc.to_string()]).collect();
        ("lich-su-chuyen-doi", bang("Lịch sử", ["Lúc", "Người làm", "Việc", "Bảng", "Thêm dòng", "Sửa ô bảng cần điền", "Sửa ô bảng dữ liệu", "Chưa ghi được"].map(String::from).to_vec(), dong))
    } else if q.loai.is_empty() {
        match lich_su::mot_lan(pool, &me, &q.lan, 1, toi_da + 1).await {
            Ok(Some(m)) => {
                let dong = m.doi.into_iter().map(|d| vec![d.bang, d.ten_dong, d.ten_cot, d.truoc, d.sau, d.do_dau, d.ket_qua]).collect();
                ("cac-o-da-doi", bang("Các ô đã đổi", ["Bảng", "Dòng", "Cột", "Trước", "Sau", "Do đâu", "Kết quả"].map(String::from).to_vec(), dong))
            }
            Ok(None) => return khong_co(),
            Err(e) => return loi(e),
        }
    } else {
        let doc = async {
            let Some((id, Some(p), _)) = lich_su::duoc_xem(pool, &me, &q.lan).await? else { return Ok(None) };
            let mut c = pool.acquire().await?;
            let mut ds = phien::cac_nguon(&mut c, p).await?;
            let mut ch: sqlx::types::Json<crate::tool::kieu::CauHinh> = sqlx::query_scalar("SELECT cau_hinh FROM cd_phien WHERE id = $1").bind(p).fetch_one(&mut *c).await?;
            tinh::mo_rong(&mut ds, &mut ch);
            let la_chinh = |n: &&tinh::Nguon| n.id.to_string() == ch.chinh;
            let n = if q.loai == "phu" { ds.iter().find(|n| !la_chinh(n) && n.ten == q.bang) } else { ds.iter().find(la_chinh) };
            let Some(n) = n.filter(|n| !n.luoi.is_empty()) else { return Ok(None) };
            Ok(Some(tinh::sau_khi_doi(n, lich_su::doi_cua(pool, id).await?.iter())))
        };
        match doc.await {
            Ok(Some(mut b)) => {
                let dau = b.remove(0);
                (if q.loai == "phu" { "bang-phu" } else { "ket-qua" }, bang("Kết quả", dau, b))
            }
            Ok(None) => return export::text_error(StatusCode::NOT_FOUND, "Không còn nội dung của lần này để tải."),
            Err(e) => return loi(e),
        }
    };
    if t.rows.len() > toi_da {
        return export::error_response(ExportError::TooMany);
    }
    let log = ExportParams { search: q.lan, status: q.loai, ..Default::default() };
    export::send(pool, me.id, &me.username, DATASET_TOOL, ten, t, xlsx, &log).await
}
