//! `GET /sua-chua/xuat?format=xlsx|csv&tab=…`: xuất danh sách phiếu ra Excel / CSV.
//!
//! Quyền: `suachua.export` (lớp chặn theo đường dẫn, `apps.rs`) và `suachua.view` (kiểm ở đây: xuất đi kèm quyền xem).
//! File chỉ có phiếu người tải được xem, theo đúng tab và bộ lọc của trang.

use axum::extract::Query;
use axum::http::{HeaderMap, StatusCode};
use axum::response::Response;
use leptos::prelude::ServerFnError;
use serde::Deserialize;

use super::repo::{self, Actor};
use crate::api::export::ExportParams;
use crate::components::ui::period::Period;
use crate::server::auth::users::AuthUser;
use crate::server::export::{audit::DATASET_TICKETS, data::{ExportError, MAX_ROWS}, http as export, Table};
use crate::sua_chua::api::*;
use crate::sua_chua::logic;

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct ExportQuery {
    format: String,
    tab: String,
    hang_muc: String,
    thiet_bi: String,
    tim: String,
    ky: Option<String>,
    nam: Option<i32>,
}

impl ExportQuery {
    fn filter(&self) -> RepairFilter {
        RepairFilter {
            tab: self.tab.clone(),
            category_id: self.hang_muc.clone(),
            equipment_id: self.thiet_bi.clone(),
            search: self.tim.clone(),
            ky: self.ky.clone(),
            nam: self.nam,
            ..Default::default()
        }
    }
}

/// Tên phần đang xuất, dùng cho tiêu đề file và nhật ký: "Đang sửa", "Đã đóng · Tháng 12/2026".
fn scope_label(f: &RepairFilter) -> String {
    match f.tab.as_str() {
        "ALL" => "Mọi trạng thái".to_string(),
        TAB_IN_PROGRESS => "Đang sửa".to_string(),
        TAB_WAITING => "Đang chờ duyệt".to_string(),
        TAB_CLOSED => match repo::period_of(f) {
            Some(p) => format!("Đã đóng · {}", p.label()),
            None => "Đã đóng".to_string(),
        },
        _ => "Chờ xử lý".to_string(),
    }
}

fn file_name(f: &RepairFilter) -> &'static str {
    match f.tab.as_str() {
        "ALL" => "maintenance-required",
        TAB_IN_PROGRESS => "maintenance-required-dang-sua",
        TAB_WAITING => "maintenance-required-dang-cho-duyet",
        TAB_CLOSED => "maintenance-required-da-dong",
        _ => "maintenance-required-cho-xu-ly",
    }
}

fn row(i: RepairItem) -> Vec<String> {
    let text = |v: Option<String>| v.unwrap_or_default();
    vec![
        i.code,
        i.reported_at,
        logic::priority_label(&i.priority).to_string(),
        logic::status_text(&i.status, i.confirm_status.as_deref(), i.pending.as_deref()),
        i.target,
        text(i.equipment_code),
        i.category,
        i.location,
        i.description,
        i.quantity.to_string(),
        i.unit,
        i.department,
        i.requester,
        text(i.claimer),
        text(i.claimed_at),
        text(i.closed_at),
        i.reply.map(|r| r.text).unwrap_or_default(),
    ]
}

pub async fn table(pool: &sqlx::PgPool, a: &Actor, f: &RepairFilter) -> Result<Table, ExportError> {
    let items = repo::export_items(pool, a, f, MAX_ROWS + 1).await?;
    if items.len() as i64 > MAX_ROWS {
        return Err(ExportError::TooMany);
    }
    Ok(khung(f, items))
}

fn khung(f: &RepairFilter, items: Vec<RepairItem>) -> Table {
    let heads = [
        ("MÃ PHIẾU", 16.0),
        ("NGÀY BÁO", 17.0),
        ("MỨC ĐỘ", 16.0),
        ("TRẠNG THÁI", 24.0),
        ("ĐỐI TƯỢNG", 34.0),
        ("ID THIẾT BỊ", 14.0),
        ("HẠNG MỤC", 20.0),
        ("VỊ TRÍ", 26.0),
        ("MÔ TẢ", 46.0),
        ("SỐ LƯỢNG", 11.0),
        ("ĐƠN VỊ", 10.0),
        ("BỘ PHẬN", 18.0),
        ("NGƯỜI BÁO", 22.0),
        ("NGƯỜI SỬA", 22.0),
        ("NGÀY NHẬN SỬA", 17.0),
        ("NGÀY ĐÓNG", 17.0),
        ("PHẢN HỒI KỸ THUẬT", 46.0),
    ];
    Table {
        sheet_name: crate::apps::SUACHUA_NAME.to_string(),
        preamble: vec![vec![format!("{} · {}", crate::apps::SUACHUA_NAME, scope_label(f))]],
        headers: heads.iter().map(|h| h.0.to_string()).collect(),
        rows: items.into_iter().map(row).collect(),
        widths: heads.iter().map(|h| h.1).collect(),
        centered_from: None,
        number_cols: Vec::new(),
    }
}

pub async fn export_handler(Query(q): Query<ExportQuery>, headers: HeaderMap) -> Response {
    let Some(user) = super::auth::http_user(&headers).await else {
        return export::text_error(StatusCode::UNAUTHORIZED, "Bạn cần đăng nhập để tải dữ liệu.");
    };
    match crate::api::auth::feature_allowed(&user, "suachua.view").await {
        Ok(true) => {}
        Ok(false) => return export::text_error(StatusCode::FORBIDDEN, "Bạn không được xem danh sách này."),
        Err(_) => return export::text_error(StatusCode::INTERNAL_SERVER_ERROR, "Lỗi hệ thống, vui lòng thử lại sau."),
    }
    let xlsx = match q.format.as_str() {
        "csv" => false,
        "xlsx" => true,
        _ => return export::text_error(StatusCode::BAD_REQUEST, "Định dạng không hợp lệ (chọn csv hoặc xlsx)."),
    };
    let pool = crate::server::db::pool();
    let f = q.filter();
    let made = async {
        let actor = super::service::actor(&user).await?;
        let category = repo::category_name(pool, &f.category_id).await?;
        Ok::<_, ExportError>((table(pool, &actor, &f).await?, category))
    };
    let (table, category) = match made.await {
        Ok(v) => v,
        Err(e) => return export::error_response(e),
    };
    // Bộ lọc ghi vào nhật ký tải dữ liệu
    let mut scope = vec![scope_label(&f)];
    scope.extend(category.map(|c| format!("Hạng mục: {c}")));
    let log = ExportParams { status: scope.join(" · "), search: f.search.clone(), ..Default::default() };
    export::send(pool, user.id, &user.username, DATASET_TICKETS, file_name(&f), table, xlsx, &log).await
}

/// Người này thấy MỌI phiếu, không chỉ phiếu của mình và bộ phận mình. Báo cáo lưu số chung cho nhiều người xem
/// nên chỉ người thấy mọi phiếu mới được lấy và xem số phiếu trong báo cáo.
pub async fn thay_het(u: &AuthUser) -> Result<bool, ServerFnError> {
    Ok(crate::api::auth::feature_allowed(u, "suachua.view").await? && super::service::actor(u).await.map_err(hong)?.is_tech)
}

fn hong(e: sqlx::Error) -> ServerFnError {
    tracing::error!("sua_chua: lỗi database: {e}");
    ServerFnError::new("Lỗi hệ thống, vui lòng thử lại sau.")
}

/// Bộ số cho thẻ Báo cáo: phiếu báo trong kỳ, cùng cột với file xuất. `None` = không được xem.
pub async fn bao_cao(u: &AuthUser, bo: &str, k: Period) -> Result<Option<Table>, ServerFnError> {
    if bo != "suachua.phieu" || !thay_het(u).await? {
        return Ok(None);
    }
    phieu_bao(u, k).await
}

/// Phiếu báo trong kỳ mà người này được xem, kể cả phiếu đã đóng (cho bot Zalo). `None` = không được xem.
pub async fn phieu_bao(u: &AuthUser, k: Period) -> Result<Option<Table>, ServerFnError> {
    if !crate::api::auth::feature_allowed(u, "suachua.view").await? {
        return Ok(None);
    }
    let a = super::service::actor(u).await.map_err(hong)?;
    let f = RepairFilter { tab: "ALL".into(), ky: Some(k.ky.param()), nam: Some(k.year), ..Default::default() };
    let (_, ds) = repo::reported_items(crate::server::db::pool(), &a, &f, MAX_ROWS).await.map_err(hong)?;
    Ok(Some(khung(&f, ds)))
}

/// Phiếu có mã này, kể cả đã đóng, nếu người này được xem (cho bot Zalo).
pub async fn phieu_theo_ma(u: &AuthUser, ma: &str) -> Result<Option<RepairItem>, ServerFnError> {
    let a = super::service::actor(u).await.map_err(hong)?;
    let f = RepairFilter { tab: "ALL".into(), search: ma.into(), ..Default::default() };
    let ds = repo::export_items(crate::server::db::pool(), &a, &f, 100).await.map_err(hong)?;
    Ok(ds.into_iter().find(|p| p.code.eq_ignore_ascii_case(ma)))
}

/// Phiếu báo trong kỳ có ảnh lúc báo hoặc lúc xong: (phiếu, ảnh lúc báo, ảnh lúc xong). `None` = không được xem.
pub async fn phieu_co_anh(u: &AuthUser, k: Period) -> Result<Option<Vec<(RepairItem, Vec<String>, Vec<String>)>>, ServerFnError> {
    if !thay_het(u).await? {
        return Ok(None);
    }
    let a = super::service::actor(u).await.map_err(hong)?;
    let f = RepairFilter { tab: "ALL".into(), ky: Some(k.ky.param()), nam: Some(k.year), ..Default::default() };
    let (_, ds) = repo::reported_items(crate::server::db::pool(), &a, &f, MAX_ROWS).await.map_err(hong)?;
    let ds: Vec<_> = ds.into_iter().filter(|p| p.photos > 0).collect();
    let anh = repo::photo_ids(crate::server::db::pool(), &ds.iter().map(|p| p.id.clone()).collect::<Vec<_>>()).await.map_err(hong)?;
    let cua = |id: &str, luc: &str| anh.iter().filter(|x| x.0 == id && x.2 == luc).map(|x| x.1.clone()).collect::<Vec<_>>();
    Ok(Some(ds.into_iter().map(|p| { let (t, s) = (cua(&p.id, "REQUEST"), cua(&p.id, "RESULT")); (p, t, s) }).filter(|x| !x.1.is_empty() || !x.2.is_empty()).collect()))
}
