//! Bot trong nhóm chat (người dùng chốt 30/12/2026): báo cáo gửi được vào nhóm; trong nhóm chỉ người admin gốc cho phép gọi được bot,
//! người khác gọi thì bot im. Ai gọi bot thì hiện ở danh sách của nhóm để admin gốc cho phép hoặc không, không phải nhắn riêng trước. Zalo chỉ gửi cho bot tin có nhắc tên bot hoặc trả lời tin của bot.

use sqlx::types::Uuid;
use sqlx::PgPool;

use super::{ghi_nhat_ky, gui, loi_db, ma_moi, token_dang_dung, tra_loi, Tin, CHO_TOI_DA, TRA_LAI};
use crate::api::zalo::{ZaloNhom, ZaloNhomGoi};
use crate::components::ui::text_fold::fold;
use crate::server::auth::users;

pub(super) async fn doc(p: &PgPool) -> Result<Vec<ZaloNhom>, sqlx::Error> {
    let nhom = sqlx::query_as::<_, (String, String, String, bool)>("SELECT chat, ten, ma, duyet FROM zalo_nhom ORDER BY duyet, luc, chat").fetch_all(p);
    let goi = sqlx::query_as::<_, (String, String, String, bool)>(
        "SELECT chat, zalo_id, ten, user_id IS NOT NULL FROM zalo_nhom_goi ORDER BY user_id IS NOT NULL, luc, zalo_id",
    )
    .fetch_all(p);
    let (nhom, goi) = futures_util::try_join!(nhom, goi)?;
    Ok(nhom
        .into_iter()
        .map(|(chat, ten, ma, duyet)| ZaloNhom {
            goi: goi
                .iter()
                .filter(|g| g.0 == chat)
                .map(|g| ZaloNhomGoi { zalo_id: g.1.clone(), ten: g.2.clone(), cho: g.3 })
                .collect(),
            chat,
            ten,
            ma,
            duyet,
        })
        .collect())
}

/// Thêm nhóm đang chờ, hoặc sửa tên và người được gọi bot. Người dùng 31/12/2026: "1 là cho phép gọi, 2 là không. sao lại có tên tài khoản
/// ở đây": cả nhóm cùng thấy câu trả lời nên không chọn tài khoản từng người, bot trả lời theo quyền của admin gốc cho phép (như báo cáo). Người gọi bot sau lúc mở form không có trong `n.goi` thì giữ nguyên.
pub async fn luu(p: &PgPool, ai: Uuid, n: &ZaloNhom) -> Result<(), String> {
    let ten = n.ten.split_whitespace().collect::<Vec<_>>().join(" ");
    if ten.is_empty() || ten.chars().count() > 100 {
        return Err("Đặt tên nhóm, tối đa 100 ký tự.".into());
    }
    let (zalo, cho): (Vec<String>, Vec<bool>) = n.goi.iter().map(|g| (g.zalo_id.clone(), g.cho)).unzip();
    let mut tx = p.begin().await.map_err(loi_db)?;
    let cu: bool = sqlx::query_scalar("SELECT duyet FROM zalo_nhom WHERE chat = $1 FOR UPDATE").bind(&n.chat).fetch_optional(&mut *tx).await.map_err(loi_db)?.ok_or("Không thấy nhóm này nữa. Tải lại danh sách.")?;
    sqlx::query("UPDATE zalo_nhom SET ten = $2, duyet = true WHERE chat = $1").bind(&n.chat).bind(&ten).execute(&mut *tx).await.map_err(loi_db)?;
    sqlx::query("UPDATE zalo_nhom_goi g SET user_id = CASE WHEN x.cho THEN $4 END FROM unnest($2::text[], $3::bool[]) x(z, cho) WHERE g.chat = $1 AND g.zalo_id = x.z")
        .bind(&n.chat)
        .bind(&zalo)
        .bind(&cho)
        .bind(ai)
        .execute(&mut *tx)
        .await
        .map_err(loi_db)?;
    let goi: i64 = sqlx::query_scalar("SELECT count(*) FROM zalo_nhom_goi WHERE chat = $1 AND user_id IS NOT NULL").bind(&n.chat).fetch_one(&mut *tx).await.map_err(loi_db)?;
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

/// Ghi người vừa gọi bot vào danh sách chờ cho phép của nhóm (nhóm chưa có dòng thì thôi).
async fn ghi_nguoi_goi(p: &PgPool, t: &Tin) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO zalo_nhom_goi (chat, zalo_id, ten) SELECT n.chat, $2, $3 FROM zalo_nhom n WHERE n.chat = $1 \
         AND (SELECT count(*) FROM zalo_nhom_goi WHERE chat = $1 AND user_id IS NULL) < $4 ON CONFLICT (chat, zalo_id) DO UPDATE SET ten = EXCLUDED.ten",
    )
    .bind(&t.chat)
    .bind(&t.zalo_id)
    .bind(&t.ten)
    .bind(CHO_TOI_DA)
    .execute(p)
    .await
    .map(|_| ())
}

/// Câu trả lời vào nhóm; `None` = im.
pub(super) async fn cau_tra_loi(p: &PgPool, t: &Tin, ten_bot: &str) -> Result<Option<Vec<String>>, sqlx::Error> {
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
        ghi_nguoi_goi(p, t).await?;
        return Ok(ma.map(|ma| vec![format!("Nhóm chưa được thêm vào app. Báo Admin mã {ma} để được thêm.")]));
    }
    let nguoi: Option<Uuid> = sqlx::query_scalar::<_, Option<Uuid>>("SELECT user_id FROM zalo_nhom_goi WHERE chat = $1 AND zalo_id = $2").bind(&t.chat).bind(&t.zalo_id).fetch_optional(p).await?.flatten();
    let Some(id) = nguoi else {
        ghi_nguoi_goi(p, t).await?;
        return Ok(None);
    };
    let Some(chu) = &t.chu else { return Ok(None) };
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
