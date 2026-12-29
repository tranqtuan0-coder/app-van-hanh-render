//! Test với Postgres thật (TEST_DATABASE_URL; database thử, bị xóa sạch) và máy Zalo giả.

use std::sync::{Arc, Mutex};

use axum::extract::{Path, State};
use axum::http::{HeaderMap, StatusCode};
use axum::Json;
use serde_json::{json, Value};
use sqlx::types::Uuid;
use sqlx::PgPool;

use super::*;

const TOKEN: &str = "123456789:Ma_Thu-abcdef";

type Goi = Arc<Mutex<Vec<(String, Value)>>>;

/// Máy Zalo giả: nhớ mọi lượt gọi; token khác `TOKEN` thì từ chối.
async fn zalo_gia() -> (String, Goi) {
    async fn nhan(State(g): State<Goi>, Path((bot, viec)): Path<(String, String)>, Json(b): Json<Value>) -> Json<Value> {
        if bot != format!("bot{TOKEN}") {
            return Json(json!({ "ok": false, "error_code": 401, "description": "Unauthorized" }));
        }
        g.lock().unwrap().push((viec.clone(), b));
        Json(json!({ "ok": true, "result": if viec == "getMe" { json!({ "id": "1", "account_name": "bot.thu", "display_name": "Bot Thử" }) } else { json!({}) } }))
    }
    let g = Goi::default();
    let r = axum::Router::new().route("/{bot}/{viec}", axum::routing::post(nhan)).with_state(g.clone());
    let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let dc = format!("http://{}", l.local_addr().unwrap());
    tokio::spawn(async move { axum::serve(l, r).await.unwrap() });
    (dc, g)
}

async fn moi() -> Option<(PgPool, Uuid, Goi)> {
    let Ok(url) = std::env::var("TEST_DATABASE_URL") else {
        eprintln!("Bỏ qua: chưa đặt TEST_DATABASE_URL");
        return None;
    };
    let p = PgPool::connect(&url).await.unwrap();
    sqlx::raw_sql("DROP SCHEMA public CASCADE; CREATE SCHEMA public;").execute(&p).await.unwrap();
    crate::server::db::run_migrations(&p).await.unwrap();
    let ai = sqlx::query_scalar("INSERT INTO users (username, full_name, password_hash, role) VALUES ('goc', 'Admin Gốc', 'x', 'ADMIN') RETURNING id").fetch_one(&p).await.unwrap();
    let (dc, g) = zalo_gia().await;
    std::env::set_var("ZALO_API_BASE", dc);
    Some((p, ai, g))
}

fn da_gui(g: &Goi) -> Vec<(String, String)> {
    let s = |v: &Value| v.as_str().unwrap_or_default().to_string();
    g.lock().unwrap().iter().filter(|x| x.0 == "sendMessage").map(|x| (s(&x.1["chat_id"]), s(&x.1["text"]))).collect()
}

fn tin(ai: &str, ten: &str, chu: &str) -> Tin {
    Tin { zalo_id: ai.into(), ten: ten.into(), chat: format!("chat-{ai}"), chu: Some(chu.into()), ma_tin: String::new() }
}

#[tokio::test]
async fn gan_bot_va_bao_dia_chi() {
    let Some((p, ai, g)) = moi().await else { return };
    assert!(luu(&p, ai, "sai:token0000", "https://app.vi-du.vn").await.unwrap_err().contains("Zalo không nhận"));
    assert!(luu(&p, ai, "../x", "https://app.vi-du.vn").await.unwrap_err().contains("không đúng dạng"));
    assert!(!xem(&p).await.unwrap().co_bot, "token sai thì không lưu");
    assert!(luu(&p, ai, "", "https://app.vi-du.vn").await.is_err(), "chưa có bot thì phải dán token");

    luu(&p, ai, TOKEN, "https://app.vi-du.vn").await.unwrap();
    let c = xem(&p).await.unwrap();
    assert!(c.co_bot && c.loi.is_empty());
    assert_eq!((c.ten.as_str(), c.dia_chi.as_str()), ("Bot Thử", "https://app.vi-du.vn/zalo/webhook"));
    let wh = g.lock().unwrap().iter().find(|x| x.0 == "setWebhook").unwrap().1.clone();
    assert_eq!(wh["url"], "https://app.vi-du.vn/zalo/webhook");
    let bi_mat = wh["secret_token"].as_str().unwrap().to_string();
    assert!(bi_mat.len() >= 32);
    assert!(!serde_json::to_string(&c).unwrap().contains(TOKEN) && !serde_json::to_string(&c).unwrap().contains(&bi_mat), "không trả bí mật ra ngoài");

    // Mở app ở máy local cùng database: kiểm được bot, không đụng địa chỉ đang chạy
    g.lock().unwrap().clear();
    luu(&p, ai, "", "http://localhost:3000").await.unwrap();
    assert!(!g.lock().unwrap().iter().any(|x| x.0 == "setWebhook"));
    assert_eq!(xem(&p).await.unwrap().dia_chi, "https://app.vi-du.vn/zalo/webhook");

    xoa(&p, ai).await.unwrap();
    assert!(!xem(&p).await.unwrap().co_bot);
    assert!(g.lock().unwrap().iter().any(|x| x.0 == "deleteWebhook"));
    let nk: Vec<String> = sqlx::query_scalar("SELECT summary FROM maintenance_history WHERE entity_type = 'zalo' ORDER BY created_at").fetch_all(&p).await.unwrap();
    assert_eq!(nk.len(), 2, "{nk:?}");
    assert!(!nk.concat().contains(TOKEN));
}

#[tokio::test]
async fn chi_nhan_tin_dung_ma_bi_mat() {
    let Some((p, ai, _)) = moi().await else { return };
    let h = |m: &str| {
        let mut h = HeaderMap::new();
        h.insert("x-bot-api-secret-token", m.parse().unwrap());
        h
    };
    assert_eq!(kiem_ma(&p, &h("gi-do")).await, StatusCode::UNAUTHORIZED, "chưa gắn bot");
    luu(&p, ai, TOKEN, "https://app.vi-du.vn").await.unwrap();
    let dung: String = sqlx::query_scalar("SELECT bi_mat FROM zalo_bot").fetch_one(&p).await.unwrap();
    assert_eq!(kiem_ma(&p, &HeaderMap::new()).await, StatusCode::UNAUTHORIZED);
    assert_eq!(kiem_ma(&p, &h("sai")).await, StatusCode::UNAUTHORIZED);
    assert_eq!(kiem_ma(&p, &h(&dung)).await, StatusCode::OK);
}

#[tokio::test]
async fn nguoi_la_cho_them_mot_lan_roi_hoi_mai() {
    let Some((p, ai, g)) = moi().await else { return };
    luu(&p, ai, TOKEN, "https://app.vi-du.vn").await.unwrap();
    let nv: Uuid = sqlx::query_scalar("INSERT INTO users (username, full_name, password_hash, role) VALUES ('nhanvien', 'Nhân Viên', 'x', 'VIEWER') RETURNING id").fetch_one(&p).await.unwrap();

    xu_ly(&p, tin("z1", "An", "tiệc hôm nay")).await;
    xu_ly(&p, tin("z1", "An", "tiệc hôm nay")).await;
    let c = xem(&p).await.unwrap();
    assert_eq!(c.nguoi.len(), 1);
    let (ma, so) = (c.nguoi[0].ma.clone(), da_gui(&g));
    assert_eq!(so.len(), 1, "người lạ nhắn dồn dập chỉ được trả lời một lần");
    assert!(so[0].0 == "chat-z1" && so[0].1.contains(&ma) && ma.len() == 4 && c.nguoi[0].user_id.is_empty());

    them(&p, ai, "z1", nv).await.unwrap();
    assert_eq!(xem(&p).await.unwrap().nguoi[0].tai_khoan, "Nhân Viên");
    let bao = da_gui(&g).pop().unwrap();
    assert!(bao.0 == "chat-z1" && bao.1.contains("Nhân Viên"), "báo đúng cuộc trò chuyện của người được thêm: {bao:?}");
    g.lock().unwrap().clear();
    for _ in 0..3 {
        xu_ly(&p, tin("z1", "An", "trợ giúp")).await;
    }
    let so = da_gui(&g);
    assert_eq!(so.len(), 3, "đã thêm thì hỏi bao nhiêu cũng trả lời, không phải thêm lại");
    assert!(so.iter().all(|s| s.1.contains("tiệc hôm nay") && !s.1.contains(&ma)));

    // Khóa tài khoản thì bot thôi trả lời số liệu
    sqlx::query("UPDATE users SET is_active = false WHERE id = $1").bind(nv).execute(&p).await.unwrap();
    xu_ly(&p, tin("z1", "An", "trợ giúp")).await;
    assert!(da_gui(&g).last().unwrap().1.contains("không còn dùng được"));
    assert!(them(&p, ai, "z1", nv).await.is_err(), "không thêm vào tài khoản đã khóa");

    bo(&p, ai, "z1").await.unwrap();
    assert!(xem(&p).await.unwrap().nguoi.is_empty());
}

#[tokio::test]
async fn khong_du_quyen_thi_khong_tra_so_lieu() {
    let Some((p, ai, g)) = moi().await else { return };
    crate::server::databases::group_migrations::run_bundled_on(&p, "vat_tu").await.unwrap();
    crate::server::db::init_pool(p.clone());
    let p = crate::server::db::pool().clone();
    luu(&p, ai, TOKEN, "https://app.vi-du.vn").await.unwrap();
    let nv: Uuid = sqlx::query_scalar("INSERT INTO users (username, full_name, password_hash, role) VALUES ('nhanvien', 'Nhân Viên', 'x', 'VIEWER') RETURNING id").fetch_one(&p).await.unwrap();
    xu_ly(&p, tin("z1", "An", "a")).await;
    them(&p, ai, "z1", nv).await.unwrap();
    xu_ly(&p, tin("z1", "An", "tồn bóng đèn")).await;
    assert!(da_gui(&g).last().unwrap().1.contains("Không tìm thấy"), "{:?}", da_gui(&g).last());
    if let Err(e) = crate::server::apps::set_roles(&p, ai, "vattu", &["ADMIN".to_string()]).await {
        panic!("{e:?}");
    }
    xu_ly(&p, tin("z1", "An", "tồn bóng đèn")).await;
    assert!(da_gui(&g).last().unwrap().1.contains("chưa có quyền"), "{:?}", da_gui(&g).last());
}

#[test]
fn doc_tin_cua_zalo() {
    let m = json!({ "message_id": "m1", "text": " Tiệc hôm nay ", "from": { "id": "z1", "display_name": "An" }, "chat": { "id": "c1", "chat_type": "PRIVATE" } });
    let than = json!({ "event_name": "message.text.received", "message": m });
    let y = Tin { zalo_id: "z1".into(), ten: "An".into(), chat: "c1".into(), chu: Some(" Tiệc hôm nay ".into()), ma_tin: "m1".into() };
    assert_eq!(doc_tin(&than), Some(y.clone()));
    assert_eq!(doc_tin(&json!({ "ok": true, "result": than })), Some(y), "có bọc result hay không đều đọc được");
    let mut nhom = than.clone();
    nhom["message"]["chat"]["chat_type"] = "GROUP".into();
    assert_eq!(doc_tin(&nhom), None, "nhóm có người lạ: không trả lời");
    let anh = json!({ "event_name": "message.image.received", "message": { "from": { "id": "z1" }, "chat": { "id": "c1" } } });
    assert_eq!(doc_tin(&anh).unwrap().chu, None);
    assert_eq!(doc_tin(&json!({ "event_name": "la" })), None);
}
