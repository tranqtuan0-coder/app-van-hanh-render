//! Mở và gửi form tự tạo khi quét mã QR. Thuộc phần lõi: người quét không cần quyền Tool hỗ trợ, và form "Không cần đăng nhập"
//! thì người ngoài cũng gọi được. Hàm máy chủ tự kiểm form nào mở cho ai (`server/ma_qr/form_gui.rs`).

use std::collections::BTreeMap;

use leptos::prelude::*;

use super::kieu_form::{KetGui, MoForm, OMo};

#[cfg(feature = "ssr")]
async fn nguoi_quet() -> Result<Option<crate::server::auth::users::AuthUser>, ServerFnError> {
    Ok(crate::api::auth::request_user().await?.filter(|u| !u.must_change_password))
}

#[cfg(feature = "ssr")]
fn loi_db(e: sqlx::Error) -> ServerFnError {
    leptos::logging::error!("form mã QR: {e}");
    ServerFnError::new("Không đọc được dữ liệu. Thử lại sau.")
}

#[server]
pub async fn quet_mo_form(mau: String, ma: String, form: String) -> Result<MoForm, ServerFnError> {
    let me = nguoi_quet().await?;
    let pool = crate::server::db::pool();
    let m = crate::server::ma_qr::form_gui::mo(pool, me.as_ref(), &mau, &ma, &form).await.map_err(loi_db)?;
    // Đọc nguồn ngay từ bây giờ, lúc trang gọi `quet_du_lieu_form` thì đã có hoặc gần xong
    if m.o.iter().any(|o| o.cho) {
        tokio::spawn(async move {
            if let Err(e) = crate::server::ma_qr::form_gui::du_lieu(pool, me.as_ref(), &mau, &ma, &form).await {
                tracing::warn!("đọc trước nguồn của form mã QR: {e}");
            }
        });
    }
    Ok(m)
}

/// Dữ liệu của các ô còn `cho` khi mở form.
#[server]
pub async fn quet_du_lieu_form(mau: String, ma: String, form: String) -> Result<Vec<OMo>, ServerFnError> {
    let me = nguoi_quet().await?;
    crate::server::ma_qr::form_gui::du_lieu(crate::server::db::pool(), me.as_ref(), &mau, &ma, &form).await.map_err(loi_db)
}

#[server(input = server_fn::codec::Json)]
pub async fn quet_gui_form(mau: String, ma: String, form: String, lan: String, gia_tri: BTreeMap<String, String>) -> Result<KetGui, ServerFnError> {
    use crate::server::ma_qr::form_gui::{gui, Gui};
    let me = nguoi_quet().await?;
    let ip = crate::api::auth::request_ip().await;
    let pool = crate::server::db::pool();
    let k = gui(pool, me.as_ref(), &Gui { mau: &mau, ma: &ma, form: &form, lan: &lan, gia_tri: &gia_tri, ip: &ip }).await.map_err(loi_db)?;
    if k.cho_ghi {
        crate::server::ma_qr::form_ghi::sau_khi_gui(pool);
    }
    Ok(k)
}
