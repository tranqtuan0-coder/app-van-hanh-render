//! `GET /vat-tu/xuat?format=xlsx|csv&bang=danh-sach|phieu&<bộ lọc của trang>`.
//! Quyền: `vattu.export` (lớp chặn theo đường dẫn) và quyền xem trang của bảng đó (kiểm ở đây).

use axum::extract::Query;
use axum::http::{HeaderMap, StatusCode};
use axum::response::Response;
use leptos::prelude::ServerFnError;
use serde::Deserialize;

use super::doc;
use crate::api::export::ExportParams;
use crate::components::ui::period::Period;
use crate::server::auth::users::AuthUser;
use crate::server::export::{audit::DATASET_SUPPLIES, http as export, Table};
use crate::vat_tu::api::*;
use crate::vat_tu::logic::Muc;

const DONG_TOI_DA: i64 = 50_000;

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct Hoi {
    format: String,
    bang: String,
    tim: String,
    loai: String,
    nhom: String,
    kho: String,
    muc: String,
    viec: String,
    ky: Option<String>,
    nam: Option<i32>,
}

/// Excel ghi thành ô số: "1234,5", không ngăn hàng nghìn.
fn so(v: Option<f64>) -> String {
    v.map(|v| ((v * 1000.0).round() / 1000.0).to_string().replace('.', ",")).unwrap_or_default()
}

pub fn bang_danh_sach(ds: &[VatTu]) -> Table {
    Table {
        sheet_name: "Vật tư".into(),
        preamble: vec![],
        headers: ["Mã", "Tên vật tư", "Quy cách", "Loại", "Nhóm", "Đơn vị tính", "Còn", "Mức tối thiểu", "Tình trạng", "Ở kho", "Kiểm kê lệch", "Cách tính tồn", "Ghi chú"].map(String::from).to_vec(),
        rows: ds
            .iter()
            .map(|v| {
                let kho = v.kho.iter().filter(|k| k.con != 0.0).map(|k| format!("{}: {}", k.kho, so(Some(k.con)))).collect::<Vec<_>>().join("; ");
                let lech = v.kho.iter().filter(|k| k.lech != 0.0).map(|k| format!("{}: {}", k.kho, so(Some(k.lech)))).collect::<Vec<_>>().join("; ");
                vec![v.ma.clone(), v.ten.clone(), v.quy_cach.clone(), ten_loai(&v.loai).into(), v.nhom.clone(), v.dvt.clone(), so(v.con), so(v.toi_thieu), Muc::cua(v.con, v.toi_thieu).ten().into(), kho, lech, ten_cach(&v.cach_dung).into(), v.ghi_chu.clone()]
            })
            .collect(),
        widths: vec![14.0, 40.0, 30.0, 18.0, 10.0, 12.0, 10.0, 14.0, 12.0, 40.0, 24.0, 18.0, 30.0],
        centered_from: None,
        number_cols: vec![6, 7],
    }
}

pub fn bang_phieu(ky: &str, ds: &[Phieu]) -> Table {
    Table {
        sheet_name: "Nhập xuất".into(),
        preamble: vec![vec![format!("Vật tư · Nhập, xuất · {ky}")]],
        headers: ["Lúc", "Việc", "Mã", "Tên vật tư", "Số lượng", "Đơn vị tính", "Kho", "Chuyển đến", "Dùng cho", "Ghi chú", "Người làm"].map(String::from).to_vec(),
        rows: ds
            .iter()
            .map(|p| vec![p.luc.clone(), ten_viec(&p.viec).into(), p.ma.clone(), p.ten.clone(), so(Some(p.so_luong)), p.dvt.clone(), p.kho.clone(), p.kho_den.clone(), p.dung_cho.clone(), p.ghi_chu.clone(), p.nguoi.clone()])
            .collect(),
        widths: vec![17.0, 12.0, 14.0, 40.0, 10.0, 12.0, 18.0, 18.0, 24.0, 30.0, 20.0],
        centered_from: None,
        number_cols: vec![4],
    }
}

pub async fn export_handler(Query(q): Query<Hoi>, headers: HeaderMap) -> Response {
    let Some(user) = super::anh::nguoi_dung(&headers).await else {
        return export::text_error(StatusCode::UNAUTHORIZED, "Bạn cần đăng nhập để tải dữ liệu.");
    };
    let phieu = q.bang == "phieu";
    match crate::api::auth::feature_allowed(&user, if phieu { "vattu.phieu" } else { "vattu.view" }).await {
        Ok(true) => {}
        Ok(false) => return export::text_error(StatusCode::FORBIDDEN, "Bạn không được xem số liệu này."),
        Err(_) => return export::text_error(StatusCode::INTERNAL_SERVER_ERROR, "Lỗi hệ thống, vui lòng thử lại sau."),
    }
    let xlsx = match q.format.as_str() {
        "csv" => false,
        "xlsx" => true,
        _ => return export::text_error(StatusCode::BAD_REQUEST, "Định dạng không hợp lệ (chọn csv hoặc xlsx)."),
    };
    let p = super::du_lieu();
    let doc = async {
        if phieu {
            let l = LocPhieu { ky: q.ky, nam: q.nam, viec: q.viec, kho: q.kho, tim: q.tim, trang: 1 };
            let ky = doc::ten_ky(&l);
            let (ds, _) = doc::cac_phieu(&p, &l, 0, DONG_TOI_DA).await?;
            Ok::<_, sqlx::Error>((bang_phieu(&ky, &ds), "vat-tu-nhap-xuat", format!("Nhập, xuất · {ky}")))
        } else {
            let l = Loc { tim: q.tim, loai: q.loai, nhom: q.nhom, kho: q.kho, muc: q.muc, trang: 1 };
            let mut b = bang_danh_sach(&doc::loc(doc::tat_ca(&p, None).await?, &l));
            crate::giao_dien::dau_tai_ve(&mut b.headers, &[("Mã", "vat_tu:ID HANG"), ("Tên vật tư", "vat_tu:TÊN VẬT TƯ"), ("Quy cách", "vat_tu:QUY CÁCH"), ("Nhóm", crate::giao_dien::NHOM_VAT_TU), ("Đơn vị tính", "vat_tu:DVT"), ("Ghi chú", "vat_tu:GHI CHÚ")]);
            Ok((b, "vat-tu", "Danh sách vật tư".to_string()))
        }
    };
    let (bang, ten, status) = match doc.await {
        Ok(b) => b,
        Err(e) => {
            super::loi_he_thong(e);
            return export::text_error(StatusCode::INTERNAL_SERVER_ERROR, "Lỗi hệ thống, vui lòng thử lại sau.");
        }
    };
    let nhat_ky = ExportParams { status, ..Default::default() };
    export::send(crate::server::db::pool(), user.id, &user.username, DATASET_SUPPLIES, ten, bang, xlsx, &nhat_ky).await
}

/// Bảng kiểm kê mọi kho trong tháng bắt đầu từ `dau` (cho bot Zalo; người gọi tự xét quyền `vattu.kiem`, `vattu.view`).
pub async fn bang_kiem_ke(dau: chrono::NaiveDate) -> Result<Table, sqlx::Error> {
    let p = super::du_lieu();
    let kho: Vec<sqlx::types::Uuid> = sqlx::query_scalar("SELECT id FROM vat_tu_kho ORDER BY ten").fetch_all(&p).await?;
    let so = |x: Option<f64>| x.map(viet_so).unwrap_or_default();
    let mut rows = Vec::new();
    for id in kho {
        let (ten, dong) = doc::bang_kiem(&p, id, dau).await?;
        rows.extend(dong.into_iter().map(|d| {
            let lech = d.dem.zip(d.theo_so).map(|(a, b)| a - b);
            vec![ten.clone(), d.ma, d.ten, d.dvt, so(d.truoc), so(Some(d.nhap)), so(Some(d.xuat)), so(d.theo_so), if d.dem.is_none() { "chưa đếm".into() } else { so(d.dem) }, so(lech), d.tinh_trang, d.nguoi, d.luc]
        }));
    }
    Ok(Table {
        sheet_name: String::new(),
        preamble: vec![],
        headers: ["Kho", "Mã", "Tên vật tư", "Đơn vị tính", "Đầu tháng", "Nhập", "Xuất", "Theo sổ", "Đếm được", "Chênh lệch", "Tình trạng", "Người đếm", "Lúc đếm"].map(String::from).to_vec(),
        rows,
        widths: vec![],
        centered_from: None,
        number_cols: vec![4, 5, 6, 7, 8, 9],
    })
}

/// Bộ số cho thẻ Báo cáo: lần nhập, xuất trong kỳ; hoặc danh sách vật tư (số còn hiện tại). `None` = không được xem.
pub async fn bao_cao(u: &AuthUser, bo: &str, k: Period) -> Result<Option<Table>, ServerFnError> {
    let p = super::du_lieu();
    let quyen = match bo {
        "vattu.nhap_xuat" => "vattu.phieu",
        "vattu.ton" => "vattu.view",
        _ => return Ok(None),
    };
    if !crate::api::auth::feature_allowed(u, quyen).await? {
        return Ok(None);
    }
    if bo == "vattu.ton" {
        return Ok(Some(bang_danh_sach(&doc::tat_ca(&p, None).await.map_err(super::loi_he_thong)?)));
    }
    let l = LocPhieu { ky: Some(k.ky.param()), nam: Some(k.year), trang: 1, ..Default::default() };
    let (ds, _) = doc::cac_phieu(&p, &l, 0, DONG_TOI_DA).await.map_err(super::loi_he_thong)?;
    Ok(Some(bang_phieu("", &ds)))
}
