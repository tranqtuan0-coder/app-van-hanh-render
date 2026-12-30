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

/// `db::pool()` là của cả tiến trình, còn mỗi `#[tokio::test]` có một runtime riêng: kết nối của test trước chết theo runtime của nó. Các test
/// đụng `db::pool()` chạy chung runtime này.
fn chay(viec: impl std::future::Future<Output = ()>) {
    static RT: LazyLock<tokio::runtime::Runtime> = LazyLock::new(|| tokio::runtime::Runtime::new().unwrap());
    RT.block_on(viec)
}

async fn pool_chung(p: PgPool) -> PgPool {
    crate::server::db::init_pool(p);
    let p = crate::server::db::pool().clone();
    // Test của module khác có thể đã đặt pool trước: hỏi vài lượt để bỏ kết nối đã chết
    for _ in 0..12 {
        let _ = sqlx::query("SELECT 1").execute(&p).await;
    }
    p
}

async fn moi() -> Option<(PgPool, Uuid, Goi)> {
    let Ok(url) = std::env::var("TEST_DATABASE_URL") else {
        eprintln!("Bỏ qua: chưa đặt TEST_DATABASE_URL");
        return None;
    };
    let p = PgPool::connect(&url).await.unwrap();
    sqlx::raw_sql("DROP SCHEMA public CASCADE; CREATE SCHEMA public;").execute(&p).await.unwrap();
    crate::server::db::run_migrations(&p).await.unwrap();
    // Quyền của test trước còn nhớ trong tiến trình
    crate::server::apps::invalidate();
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
    Tin { zalo_id: ai.into(), ten: ten.into(), chat: format!("chat-{ai}"), nhom: false, chu: Some(chu.into()), ma_tin: String::new() }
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

#[test]
fn khong_du_quyen_thi_khong_tra_so_lieu() {
    chay(async {
        let Some((p, ai, g)) = moi().await else { return };
        crate::server::databases::group_migrations::run_bundled_on(&p, "vat_tu").await.unwrap();
        let p = pool_chung(p).await;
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
    });
}

#[test]
fn doc_tin_cua_zalo() {
    let m = json!({ "message_id": "m1", "text": " Tiệc hôm nay ", "from": { "id": "z1", "display_name": "An" }, "chat": { "id": "c1", "chat_type": "PRIVATE" } });
    let than = json!({ "event_name": "message.text.received", "message": m });
    let y = Tin { zalo_id: "z1".into(), ten: "An".into(), chat: "c1".into(), nhom: false, chu: Some(" Tiệc hôm nay ".into()), ma_tin: "m1".into() };
    assert_eq!(doc_tin(&than), Some(y.clone()));
    assert_eq!(doc_tin(&json!({ "ok": true, "result": than })), Some(y), "có bọc result hay không đều đọc được");
    let mut nhom = than.clone();
    nhom["message"]["chat"]["chat_type"] = "GROUP".into();
    assert!(doc_tin(&nhom).unwrap().nhom, "tin trong nhóm phải nhận ra là nhóm");
    let anh = json!({ "event_name": "message.image.received", "message": { "from": { "id": "z1" }, "chat": { "id": "c1" } } });
    assert_eq!(doc_tin(&anh).unwrap().chu, None);
    assert_eq!(doc_tin(&json!({ "event_name": "la" })), None);
}

fn bao_cao(noi_dung: &[&str], nguoi: &[&str]) -> crate::api::zalo::ZaloBaoCao {
    let s = |v: &[&str]| v.iter().map(|x| x.to_string()).collect();
    crate::api::zalo::ZaloBaoCao { ten: "Báo cáo sáng".into(), noi_dung: s(noi_dung), kieu: "ngay".into(), ngay: 1, gio: "07:00".into(), nguoi: s(nguoi), bat: true, ..Default::default() }
}

/// Bot đã gắn; "z1" = nhân viên (Người theo dõi), "z2" = admin gốc.
async fn co_nguoi() -> Option<(PgPool, Uuid, Uuid, Goi)> {
    let (p, ai, g) = moi().await?;
    crate::server::databases::group_migrations::run_bundled_on(&p, "vat_tu").await.unwrap();
    crate::server::databases::group_migrations::run_bundled_on(&p, "so_lieu_nang_luong").await.unwrap();
    let p = pool_chung(p).await;
    luu(&p, ai, TOKEN, "https://app.vi-du.vn").await.unwrap();
    let nv: Uuid = sqlx::query_scalar("INSERT INTO users (username, full_name, password_hash, role) VALUES ('nhanvien', 'Nhân Viên', 'x', 'VIEWER') RETURNING id").fetch_one(&p).await.unwrap();
    for (z, ten, u) in [("z1", "An", nv), ("z2", "Bình", ai)] {
        xu_ly(&p, tin(z, ten, "a")).await;
        them(&p, ai, z, u).await.unwrap();
    }
    g.lock().unwrap().clear();
    Some((p, ai, nv, g))
}

async fn den_gio(p: &PgPool, truoc: &str) {
    sqlx::query("UPDATE zalo_bao_cao SET ke_tiep = now() - $1::interval WHERE bat").bind(truoc).execute(p).await.unwrap();
}

#[test]
fn bao_cao_tu_gui_dung_mot_lan_moi_luot() {
    chay(async {
        let Some((p, ai, nv, g)) = co_nguoi().await else { return };
        bao_cao::luu(&p, ai, &bao_cao(&["nang_luong", "sap_het"], &["z1", "z2"])).await.unwrap();
        let c = xem(&p).await.unwrap().bao_cao;
        assert_eq!((c.len(), c[0].ten.as_str(), c[0].gio.as_str(), c[0].nguoi.len(), c[0].noi_dung.len()), (1, "Báo cáo sáng", "07:00", 2, 2));
        assert!(!c[0].lan_toi.is_empty() && c[0].gan_nhat.is_empty());

        bao_cao::tick(&p).await;
        assert!(da_gui(&g).is_empty(), "chưa tới giờ");
        assert!(bao_cao::secs_until_next(&p).await.unwrap() > 0.0);

        // App ngủ 3 ngày: gửi một tin cho mỗi người, ghi rõ gửi trễ; hai vòng lặp chạy cùng lúc cũng không gửi đôi
        den_gio(&p, "3 days").await;
        tokio::join!(bao_cao::tick(&p), bao_cao::tick(&p));
        let so = da_gui(&g);
        assert_eq!(so.len(), 2, "{so:?}");
        assert!(so.iter().any(|s| s.0 == "chat-z1") && so.iter().any(|s| s.0 == "chat-z2"));
        assert!(so.iter().all(|s| s.1.starts_with("Báo cáo sáng") && s.1.contains("Gửi trễ") && s.1.contains("Năng Lượng chưa có nguồn") && s.1.contains("vật tư")), "{so:?}");
        assert!(xem(&p).await.unwrap().bao_cao[0].gan_nhat.contains("Đã gửi 2 người."));
        bao_cao::tick(&p).await;
        assert_eq!(da_gui(&g).len(), 2, "lượt đã gửi thì thôi");

        // Đúng giờ thì không ghi gửi trễ; phần không có quyền thì không có trong tin; tài khoản khóa thì không gửi
        g.lock().unwrap().clear();
        crate::server::apps::set_roles(&p, ai, "vattu", &["ADMIN".to_string()]).await.unwrap();
        den_gio(&p, "5 seconds").await;
        bao_cao::tick(&p).await;
        let so = da_gui(&g);
        let cua = |z: &str| so.iter().find(|s| s.0 == z).unwrap().1.clone();
        assert!(!cua("chat-z1").contains("vật tư") && cua("chat-z1").contains("Năng Lượng") && cua("chat-z2").contains("vật tư"), "{so:?}");
        assert!(!cua("chat-z1").contains("Gửi trễ"));

        g.lock().unwrap().clear();
        sqlx::query("UPDATE users SET is_active = false WHERE id = $1").bind(nv).execute(&p).await.unwrap();
        den_gio(&p, "5 seconds").await;
        bao_cao::tick(&p).await;
        assert_eq!(da_gui(&g).len(), 1);
        assert!(xem(&p).await.unwrap().bao_cao[0].gan_nhat.contains("An: tài khoản không còn dùng được"));

        // Gỡ bot: giữ lịch, không gửi, không thức dậy liên tục
        den_gio(&p, "5 seconds").await;
        xoa(&p, ai).await.unwrap();
        assert_eq!(bao_cao::secs_until_next(&p).await, None);
    });
}

#[test]
fn bao_cao_luu_sua_tat_xoa() {
    chay(async {
        let Some((p, ai, _, g)) = co_nguoi().await else { return };
        let sai = |f: fn(&mut crate::api::zalo::ZaloBaoCao)| {
            let mut b = bao_cao(&["viec"], &["z1"]);
            f(&mut b);
            b
        };
        for b in [sai(|b| b.ten = " ".into()), sai(|b| b.noi_dung.clear()), sai(|b| b.noi_dung = vec!["la".into()]), sai(|b| b.nguoi.clear()), sai(|b| b.nguoi = vec!["khong-co".into()]), sai(|b| b.gio = "25:00".into()), sai(|b| b.kieu = "nam".into())] {
            assert!(bao_cao::luu(&p, ai, &b).await.is_err(), "{b:?}");
        }
        assert!(xem(&p).await.unwrap().bao_cao.is_empty(), "sai thì không lưu gì");

        let mut b = bao_cao(&["viec"], &["z1", "z2"]);
        bao_cao::luu(&p, ai, &b).await.unwrap();
        b = xem(&p).await.unwrap().bao_cao.remove(0);
        (b.kieu, b.thu, b.nguoi, b.bat) = ("tuan".into(), 4, vec!["z2".into()], false);
        bao_cao::luu(&p, ai, &b).await.unwrap();
        let c = xem(&p).await.unwrap().bao_cao;
        assert_eq!((c.len(), c[0].lich().as_str(), c[0].nguoi.clone(), c[0].bat, c[0].lan_toi.as_str()), (1, "Thứ sáu hằng tuần lúc 07:00", vec!["z2".to_string()], false, ""));
        assert_eq!(bao_cao::secs_until_next(&p).await, None, "đang tắt");

        // Bỏ người khỏi bot thì báo cáo thôi gửi cho người đó
        b.bat = true;
        bao_cao::luu(&p, ai, &b).await.unwrap();
        bo(&p, ai, "z2").await.unwrap();
        assert!(xem(&p).await.unwrap().bao_cao[0].nguoi.is_empty());
        den_gio(&p, "5 seconds").await;
        bao_cao::tick(&p).await;
        assert!(da_gui(&g).is_empty());

        bao_cao::xoa(&p, ai, b.id.parse().unwrap()).await.unwrap();
        assert!(xem(&p).await.unwrap().bao_cao.is_empty());
        let nk: Vec<String> = sqlx::query_scalar("SELECT summary FROM maintenance_history WHERE entity_type = 'zalo' AND summary LIKE '%báo cáo%' ORDER BY created_at").fetch_all(&p).await.unwrap();
        assert_eq!(nk.len(), 4, "tạo, sửa hai lần, xóa: {nk:?}");
    });
}

#[test]
fn bao_cao_xem_truoc_va_gui_thu() {
    chay(async {
        let Some((p, ai, _, g)) = co_nguoi().await else { return };
        let u = users::theo_id(&p, ai).await.unwrap().unwrap();
        let b = bao_cao(&["nang_luong"], &[]);
        let t = bao_cao::thu(&p, &u, &b, false).await.unwrap();
        assert!(t.len() == 1 && t[0].starts_with("Báo cáo sáng"), "{t:?}");
        assert!(da_gui(&g).is_empty(), "xem trước thì không gửi");
        bao_cao::thu(&p, &u, &b, true).await.unwrap();
        assert_eq!(da_gui(&g), [("chat-z2".to_string(), t[0].clone())], "chỉ gửi cho người bấm");
        assert!(xem(&p).await.unwrap().bao_cao.is_empty(), "thử thì không lưu");
        bo(&p, ai, "z2").await.unwrap();
        assert!(bao_cao::thu(&p, &u, &b, true).await.unwrap_err().contains("nhắn"), "chưa có mình trong bot");
    });
}

fn tin_nhom(ai: &str, chu: &str) -> Tin {
    Tin { chat: "nhom-kt".into(), nhom: true, ..tin(ai, "Ai đó", chu) }
}

#[test]
fn nhom_chi_nguoi_duoc_chi_dinh_goi_bot() {
    chay(async {
        let Some((p, ai, nv, g)) = co_nguoi().await else { return };
        // Nhóm lạ: chỉ báo mã, một lần; ai gọi thì ghi vào danh sách của nhóm, không cần nhắn riêng
        xu_ly(&p, tin_nhom("z9", "@Bot Thử vật tư sắp hết")).await;
        xu_ly(&p, tin_nhom("z2", "@Bot Thử vật tư sắp hết")).await;
        let mut n = xem(&p).await.unwrap().nhom;
        let so = da_gui(&g);
        assert_eq!((n.len(), so.len(), xem(&p).await.unwrap().nguoi.len()), (1, 1, 2), "{so:?}");
        assert!(!n[0].duyet && so[0].0 == "nhom-kt" && so[0].1.contains(&n[0].ma));
        assert!(n[0].goi.len() == 2 && n[0].goi.iter().all(|x| x.ten == "Ai đó" && x.user_id.is_empty()));

        let mut n = n.remove(0);
        assert!(nhom::luu(&p, ai, &n).await.is_err(), "phải đặt tên nhóm");
        n.ten = "Tổ Kỹ thuật".into();
        let dat = |n: &mut crate::api::zalo::ZaloNhom, u: &str| n.goi.iter_mut().find(|x| x.zalo_id == "z9").unwrap().user_id = u.into();
        dat(&mut n, "khong-dung");
        assert!(nhom::luu(&p, ai, &n).await.is_err());
        dat(&mut n, &nv.to_string());
        nhom::luu(&p, ai, &n).await.unwrap();
        let c = xem(&p).await.unwrap().nhom;
        assert!(c.len() == 1 && c[0].duyet && c[0].ten == "Tổ Kỹ thuật");
        assert_eq!(c[0].goi.iter().map(|x| (x.zalo_id.as_str(), x.tai_khoan.as_str())).collect::<Vec<_>>(), [("z2", ""), ("z9", "Nhân Viên")], "chờ cho phép đứng trước");
        assert_eq!(da_gui(&g).last().unwrap().0, "nhom-kt", "báo trong nhóm là đã thêm");

        // Người được cho phép gọi thì trả lời vào nhóm; người khác, kể cả admin gốc và người mới, thì im
        g.lock().unwrap().clear();
        xu_ly(&p, tin_nhom("z9", "@Bot Thử vật tư sắp hết")).await;
        let so = da_gui(&g);
        assert!(so.len() == 1 && so[0].0 == "nhom-kt" && so[0].1.contains("vật tư"), "{so:?}");
        for z in ["z2", "z8"] {
            xu_ly(&p, tin_nhom(z, "@Bot Thử vật tư sắp hết")).await;
        }
        assert_eq!(da_gui(&g).len(), 1);
        assert!(xem(&p).await.unwrap().nhom[0].goi.iter().any(|x| x.zalo_id == "z8"), "người mới hiện ở danh sách chờ");
        // Lưu danh sách cũ (chưa có z8) không làm mất z8
        nhom::luu(&p, ai, &n).await.unwrap();
        assert_eq!(xem(&p).await.unwrap().nhom[0].goi.len(), 3);

        // Được gọi trong nhóm không có nghĩa là hỏi riêng được
        xu_ly(&p, tin("z9", "Ai đó", "vật tư sắp hết")).await;
        assert!(da_gui(&g).last().unwrap().1.contains("chưa được thêm"));

        // Vẫn theo quyền của tài khoản
        crate::server::apps::set_roles(&p, ai, "vattu", &["ADMIN".to_string()]).await.unwrap();
        xu_ly(&p, tin_nhom("z9", "@Bot Thử vật tư sắp hết")).await;
        assert!(da_gui(&g).last().unwrap().1.contains("chưa có quyền"));

        // Tài khoản khóa, hoặc thôi cho phép: im. Không cho phép bằng tài khoản đã khóa
        let so = da_gui(&g).len();
        sqlx::query("UPDATE users SET is_active = false WHERE id = $1").bind(nv).execute(&p).await.unwrap();
        xu_ly(&p, tin_nhom("z9", "@Bot Thử trợ giúp")).await;
        dat(&mut n, "");
        nhom::luu(&p, ai, &n).await.unwrap();
        dat(&mut n, &nv.to_string());
        assert!(nhom::luu(&p, ai, &n).await.is_err());
        sqlx::query("UPDATE users SET is_active = true WHERE id = $1").bind(nv).execute(&p).await.unwrap();
        xu_ly(&p, tin_nhom("z9", "@Bot Thử trợ giúp")).await;
        assert_eq!(da_gui(&g).len(), so);

        nhom::bo(&p, ai, "nhom-kt").await.unwrap();
        assert!(xem(&p).await.unwrap().nhom.is_empty());
    });
}

#[test]
fn bao_cao_gui_vao_nhom() {
    chay(async {
        let Some((p, ai, _, g)) = co_nguoi().await else { return };
        xu_ly(&p, tin_nhom("z9", "@Bot Thử")).await;
        let mut b = bao_cao(&["nang_luong", "sap_het"], &["z1"]);
        b.nhom = vec!["nhom-kt".into()];
        b.nguoi.clear();
        assert!(bao_cao::luu(&p, ai, &b).await.is_err(), "nhóm chưa được thêm thì không nhận báo cáo");
        let mut n = xem(&p).await.unwrap().nhom.remove(0);
        n.ten = "Tổ Kỹ thuật".into();
        nhom::luu(&p, ai, &n).await.unwrap();
        g.lock().unwrap().clear();

        b.nguoi = vec!["z1".into()];
        bao_cao::luu(&p, ai, &b).await.unwrap();
        assert_eq!(xem(&p).await.unwrap().bao_cao[0].nhom, ["nhom-kt"]);
        // Nhân viên không có quyền Vật tư, nhóm vẫn nhận đủ phần admin gốc đã chọn
        crate::server::apps::set_roles(&p, ai, "vattu", &["ADMIN".to_string()]).await.unwrap();
        den_gio(&p, "5 seconds").await;
        bao_cao::tick(&p).await;
        let so = da_gui(&g);
        let cua = |z: &str| so.iter().find(|s| s.0 == z).unwrap().1.clone();
        assert!(so.len() == 2 && cua("nhom-kt").contains("vật tư") && !cua("chat-z1").contains("vật tư"), "{so:?}");
        assert!(xem(&p).await.unwrap().bao_cao[0].gan_nhat.contains("Đã gửi 1 người, 1 nhóm"));

        // Admin đặt báo cáo bị khóa: không gửi vào nhóm, nêu lý do
        sqlx::query("UPDATE users SET is_active = false WHERE id = $1").bind(ai).execute(&p).await.unwrap();
        den_gio(&p, "5 seconds").await;
        bao_cao::tick(&p).await;
        assert_eq!(da_gui(&g).len(), 3);
        assert!(xem(&p).await.unwrap().bao_cao[0].gan_nhat.contains("Tổ Kỹ thuật:"));
    });
}
