//! `GET /nang-luong/xuat?format=xlsx|csv&loai=dien&ky=t12&nam=2026`: xuất số liệu một file trong kỳ đang chọn.
//! Quyền: `nangluong.export` (lớp chặn theo đường dẫn, `apps.rs`) và quyền xem trang của file đó (kiểm ở đây).

use axum::extract::Query;
use axum::http::{HeaderMap, StatusCode};
use axum::response::Response;
use leptos::prelude::ServerFnError;
use serde::Deserialize;

use crate::api::export::ExportParams;
use crate::server::auth::users::AuthUser;
use crate::components::ui::day::Day;
use crate::components::ui::period::{Period, PeriodQuery};
use crate::nang_luong::api::{CotThieu, Ngay};
use crate::nang_luong::cot::{theo_slug, FileNangLuong, So, FILES};
use crate::server::export::{audit::DATASET_ENERGY, http as export, Table};

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct ExportQuery {
    format: String,
    loai: String,
    ky: Option<String>,
    nam: Option<i32>,
}

/// Số không ngăn hàng nghìn, dấu phẩy thập phân (Excel ghi thành ô số, xem `Table::number_cols`).
fn so_tho(v: Option<f64>, so: So) -> String {
    let Some(v) = v else { return String::new() };
    let v = if so == So::Tien { v.round() } else { (v * 100.0).round() / 100.0 };
    v.to_string().replace('.', ",")
}

/// `bo` = các cột người dùng bỏ qua vì file không có.
pub fn bang(f: &FileNangLuong, ky: &str, ngay: &[Ngay], bo: &[usize]) -> Table {
    let cot: Vec<_> = f.so.iter().enumerate().filter(|(k, _)| !bo.contains(k)).collect();
    let mut headers = vec!["Ngày".to_string()];
    let mut widths = vec![12.0];
    headers.push("Sự kiện".into());
    widths.push(24.0);
    let dau = headers.len();
    headers.extend(cot.iter().map(|(_, c)| c.ten.to_string()));
    widths.extend(cot.iter().map(|(_, c)| (c.ten.chars().count() as f64 + 4.0).max(12.0)));
    if !f.co_su_kien {
        headers.push("Số line sảnh".into());
        widths.push(16.0);
    }
    headers.push("User nhập".into());
    widths.push(16.0);
    let rows = ngay
        .iter()
        .map(|n| {
            let mut r = vec![n.ngay.clone(), n.su_kien.clone()];
            r.extend(cot.iter().map(|(k, c)| so_tho(n.so.get(*k).copied().flatten(), c.so)));
            if !f.co_su_kien {
                r.push(so_tho(n.line, So::Luong));
            }
            r.push(n.nguoi_nhap.clone());
            r
        })
        .collect();
    Table {
        sheet_name: f.ten.to_string(),
        preamble: vec![vec![format!("Năng Lượng · {} · {ky}", f.ten)]],
        headers,
        rows,
        widths,
        centered_from: None,
        number_cols: (dau..dau + cot.len() + usize::from(!f.co_su_kien)).collect(),
    }
}

fn cua(f: &FileNangLuong, thieu: [CotThieu; 4], ngay: &[Ngay]) -> Vec<usize> {
    let i = FILES.iter().position(|x| x.kind == f.kind).unwrap_or_default();
    super::doc::chi_cot_trong(thieu.into_iter().nth(i).unwrap_or_default(), ngay).bo
}

async fn http_user(headers: &HeaderMap) -> Option<crate::server::auth::users::AuthUser> {
    let token = crate::server::auth::http::session_token(headers)?;
    let user = crate::server::auth::session::lookup(crate::server::db::pool(), &token).await.ok()??;
    (!user.must_change_password).then_some(user)
}

pub async fn export_handler(Query(q): Query<ExportQuery>, headers: HeaderMap) -> Response {
    let Some(user) = http_user(&headers).await else {
        return export::text_error(StatusCode::UNAUTHORIZED, "Bạn cần đăng nhập để tải dữ liệu.");
    };
    let Some(f) = theo_slug(&q.loai) else {
        return export::text_error(StatusCode::BAD_REQUEST, "Không có bộ số liệu này.");
    };
    match crate::api::auth::feature_allowed(&user, f.feature).await {
        Ok(true) => {}
        Ok(false) => return export::text_error(StatusCode::FORBIDDEN, "Bạn không được xem số liệu này."),
        Err(_) => return export::text_error(StatusCode::INTERNAL_SERVER_ERROR, "Lỗi hệ thống, vui lòng thử lại sau."),
    }
    let xlsx = match q.format.as_str() {
        "csv" => false,
        "xlsx" => true,
        _ => return export::text_error(StatusCode::BAD_REQUEST, "Định dạng không hợp lệ (chọn csv hoặc xlsx)."),
    };
    let pool = crate::server::db::pool();
    let p = PeriodQuery::from_raw(q.ky.as_deref(), q.nam).resolve(Day::from(crate::server::auto_plan::today_vn()));
    let (ngay, thieu) = match tokio::try_join!(super::doc::dong_cua(pool, f, p), super::doc::cot_thieu(pool)) {
        Ok(((ngay, _), t)) => {
            let t = cua(f, t, &ngay);
            (ngay, t)
        }
        Err(e) => {
            super::loi_he_thong(e);
            return export::text_error(StatusCode::INTERNAL_SERVER_ERROR, "Lỗi hệ thống, vui lòng thử lại sau.");
        }
    };
    let ten_file = format!("nang-luong-{}-{}-{}", f.slug, p.ky.param(), p.year);
    let nhat_ky = ExportParams { status: format!("{} · {}", f.ten, p.label()), ..Default::default() };
    export::send(pool, user.id, &user.username, DATASET_ENERGY, &ten_file, bang(f, &p.label(), &ngay, &thieu), xlsx, &nhat_ky).await
}

/// Bộ số cho thẻ Báo cáo, cùng bảng với file xuất. `None` = không có bộ này hoặc không được xem.
pub async fn bao_cao(u: &AuthUser, bo: &str, k: Period) -> Result<Option<Table>, ServerFnError> {
    let Some(f) = FILES.iter().find(|f| f.feature == bo) else { return Ok(None) };
    if !crate::api::auth::feature_allowed(u, f.feature).await? {
        return Ok(None);
    }
    let pool = crate::server::db::pool();
    let (ngay, thieu) = tokio::try_join!(super::doc::dong_cho_bao_cao(pool, f, k), super::doc::cot_thieu(pool)).map_err(super::loi_he_thong)?;
    Ok(Some(bang(f, "", &ngay, &cua(f, thieu, &ngay))))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::nang_luong::cot::{DIEN, NUOC_CAP};

    #[test]
    fn bang_dung_cot_va_cot_so() {
        let n = Ngay { ngay: "14/12/2026".into(), nguoi_nhap: "ktv01".into(), su_kien: "Event".into(), line: Some(4.0), so: vec![Some(155.0), Some(55.25), None, Some(863500.4)], ..Default::default() };
        let t = bang(&FILES[NUOC_CAP], "Tháng 12/2026", &[n], &[]);
        assert_eq!(t.headers, ["Ngày", "Sự kiện", "Chỉ số mới", "Tổng/m3", "Đơn giá", "Thành tiền", "Số line sảnh", "User nhập"]);
        assert_eq!(t.rows[0], ["14/12/2026", "Event", "155", "55,25", "", "863500", "4", "ktv01"]);
        assert_eq!(t.number_cols, [2, 3, 4, 5, 6]);
        let t = bang(&FILES[NUOC_CAP], "x", &[], &[2, 3]);
        assert_eq!((t.headers.join("|"), t.number_cols), ("Ngày|Sự kiện|Chỉ số mới|Tổng/m3|Số line sảnh|User nhập".to_string(), vec![2, 3, 4]));
        let t = bang(&FILES[DIEN], "x", &[], &[]);
        assert_eq!((t.headers.len(), t.widths.len(), t.number_cols[0]), (15, 15, 2));
    }
}
