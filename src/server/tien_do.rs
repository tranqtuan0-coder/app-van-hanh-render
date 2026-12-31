//! Tiến độ của việc chạy lâu (người dùng yêu cầu 26/12/2026). Trình duyệt gửi kèm tiêu đề `x-tien-do: <mã>` (`public/xem/tien-do.js`);
//! trong lúc yêu cầu đó chạy, code ở bất kỳ tầng nào gọi `bao("Đang ghi…", xong, tong)`, trình duyệt hỏi `GET /tien-do?ma=<mã>`.
//! Giữ trong bộ nhớ của máy chủ, yêu cầu xong là bỏ. Không có mã (việc chạy theo giờ, test) thì `bao` không làm gì.

use std::collections::HashMap;
use std::sync::{LazyLock, Mutex};

use axum::extract::{Query, Request};
use axum::http::{header, Method, StatusCode};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use axum::{Extension, Json};
use serde::{Deserialize, Serialize};

use crate::server::auth::{session::RequestUser, xem_thu};

const TOI_DA: usize = 2_000;

/// Một bước đang làm. `tong` = 0: chưa biết bao nhiêu, trình duyệt hiện số giây.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Buoc {
    pub chu: String,
    pub xong: usize,
    pub tong: usize,
}

/// `buoc` = `None`: yêu cầu đang chạy, chưa có bước nào để hiện. `duoc`: đã kiểm người hỏi là Admin.
#[derive(Default)]
struct Viec {
    buoc: Option<Buoc>,
    duoc: bool,
}

static KHO: LazyLock<Mutex<HashMap<String, Viec>>> = LazyLock::new(Default::default);

tokio::task_local! {
    static MA: String;
}

fn dat(ma: &str, chu: &str, xong: usize, tong: usize) {
    // Chỉ ghi vào yêu cầu còn mở: việc chạy tiếp sau khi trình duyệt đã ngắt thì không để lại gì
    if let Some(b) = KHO.lock().ok().as_mut().and_then(|k| k.get_mut(ma)) {
        b.buoc = Some(Buoc { chu: chu.to_string(), xong, tong });
    }
}

/// Ghi bước đang làm của yêu cầu này.
pub fn bao(chu: &str, xong: usize, tong: usize) {
    let _ = MA.try_with(|m| dat(m, chu, xong, tong));
}

/// Mã của yêu cầu đang chạy, để mang sang luồng khác (`spawn_blocking`) rồi gọi `trong`.
pub fn ma() -> Option<String> {
    MA.try_with(Clone::clone).ok()
}

pub fn trong<T>(ma: Option<String>, f: impl FnOnce() -> T) -> T {
    match ma {
        Some(m) => MA.sync_scope(m, f),
        None => f(),
    }
}

/// Bọc việc giao cho `tokio::spawn` để vẫn báo được tiến độ của yêu cầu đang chạy.
pub async fn mang<F: std::future::Future>(ma: Option<String>, f: F) -> F::Output {
    match ma {
        Some(m) => MA.scope(m, f).await,
        None => f.await,
    }
}

/// Yêu cầu xong, hoặc bị ngắt giữa chừng: bỏ dòng tiến độ.
struct Don(String);
impl Don {
    fn mo(m: &str) -> Option<Don> {
        let mut k = KHO.lock().ok()?;
        if k.len() >= TOI_DA || k.contains_key(m) {
            return None;
        }
        k.insert(m.to_string(), Viec::default());
        Some(Don(m.to_string()))
    }
}
impl Drop for Don {
    fn drop(&mut self) {
        if let Ok(mut k) = KHO.lock() {
            k.remove(&self.0);
        }
    }
}

/// Câu hiện trước khi code báo bước cụ thể. Hàm chỉ đọc, đăng nhập: `None` (không hiện).
fn cau_dau(path: &str) -> Option<&'static str> {
    let Some(rest) = path.strip_prefix("/api/") else { return Some("Đang lưu") };
    let ten = rest.rsplit('/').next().unwrap_or("").trim_end_matches(|c: char| c.is_ascii_digit());
    if !xem_thu::GHI.contains(&ten) {
        return None;
    }
    let co = |ds: &[&str]| ds.iter().any(|x| ten.contains(x));
    Some(if co(&["luu", "save", "add", "them", "create", "update", "ghi"]) {
        "Đang lưu"
    } else if co(&["dong_bo", "commit", "sync_app", "sync_sheet"]) {
        "Đang đồng bộ"
    } else if co(&["scan_mail", "refresh_mail"]) {
        "Đang quét mail"
    } else if co(&["xem", "preview", "doc_", "tabs", "nguon"]) {
        "Đang đọc dữ liệu"
    } else if co(&["kiem", "check", "test_"]) {
        "Đang kiểm tra"
    } else if co(&["xoa", "delete", "remove"]) {
        "Đang xóa"
    } else {
        "Đang thực hiện"
    })
}

fn ma_dung(s: &str) -> bool {
    s.len() == 32 && s.bytes().all(|b| b.is_ascii_hexdigit())
}

/// Lớp trong cùng, mọi yêu cầu đều qua đây.
pub async fn lop(request: Request, next: Next) -> Response {
    let ghi = la_ghi(request.method(), request.uri().path());
    let tra = lop_tien_do(request, next).await;
    if ghi {
        crate::server::sync_schedule::WAKE_BAO.notify_one();
    }
    tra
}

/// Yêu cầu có thể đã đổi dữ liệu của app.
fn la_ghi(cach: &Method, path: &str) -> bool {
    *cach == Method::POST && path != crate::server::auth::middleware::ZALO_WEBHOOK && cau_dau(path).is_some()
}

async fn lop_tien_do(request: Request, next: Next) -> Response {
    let m = request.headers().get("x-tien-do").and_then(|h| h.to_str().ok()).filter(|m| *request.method() == Method::POST && ma_dung(m)).map(String::from);
    let Some(m) = m else { return next.run(request).await };
    let Some(_don) = Don::mo(&m) else { return next.run(request).await };
    if let Some(c) = cau_dau(request.uri().path()) {
        dat(&m, c, 0, 0);
    }
    MA.scope(m, next.run(request)).await
}

#[derive(Deserialize)]
pub struct Hoi {
    ma: String,
}

/// `GET /tien-do?ma=`: bước đang làm, `null` = chưa có gì để hiện. Chỉ Admin xem (người dùng, 26/12/2026: "Hiện thanh chỉ admin
/// thôi"); vai trò khác nhận 403 và trình duyệt không hiện thanh.
///
/// Trình duyệt hỏi mỗi giây, đúng lúc máy chủ đang bận, nên chỉ kiểm phiên (tra database) một lần cho mỗi việc: mã là chuỗi ngẫu
/// nhiên 128 bit chỉ trang gửi yêu cầu biết. Xem `tra_nhanh`.
pub async fn xem(nguoi: Option<Extension<RequestUser>>, Query(h): Query<Hoi>) -> Response {
    if !nguoi.is_some_and(|Extension(RequestUser(u))| u.role.is_admin()) {
        return StatusCode::FORBIDDEN.into_response();
    }
    let b = KHO.lock().ok().and_then(|mut k| {
        k.get_mut(&h.ma).and_then(|v| {
            v.duoc = true;
            v.buoc.clone()
        })
    });
    tra(b)
}

fn tra(b: Option<Buoc>) -> Response {
    ([(header::CACHE_CONTROL, "no-store")], Json(b)).into_response()
}

/// Trả lời ngay trước lớp kiểm đăng nhập: chưa có bước nào để hiện, hoặc việc này đã kiểm người hỏi. `None` = phải kiểm.
pub fn tra_nhanh(query: &str) -> Option<Response> {
    let ma = query.strip_prefix("ma=")?;
    let k = KHO.lock().ok()?;
    match k.get(ma) {
        Some(Viec { buoc: Some(_), duoc: false }) => None,
        v => Some(tra(v.and_then(|v| v.buoc.clone()))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lay(m: &str) -> Option<Buoc> {
        KHO.lock().unwrap().get(m).and_then(|v| v.buoc.clone())
    }

    #[test]
    fn yeu_cau_nao_la_ghi() {
        assert!(la_ghi(&Method::POST, "/api/suachua_report123") && la_ghi(&Method::POST, "/sua-chua/anh"));
        assert!(!la_ghi(&Method::POST, "/api/zalo_xem123") && !la_ghi(&Method::GET, "/sua-chua/anh") && !la_ghi(&Method::POST, "/zalo/webhook"));
    }

    #[test]
    fn chi_kiem_phien_mot_lan() {
        let m = "c".repeat(32);
        let q = format!("ma={m}");
        let _don = Don::mo(&m).unwrap();
        assert!(tra_nhanh(&q).is_some(), "chưa có bước: trả rỗng, khỏi tra phiên");
        dat(&m, "Đang ghi", 1, 2);
        assert!(tra_nhanh(&q).is_none(), "có bước: phải kiểm là Admin");
        KHO.lock().unwrap().get_mut(&m).unwrap().duoc = true;
        assert!(tra_nhanh(&q).is_some(), "đã kiểm: khỏi tra lại");
    }

    #[tokio::test]
    async fn bao_dung_viec_xong_thi_bo() {
        let m = "a".repeat(32);
        bao("ngoài yêu cầu", 1, 2);
        {
let _don = Don::mo(&m).unwrap();
            assert!(Don::mo(&m).is_none(), "mã đang dùng");
            MA.scope(m.clone(), async {
                bao("Đang ghi", 3, 10);
                assert_eq!(lay(&m), Some(Buoc { chu: "Đang ghi".into(), xong: 3, tong: 10 }));
                let k = ma();
                tokio::task::spawn_blocking(move || trong(k, || bao("Đang soát", 1, 0))).await.unwrap();
                assert_eq!(lay(&m).unwrap().chu, "Đang soát");
                tokio::spawn(mang(ma(), async { bao("Đang gửi", 0, 0) })).await.unwrap();
                assert_eq!(lay(&m).unwrap().chu, "Đang gửi");
            })
            .await;
        }
        // Việc chạy tiếp sau khi yêu cầu đã đóng: không để lại dòng nào
        trong(Some(m.clone()), || bao("muộn", 1, 2));
        assert!(!KHO.lock().unwrap().contains_key(&m));
    }

    #[test]
    fn cau_theo_ten_ham() {
        for (p, r) in [
            ("/api/tool/tool_ca_ghi1234", Some("Đang lưu")),
            ("/api/tool_dlc_dong_bo99", Some("Đang đồng bộ")),
            ("/api/scan_mail1", Some("Đang quét mail")),
            ("/api/vattu_doc_sheet1", Some("Đang đọc dữ liệu")),
            ("/api/delete_account1", Some("Đang xóa")),
            ("/api/list_equipment1", None),
            ("/api/login1", None),
            ("/ho-so/them", Some("Đang lưu")),
        ] {
            assert_eq!(cau_dau(p), r, "{p}");
        }
        assert!(ma_dung(&"0f".repeat(16)) && !ma_dung("") && !ma_dung(&"z".repeat(32)));
    }
}
