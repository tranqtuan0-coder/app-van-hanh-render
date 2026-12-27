//! Địa chỉ của app theo yêu cầu đang xử lý.

use axum::http::HeaderMap;

/// Địa chỉ app mà người đang dùng mở: ghi vào mã QR, báo Google chỗ trả về.
pub fn dia_chi(h: &HeaderMap) -> Option<String> {
    let lay = |k: &str| h.get(k).and_then(|v| v.to_str().ok()).map(|v| v.split(',').next().unwrap_or_default().trim().to_string()).filter(|v| !v.is_empty());
    let may = lay("x-forwarded-host").or_else(|| lay("host"))?;
    if may.len() > 200 || !may.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | ':')) {
        return None;
    }
    let giao = lay("x-forwarded-proto").filter(|p| p == "http" || p == "https").unwrap_or_else(|| if noi_bo(&may) { "http" } else { "https" }.into());
    Some(format!("{giao}://{may}"))
}

pub fn noi_bo(may: &str) -> bool {
    ["localhost", "127.", "192.168.", "10."].iter().any(|d| may.starts_with(d))
}
