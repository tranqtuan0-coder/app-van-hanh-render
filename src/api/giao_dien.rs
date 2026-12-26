//! Lưu Cài đặt giao diện (chỉ Admin). Đọc: `crate::giao_dien`.

use leptos::prelude::*;

use crate::giao_dien::GiaoDien;

/// Logo sau khi thu nhỏ ở trình duyệt (256px)
pub const LOGO_TOI_DA: usize = 300 * 1024;

#[server]
pub async fn giao_dien_luu(moi: GiaoDien) -> Result<(), ServerFnError> {
    let me = crate::api::auth::require_admin().await?;
    let moi = moi.sach().map_err(ServerFnError::new)?;
    crate::server::giao_dien::luu(crate::server::db::pool(), me.id, moi).await.map_err(loi)
}

/// `anh` = nội dung PNG dạng base64; rỗng = về logo mặc định.
#[server]
pub async fn giao_dien_logo(anh: String) -> Result<(), ServerFnError> {
    use base64::Engine;
    let me = crate::api::auth::require_admin().await?;
    let du_lieu = if anh.is_empty() {
        None
    } else {
        let d = base64::engine::general_purpose::STANDARD.decode(&anh).map_err(|_| ServerFnError::new("Ảnh không hợp lệ."))?;
        if !d.starts_with(b"\x89PNG\r\n\x1a\n") || d.len() > LOGO_TOI_DA {
            return Err(ServerFnError::new("Ảnh không hợp lệ."));
        }
        Some(d)
    };
    crate::server::giao_dien::dat_logo(crate::server::db::pool(), me.id, du_lieu).await.map_err(loi)
}

#[cfg(feature = "ssr")]
fn loi(e: sqlx::Error) -> ServerFnError {
    eprintln!("Lỗi database: {e}");
    ServerFnError::new("Lỗi hệ thống, vui lòng thử lại sau.")
}
