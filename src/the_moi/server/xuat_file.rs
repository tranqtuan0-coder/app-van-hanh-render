//! `GET /the/<khóa>/xuat?format=xlsx|csv&ky=&nam=&tim=`: bảng dữ liệu đang xem, đủ mọi ô, thêm các số ở Tổng quan ở đầu.

use axum::extract::{Path, Query};
use axum::http::{HeaderMap, StatusCode};
use axum::response::Response;
use leptos::prelude::ServerFnError;
use serde::Deserialize;

use super::doc::{ky_cua, loc};
use super::{duoc, p, the};
use crate::api::export::ExportParams;
use crate::components::ui::Period;
use crate::server::auth::users::AuthUser;
use crate::server::export::{audit::DATASET_THE_MOI, http as export, Table};
use crate::server::the_tu_tao::DongLuu;
use crate::the_tu_tao::{so_cua, tinh, LoaiO, TheTuTao};

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct Hoi {
    format: String,
    ky: Option<String>,
    nam: Option<i32>,
    tim: String,
}

pub fn bang(t: &TheTuTao, ky: &str, ds: &[DongLuu]) -> Table {
    let cot: Vec<(String, String, LoaiO)> =
        t.o.iter().map(|o| (o.ma.clone(), o.ten.clone(), o.loai)).chain(t.tinh_dong.iter().map(|x| (x.ma.clone(), x.ten.clone(), LoaiO::So))).collect();
    let o = |d: &DongLuu, ma: &str, loai: LoaiO| match loai {
        // Excel ghi thành ô số: "1234,5", không ngăn hàng nghìn
        LoaiO::So => tinh::gia_tri(t, ma, &d.d).map(|v| ((v * 1000.0).round() / 1000.0).to_string().replace('.', ",")).unwrap_or_default(),
        LoaiO::Anh | LoaiO::Tep => d.d.get(ma).map(|v| v.split(',').filter_map(|i| d.tep.get(i)).cloned().collect::<Vec<_>>().join(", ")).unwrap_or_default(),
        LoaiO::Tick => d.d.get(ma).map(|_| "Có".to_string()).unwrap_or_default(),
        _ => t.hien(ma, &d.d),
    };
    Table {
        sheet_name: t.ten.chars().filter(|c| !"[]:*?/\\".contains(*c)).take(31).collect(),
        preamble: vec![vec![format!("{} · {ky}", t.ten)]],
        headers: cot.iter().map(|c| c.1.clone()).chain(["Người nhập".to_string()]).collect(),
        rows: ds.iter().map(|d| cot.iter().map(|c| o(d, &c.0, c.2)).chain([d.nguoi.clone()]).collect()).collect(),
        widths: cot.iter().map(|c| if c.2 == LoaiO::Chu { 36.0 } else { (c.1.chars().count() as f64 + 4.0).max(14.0) }).chain([20.0]).collect(),
        centered_from: None,
        number_cols: cot.iter().enumerate().filter(|(_, c)| c.2 == LoaiO::So).map(|(i, _)| i).collect(),
    }
}

pub async fn export_handler(Path(khoa): Path<String>, Query(q): Query<Hoi>, headers: HeaderMap) -> Response {
    let Some(u) = super::tep::nguoi_dung(&headers).await else {
        return export::text_error(StatusCode::UNAUTHORIZED, "Bạn cần đăng nhập để tải dữ liệu.");
    };
    let loi = || export::text_error(StatusCode::INTERNAL_SERVER_ERROR, "Lỗi hệ thống, vui lòng thử lại sau.");
    let Some(so) = so_cua(&khoa) else { return export::text_error(StatusCode::NOT_FOUND, "Không tìm thấy thẻ.") };
    // Tải được bảng thì cũng phải được xem bảng
    match (duoc(&u, so, "export").await, duoc(&u, so, "view").await) {
        (Ok(true), Ok(true)) => {}
        (Ok(_), Ok(_)) => return export::text_error(StatusCode::FORBIDDEN, "Bạn không được tải dữ liệu của thẻ này."),
        _ => return loi(),
    }
    let xlsx = match q.format.as_str() {
        "csv" => false,
        "xlsx" => true,
        _ => return export::text_error(StatusCode::BAD_REQUEST, "Định dạng không hợp lệ (chọn csv hoặc xlsx)."),
    };
    let Ok(Some(t)) = the(so).await else { return loi() };
    let k = ky_cua(q.ky.as_deref(), q.nam);
    let Ok(ds) = loc(&t, k, &q.tim).await else { return loi() };
    let nhat_ky = ExportParams { status: format!("{} · {}", t.the.ten, k.label()), ..Default::default() };
    let ten = format!("the-{khoa}-{}-{}", k.ky.param(), k.year);
    export::send(p(), u.id, &u.username, DATASET_THE_MOI, &ten, bang(&t.the, &k.label(), &ds), xlsx, &nhat_ky).await
}

/// Bộ số cho thẻ Báo cáo: các dòng của một thẻ tự tạo. `None` = không có thẻ hoặc không được xem.
pub async fn bao_cao(u: &AuthUser, bo: &str, k: Period) -> Result<Option<Table>, ServerFnError> {
    let Some(so) = bo.strip_suffix(".dong").and_then(so_cua) else { return Ok(None) };
    let Some(t) = the(so).await? else { return Ok(None) };
    if !duoc(u, so, "view").await? {
        return Ok(None);
    }
    Ok(Some(bang(&t.the, "", &loc(&t, k, "").await?)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bang_du_cot_va_so_dung_dang() {
        let t = (crate::the_tu_tao::mau::MAU[1].tao)();
        let ma = |ten: &str| t.o.iter().find(|o| o.ten == ten).unwrap().ma.clone();
        let d = DongLuu {
            id: 1,
            ban: 1,
            ngay: "2026-12-24".parse().unwrap(),
            nguoi: "Người A".into(),
            nguoi_id: None,
            luc: Default::default(),
            d: [("Ngày", "2026-12-24"), ("Số lượng", "1200"), ("Đơn giá", "2.5")].map(|(a, b)| (ma(a), b.to_string())).into(),
            tep: Default::default(),
            tu_sheet: false,
        };
        let b = bang(&t, "Tháng 12/2026", &[d]);
        assert_eq!(b.headers, ["Ngày", "Loại", "Vật tư", "Số lượng", "Đơn giá", "Người nhập", "Thành tiền", "Người nhập"]);
        assert_eq!(b.rows[0], ["24/12/2026", "", "", "1200", "2,5", "", "3000", "Người A"]);
        assert_eq!((b.number_cols, b.widths.len()), (vec![3, 4, 6], 8));
    }
}
