//! Nhập, sửa, xóa dòng của thẻ.

use leptos::prelude::ServerFnError;
use sqlx::types::Uuid;

use super::{hong, ket_qua, p, quyen, sheet, the};
use crate::server::han_sua;
use crate::api::equipment::MutationResult;
use crate::server::auth::users::AuthUser;
use crate::server::auto_plan::today_vn;
use crate::server::the_tu_tao as kho;
use crate::the_moi::api::Quyen;
use crate::the_tu_tao::{Dong, KieuNoi, TheTuTao};

const KHONG_CON: &str = "Mục này không còn. Hãy tải lại trang.";

fn xong(cau: String, code: String) -> MutationResult {
    MutationResult { ok: true, message: cau, code }
}

/// Được sửa dòng này: dòng của mình cần quyền Nhập, dòng người khác cần quyền Sửa. `Err(Ok(..))` = câu báo.
pub(super) async fn duoc_sua(u: &AuthUser, so: i32, id: i64) -> Result<TheTuTao, Result<String, ServerFnError>> {
    let Some(t) = the(so).await.map_err(Err)? else { return Err(Ok("Thẻ này không còn. Hãy tải lại trang.".into())) };
    let Quyen { nhap, sua, .. } = quyen(u, &t).await.map_err(Err)?;
    if id == 0 {
        return if nhap { Ok(t.the) } else { Err(Ok("Bạn không được nhập ở thẻ này.".into())) };
    }
    match kho::chu_dong(p(), so, id).await.map_err(|e| Err(hong(e)))? {
        None => Err(Ok(KHONG_CON.into())),
        Some((chu, luc)) if sua || (nhap && chu == Some(u.id) && han_sua::duoc_sua(u, chu, luc)) => Ok(t.the),
        Some(_) if u.role.can_edit() => Err(Ok("Bạn chỉ sửa, xóa được dòng của mình.".into())),
        Some(_) => Err(Ok(han_sua::HET_HAN.into())),
    }
}

macro_rules! thu {
    ($r:expr) => {
        match $r {
            Ok(v) => v,
            Err(Ok(c)) => return Ok(MutationResult::failure(c)),
            Err(Err(e)) => return Err(e),
        }
    };
}

pub async fn luu_dong(u: &AuthUser, so: i32, id: i64, ban: i32, d: &Dong) -> Result<MutationResult, ServerFnError> {
    let the = thu!(duoc_sua(u, so, id).await);
    let r = if id == 0 {
        ket_qua(kho::them_dong(p(), u.id, so, d, today_vn()).await, |id| xong(format!("Đã lưu {}.", the.goi), id.to_string()))
    } else {
        ket_qua(kho::sua_dong(p(), u.id, so, id, ban, d).await, |_| xong(format!("Đã sửa {}.", the.goi), id.to_string()))
    }?;
    if r.ok && id == 0 && the.noi.kieu == KieuNoi::GhiSheet {
        sheet::ghi_nen(so);
    }
    Ok(r)
}

pub async fn xoa_dong(u: &AuthUser, so: i32, id: i64, ban: i32) -> Result<MutationResult, ServerFnError> {
    let the = thu!(duoc_sua(u, so, id.max(1)).await);
    ket_qua(kho::xoa_dong(p(), u.id, so, id, ban).await, |_| xong(format!("Đã xóa {}.", the.goi), String::new()))
}

pub async fn xoa_tep(u: &AuthUser, so: i32, tep: &str) -> Result<MutationResult, ServerFnError> {
    let Ok(tep) = Uuid::parse_str(tep) else { return Ok(MutationResult::failure(KHONG_CON)) };
    let Some(dong) = kho::dong_cua_tep(p(), so, tep).await.map_err(hong)? else { return Ok(MutationResult::failure(KHONG_CON)) };
    thu!(duoc_sua(u, so, dong).await);
    ket_qua(kho::xoa_tep(p(), u.id, so, tep).await, |_| xong("Đã xóa.".into(), String::new()))
}
