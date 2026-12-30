//! Bot trong nhóm chat (người dùng chốt 30/12/2026): báo cáo gửi được vào nhóm; trong nhóm chỉ người admin gốc chỉ định gọi được bot,
//! người khác gọi thì bot im. Zalo chỉ gửi cho bot tin có nhắc tên bot hoặc trả lời tin của bot.

use sqlx::types::Uuid;
use sqlx::PgPool;

use super::{ghi_nhat_ky, gui, loi_db, ma_moi, token_dang_dung, tra_loi, Tin, CHO_TOI_DA, TRA_LAI};
use crate::api::zalo::ZaloNhom;
use crate::components::ui::text_fold::fold;
use crate::server::auth::users;

pub(super) async fn doc(p: &PgPool) -> Result<Vec<ZaloNhom>, sqlx::Error> {
    let ds: Vec<(String, String, String, bool, Vec<String>)> = sqlx::query_as(
        "SELECT n.chat, n.ten, n.ma, n.duyet, ARRAY(SELECT g.zalo_id FROM zalo_nhom_goi g WHERE g.chat = n.chat ORDER BY 1) FROM zalo_nhom n ORDER BY n.duyet, n.luc, n.chat",
    )
    .fetch_all(p)
    .await?;
    Ok(ds.into_iter().map(|(chat, ten, ma, duyet, goi)| ZaloNhom { chat, ten, ma, duyet, goi }).collect())
}

/// Thêm nhóm đang chờ, hoặc sửa tên và người được gọi bot.
pub async fn luu(p: &PgPool, ai: Uuid, n: &ZaloNhom) -> Result<(), String> {
    let ten = n.ten.split_whitespace().collect::<Vec<_>>().join(" ");
    if ten.is_empty() || ten.chars().count() > 100 {
        return Err("Đặt tên nhóm, tối đa 100 ký tự.".into());
    }
    let mut tx = p.begin().await.map_err(loi_db)?;
    let cu: bool = sqlx::query_scalar("SELECT duyet FROM zalo_nhom WHERE chat = $1 FOR UPDATE").bind(&n.chat).fetch_optional(&mut *tx).await.map_err(loi_db)?.ok_or("Không thấy nhóm này nữa. Tải lại danh sách.")?;
    sqlx::query("UPDATE zalo_nhom SET ten = $2, duyet = true WHERE chat = $1").bind(&n.chat).bind(&ten).execute(&mut *tx).await.map_err(loi_db)?;
    sqlx::query("DELETE FROM zalo_nhom_goi WHERE chat = $1").bind(&n.chat).execute(&mut *tx).await.map_err(loi_db)?;
    let goi = sqlx::query("INSERT INTO zalo_nhom_goi (chat, zalo_id) SELECT $1, zalo_id FROM zalo_nguoi WHERE user_id IS NOT NULL AND zalo_id = ANY($2)")
        .bind(&n.chat)
        .bind(&n.goi)
        .execute(&mut *tx)
        .await
        .map_err(loi_db)?
        .rows_affected();
    ghi_nhat_ky(&mut tx, ai, if cu { "UPDATE" } else { "CREATE" }, format!("{} nhóm Zalo {ten}, {goi} người được gọi bot", if cu { "Sửa" } else { "Thêm" })).await?;
    tx.commit().await.map_err(loi_db)?;
    if !cu {
        if let Some(t) = token_dang_dung(p).await? {
            let _ = gui(&t, &n.chat, "Nhóm đã được thêm vào app.").await;
        }
    }
    Ok(())
}

pub async fn bo(p: &PgPool, ai: Uuid, chat: &str) -> Result<(), String> {
    let mut tx = p.begin().await.map_err(loi_db)?;
    if let Some((ten, duyet)) = sqlx::query_as::<_, (String, bool)>("DELETE FROM zalo_nhom WHERE chat = $1 RETURNING ten, duyet").bind(chat).fetch_optional(&mut *tx).await.map_err(loi_db)? {
        if duyet {
            ghi_nhat_ky(&mut tx, ai, "DELETE", format!("Bỏ nhóm Zalo {ten} khỏi bot")).await?;
        }
    }
    tx.commit().await.map_err(loi_db)
}

/// Bỏ "@tên bot" trong tin nhóm.
fn bo_ten_bot(chu: &str, ten: &str) -> String {
    let tu: Vec<&str> = chu.split_whitespace().collect();
    let gon: Vec<String> = tu.iter().map(|t| fold(t)).collect();
    let bot: Vec<String> = format!("@{ten}").split_whitespace().map(fold).collect();
    if let Some(i) = (0..tu.len()).find(|i| gon[*i..].starts_with(&bot)) {
        return [&tu[..i], &tu[i + bot.len()..]].concat().join(" ");
    }
    // Zalo ghi tên bot khác tên app nhớ: chỉ biết chắc chữ đầu
    tu.iter().skip(usize::from(tu.first().is_some_and(|t| t.starts_with('@')))).copied().collect::<Vec<_>>().join(" ")
}

/// Câu trả lời vào nhóm; `None` = im.
pub(super) async fn cau_tra_loi(p: &PgPool, t: &Tin, ten_bot: &str) -> Result<Option<String>, sqlx::Error> {
    let duyet: Option<bool> = sqlx::query_scalar("SELECT duyet FROM zalo_nhom WHERE chat = $1").bind(&t.chat).fetch_optional(p).await?;
    if duyet != Some(true) {
        let ma: Option<String> = sqlx::query_scalar(
            "INSERT INTO zalo_nhom (chat, ma, tra_luc) SELECT $1, $2, now() \
             WHERE EXISTS (SELECT 1 FROM zalo_nhom WHERE chat = $1) OR (SELECT count(*) FROM zalo_nhom WHERE NOT duyet) < $3 \
             ON CONFLICT (chat) DO UPDATE SET tra_luc = now() \
             WHERE zalo_nhom.tra_luc IS NULL OR zalo_nhom.tra_luc < now() - make_interval(mins => $4) RETURNING ma",
        )
        .bind(&t.chat)
        .bind(ma_moi())
        .bind(CHO_TOI_DA)
        .bind(TRA_LAI)
        .fetch_optional(p)
        .await?;
        return Ok(ma.map(|ma| format!("Nhóm chưa được thêm vào app. Báo Admin mã {ma} để được thêm.")));
    }
    let nguoi: Option<Uuid> = sqlx::query_scalar("SELECT z.user_id FROM zalo_nhom_goi g JOIN zalo_nguoi z USING (zalo_id) WHERE g.chat = $1 AND g.zalo_id = $2 AND z.user_id IS NOT NULL")
        .bind(&t.chat)
        .bind(&t.zalo_id)
        .fetch_optional(p)
        .await?;
    let (Some(id), Some(chu)) = (nguoi, &t.chu) else { return Ok(None) };
    let Some(u) = users::theo_id(p, id).await? else { return Ok(None) };
    Ok(Some(tra_loi::tra_loi(&u, &bo_ten_bot(chu, ten_bot)).await))
}

#[cfg(test)]
#[test]
fn bo_ten_bot_trong_tin_nhom() {
    assert_eq!(bo_ten_bot("@Bot Thử tồn bóng đèn", "Bot Thử"), "tồn bóng đèn");
    assert_eq!(bo_ten_bot("tồn bóng đèn @bot thử", "Bot Thử"), "tồn bóng đèn");
    assert_eq!(bo_ten_bot("@Bot Thử", "Bot Thử"), "");
    assert_eq!(bo_ten_bot("@TenKhac tiệc hôm nay", "Bot Thử"), "tiệc hôm nay", "Zalo ghi tên bot khác tên app đang nhớ");
    assert_eq!(bo_ten_bot("tồn bóng đèn", "Bot Thử"), "tồn bóng đèn");
}
