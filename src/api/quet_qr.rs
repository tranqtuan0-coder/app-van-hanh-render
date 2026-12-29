//! Trang mở ra khi quét mã QR (`/q/<mẫu>?m=<mã>`). Thuộc phần lõi: người quét không cần quyền Tool hỗ trợ.
use leptos::prelude::*;
use serde::{Deserialize, Serialize};

/// Form có sẵn gắn được vào mẫu QR: (khóa, tên, quyền của người quét phải có).
pub const FORM: [(&str, &str, &str); 2] = [("bao_sua", "Báo sửa chữa", "suachua.report"), ("bao_tri", "Ghi bảo trì", "maintenance.history_add")];

/// Người quét mở được form "Sửa chữa thiết bị" (đủ `QUYEN_SUA_TB`): là kỹ thuật thì thay cho "Báo sửa chữa".
pub const SUA_TB: &str = "sua_tb";
pub const QUYEN_SUA_TB: [&str; 2] = ["maintenance.repairs", "maintenance.repair_add"];

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Quet {
    /// Vì sao không mở được; rỗng = được
    pub loi: String,
    pub mau: String,
    pub ma: String,
    pub ten: String,
    /// (tên form, đường dẫn), chỉ các form người quét được dùng
    pub form: Vec<(String, String)>,
    /// (id, tên, không cần đăng nhập) các form tự tạo mở được
    pub tu_tao: Vec<(String, String, bool)>,
    pub da_dang_nhap: bool,
    /// Mã hoặc cả mẫu đang tắt
    pub tat: bool,
    /// Số form chỉ thấy sau khi đăng nhập
    pub can_dang_nhap: usize,
}

/// Trang đăng nhập, xong quay lại đúng mã.
pub fn dang_nhap(mau: &str, ma: &str) -> String {
    use crate::api::export::urlencode;
    format!("/login?next={}", urlencode(&format!("/q/{}?m={}", urlencode(mau), urlencode(ma))))
}

/// Người vừa quét mã: ghi lịch sử, trả các form được dùng. Chưa đăng nhập mà mẫu không có form nào mở cho người ngoài thì
/// sang trang đăng nhập, không trả gì về mã.
#[server]
pub async fn quet_qr(mau: String, ma: String) -> Result<Quet, ServerFnError> {
    let me = crate::api::auth::request_user().await?.filter(|u| !u.must_change_password);
    let mut duoc = Vec::new();
    if let Some(me) = &me {
        // Đọc quyền một lần cho mọi form
        let co = crate::api::auth::allowed_features(me).await.map_err(|e| {
            leptos::logging::error!("quét mã QR: {e}");
            ServerFnError::new("Không đọc được dữ liệu. Thử lại sau.")
        })?;
        let co = |quyen: &str| co.iter().any(|k| k == quyen);
        duoc.extend(FORM.iter().filter(|f| co(f.2)).map(|f| f.0));
        if QUYEN_SUA_TB.iter().all(|q| co(q)) {
            duoc.push(SUA_TB);
        }
    }
    let pool = crate::server::db::pool();
    let (k, lan) = crate::server::quet_qr::tim(pool, me.as_ref(), &mau, &ma, &duoc).await.map_err(|e| {
        leptos::logging::error!("quét mã QR: {e}");
        ServerFnError::new("Không đọc được dữ liệu. Thử lại sau.")
    })?;
    // Ghi lịch sử quét sau, người quét không phải chờ
    if let Some(l) = lan {
        tokio::spawn(async move {
            if let Err(e) = crate::server::quet_qr::ghi(pool, &l).await {
                tracing::error!("ghi lịch sử quét mã QR: {e}");
            }
        });
    }
    if me.is_none() && k.tu_tao.is_empty() && !k.tat {
        leptos_axum::redirect(&dang_nhap(&mau, &ma));
        return Ok(Quet { loi: "Cần đăng nhập để dùng mã này.".into(), ..Default::default() });
    }
    Ok(k)
}
