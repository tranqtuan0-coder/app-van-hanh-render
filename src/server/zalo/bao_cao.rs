//! Báo cáo bot tự gửi theo lịch (người dùng chốt 29/12/2026: tin chữ). Mỗi báo cáo giữ sẵn giờ gửi lần tới (`ke_tiep`); vòng lặp nền
//! giành lượt bằng cách dời `ke_tiep` sang lần sau rồi mới gửi, nên không gửi hai lần. App ngủ (Render miễn phí) qua nhiều lượt thì khi thức
//! dậy chỉ gửi một tin, ghi rõ giờ hẹn. Người nhận chỉ thấy phần họ có quyền xem trong app; nhóm nhận mọi phần
//! đã chọn (theo quyền của admin gốc lưu báo cáo sau cùng).

use std::collections::HashMap;

use chrono::{DateTime, Datelike, Duration, FixedOffset, TimeZone, Utc};
use sqlx::types::Uuid;
use sqlx::PgPool;

use super::{ghi_nhat_ky, gui, hoi, loi_db, token_dang_dung, tra_loi};
use crate::api::zalo::{ZaloBaoCao, NOI_DUNG};
use crate::components::ui::day::days_in_month;
use crate::nang_luong::api::KyTin;
use crate::server::auth::users::{self, AuthUser};

/// Gửi sau giờ hẹn quá bấy nhiêu phút thì ghi rõ là trễ.
const TRE: i64 = 10;
pub(super) const NHOM_THIEU_ADMIN: &str = "tài khoản admin đặt mục này không còn dùng được, mở mục này rồi Lưu lại";

fn vn() -> FixedOffset {
    FixedOffset::east_opt(7 * 3600).expect("UTC+7 hợp lệ")
}

pub(super) fn viet_gio(t: DateTime<Utc>) -> String {
    t.with_timezone(&vn()).format("%H:%M %d/%m/%Y").to_string()
}

fn ky_cua(kieu: &str) -> Option<KyTin> {
    match kieu {
        "ngay" => Some(KyTin::Ngay),
        "tuan" => Some(KyTin::Tuan),
        "thang" => Some(KyTin::Thang),
        _ => None,
    }
}

/// Lần gửi đầu tiên SAU `sau`.
fn ke_tiep(kieu: KyTin, thu: i16, ngay: i16, phut: i16, sau: DateTime<Utc>) -> DateTime<Utc> {
    let dau = sau.with_timezone(&vn()).date_naive();
    (0..=62)
        .map(|k| dau + Duration::days(k))
        .filter(|d| match kieu {
            KyTin::Ngay => true,
            KyTin::Tuan => d.weekday().num_days_from_monday() as i16 == thu,
            KyTin::Thang => d.day() == (ngay.max(1) as u32).min(days_in_month(d.year(), d.month())),
        })
        .filter_map(|d| vn().from_local_datetime(&(d.and_time(chrono::NaiveTime::MIN) + Duration::minutes(phut.into()))).single())
        .map(|t| t.with_timezone(&Utc))
        .find(|t| *t > sau)
        .unwrap_or(sau + Duration::days(1))
}

type Dong = (Uuid, String, Vec<String>, String, i16, i16, i16, bool, Option<DateTime<Utc>>, Option<DateTime<Utc>>, String, Vec<String>, Vec<String>);

pub(super) async fn doc(p: &PgPool) -> Result<Vec<ZaloBaoCao>, sqlx::Error> {
    let ds: Vec<Dong> = sqlx::query_as(
        "SELECT b.id, b.ten, b.noi_dung, b.kieu, b.thu, b.ngay, b.phut, b.bat, b.ke_tiep, b.gui_luc, b.ket_qua, \
         ARRAY(SELECT n.zalo_id FROM zalo_bao_cao_nguoi n WHERE n.bao_cao = b.id ORDER BY 1), ARRAY(SELECT n.chat FROM zalo_bao_cao_nhom n WHERE n.bao_cao = b.id ORDER BY 1) FROM zalo_bao_cao b ORDER BY b.tao_luc, b.id",
    )
    .fetch_all(p)
    .await?;
    Ok(ds
        .into_iter()
        .map(|(id, ten, noi_dung, kieu, thu, ngay, phut, bat, toi, gui, ket_qua, nguoi, nhom)| ZaloBaoCao {
            id: id.to_string(),
            ten,
            noi_dung,
            kieu,
            thu,
            ngay,
            gio: format!("{:02}:{:02}", phut / 60, phut % 60),
            nguoi,
            nhom,
            bat,
            lan_toi: toi.map(viet_gio).unwrap_or_default(),
            gan_nhat: gui.map(|g| format!("{}. {ket_qua}", viet_gio(g))).unwrap_or_default(),
        })
        .collect())
}

/// Tên đã gọn và các phần đã chọn, theo thứ tự `NOI_DUNG`.
fn kiem_noi_dung(bc: &ZaloBaoCao) -> Result<(String, Vec<String>, KyTin), String> {
    let ten = bc.ten.split_whitespace().collect::<Vec<_>>().join(" ");
    if ten.is_empty() || ten.chars().count() > 100 {
        return Err("Đặt tên báo cáo, tối đa 100 ký tự.".into());
    }
    if bc.noi_dung.is_empty() || bc.noi_dung.iter().any(|n| !NOI_DUNG.iter().any(|x| x.0 == n)) {
        return Err("Chọn ít nhất một nội dung.".into());
    }
    let phan = NOI_DUNG.iter().filter(|x| bc.noi_dung.iter().any(|n| n == x.0)).map(|x| x.0.to_string()).collect();
    Ok((ten, phan, ky_cua(&bc.kieu).ok_or("Chọn lịch gửi.")?))
}

pub async fn luu(p: &PgPool, ai: Uuid, bc: &ZaloBaoCao) -> Result<(), String> {
    let (ten, phan, ky) = kiem_noi_dung(bc)?;
    let phut = chrono::NaiveTime::parse_from_str(&bc.gio, "%H:%M").map(|t| (chrono::Timelike::num_seconds_from_midnight(&t) / 60) as i16).map_err(|_| "Chọn giờ gửi.")?;
    if !(0..=6).contains(&bc.thu) || !(1..=31).contains(&bc.ngay) {
        return Err("Chọn lịch gửi.".into());
    }
    if bc.bat && bc.nguoi.is_empty() && bc.nhom.is_empty() {
        return Err("Chọn ít nhất một người hoặc một nhóm nhận.".into());
    }
    let toi = bc.bat.then(|| ke_tiep(ky, bc.thu, bc.ngay, phut, Utc::now()));
    let cu: Option<Uuid> = if bc.id.is_empty() { None } else { Some(bc.id.parse().map_err(|_| "Yêu cầu không hợp lệ.")?) };
    let mut tx = p.begin().await.map_err(loi_db)?;
    let id: Option<Uuid> = sqlx::query_scalar(match cu {
        None => "INSERT INTO zalo_bao_cao (id, ten, noi_dung, kieu, thu, ngay, phut, bat, ke_tiep, nguoi_dat) VALUES (COALESCE($1, gen_random_uuid()), $2, $3, $4, $5, $6, $7, $8, $9, $10) RETURNING id",
        Some(_) => "UPDATE zalo_bao_cao SET ten = $2, noi_dung = $3, kieu = $4, thu = $5, ngay = $6, phut = $7, bat = $8, ke_tiep = $9, nguoi_dat = $10 WHERE id = $1 RETURNING id",
    })
    .bind(cu)
    .bind(&ten)
    .bind(phan)
    .bind(&bc.kieu)
    .bind(bc.thu)
    .bind(bc.ngay)
    .bind(phut)
    .bind(bc.bat)
    .bind(toi)
    .bind(ai)
    .fetch_optional(&mut *tx)
    .await
    .map_err(loi_db)?;
    let id = id.ok_or("Báo cáo này đã bị xóa. Tải lại trang.")?;
    sqlx::query("DELETE FROM zalo_bao_cao_nguoi WHERE bao_cao = $1").bind(id).execute(&mut *tx).await.map_err(loi_db)?;
    let them = sqlx::query("INSERT INTO zalo_bao_cao_nguoi (bao_cao, zalo_id) SELECT $1, zalo_id FROM zalo_nguoi WHERE user_id IS NOT NULL AND zalo_id = ANY($2)")
        .bind(id)
        .bind(&bc.nguoi)
        .execute(&mut *tx)
        .await
        .map_err(loi_db)?;
    sqlx::query("DELETE FROM zalo_bao_cao_nhom WHERE bao_cao = $1").bind(id).execute(&mut *tx).await.map_err(loi_db)?;
    let nhom = sqlx::query("INSERT INTO zalo_bao_cao_nhom (bao_cao, chat) SELECT $1, chat FROM zalo_nhom WHERE duyet AND chat = ANY($2)").bind(id).bind(&bc.nhom).execute(&mut *tx).await.map_err(loi_db)?;
    if bc.bat && them.rows_affected() + nhom.rows_affected() == 0 {
        return Err("Người nhận, nhóm nhận không còn trong bot. Tải lại trang rồi chọn lại.".into());
    }
    ghi_nhat_ky(&mut tx, ai, if cu.is_some() { "UPDATE" } else { "CREATE" }, format!("Đặt báo cáo Zalo tự gửi: {ten} ({})", if bc.bat { bc.lich() } else { "đang tắt".into() })).await?;
    tx.commit().await.map_err(loi_db)?;
    crate::server::sync_schedule::WAKE_ZALO.notify_one();
    Ok(())
}

pub async fn xoa(p: &PgPool, ai: Uuid, id: Uuid) -> Result<(), String> {
    let mut tx = p.begin().await.map_err(loi_db)?;
    if let Some(ten) = sqlx::query_scalar::<_, String>("DELETE FROM zalo_bao_cao WHERE id = $1 RETURNING ten").bind(id).fetch_optional(&mut *tx).await.map_err(loi_db)? {
        ghi_nhat_ky(&mut tx, ai, "DELETE", format!("Xóa báo cáo Zalo tự gửi: {ten}")).await?;
    }
    tx.commit().await.map_err(loi_db)
}

// ---------------------------------------------------------------- lời báo cáo

/// Ghép các phần thành ít tin nhất, mỗi tin tối đa `hoi::TOI_DA` ký tự, không cắt ngang một phần.
fn ghep(phan: &[String]) -> Vec<String> {
    let mut ra: Vec<String> = Vec::new();
    for p in phan {
        match ra.last_mut() {
            Some(t) if t.chars().count() + 2 + p.chars().count() <= hoi::TOI_DA => {
                t.push_str("\n\n");
                t.push_str(p);
            }
            _ => ra.push(p.clone()),
        }
    }
    ra
}

/// Rỗng = người này không có quyền xem phần nào.
async fn soan(u: &AuthUser, dau: String, phan: &[String], ky: KyTin) -> Vec<String> {
    let mut ds = vec![dau];
    for ma in phan {
        match tra_loi::phan(u, ma, ky).await {
            // Phiếu BEO dài: tách thành nhiều tin, không bớt dòng
            Ok(Some(d)) if ma == "beo" => ds.extend(hoi::tach_tin(&d)),
            Ok(Some(d)) => ds.push(hoi::gon_tin(&d)),
            Ok(None) => {}
            Err(e) => {
                tracing::warn!("báo cáo zalo, phần {ma}: {e}");
                let ten = NOI_DUNG.iter().find(|x| x.0 == ma).map_or("", |x| x.1);
                ds.push(format!("{ten}: chưa lấy được số liệu, xem trong app."));
            }
        }
    }
    if ds.len() == 1 { Vec::new() } else { ghep(&ds) }
}

pub async fn thu(p: &PgPool, u: &AuthUser, bc: &ZaloBaoCao, gui_luon: bool) -> Result<Vec<String>, String> {
    let (ten, phan, ky) = kiem_noi_dung(bc)?;
    let toi_dau = if gui_luon {
        let token = token_dang_dung(p).await?.ok_or("Chưa gắn bot.")?;
        let chat: Vec<String> = sqlx::query_scalar("SELECT chat FROM zalo_nguoi WHERE user_id = $1").bind(u.id).fetch_all(p).await.map_err(loi_db)?;
        if chat.is_empty() {
            return Err("Tài khoản của bạn chưa có trong bot. Mở bot trên Zalo, nhắn một tin rồi bấm Thêm ở danh sách Chờ thêm.".into());
        }
        Some((token, chat))
    } else {
        None
    };
    let tin = soan(u, ten, &phan, ky).await;
    if let Some((token, chat)) = toi_dau {
        for c in &chat {
            for t in &tin {
                gui(&token, c, t).await?;
            }
        }
    }
    Ok(tin)
}

// ---------------------------------------------------------------- gửi theo lịch

pub async fn secs_until_next(p: &PgPool) -> Option<f64> {
    sqlx::query_scalar("SELECT EXTRACT(EPOCH FROM min(ke_tiep) - now())::float8 FROM zalo_bao_cao WHERE bat AND EXISTS (SELECT 1 FROM zalo_bot)").fetch_one(p).await.ok().flatten()
}

pub async fn tick(p: &PgPool) {
    if let Err(e) = gui_den_han(p).await {
        tracing::warn!("báo cáo zalo: {e}");
    }
}

async fn gui_den_han(p: &PgPool) -> Result<(), sqlx::Error> {
    type Han = (Uuid, String, Vec<String>, String, i16, i16, i16, DateTime<Utc>);
    let Some(token) = sqlx::query_scalar::<_, String>("SELECT token FROM zalo_bot").fetch_optional(p).await? else { return Ok(()) };
    let ds: Vec<Han> = sqlx::query_as("SELECT id, ten, noi_dung, kieu, thu, ngay, phut, ke_tiep FROM zalo_bao_cao WHERE bat AND ke_tiep <= now() ORDER BY ke_tiep").fetch_all(p).await?;
    for (id, ten, phan, kieu, thu, ngay, phut, hen) in ds {
        let Some(ky) = ky_cua(&kieu) else { continue };
        let nay = Utc::now();
        // Dời lịch trước khi gửi: máy khác hay vòng khác thấy lịch đã đổi thì thôi
        let gianh = sqlx::query("UPDATE zalo_bao_cao SET ke_tiep = $3 WHERE id = $1 AND ke_tiep = $2 AND bat").bind(id).bind(hen).bind(ke_tiep(ky, thu, ngay, phut, nay)).execute(p).await?;
        if gianh.rows_affected() == 0 {
            continue;
        }
        let dau = if nay - hen > Duration::minutes(TRE) { format!("{ten}\n(Gửi trễ, hẹn lúc {})", viet_gio(hen)) } else { ten };
        let ket_qua = gui_mot(p, &token, id, &dau, &phan, ky).await?;
        sqlx::query("UPDATE zalo_bao_cao SET gui_luc = now(), ket_qua = $2 WHERE id = $1").bind(id).bind(ket_qua).execute(p).await?;
    }
    Ok(())
}

async fn gui_mot(p: &PgPool, token: &str, id: Uuid, dau: &str, phan: &[String], ky: KyTin) -> Result<String, sqlx::Error> {
    // Nhóm (cột cuối `true`) lấy số theo quyền của admin gốc đã đặt báo cáo
    let nguoi: Vec<(String, String, Option<Uuid>, bool)> = sqlx::query_as(
        "SELECT z.ten, z.chat, z.user_id, false FROM zalo_bao_cao_nguoi n JOIN zalo_nguoi z USING (zalo_id) WHERE n.bao_cao = $1 AND z.user_id IS NOT NULL \
         UNION ALL SELECT g.ten, g.chat, b.nguoi_dat, true FROM zalo_bao_cao_nhom n JOIN zalo_nhom g USING (chat) JOIN zalo_bao_cao b ON b.id = n.bao_cao WHERE n.bao_cao = $1 ORDER BY 4, 1, 2",
    )
    .bind(id)
    .fetch_all(p)
    .await?;
    if nguoi.is_empty() {
        return Ok("Không còn người nhận.".into());
    }
    // Một tài khoản dùng nhiều Zalo thì chỉ soạn một lần
    let mut da_soan: HashMap<Uuid, Result<Vec<String>, String>> = HashMap::new();
    let (mut duoc, mut duoc_nhom, mut hong) = (0, 0, Vec::new());
    for (ten, chat, user_id, la_nhom) in nguoi {
        let Some(user_id) = user_id else {
            hong.push(format!("{ten}: {NHOM_THIEU_ADMIN}"));
            continue;
        };
        if let std::collections::hash_map::Entry::Vacant(o) = da_soan.entry(user_id) {
            o.insert(match users::theo_id(p, user_id).await? {
                None => Err("tài khoản không còn dùng được".into()),
                Some(u) => match soan(&u, dau.to_string(), phan, ky).await {
                    t if t.is_empty() => Err("không có quyền xem nội dung nào".into()),
                    t => Ok(t),
                },
            });
        }
        let kq = match &da_soan[&user_id] {
            Err(_) if la_nhom => Err(NHOM_THIEU_ADMIN.to_string()),
            Err(e) => Err(e.clone()),
            Ok(tin) => {
                let mut kq = Ok(());
                for t in tin {
                    kq = gui(token, &chat, t).await;
                    if kq.is_err() {
                        break;
                    }
                }
                kq
            }
        };
        match kq {
            Ok(()) if la_nhom => duoc_nhom += 1,
            Ok(()) => duoc += 1,
            Err(e) => hong.push(format!("{ten}: {e}")),
        }
    }
    let mut ra = if duoc_nhom > 0 { format!("Đã gửi {duoc} người, {duoc_nhom} nhóm.") } else { format!("Đã gửi {duoc} người.") };
    if !hong.is_empty() {
        ra.push_str(&format!(" Chưa gửi được: {}.", hong.join("; ").trim_end_matches('.')));
    }
    Ok(ra)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn vn(s: &str) -> DateTime<Utc> {
        DateTime::parse_from_rfc3339(&format!("{s}:00+07:00")).unwrap().with_timezone(&Utc)
    }

    #[test]
    fn lan_gui_toi() {
        // 29/12/2026 là thứ ba
        let nay = vn("2026-12-29T07:00");
        assert_eq!(ke_tiep(KyTin::Ngay, 0, 1, 7 * 60 + 30, nay), vn("2026-12-29T07:30"));
        assert_eq!(ke_tiep(KyTin::Ngay, 0, 1, 7 * 60, nay), vn("2026-12-30T07:00"), "đúng giờ vừa gửi thì là hôm sau");
        assert_eq!(ke_tiep(KyTin::Ngay, 0, 1, 0, nay), vn("2026-12-30T00:00"), "0 giờ Việt Nam, không phải giờ quốc tế");
        assert_eq!(ke_tiep(KyTin::Tuan, 0, 1, 7 * 60, nay), vn("2027-01-04T07:00"));
        assert_eq!(ke_tiep(KyTin::Tuan, 1, 1, 8 * 60, nay), vn("2026-12-29T08:00"));
        assert_eq!(ke_tiep(KyTin::Thang, 0, 1, 7 * 60, nay), vn("2027-01-01T07:00"));
        assert_eq!(ke_tiep(KyTin::Thang, 0, 31, 7 * 60, vn("2027-02-01T00:00")), vn("2027-02-28T07:00"), "tháng ngắn: ngày cuối tháng");
        assert_eq!(ke_tiep(KyTin::Thang, 0, 31, 7 * 60, vn("2027-02-28T07:00")), vn("2027-03-31T07:00"));
    }

    #[test]
    fn ghep_phan_thanh_tin() {
        let p = |c: &str, n: usize| c.repeat(n);
        assert_eq!(ghep(&["a".into(), "b".into()]), ["a\n\nb"]);
        let t = ghep(&[p("a", 1200), p("b", 700), p("c", 300)]);
        assert_eq!(t.len(), 2, "quá 2000 ký tự thì tách tin ở ranh giới phần");
        assert_eq!(t[0].chars().count(), 1902);
        assert_eq!(t[1], p("c", 300));
        assert!(ghep(&[]).is_empty());
    }
}
