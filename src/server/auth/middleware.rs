use axum::extract::Request;
use axum::middleware::Next;
use axum::http::{header, StatusCode};
use axum::response::{Html, IntoResponse, Redirect, Response};

use super::{http, session};
use crate::server::db;

/// Trang báo khi chưa hỏi được database; tự mở lại sau 5 giây.
const TAM_NGHI: &str = "<!DOCTYPE html><html lang=\"vi\"><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width\">\
<meta http-equiv=\"refresh\" content=\"5\"><title>Đang kết nối lại</title></head>\
<body style=\"font-family:sans-serif;padding:3rem 1.5rem;text-align:center\"><p>Chưa kết nối được database. Trang tự mở lại sau 5 giây.</p></body></html>";

/// Zalo gọi vào đây, không có phiên đăng nhập: `server/zalo` (khối ứng dụng) tự kiểm mã bí mật.
pub const ZALO_WEBHOOK: &str = "/zalo/webhook";

fn is_public(path: &str) -> bool {
    path == "/login"
        || path == "/healthz"
        || path == crate::server::gui_drive::RIENG_TU
        || path == ZALO_WEBHOOK
        || path == "/favicon.ico"
        || path == "/logo"
        || path == "/bieu-tuong"
        || path == "/event-visual.css"
        || path == "/ho-so.css"
        || path.starts_with("/pkg/")
        || path.starts_with("/xem/")
        || path.starts_with("/api/")
}

/// Chưa đăng nhập vẫn đi tiếp: trang mở ra khi quét mã QR và chỗ nhận ảnh của form.
fn mo_khi_chua_dang_nhap(path: &str) -> bool {
    path == "/quet/anh" || path.strip_prefix("/q/").is_some_and(|m| !m.is_empty() && m.bytes().all(|b| b.is_ascii_alphanumeric()))
}

/// Yêu cầu này có tính là "đang dùng app" không: không tính file tĩnh và việc trang tự hỏi số thông báo khi để mở.
fn la_dang_dung(path: &str) -> bool {
    path.starts_with("/api/") && !path.starts_with("/api/bong_bong_so") || !is_public(path) && path != "/tien-do"
}

/// Như `chan`, thêm: phiên đang dùng thì tính lại 7 ngày và gửi lại cookie.
pub async fn require_login(request: Request, next: Next) -> Response {
    if request.uri().path() == "/tien-do" {
        if let Some(r) = crate::server::tien_do::tra_nhanh(request.uri().query().unwrap_or("")) {
            return r;
        }
    }
    let dung = la_dang_dung(request.uri().path()).then(|| http::session_token(request.headers())).flatten();
    let host = request.headers().get(header::HOST).and_then(|h| h.to_str().ok()).map(String::from);
    let moi = match &dung {
        Some(t) => session::gia_han(db::pool(), t).await,
        None => false,
    };
    let mut r = chan(request, next).await;
    // Đăng nhập, đăng xuất, đổi mật khẩu tự đặt cookie của mình: không ghi đè
    if let (true, Some(t), false) = (moi, dung, r.headers().contains_key(header::SET_COOKIE)) {
        if let Ok(v) = http::session_cookie(&t, host.as_deref()).parse() {
            r.headers_mut().insert(header::SET_COOKIE, v);
        }
    }
    r
}

/// Chặn mọi trang nếu chưa đăng nhập. Tài khoản còn mật khẩu tạm chỉ được vào /change-password.
async fn chan(mut request: Request, next: Next) -> Response {
    let path = request.uri().path().to_string();
    if is_public(&path) {
        return next.run(request).await;
    }

    let token = http::session_token(request.headers());
    let user = match token {
        Some(token) => match session::tra(db::pool(), &token).await {
            Ok(user) => user,
            Err(e) => {
                // Không đẩy ra trang đăng nhập: phiên vẫn còn, chỉ là chưa hỏi được database
                eprintln!("Lỗi kiểm tra phiên đăng nhập: {e}");
                return if path.starts_with("/api/") {
                    (StatusCode::SERVICE_UNAVAILABLE, "Không kiểm tra được phiên đăng nhập. Thử lại sau.").into_response()
                } else {
                    (StatusCode::SERVICE_UNAVAILABLE, Html(TAM_NGHI)).into_response()
                };
            }
        },
        None => None,
    };

    match user {
        // Quét mã QR, gửi ảnh của form: form tự tạo có thể không cần đăng nhập. Hàm phía sau tự kiểm, form cần đăng nhập thì
        // đưa sang trang đăng nhập rồi quay lại đúng mã
        None if mo_khi_chua_dang_nhap(&path) => next.run(request).await,
        None => match request.uri().path_and_query().and_then(|p| crate::browser::duong_quet(p.as_str())) {
            Some(p) => Redirect::to(&format!("/login?next={}", crate::api::export::urlencode(p))).into_response(),
            // Gửi ảnh, file: trả 401 để trang hiện ô đăng nhập lại; chuyển hướng thì trình duyệt tưởng đã gửi xong
            None if request.method() == axum::http::Method::POST => (StatusCode::UNAUTHORIZED, "Phiên đăng nhập đã hết hạn.").into_response(),
            None => Redirect::to("/login").into_response(),
        },
        Some(u) if u.must_change_password && path != "/change-password" => {
            Redirect::to("/change-password").into_response()
        }
        Some(u) => {
            request.extensions_mut().insert(session::RequestUser(u));
            next.run(request).await
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{is_public, la_dang_dung, mo_khi_chua_dang_nhap};

    #[test]
    fn chi_trang_quet_mo_khi_chua_dang_nhap() {
        for p in ["/q/K7M2QX", "/quet/anh"] {
            assert!(mo_khi_chua_dang_nhap(p), "{p}");
        }
        for p in ["/", "/q", "/q/", "/q/a/b", "/q/../settings", "/quet", "/quet/anh/1", "/tool/ma-qr", "/tool/ma-qr/anh-form/1"] {
            assert!(!mo_khi_chua_dang_nhap(p), "{p}");
        }
    }

    #[test]
    fn viec_nao_tinh_la_dang_dung() {
        for p in ["/", "/nang-luong/dien", "/api/bao_tri123", "/export/equipment"] {
            assert!(la_dang_dung(p), "{p}");
        }
        for p in ["/pkg/app.wasm", "/logo", "/bieu-tuong", "/healthz", "/login", "/api/bong_bong_so123", "/tien-do"] {
            assert!(!la_dang_dung(p), "{p}");
        }
    }

    #[test]
    fn only_login_assets_and_server_functions_are_public() {
        for path in [
            "/login",
            "/favicon.ico",
            "/logo",
            "/bieu-tuong",
            "/event-visual.css",
            "/ho-so.css",
            "/pkg/maintenance_dashboard.css",
            "/pkg/app.wasm",
            "/xem/xem.js",
            "/xem/pdfjs/pdf.worker.min.mjs",
            "/api/login12345",
            "/healthz",
            "/quyen-rieng-tu",
            "/zalo/webhook",
        ] {
            assert!(is_public(path), "{path} phải công khai");
        }
        for path in [
            "/",
            "/bao-tri/tong-quan",
            "/dashboard",
            "/equipment/A0001",
            "/export/equipment",
            "/import-export",
            "/settings",
            "/q/K7M2QX",
            "/mau-giao-dien",
            "/events",
            "/events/admin",
            "/events/123",
            "/ho-so",
            "/ho-so/8",
            "/ho-so/tep/ABCDEFGHIJ",
            "/ho-so/them",
            "/maintenance/annual",
            "/pkg",
            "/pkgx/a",
            "/loginx",
            "/login/extra",
            "/api",
            "/healthz/x",
            "/health",
        ] {
            assert!(!is_public(path), "{path} KHÔNG được công khai");
        }
    }
}