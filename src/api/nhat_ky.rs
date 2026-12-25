//! Nhật ký hoạt động (Cài đặt, chỉ Admin): xem trước và xóa nhật ký cũ, số tháng tự xóa. Danh sách: `api/settings.rs`.

use leptos::prelude::*;
use serde::{Deserialize, Serialize};

use crate::api::equipment::MutationResult;

/// (khóa, tên) của từng loại nhật ký. Bộ lọc `loai` là các khóa cách nhau bằng dấu phẩy, rỗng = tất cả.
pub const LOAI: [(&str, &str); 3] = [("dang_nhap", "Đăng nhập"), ("thao_tac", "Thao tác"), ("tai", "Tải file")];
/// Số tháng được chọn để tự xóa; 0 = không tự xóa.
pub const THANG: [i32; 5] = [3, 6, 12, 24, 0];
pub const THANG_MAC_DINH: i32 = 12;

pub fn tach_loai(loai: &str) -> Result<Vec<String>, String> {
    let ds: Vec<String> = loai.split(',').map(str::trim).filter(|k| !k.is_empty()).map(String::from).collect();
    if ds.iter().any(|k| !LOAI.iter().any(|(m, _)| m == k)) {
        return Err("Loại nhật ký không hợp lệ.".into());
    }
    Ok(ds)
}

/// Số dòng và dung lượng sẽ xóa.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SeXoa {
    pub dong: i64,
    pub byte: i64,
}

#[cfg(feature = "ssr")]
fn loi(e: sqlx::Error) -> ServerFnError {
    eprintln!("Lỗi database: {e}");
    ServerFnError::new("Lỗi hệ thống, vui lòng thử lại sau.")
}

/// Đếm trước khi xóa. `tu` rỗng = từ đầu; `den` phải trước hôm nay.
#[server]
pub async fn nhat_ky_dem(tu: String, den: String, loai: String) -> Result<SeXoa, ServerFnError> {
    crate::api::auth::require_admin().await?;
    let k = crate::server::nhat_ky::Khoang::doc(&tu, &den, &loai).map_err(ServerFnError::new)?;
    crate::server::nhat_ky::dem(crate::server::db::pool(), &k).await.map_err(loi)
}

#[server]
pub async fn nhat_ky_xoa(tu: String, den: String, loai: String) -> Result<MutationResult, ServerFnError> {
    let me = crate::api::auth::require_admin().await?;
    let k = match crate::server::nhat_ky::Khoang::doc(&tu, &den, &loai) {
        Ok(k) => k,
        Err(m) => return Ok(MutationResult::failure(m)),
    };
    let n = crate::server::nhat_ky::xoa(crate::server::db::pool(), me.id, &k).await.map_err(loi)?;
    Ok(MutationResult { ok: true, message: format!("Đã xóa {n} dòng nhật ký."), code: String::new() })
}

/// Số tháng tự xóa đang đặt.
#[server]
pub async fn nhat_ky_thang() -> Result<i32, ServerFnError> {
    crate::api::auth::require_admin().await?;
    crate::server::nhat_ky::thang(crate::server::db::pool()).await.map_err(loi)
}

#[server]
pub async fn nhat_ky_luu_thang(thang: i32) -> Result<MutationResult, ServerFnError> {
    let me = crate::api::auth::require_admin().await?;
    if !THANG.contains(&thang) {
        return Ok(MutationResult::failure("Số tháng không hợp lệ."));
    }
    crate::server::nhat_ky::luu_thang(crate::server::db::pool(), me.id, thang).await.map_err(loi)?;
    let message = if thang == 0 { "Đã tắt tự xóa nhật ký.".into() } else { format!("Tự xóa nhật ký cũ hơn {thang} tháng.") };
    Ok(MutationResult { ok: true, message, code: String::new() })
}
