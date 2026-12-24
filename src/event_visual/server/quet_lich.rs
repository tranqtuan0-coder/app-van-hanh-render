//! Lịch tự quét mail phiếu BEO và kết quả lần quét gần nhất (bảng `mail_quet`, database chính).
//! Việc đọc mail vẫn ở `mail.rs`; ở đây chỉ gọi, ghi kết quả và tính giờ. Bộ lập lịch gọi `tick`.

use super::{internal, mail, mail_settings};
use crate::event_visual::api::{LanQuetMail, QuetMailView, ScanReport};
use leptos::prelude::ServerFnError;
use sqlx::types::Uuid;
use sqlx::PgPool;

/// Chu kỳ người dùng chọn được (phút): "Chỉ khi bấm" hoặc "Mỗi 15 phút" (QT11).
pub const CHU_KY: i32 = 15;
const TOI_DA_GHI_CHU: usize = 200;
/// Được tự quét: có chu kỳ, có cấu hình mail, và không phải đang chờ sửa mật khẩu (sửa cấu hình thì chạy lại).
const DUOC: &str = "q.phut IS NOT NULL AND s.kind = 'mail' AND NOT (q.sai_mk AND s.updated_at <= q.luc)";

/// Một lượt của bộ lập lịch: đến hạn thì quét ở việc nền riêng, không bắt các nguồn khác chờ.
pub async fn tick(pool: &PgPool) {
    if mail::dang_quet() {
        return;
    }
    match giu_luot(pool).await {
        Ok(true) => {
            tokio::spawn(async {
                match chay(String::new(), None, None).await {
                    Ok(r) => tracing::info!("tự quét mail: {} mail, {} phiếu mới, {} ghi đè", r.mails_found, r.inserted, r.updated),
                    Err(e) => tracing::warn!("tự quét mail: {}", cau_loi(&e)),
                }
                crate::server::sync_schedule::wake();
            });
        }
        Ok(false) => {}
        Err(e) => tracing::warn!("tự quét mail: không đọc được lịch: {e}"),
    }
}

/// Nhận lượt tự quét nếu đến hạn. Giữ 15 phút: máy chủ tắt giữa chừng thì hết giờ giữ sẽ quét lại.
pub(super) async fn giu_luot(pool: &PgPool) -> Result<bool, sqlx::Error> {
    let r = sqlx::query(&format!(
        "UPDATE mail_quet q SET giu_toi = now() + interval '15 minutes' FROM server_settings s \
         WHERE {DUOC} AND (q.luc IS NULL OR q.luc + make_interval(mins => q.phut) <= now()) \
           AND (q.giu_toi IS NULL OR q.giu_toi <= now())"
    ))
    .execute(pool)
    .await?;
    Ok(r.rows_affected() > 0)
}

/// Số giây tới lượt tự quét sau; `None` = không có lịch.
pub async fn secs_until_next(pool: &PgPool) -> Option<f64> {
    sqlx::query_scalar(&format!(
        "SELECT EXTRACT(EPOCH FROM GREATEST(COALESCE(q.luc + make_interval(mins => q.phut), now()), COALESCE(q.giu_toi, now())) - now())::float8 \
         FROM mail_quet q, server_settings s WHERE {DUOC}"
    ))
    .fetch_optional(pool)
    .await
    .ok()
    .flatten()
}

fn cau_loi(e: &ServerFnError) -> String {
    match e {
        ServerFnError::ServerError(m) => m.clone(),
        e => e.to_string(),
    }
}

/// Quét rồi ghi lại kết quả. `nguoi` = người bấm; `None` = lượt tự động.
pub async fn chay(since: String, recent_days: Option<i64>, nguoi: Option<String>) -> Result<ScanReport, ServerFnError> {
    let r = mail::scan(since, recent_days).await;
    ghi(&super::main_pool(), &r, nguoi).await;
    r
}

pub(super) async fn ghi(pool: &PgPool, r: &Result<ScanReport, ServerFnError>, nguoi: Option<String>) {
    let loi = r.as_ref().err().map(cau_loi).unwrap_or_default();
    let q = if loi == mail::CAU_BAN {
        // Không phải kết quả của lần quét nào. Lượt tự động thì để một phút sau thử lại.
        if nguoi.is_some() {
            return;
        }
        sqlx::query("UPDATE mail_quet SET giu_toi = now() + interval '1 minute'")
    } else {
        let ket_qua = r.as_ref().ok().map(|r| {
            let mut r = r.clone();
            let du = r.messages.len().saturating_sub(TOI_DA_GHI_CHU);
            r.messages.truncate(TOI_DA_GHI_CHU);
            if du > 0 {
                r.messages.push(format!("Còn {du} ghi chú nữa."));
            }
            serde_json::to_value(r).unwrap_or_default()
        });
        sqlx::query("UPDATE mail_quet SET luc = now(), tu_dong = $1, nguoi = $2, ket_qua = $3, loi = $4, sai_mk = $5, giu_toi = NULL")
            .bind(nguoi.is_none())
            .bind(nguoi.unwrap_or_default())
            .bind(ket_qua)
            .bind(loi.chars().take(500).collect::<String>())
            .bind(mail::la_sai_mat_khau(&loi))
    };
    if let Err(e) = q.execute(pool).await {
        tracing::error!("quét mail: không lưu được kết quả lần quét: {e}");
    }
}

/// "bep@vidu.vn" → "b•••@vidu.vn".
fn che(user: &str) -> String {
    let (ten, mien) = user.split_once('@').map(|(t, m)| (t, format!("@{m}"))).unwrap_or((user, String::new()));
    match ten.chars().next() {
        Some(c) => format!("{c}•••{mien}"),
        None => String::new(),
    }
}

pub async fn xem(pool: &PgPool) -> Result<QuetMailView, ServerFnError> {
    type Dong = (Option<i32>, Option<String>, bool, String, Option<serde_json::Value>, String, bool);
    let (phut, luc, tu_dong, nguoi, ket_qua, loi, sai_mk): Dong = sqlx::query_as(
        "SELECT phut, to_char(luc AT TIME ZONE 'Asia/Ho_Chi_Minh', 'DD/MM/YYYY HH24:MI'), tu_dong, nguoi, ket_qua, loi, \
                sai_mk AND NOT EXISTS (SELECT 1 FROM server_settings s WHERE s.kind = 'mail' AND s.updated_at > mail_quet.luc) \
         FROM mail_quet",
    )
    .fetch_one(pool)
    .await
    .map_err(internal)?;
    let cau_hinh = mail_settings::view(pool).await.map_err(internal)?;
    Ok(QuetMailView {
        phut,
        hop_thu: che(&cau_hinh.user),
        tien_to: cau_hinh.subject_prefix,
        ngung: phut.is_some() && sai_mk,
        lan: luc.map(|luc| LanQuetMail { luc, tu_dong, nguoi, ket_qua: ket_qua.and_then(|v| serde_json::from_value(v).ok()), loi }),
    })
}

pub async fn dat(pool: &PgPool, actor: Uuid, phut: Option<i32>) -> Result<(), ServerFnError> {
    if phut.is_some_and(|p| p != CHU_KY) {
        return Err(ServerFnError::new("Chu kỳ tự quét không hợp lệ."));
    }
    let mut tx = pool.begin().await.map_err(internal)?;
    let cu: Option<i32> = sqlx::query_scalar("SELECT phut FROM mail_quet FOR UPDATE").fetch_one(&mut *tx).await.map_err(internal)?;
    if cu == phut {
        return Ok(());
    }
    sqlx::query("UPDATE mail_quet SET phut = $1").bind(phut).execute(&mut *tx).await.map_err(internal)?;
    let cau = format!("Đặt tự quét mail: {}", crate::server::sync_schedule::describe(phut));
    mail_settings::audit(&mut tx, Some(actor), "UPDATE", cau, Some(serde_json::json!({ "phut": cu })), serde_json::json!({ "phut": phut }))
        .await
        .map_err(internal)?;
    tx.commit().await.map_err(internal)?;
    crate::server::sync_schedule::wake();
    Ok(())
}

#[cfg(test)]
mod tests {
    #[test]
    fn chi_dung_khi_sai_mat_khau() {
        use super::mail::la_sai_mat_khau as sai;
        assert!(sai("Đăng nhập mail thất bại (server trả lời: invalid password). Kiểm tra…"));
        assert!(!sai("Đăng nhập mail thất bại (server trả lời: [IN-USE] mailbox busy). Kiểm tra…"));
        assert!(!sai("Đăng nhập mail thất bại: hết thời gian chờ"));
        assert!(!sai("Không kết nối được mail server"));
    }

    #[test]
    fn che_ten_hop_thu() {
        assert_eq!(super::che("bep@vidu.vn"), "b•••@vidu.vn");
        assert_eq!(super::che("điện"), "đ•••");
        assert_eq!(super::che(""), "");
    }
}
