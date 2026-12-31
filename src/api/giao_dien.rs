//! Lưu Cài đặt giao diện (chỉ Admin). Đọc: `crate::giao_dien`.

use leptos::prelude::*;

use crate::giao_dien::GiaoDien;

/// Tên cột trong file đang dùng cho nhãn bộ lọc.
#[server]
pub async fn giao_dien_cot() -> Result<std::collections::BTreeMap<String, String>, ServerFnError> {
    crate::api::auth::require_admin().await?;
    Ok(crate::giao_dien::dang().cot.clone())
}

/// Trình duyệt: vừa đổi nguồn thì các trang mở sau đó ghi nhãn theo tên cột mới, không phải tải lại trang.
pub async fn nap_lai_cot() {
    if let Ok(cot) = giao_dien_cot().await {
        crate::giao_dien::dat(GiaoDien { cot, ..(*crate::giao_dien::dang()).clone() });
    }
}

/// Logo sau khi thu nhỏ ở trình duyệt (256px)
pub const LOGO_TOI_DA: usize = 300 * 1024;

#[server]
pub async fn giao_dien_luu(moi: GiaoDien) -> Result<(), ServerFnError> {
    let me = crate::api::auth::require_admin().await?;
    let moi = moi.sach().map_err(ServerFnError::new)?;
    crate::server::giao_dien::luu(crate::server::db::pool(), me.id, moi).await.map_err(loi)
}

/// `anh` = nội dung PNG dạng base64; rỗng = về logo mặc định. Trả số bản của logo (0 = mặc định).
#[server]
pub async fn giao_dien_logo(anh: String) -> Result<i64, ServerFnError> {
    let me = crate::api::auth::require_admin().await?;
    crate::server::giao_dien::dat_logo(crate::server::db::pool(), me.id, doc_png(&anh)?).await.map_err(loi)?;
    Ok(crate::giao_dien::dang().logo)
}

/// Biểu tượng của app trên màn hình điện thoại; rỗng = bỏ, dùng lại logo. Trả số bản (0 = chưa đặt riêng).
#[server]
pub async fn giao_dien_bieu_tuong(anh: String) -> Result<i64, ServerFnError> {
    let me = crate::api::auth::require_admin().await?;
    crate::server::giao_dien::dat_bieu_tuong(crate::server::db::pool(), me.id, doc_png(&anh)?).await.map_err(loi)?;
    Ok(crate::giao_dien::dang().bieu_tuong)
}

#[cfg(feature = "ssr")]
fn doc_png(anh: &str) -> Result<Option<Vec<u8>>, ServerFnError> {
    use base64::Engine;
    if anh.is_empty() {
        return Ok(None);
    }
    base64::engine::general_purpose::STANDARD
        .decode(anh)
        .ok()
        .filter(|d| d.starts_with(b"\x89PNG\r\n\x1a\n") && d.len() <= LOGO_TOI_DA)
        .map(Some)
        .ok_or_else(|| ServerFnError::new("Ảnh không hợp lệ."))
}

#[cfg(feature = "ssr")]
fn loi(e: sqlx::Error) -> ServerFnError {
    eprintln!("Lỗi database: {e}");
    ServerFnError::new("Lỗi hệ thống, vui lòng thử lại sau.")
}
