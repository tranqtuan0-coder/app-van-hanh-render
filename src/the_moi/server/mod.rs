//! Phần máy chủ của thẻ tự tạo: quyền, lấy số cho các trang, xuất file, ảnh, Google Sheet.

pub mod doc;
pub mod ghi;
pub mod quan_ly;
pub mod sheet;
pub mod tep;
pub mod xuat_file;

use leptos::prelude::ServerFnError;
use sqlx::PgPool;

use super::api::Quyen;
use crate::api::auth::feature_allowed;
use crate::api::equipment::MutationResult;
use crate::server::auth::users::AuthUser;
use crate::server::the_tu_tao::{self as kho, Loi, The};
use crate::the_tu_tao::{khoa, KieuNoi};

fn p() -> &'static PgPool {
    crate::server::db::pool()
}

fn hong(e: impl std::fmt::Display) -> ServerFnError {
    tracing::error!("Thẻ tự tạo: {e}");
    ServerFnError::new("Lỗi hệ thống, vui lòng thử lại sau.")
}

/// Câu báo cho người dùng thì trả về trong kết quả; lỗi database thì chỉ ghi log.
fn ket_qua<T>(r: Result<T, Loi>, xong: impl FnOnce(T) -> MutationResult) -> Result<MutationResult, ServerFnError> {
    match r {
        Ok(v) => Ok(xong(v)),
        Err(Loi::Bao(c)) => Ok(MutationResult::failure(c)),
        Err(Loi::Db(e)) => Err(hong(e)),
    }
}

async fn duoc(u: &AuthUser, so: i32, viec: &str) -> Result<bool, ServerFnError> {
    let f = format!("{}.{viec}", khoa(so));
    // Thẻ vừa bị xóa thì không còn tính năng nào
    if crate::apps::find_feature(&f).is_none() {
        return Ok(false);
    }
    feature_allowed(u, &f).await
}

async fn quyen(u: &AuthUser, the: &The) -> Result<Quyen, ServerFnError> {
    // Dữ liệu đọc từ Sheet: sửa trên Sheet, sửa trong app sẽ mất ở lần đọc sau
    let chi_doc = the.the.noi.kieu == KieuNoi::DocSheet || u.xem_thu;
    Ok(Quyen {
        xem: duoc(u, the.so, "view").await?,
        nhap: !chi_doc && duoc(u, the.so, "nhap").await?,
        sua: !chi_doc && u.role.can_edit() && duoc(u, the.so, "sua").await?,
        xuat: duoc(u, the.so, "export").await?,
    })
}

async fn the(so: i32) -> Result<Option<The>, ServerFnError> {
    kho::mot(p(), so).await.map_err(hong)
}
