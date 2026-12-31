//! Bot Zalo miễn phí trả lời số liệu của app (người dùng chốt 29/12/2026). Hỏi theo mẫu câu (`hoi.rs`), số lấy thẳng từ database (`tra_loi.rs`),
//! không dùng AI. Nằm ở khối ứng dụng vì cần số liệu của mọi thẻ.
//! - Admin gốc dán Bot Token một lần ở Cài đặt dữ liệu › Kết nối, mục G; app báo địa chỉ `POST /zalo/webhook` của mình cho Zalo.
//! - Ai nhắn lần đầu thì vào danh sách chờ, bot báo mã 4 số; admin gốc chọn tài khoản app cho người đó. Một lần, sau đó hỏi mãi.
//! - Mỗi câu hỏi xét lại tài khoản còn dùng được không và quyền xem hiện tại. Trong nhóm: `nhom.rs`.
//! Token nằm trong địa chỉ gọi Zalo: lỗi của reqwest phải bỏ địa chỉ trước khi ghi log.

mod bang;
pub mod bao_cao;
mod hoi;
pub mod nhom;
pub mod noi_dung;
#[cfg(test)]
mod pg_tests;
pub mod tra_loi;
pub mod tu_bao;

use std::collections::VecDeque;
use std::sync::{LazyLock, Mutex};
use std::time::Duration;

use axum::body::Bytes;
use axum::http::{HeaderMap, StatusCode};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use sqlx::types::Uuid;
use sqlx::PgPool;

use crate::api::zalo::{ZaloCaiDat, ZaloNguoi};
use crate::server::auth::{password::random_bytes, session::new_token, users};
use crate::server::db;

pub use crate::server::auth::middleware::ZALO_WEBHOOK as WEBHOOK;
/// Người lạ: nhớ tối đa bấy nhiêu người chờ, mỗi người được trả lời lại sau bấy nhiêu phút.
const CHO_TOI_DA: i64 = 100;
const TRA_LAI: i32 = 10;

fn loi_db(e: sqlx::Error) -> String {
    tracing::error!("zalo: {e}");
    "Lỗi hệ thống, vui lòng thử lại.".into()
}

// ---------------------------------------------------------------- gọi Zalo

/// Địa chỉ của Zalo; đổi được bằng `ZALO_API_BASE` CHỈ để kiểm thử với máy giả.
fn noi() -> String {
    std::env::var("ZALO_API_BASE").ok().filter(|s| !s.trim().is_empty()).unwrap_or_else(|| "https://bot-api.zaloplatforms.com".into())
}

async fn goi(token: &str, viec: &str, than: Value) -> Result<Value, String> {
    static MAY: LazyLock<Option<reqwest::Client>> =
        LazyLock::new(|| reqwest::Client::builder().redirect(reqwest::redirect::Policy::none()).timeout(Duration::from_secs(20)).build().ok());
    let may = MAY.as_ref().ok_or("Lỗi hệ thống, vui lòng thử lại.")?;
    let hong = |e: reqwest::Error| {
        tracing::warn!("zalo {viec}: {}", e.without_url());
        "Không gọi được Zalo. Thử lại sau ít phút.".to_string()
    };
    let r = may.post(format!("{}/bot{token}/{viec}", noi().trim_end_matches('/'))).json(&than).send().await.map_err(hong)?;
    let mut v: Value = r.json().await.map_err(hong)?;
    if v["ok"] == true {
        return Ok(v["result"].take());
    }
    let ly_do: String = v["description"].as_str().unwrap_or("không rõ lý do").chars().take(200).collect();
    tracing::warn!("zalo {viec}: {} {ly_do}", v["error_code"]);
    Err(format!("Zalo không nhận: {ly_do}"))
}

/// Lỗi đã ghi log trong `goi`.
async fn gui(token: &str, chat: &str, chu: &str) -> Result<(), String> {
    goi(token, "sendMessage", json!({ "chat_id": chat, "text": chu })).await.map(|_| ())
}

// ---------------------------------------------------------------- admin gốc

async fn ghi_nhat_ky(tx: &mut sqlx::PgConnection, ai: Uuid, viec: &str, cau: String) -> Result<(), String> {
    sqlx::query("INSERT INTO maintenance_history (user_id, entity_type, action, summary) VALUES ($1, 'zalo', $2, $3)")
        .bind(ai)
        .bind(viec)
        .bind(cau)
        .execute(tx)
        .await
        .map(|_| ())
        .map_err(loi_db)
}

async fn token_dang_dung(p: &PgPool) -> Result<Option<String>, String> {
    sqlx::query_scalar("SELECT token FROM zalo_bot").fetch_optional(p).await.map_err(loi_db)
}

pub async fn xem(p: &PgPool) -> Result<ZaloCaiDat, String> {
    type DongNguoi = (String, String, String, Option<Uuid>, Option<String>, Option<bool>);
    let bot = sqlx::query_as::<_, (String, String, String)>("SELECT ten, dia_chi, loi FROM zalo_bot").fetch_optional(p);
    let nguoi = sqlx::query_as::<_, DongNguoi>(
        "SELECT z.zalo_id, z.ten, z.ma, z.user_id, u.full_name, u.is_active AND u.deleted_at IS NULL FROM zalo_nguoi z LEFT JOIN users u ON u.id = z.user_id \
         ORDER BY z.user_id IS NOT NULL, z.luc DESC, z.zalo_id",
    )
    .fetch_all(p);
    let tai_khoan = sqlx::query_as::<_, (Uuid, String)>("SELECT id, full_name FROM users WHERE is_active AND deleted_at IS NULL ORDER BY full_name, id").fetch_all(p);
    let (bot, nguoi, tai_khoan, bao_cao, tu_bao, nhom, noi_dung, bang) = futures_util::try_join!(bot, nguoi, tai_khoan, bao_cao::doc(p), tu_bao::doc(p), nhom::doc(p), noi_dung::doc(p), bang::doc_ds(p)).map_err(loi_db)?;
    let co_bot = bot.is_some();
    let (ten, dia_chi, loi) = bot.unwrap_or_default();
    Ok(ZaloCaiDat {
        co_bot,
        ten,
        dia_chi,
        loi,
        nguoi: nguoi
            .into_iter()
            .map(|(zalo_id, ten, ma, u, tk, dung)| ZaloNguoi { zalo_id, ten, ma, user_id: u.map(|u| u.to_string()).unwrap_or_default(), tai_khoan: tk.unwrap_or_default(), khoa: dung == Some(false) })
            .collect(),
        tai_khoan: tai_khoan.into_iter().map(|(id, ten)| (id.to_string(), ten)).collect(),
        bao_cao,
        tu_bao,
        nhom,
        noi_dung,
        co: noi_dung::moi_noi_dung(&bang),
    })
}

/// Gắn bot (`token` rỗng = kiểm lại bot đang gắn): hỏi Zalo tên bot, rồi báo địa chỉ app. `goc` không phải https (máy local) thì chỉ
/// kiểm token, giữ nguyên địa chỉ đang báo, vì Zalo chỉ gửi tin tới địa chỉ https trên mạng.
pub async fn luu(p: &PgPool, ai: Uuid, token: &str, goc: &str) -> Result<(), String> {
    let cu: Option<(String, String, String)> = sqlx::query_as("SELECT token, bi_mat, dia_chi FROM zalo_bot").fetch_optional(p).await.map_err(loi_db)?;
    let token = match (token.trim(), &cu) {
        ("", None) => return Err("Dán Bot Token trước.".into()),
        ("", Some(c)) => c.0.clone(),
        (t, _) => t.to_string(),
    };
    if !(10..=300).contains(&token.len()) || !token.chars().all(|c| c.is_ascii_alphanumeric() || ":_-".contains(c)) {
        return Err("Bot Token không đúng dạng. Chép nguyên token Zalo gửi, không thừa chữ.".into());
    }
    let bot = goi(&token, "getMe", json!({})).await?;
    let ten = ["display_name", "account_name", "name"].iter().find_map(|k| bot[*k].as_str()).unwrap_or("Bot Zalo").chars().take(100).collect::<String>();
    // Cùng bot thì giữ mã bí mật và địa chỉ đang chạy
    let (bi_mat, mut dia_chi) = cu.as_ref().filter(|c| c.0 == token).map(|c| (c.1.clone(), c.2.clone())).unwrap_or_else(|| (new_token(), String::new()));
    let mut loi = String::new();
    if goc.starts_with("https://") {
        let moi = format!("{goc}{WEBHOOK}");
        match goi(&token, "setWebhook", json!({ "url": moi, "secret_token": bi_mat })).await {
            Ok(_) => dia_chi = moi,
            Err(e) => loi = e,
        }
    }
    let mut tx = p.begin().await.map_err(loi_db)?;
    sqlx::query(
        "INSERT INTO zalo_bot (token, bi_mat, ten, dia_chi, loi) VALUES ($1, $2, $3, $4, $5) ON CONFLICT (mot) DO UPDATE SET \
         token = EXCLUDED.token, bi_mat = EXCLUDED.bi_mat, ten = EXCLUDED.ten, dia_chi = EXCLUDED.dia_chi, loi = EXCLUDED.loi, luc = now()",
    )
    .bind(&token)
    .bind(&bi_mat)
    .bind(&ten)
    .bind(&dia_chi)
    .bind(&loi)
    .execute(&mut *tx)
    .await
    .map_err(loi_db)?;
    if cu.as_ref().is_none_or(|c| c.0 != token) {
        ghi_nhat_ky(&mut tx, ai, if cu.is_some() { "UPDATE" } else { "CREATE" }, format!("Gắn bot Zalo {ten}")).await?;
    }
    tx.commit().await.map_err(loi_db)?;
    if loi.is_empty() { Ok(()) } else { Err(loi) }
}

/// Gỡ bot: Zalo thôi gửi tin tới app, token bị xóa. Người đã thêm vẫn giữ để gắn lại bot khỏi thêm lại.
pub async fn xoa(p: &PgPool, ai: Uuid) -> Result<(), String> {
    let Some(token) = token_dang_dung(p).await? else { return Ok(()) };
    let _ = goi(&token, "deleteWebhook", json!({})).await;
    let mut tx = p.begin().await.map_err(loi_db)?;
    sqlx::query("DELETE FROM zalo_bot").execute(&mut *tx).await.map_err(loi_db)?;
    ghi_nhat_ky(&mut tx, ai, "DELETE", "Gỡ bot Zalo".into()).await?;
    tx.commit().await.map_err(loi_db)
}

pub async fn them(p: &PgPool, ai: Uuid, zalo_id: &str, user_id: Uuid) -> Result<(), String> {
    let u = users::theo_id(p, user_id).await.map_err(loi_db)?.ok_or("Tài khoản này không còn dùng được.")?;
    let mut tx = p.begin().await.map_err(loi_db)?;
    let (ten, chat): (String, String) = sqlx::query_as("UPDATE zalo_nguoi SET user_id = $2 WHERE zalo_id = $1 RETURNING ten, chat")
        .bind(zalo_id)
        .bind(user_id)
        .fetch_optional(&mut *tx)
        .await
        .map_err(loi_db)?
        .ok_or("Không thấy người này nữa. Tải lại danh sách.")?;
    ghi_nhat_ky(&mut tx, ai, "UPDATE", format!("Cho {ten} (Zalo) hỏi bot bằng tài khoản {}", u.full_name)).await?;
    tx.commit().await.map_err(loi_db)?;
    if let Some(t) = token_dang_dung(p).await? {
        let _ = gui(&t, &chat, &format!("Đã thêm bạn vào app với tài khoản {}. Gõ \"trợ giúp\" để xem các câu hỏi được.", u.full_name)).await;
    }
    Ok(())
}

pub async fn bo(p: &PgPool, ai: Uuid, zalo_id: &str) -> Result<(), String> {
    let mut tx = p.begin().await.map_err(loi_db)?;
    if let Some(ten) = sqlx::query_scalar::<_, String>("DELETE FROM zalo_nguoi WHERE zalo_id = $1 RETURNING ten").bind(zalo_id).fetch_optional(&mut *tx).await.map_err(loi_db)? {
        ghi_nhat_ky(&mut tx, ai, "DELETE", format!("Bỏ {ten} (Zalo) khỏi bot")).await?;
    }
    tx.commit().await.map_err(loi_db)
}

// ---------------------------------------------------------------- tin nhắn tới

#[derive(Clone, Debug, PartialEq)]
struct Tin {
    zalo_id: String,
    ten: String,
    chat: String,
    nhom: bool,
    /// `None` = ảnh, nhãn dán...
    chu: Option<String>,
    ma_tin: String,
}

/// `None` = không phải tin nhắn của một người.
fn doc_tin(v: &Value) -> Option<Tin> {
    let v = if v["event_name"].is_string() { v } else { &v["result"] };
    let m = &v["message"];
    let chu = |v: &Value, dai: usize| v.as_str().map(|s| s.chars().take(dai).collect::<String>()).filter(|s| !s.is_empty());
    if !v["event_name"].as_str()?.starts_with("message.") {
        return None;
    }
    let ai = &m["from"];
    Some(Tin {
        zalo_id: chu(&ai["id"], 100)?,
        ten: chu(&ai["display_name"], 100).or_else(|| chu(&ai["name"], 100)).unwrap_or_default(),
        chat: chu(&m["chat"]["id"], 100)?,
        nhom: m["chat"]["chat_type"].as_str().is_some_and(|t| t.eq_ignore_ascii_case("group")),
        chu: chu(&m["text"], 300),
        ma_tin: chu(&m["message_id"], 100).unwrap_or_default(),
    })
}

/// Zalo gửi kèm mã bí mật app đã đưa lúc báo địa chỉ; sai mã là người khác giả Zalo.
async fn kiem_ma(p: &PgPool, h: &HeaderMap) -> StatusCode {
    let Some(gui_toi) = h.get("x-bot-api-secret-token").filter(|v| v.len() <= 256) else { return StatusCode::UNAUTHORIZED };
    match sqlx::query_scalar::<_, String>("SELECT bi_mat FROM zalo_bot").fetch_optional(p).await {
        // So bản băm để thời gian so không lộ mã
        Ok(Some(m)) if Sha256::digest(m.as_bytes()) == Sha256::digest(gui_toi.as_bytes()) => StatusCode::OK,
        Ok(_) => StatusCode::UNAUTHORIZED,
        Err(e) => {
            loi_db(e);
            StatusCode::SERVICE_UNAVAILABLE
        }
    }
}

/// Zalo gửi lại tin đã nhận (mạng chậm) thì chỉ trả lời một lần.
fn da_nhan(ma: &str) -> bool {
    static GAN_DAY: Mutex<VecDeque<String>> = Mutex::new(VecDeque::new());
    if ma.is_empty() {
        return false;
    }
    let mut g = GAN_DAY.lock().unwrap_or_else(|e| e.into_inner());
    if g.iter().any(|m| m == ma) {
        return true;
    }
    if g.len() >= 300 {
        g.pop_front();
    }
    g.push_back(ma.into());
    false
}

/// `POST /zalo/webhook`: trả lời Zalo ngay, tìm số liệu và nhắn lại ở việc nền.
pub async fn webhook(h: HeaderMap, than: Bytes) -> StatusCode {
    let p = db::pool();
    let ma = kiem_ma(p, &h).await;
    if ma != StatusCode::OK {
        return ma;
    }
    if let Some(t) = serde_json::from_slice::<Value>(&than).ok().as_ref().and_then(doc_tin) {
        if !da_nhan(&t.ma_tin) {
            tokio::spawn(async move { xu_ly(p, t).await });
        }
    }
    StatusCode::OK
}

async fn xu_ly(p: &PgPool, t: Tin) {
    match cau_tra_loi(p, &t).await {
        Ok(Some((token, chu))) => {
            for c in &chu {
                if gui(&token, &t.chat, c).await.is_err() {
                    break;
                }
            }
        }
        Ok(None) => {}
        Err(e) => {
            loi_db(e);
        }
    }
}

fn ma_moi() -> String {
    format!("{:04}", u32::from_le_bytes(random_bytes()) % 10_000)
}

async fn cau_tra_loi(p: &PgPool, t: &Tin) -> Result<Option<(String, Vec<String>)>, sqlx::Error> {
    if t.nhom {
        let Some((token, ten)) = sqlx::query_as::<_, (String, String)>("SELECT token, ten FROM zalo_bot").fetch_optional(p).await? else { return Ok(None) };
        return Ok(nhom::cau_tra_loi(p, t, &ten).await?.map(|c| (token, c)));
    }
    let (bot, nguoi) = futures_util::try_join!(
        sqlx::query_scalar::<_, String>("SELECT token FROM zalo_bot").fetch_optional(p),
        sqlx::query_scalar::<_, Option<Uuid>>("SELECT user_id FROM zalo_nguoi WHERE zalo_id = $1").bind(&t.zalo_id).fetch_optional(p),
    )?;
    let Some(token) = bot else { return Ok(None) };
    let Some(user_id) = nguoi.flatten() else {
        // Người chờ đã đầy thì thôi nhận người mới; mỗi người chỉ được trả lời lại sau `TRA_LAI` phút
        let ma: Option<String> = sqlx::query_scalar(
            "INSERT INTO zalo_nguoi (zalo_id, ten, ma, chat, tra_luc) SELECT $1, $2, $3, $6, now() \
             WHERE EXISTS (SELECT 1 FROM zalo_nguoi WHERE zalo_id = $1) OR (SELECT count(*) FROM zalo_nguoi WHERE user_id IS NULL) < $4 \
             ON CONFLICT (zalo_id) DO UPDATE SET ten = EXCLUDED.ten, chat = EXCLUDED.chat, tra_luc = now() \
             WHERE zalo_nguoi.tra_luc IS NULL OR zalo_nguoi.tra_luc < now() - make_interval(mins => $5) RETURNING ma",
        )
        .bind(&t.zalo_id)
        .bind(&t.ten)
        .bind(ma_moi())
        .bind(CHO_TOI_DA)
        .bind(TRA_LAI)
        .bind(&t.chat)
        .fetch_optional(p)
        .await?;
        return Ok(ma.map(|ma| (token, vec![format!("Bạn chưa được thêm vào app. Báo Admin mã {ma} để được thêm. Chỉ cần làm một lần.")])));
    };
    let Some(user) = users::theo_id(p, user_id).await? else {
        return Ok(Some((token, vec!["Tài khoản của bạn trong app không còn dùng được. Hỏi Admin.".into()])));
    };
    let chu = match &t.chu {
        Some(c) => tra_loi::tra_loi(&user, c).await,
        None => vec!["Bot chỉ đọc được chữ. Gõ \"trợ giúp\" để xem các câu hỏi được.".into()],
    };
    Ok(Some((token, chu)))
}
