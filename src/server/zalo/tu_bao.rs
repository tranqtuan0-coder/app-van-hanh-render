//! Bot tự báo khi app có thay đổi (người dùng 31/12/2026: "app có thay đổi mới đều có thể báo được, nhưng phải do người dùng chọn nội dung").
//! Một cách làm cho mọi nội dung: nhớ bảng ở lần đọc trước (`zalo_tu_bao_moc`), đọc lại sau mỗi lần có người ghi hoặc đồng bộ nền, dòng nào khác
//! thì báo. Vì vậy thẻ tự tạo, dữ liệu từ Google Sheet, BEO quét từ mail đều báo được mà không phải viết riêng.
//! Lần đọc đầu sau khi bật chỉ để nhớ, không báo. Người nhận chỉ thấy dòng họ xem được trong app.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use chrono::{DateTime, FixedOffset, Utc};
use sqlx::types::{Json, Uuid};
use sqlx::PgPool;

use super::bang::{self, dong_gon, BangCo, Moc, COT_AN};
use super::bao_cao::{viet_gio, NHOM_THIEU_ADMIN};
use super::noi_dung::{self, Chon};
use super::{ghi_nhat_ky, gui, hoi, loi_db};
use crate::api::zalo::{ZaloTuBao, BOT_CO};
use crate::server::auth::users::{self, AuthUser};

/// Số dòng kể ra của mỗi loại thay đổi trong một bảng.
const KE: usize = 10;
/// Quá bấy nhiêu dòng khác nhau (nhập cả file) thì chỉ báo số dòng.
const GHEP_TOI_DA: usize = 300;

type Dong = Vec<String>;

// ---------------------------------------------------------------- so hai lần đọc

#[derive(Debug, Default, PartialEq)]
struct Khac {
    cot: Vec<String>,
    so: Vec<usize>,
    /// Các cột được gửi
    hien: Vec<usize>,
    moi: Vec<Dong>,
    /// (trước, sau)
    sua: Vec<(Dong, Dong)>,
    xoa: Vec<Dong>,
    /// Đổi quá nhiều, không ghép được dòng cũ với dòng mới
    nhieu: bool,
}

/// Cột mã của dòng ("ID THIẾT BỊ", "MÃ PHIẾU"): không trùng, không trống ở cả hai lần đọc.
fn cot_ma(cot: &[String], cu: &[&Dong], moi: &[&Dong]) -> Option<usize> {
    let rieng = |ds: &[&Dong], i: usize| {
        let mut da = BTreeSet::new();
        ds.iter().all(|r| !r[i].is_empty() && da.insert(&r[i]))
    };
    (0..cot.len()).find(|i| {
        let c = cot[*i].to_lowercase();
        (c == COT_AN || c == "số phiếu" || c.split(|k: char| !k.is_alphanumeric()).any(|t| t == "id" || t == "mã")) && rieng(cu, *i) && rieng(moi, *i)
    })
}

/// Hai dòng là một nếu giống nhau từ nửa số ô có chữ trở lên.
fn giong(a: &Dong, b: &Dong) -> usize {
    let co = a.iter().zip(b).filter(|(x, y)| !x.is_empty() || !y.is_empty()).count();
    let nhu = a.iter().zip(b).filter(|(x, y)| !x.is_empty() && x == y).count();
    if nhu * 2 >= co { nhu } else { 0 }
}

/// `None` = không so được (bảng đổi cột): nhớ lại từ đầu, không báo.
fn so_bang(cu: &Moc, moi: &Moc, chon: &Chon, ma: &str) -> Option<Khac> {
    if cu.cot != moi.cot && !cu.cot.is_empty() && !moi.cot.is_empty() {
        return None;
    }
    let cot = if moi.cot.is_empty() { cu.cot.clone() } else { moi.cot.clone() };
    let chung = |a: &'_ Moc, b: &Moc| -> Vec<Dong> { a.ky.iter().filter(|(k, _)| b.ky.contains_key(*k)).flat_map(|(_, r)| r.clone()).collect() };
    let (a, b) = (chung(cu, moi), chung(moi, cu));
    let mut dem: HashMap<&Dong, i64> = HashMap::new();
    a.iter().for_each(|r| *dem.entry(r).or_default() -= 1);
    b.iter().for_each(|r| *dem.entry(r).or_default() += 1);
    let mut con = dem.clone();
    let mut lay = |ds: &'_ [Dong], dau: i64| -> Vec<Dong> {
        ds.iter()
            .filter(|r| {
                let c = con.get_mut(*r).expect("đã đếm");
                let lay = *c * dau > 0;
                if lay {
                    *c -= dau;
                }
                lay
            })
            .cloned()
            .collect()
    };
    let (mut xoa, mut them) = (lay(&a, -1), lay(&b, 1));
    let hien = (0..cot.len()).filter(|i| cot[*i] != COT_AN && chon.co(ma_cot(ma, &cot[*i]))).collect();
    let mut k = Khac { so: moi.so.clone(), hien, cot, ..Default::default() };
    let khoa = cot_ma(&k.cot, &a.iter().collect::<Vec<_>>(), &b.iter().collect::<Vec<_>>());
    if khoa.is_none() && xoa.len() + them.len() > GHEP_TOI_DA {
        k.nhieu = !xoa.is_empty() && !them.is_empty();
    } else {
        let theo_ma: HashMap<String, usize> = khoa.map(|c| them.iter().enumerate().map(|(i, r)| (r[c].clone(), i)).collect()).unwrap_or_default();
        let mut da = vec![false; them.len()];
        xoa.retain(|x| {
            let cap = match khoa {
                Some(c) => theo_ma.get(&x[c]).copied(),
                None => them.iter().enumerate().filter(|(i, _)| !da[*i]).map(|(i, r)| (giong(x, r), i)).filter(|g| g.0 > 0).max_by_key(|g| (g.0, std::cmp::Reverse(g.1))).map(|g| g.1),
            };
            let Some(i) = cap else { return true };
            da[i] = true;
            k.sua.push((x.clone(), them[i].clone()));
            false
        });
        let mut i = 0;
        them.retain(|_| {
            i += 1;
            !da[i - 1]
        });
        // Chỉ đổi ở cột không gửi thì coi như không đổi
        let hien = &k.hien;
        k.sua.retain(|(a, b)| hien.iter().any(|i| a[*i] != b[*i]));
    }
    (k.moi, k.xoa) = (them, xoa);
    Some(k)
}

/// Mã chi tiết dùng ở phần "Bot trả lời được gì": bảng thì là tên cột, phiếu BEO có mã riêng.
fn ma_cot<'a>(ma: &str, cot: &'a str) -> &'a str {
    if ma != "beo" {
        return cot;
    }
    BOT_CO.iter().filter(|b| b.ma == "beo").flat_map(|b| b.chi_tiet).find(|c| c.1 == cot).map_or(cot, |c| c.0)
}

// ---------------------------------------------------------------- lời báo

fn cat(s: &str, dai: usize) -> String {
    let s = s.split_whitespace().collect::<Vec<_>>().join(" ");
    if s.chars().count() > dai { s.chars().take(dai).collect::<String>() + "…" } else { s }
}

impl Khac {
    /// Vài ô đầu, đủ để biết là dòng nào.
    fn ten_dong(&self, r: &Dong, bo: &[usize]) -> String {
        let cot: Vec<usize> = self.hien.iter().copied().filter(|i| !bo.contains(i) && !r[*i].is_empty()).take(4).collect();
        cat(&dong_gon(&cot, &self.cot, &self.so, r), 200)
    }

    fn dong_sua(&self, (a, b): &(Dong, Dong)) -> Vec<String> {
        let doi: Vec<usize> = self.hien.iter().copied().filter(|i| a[*i] != b[*i]).collect();
        let mut ra = vec![format!("• {}", self.ten_dong(b, &doi))];
        for i in doi {
            let (x, y) = (&a[i], &b[i]);
            if x.chars().count().max(y.chars().count()) <= 80 && !x.contains('\n') && !y.contains('\n') {
                let hoac = |s: &String| if s.is_empty() { "(trống)".to_string() } else { s.clone() };
                ra.push(format!("  {}: {} → {}", self.cot[i], hoac(x), hoac(y)));
                continue;
            }
            // Ô dài (thực đơn, cụ thể): chỉ kể câu thêm, câu bớt
            let (dx, dy): (Vec<&str>, Vec<&str>) = (x.lines().map(str::trim).collect(), y.lines().map(str::trim).collect());
            let bot = dx.iter().filter(|d| !d.is_empty() && !dy.contains(d)).map(|d| format!("  − {}", cat(d, 120)));
            let them = dy.iter().filter(|d| !d.is_empty() && !dx.contains(d)).map(|d| format!("  + {}", cat(d, 120)));
            let cau: Vec<String> = bot.chain(them).collect();
            ra.push(format!("  {}:{}", self.cot[i], if cau.is_empty() { " đổi thứ tự các dòng" } else { "" }));
            let con = cau.len().saturating_sub(8);
            ra.extend(cau.into_iter().take(8));
            if con > 0 {
                ra.push(format!("  … còn {con} dòng khác"));
            }
        }
        ra
    }

    fn dong_moi(&self, r: &Dong, ke_du: bool) -> Vec<String> {
        if !ke_du {
            return vec![format!("• {}", dong_gon(&self.hien, &self.cot, &self.so, r))];
        }
        // Phiếu BEO: nhiều mục dài, mỗi mục một dòng
        let (dau, sau) = self.hien.split_at(2.min(self.hien.len()));
        let mut ra = vec![format!("• {}", dong_gon(dau, &self.cot, &self.so, r))];
        ra.extend(sau.iter().filter(|i| !r[**i].is_empty()).map(|i| format!("  {}: {}", self.cot[*i], cat(&r[*i], 300))));
        ra
    }

    /// Các dòng của tin; rỗng = không có gì thuộc loại người nhận muốn biết.
    fn viet(&self, ten: &str, tb: &ZaloTuBao) -> Vec<String> {
        let mut ra = Vec::new();
        let mut phan = |loai: &str, co: bool, ds: Vec<Vec<String>>| {
            if !co || ds.is_empty() {
                return;
            }
            ra.push(format!("{loai} ({})", ds.len()));
            let con = ds.len().saturating_sub(KE);
            ra.extend(ds.into_iter().take(KE).flatten());
            if con > 0 {
                ra.push(format!("… và {con} dòng nữa, xem trong app."));
            }
        };
        if self.nhieu {
            let cau = format!("Đổi nhiều dòng cùng lúc: {} dòng mới hoặc vừa sửa, {} dòng cũ không còn như trước. Xem trong app.", self.moi.len(), self.xoa.len());
            return vec![ten.to_uppercase(), cau];
        }
        let ke_du = self.cot.first().is_some_and(|c| c == COT_AN) && self.moi.len() <= 3;
        phan("Mới", tb.moi, self.moi.iter().map(|r| self.dong_moi(r, ke_du)).collect());
        phan("Sửa", tb.sua, self.sua.iter().map(|s| self.dong_sua(s)).collect());
        phan("Xóa", tb.xoa, self.xoa.iter().map(|r| vec![format!("• {}", self.ten_dong(r, &[]))]).collect());
        if !ra.is_empty() {
            ra.insert(0, ten.to_uppercase());
        }
        ra
    }

    /// Chỉ giữ dòng người này đang xem được. Dòng đã xóa thì không còn để xét, nên chỉ báo cho người xem được cả bảng.
    fn loc(&self, cua_ho: &Moc, ca_bang: &Moc) -> Khac {
        let xem: BTreeSet<&Dong> = cua_ho.ky.values().flatten().collect();
        let du = cua_ho.ky == ca_bang.ky;
        Khac {
            cot: self.cot.clone(),
            so: self.so.clone(),
            hien: self.hien.clone(),
            moi: self.moi.iter().filter(|r| xem.contains(r)).cloned().collect(),
            sua: self.sua.iter().filter(|s| xem.contains(&s.1)).cloned().collect(),
            xoa: if du { self.xoa.clone() } else { Vec::new() },
            nhieu: self.nhieu && du,
        }
    }
}

// ---------------------------------------------------------------- cài đặt

type DongCai = (Uuid, String, Vec<String>, bool, bool, bool, bool, Option<DateTime<Utc>>, String, Vec<String>, Vec<String>);

pub(super) async fn doc(p: &PgPool) -> Result<Vec<ZaloTuBao>, sqlx::Error> {
    let ds: Vec<DongCai> = sqlx::query_as(
        "SELECT b.id, b.ten, b.noi_dung, b.moi, b.sua, b.xoa, b.bat, b.gui_luc, b.ket_qua, \
         ARRAY(SELECT n.zalo_id FROM zalo_tu_bao_nguoi n WHERE n.tu_bao = b.id ORDER BY 1), ARRAY(SELECT n.chat FROM zalo_tu_bao_nhom n WHERE n.tu_bao = b.id ORDER BY 1) \
         FROM zalo_tu_bao b ORDER BY b.tao_luc, b.id",
    )
    .fetch_all(p)
    .await?;
    Ok(ds
        .into_iter()
        .map(|(id, ten, noi_dung, moi, sua, xoa, bat, luc, ket_qua, nguoi, nhom)| ZaloTuBao {
            id: id.to_string(),
            ten,
            noi_dung,
            moi,
            sua,
            xoa,
            nguoi,
            nhom,
            bat,
            gan_nhat: luc.map(|g| format!("{}. {ket_qua}", viet_gio(g))).unwrap_or_default(),
        })
        .collect())
}

async fn moi_bang(p: &PgPool) -> Result<Vec<BangCo>, sqlx::Error> {
    let mut v = bang::doc_ds(p).await?;
    v.insert(0, bang::beo());
    Ok(v)
}

pub async fn luu(p: &PgPool, ai: Uuid, tb: &ZaloTuBao) -> Result<(), String> {
    let ten = tb.ten.split_whitespace().collect::<Vec<_>>().join(" ");
    if ten.is_empty() || ten.chars().count() > 100 {
        return Err("Đặt tên, tối đa 100 ký tự.".into());
    }
    // Thẻ đã xóa thì tự bỏ khỏi danh sách
    let phan: Vec<String> = moi_bang(p).await.map_err(loi_db)?.into_iter().map(|b| b.ma).filter(|m| tb.noi_dung.contains(m)).collect();
    if phan.is_empty() {
        return Err("Chọn ít nhất một nội dung.".into());
    }
    if !(tb.moi || tb.sua || tb.xoa) {
        return Err("Chọn báo khi có dòng mới, dòng sửa hay dòng xóa.".into());
    }
    if tb.bat && tb.nguoi.is_empty() && tb.nhom.is_empty() {
        return Err("Chọn ít nhất một người hoặc một nhóm nhận.".into());
    }
    let cu: Option<Uuid> = if tb.id.is_empty() { None } else { Some(tb.id.parse().map_err(|_| "Yêu cầu không hợp lệ.")?) };
    let mut tx = p.begin().await.map_err(loi_db)?;
    let id: Option<Uuid> = sqlx::query_scalar(match cu {
        None => "INSERT INTO zalo_tu_bao (id, ten, noi_dung, moi, sua, xoa, bat, nguoi_dat) VALUES (COALESCE($1, gen_random_uuid()), $2, $3, $4, $5, $6, $7, $8) RETURNING id",
        Some(_) => "UPDATE zalo_tu_bao SET ten = $2, noi_dung = $3, moi = $4, sua = $5, xoa = $6, bat = $7, nguoi_dat = $8 WHERE id = $1 RETURNING id",
    })
    .bind(cu)
    .bind(&ten)
    .bind(&phan)
    .bind(tb.moi)
    .bind(tb.sua)
    .bind(tb.xoa)
    .bind(tb.bat)
    .bind(ai)
    .fetch_optional(&mut *tx)
    .await
    .map_err(loi_db)?;
    let id = id.ok_or("Mục này đã bị xóa. Tải lại trang.")?;
    // Một câu cho cả hai danh sách: mỗi câu là một lượt đi về tới database ở xa
    let nhan: i64 = sqlx::query_scalar(
        "WITH n AS (SELECT zalo_id FROM zalo_nguoi WHERE user_id IS NOT NULL AND zalo_id = ANY($2)), g AS (SELECT chat FROM zalo_nhom WHERE duyet AND chat = ANY($3)), \
         xn AS (DELETE FROM zalo_tu_bao_nguoi WHERE tu_bao = $1 AND zalo_id NOT IN (SELECT zalo_id FROM n)), xg AS (DELETE FROM zalo_tu_bao_nhom WHERE tu_bao = $1 AND chat NOT IN (SELECT chat FROM g)), \
         tn AS (INSERT INTO zalo_tu_bao_nguoi (tu_bao, zalo_id) SELECT $1, zalo_id FROM n ON CONFLICT DO NOTHING), tg AS (INSERT INTO zalo_tu_bao_nhom (tu_bao, chat) SELECT $1, chat FROM g ON CONFLICT DO NOTHING) \
         SELECT (SELECT count(*) FROM n) + (SELECT count(*) FROM g)",
    )
    .bind(id)
    .bind(&tb.nguoi)
    .bind(&tb.nhom)
    .fetch_one(&mut *tx)
    .await
    .map_err(loi_db)?;
    if tb.bat && nhan == 0 {
        return Err("Người nhận, nhóm nhận không còn trong bot. Tải lại trang rồi chọn lại.".into());
    }
    let cau = if tb.bat { format!("{} nội dung", phan.len()) } else { "đang tắt".into() };
    ghi_nhat_ky(&mut tx, ai, if cu.is_some() { "UPDATE" } else { "CREATE" }, format!("Đặt bot Zalo tự báo khi có thay đổi: {ten} ({cau})")).await?;
    tx.commit().await.map_err(loi_db)?;
    // Nhớ bảng ngay, để thay đổi vừa sau lúc bật cũng được báo
    crate::server::sync_schedule::WAKE_BAO.notify_one();
    Ok(())
}

pub async fn xoa(p: &PgPool, ai: Uuid, id: Uuid) -> Result<(), String> {
    let mut tx = p.begin().await.map_err(loi_db)?;
    if let Some(ten) = sqlx::query_scalar::<_, String>("DELETE FROM zalo_tu_bao WHERE id = $1 RETURNING ten").bind(id).fetch_optional(&mut *tx).await.map_err(loi_db)? {
        ghi_nhat_ky(&mut tx, ai, "DELETE", format!("Xóa mục bot Zalo tự báo: {ten}")).await?;
    }
    tx.commit().await.map_err(loi_db)
}

// ---------------------------------------------------------------- chạy nền

/// Lượt so gần nhất, để lượt đồng bộ nền dày (15 giây một lần) không kéo theo việc đọc lại mọi bảng.
static LAN_SO: Mutex<Option<Instant>> = Mutex::new(None);
const NEN_CACH: Duration = Duration::from_secs(240);

/// Sau mỗi lượt đồng bộ nền: dữ liệu từ Sheet, từ mail có thể đã đổi.
pub fn sau_luot_nen() {
    if LAN_SO.lock().ok().and_then(|l| *l).is_none_or(|l| l.elapsed() >= NEN_CACH) {
        crate::server::sync_schedule::WAKE_BAO.notify_one();
    }
}

pub async fn tick(p: &PgPool) {
    if let Ok(mut l) = LAN_SO.lock() {
        *l = Some(Instant::now());
    }
    if let Err(e) = so_va_bao(p).await {
        tracing::warn!("zalo tự báo: {e}");
    }
}

async fn so_va_bao(p: &PgPool) -> Result<(), sqlx::Error> {
    let Some(token) = sqlx::query_scalar::<_, String>("SELECT token FROM zalo_bot").fetch_optional(p).await? else { return Ok(()) };
    let muc: Vec<ZaloTuBao> = doc(p).await?.into_iter().filter(|m| m.bat).collect();
    let dung: Vec<String> = muc.iter().flat_map(|m| m.noi_dung.clone()).collect::<BTreeSet<_>>().into_iter().collect();
    // Nội dung thôi theo dõi: bật lại thì nhớ từ đầu, không báo dồn
    sqlx::query("DELETE FROM zalo_tu_bao_moc WHERE NOT (ma = ANY($1))").bind(&dung).execute(p).await?;
    if dung.is_empty() {
        return Ok(());
    }
    let Some(doc_bang) = sqlx::query_scalar::<_, Uuid>("SELECT id FROM users WHERE role = 'ADMIN' AND is_active AND deleted_at IS NULL ORDER BY created_at, id LIMIT 1").fetch_optional(p).await? else { return Ok(()) };
    let Some(admin) = users::theo_id(p, doc_bang).await? else { return Ok(()) };
    let nay = Utc::now().with_timezone(&FixedOffset::east_opt(7 * 3600).expect("UTC+7 hợp lệ")).date_naive();
    let cai = noi_dung::doc(p).await?;

    // Đổi của từng bảng, theo thứ tự trong app
    let mut doi: Vec<(BangCo, Khac, Moc)> = Vec::new();
    for b in moi_bang(p).await?.into_iter().filter(|b| dung.contains(&b.ma)) {
        // Công tắc của nội dung chỉ dành cho câu trả lời; tự báo theo nội dung đã chọn ở đây, như báo cáo tự gửi
        let chon = noi_dung::cua(&cai, &b.ma).1;
        // Mốc cũ lấy trước khi đọc bảng: ai giành được dòng mốc thì bảng của người đó mới hơn mốc
        let cu: Option<(Json<Moc>, DateTime<Utc>)> = sqlx::query_as("SELECT bang, luc FROM zalo_tu_bao_moc WHERE ma = $1").bind(&b.ma).fetch_optional(p).await?;
        let moi = match bang::moc(&admin, p, &b, nay).await {
            Ok(Some(m)) => m,
            Ok(None) => continue,
            // Chưa đọc được thì giữ mốc cũ, lượt sau so tiếp
            Err(e) => {
                tracing::warn!("zalo tự báo, {}: {e}", b.ma);
                continue;
            }
        };
        let Some((Json(cu), luc)) = cu else {
            sqlx::query("INSERT INTO zalo_tu_bao_moc (ma, bang) VALUES ($1, $2) ON CONFLICT DO NOTHING").bind(&b.ma).bind(Json(&moi)).execute(p).await?;
            continue;
        };
        if cu == moi {
            continue;
        }
        let gianh = sqlx::query("UPDATE zalo_tu_bao_moc SET bang = $3, luc = clock_timestamp() WHERE ma = $1 AND luc = $2").bind(&b.ma).bind(luc).bind(Json(&moi)).execute(p).await?;
        if gianh.rows_affected() == 0 {
            continue;
        }
        if let Some(k) = so_bang(&cu, &moi, &chon, &b.ma).filter(|k| !(k.moi.is_empty() && k.sua.is_empty() && k.xoa.is_empty())) {
            doi.push((b, k, moi));
        }
    }
    if doi.is_empty() {
        return Ok(());
    }
    let mut xem = NguoiXem { p, nay, da: HashMap::new() };
    for m in &muc {
        if let Some(kq) = gui_mot(p, &token, m, &doi, &mut xem).await? {
            sqlx::query("UPDATE zalo_tu_bao SET gui_luc = now(), ket_qua = $2 WHERE id = $1::uuid").bind(&m.id).bind(kq).execute(p).await?;
        }
    }
    Ok(())
}

/// Nhớ phần mỗi người xem được trong lượt này: một người có thể nhận nhiều mục.
struct NguoiXem<'a> {
    p: &'a PgPool,
    nay: chrono::NaiveDate,
    da: HashMap<(Uuid, String), Option<Khac>>,
}

impl NguoiXem<'_> {
    async fn khac(&mut self, u: &AuthUser, (b, k, ca_bang): &(BangCo, Khac, Moc)) -> Option<&Khac> {
        let khoa = (u.id, b.ma.clone());
        if !self.da.contains_key(&khoa) {
            let cua_ho = bang::moc(u, self.p, b, self.nay).await.unwrap_or_else(|e| {
                tracing::warn!("zalo tự báo, {}: {e}", b.ma);
                None
            });
            self.da.insert(khoa.clone(), cua_ho.map(|m| k.loc(&m, ca_bang)));
        }
        self.da[&khoa].as_ref()
    }
}

/// `None` = không có gì để báo cho ai.
async fn gui_mot(p: &PgPool, token: &str, m: &ZaloTuBao, doi: &[(BangCo, Khac, Moc)], xem: &mut NguoiXem<'_>) -> Result<Option<String>, sqlx::Error> {
    if !doi.iter().any(|d| m.noi_dung.contains(&d.0.ma)) {
        return Ok(None);
    }
    let nhan: Vec<(String, String, Option<Uuid>, bool)> = sqlx::query_as(
        "SELECT z.ten, z.chat, z.user_id, false FROM zalo_tu_bao_nguoi n JOIN zalo_nguoi z USING (zalo_id) WHERE n.tu_bao = $1::uuid AND z.user_id IS NOT NULL \
         UNION ALL SELECT g.ten, g.chat, b.nguoi_dat, true FROM zalo_tu_bao_nhom n JOIN zalo_nhom g USING (chat) JOIN zalo_tu_bao b ON b.id = n.tu_bao WHERE n.tu_bao = $1::uuid ORDER BY 4, 1, 2",
    )
    .bind(&m.id)
    .fetch_all(p)
    .await?;
    let mut nguoi: BTreeMap<Uuid, Option<AuthUser>> = BTreeMap::new();
    let (mut duoc, mut duoc_nhom, mut hong) = (0, 0, Vec::new());
    for (ten, chat, user_id, la_nhom) in nhan {
        let u = match user_id {
            Some(id) => {
                if let std::collections::btree_map::Entry::Vacant(o) = nguoi.entry(id) {
                    o.insert(users::theo_id(p, id).await?);
                }
                nguoi[&id].as_ref()
            }
            None => None,
        };
        let Some(u) = u else {
            hong.push(format!("{ten}: {}", if la_nhom { NHOM_THIEU_ADMIN } else { "tài khoản không còn dùng được" }));
            continue;
        };
        let mut dong = Vec::new();
        for d in doi.iter().filter(|d| m.noi_dung.contains(&d.0.ma)) {
            if let Some(k) = xem.khac(u, d).await {
                let v = k.viet(&d.0.ten, m);
                if !v.is_empty() {
                    dong.push(String::new());
                    dong.extend(v);
                }
            }
        }
        if dong.is_empty() {
            continue;
        }
        dong.insert(0, m.ten.clone());
        let mut kq = Ok(());
        for t in hoi::tach_tin(&dong) {
            kq = gui(token, &chat, &t).await;
            if kq.is_err() {
                break;
            }
        }
        match kq {
            Ok(()) if la_nhom => duoc_nhom += 1,
            Ok(()) => duoc += 1,
            Err(e) => hong.push(format!("{ten}: {e}")),
        }
    }
    if duoc + duoc_nhom == 0 && hong.is_empty() {
        return Ok(None);
    }
    let mut ra = if duoc_nhom > 0 { format!("Đã báo {duoc} người, {duoc_nhom} nhóm.") } else { format!("Đã báo {duoc} người.") };
    if !hong.is_empty() {
        ra.push_str(&format!(" Chưa gửi được: {}.", hong.join("; ").trim_end_matches('.')));
    }
    Ok(Some(ra))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bang(cot: &[&str], ky: &[(&str, &[&[&str]])]) -> Moc {
        let s = |v: &[&str]| v.iter().map(|c| c.to_string()).collect::<Vec<_>>();
        Moc { cot: s(cot), so: vec![], ky: ky.iter().map(|(k, r)| (k.to_string(), r.iter().map(|r| s(r)).collect())).collect() }
    }

    fn tb() -> ZaloTuBao {
        ZaloTuBao { moi: true, sua: true, xoa: true, ..Default::default() }
    }

    fn so(a: &Moc, b: &Moc) -> Khac {
        so_bang(a, b, &Chon::default(), "bang.x").unwrap()
    }

    #[test]
    fn moi_sua_xoa() {
        let c = ["MÃ PHIẾU", "TRẠNG THÁI", "MÔ TẢ"];
        let a = bang(&c, &[("2026-12", &[&["1", "Chờ", "Đèn hỏng"], &["2", "Chờ", "Quạt kêu"], &["3", "Chờ", "Cửa kẹt"]])]);
        let b = bang(&c, &[("2026-12", &[&["4", "Chờ", "Đèn hỏng"], &["2", "Đang sửa", "Quạt kêu"], &["3", "Chờ", "Cửa kẹt"]])]);
        let k = so(&a, &b);
        assert_eq!((k.moi.len(), k.sua.len(), k.xoa.len()), (1, 1, 1), "phiếu 4 giống phiếu 1 nhưng khác mã: mới và xóa, không phải sửa");
        let t = k.viet("Phiếu", &tb()).join("\n");
        assert_eq!(t, "PHIẾU\nMới (1)\n• 4 · Chờ · Đèn hỏng\nSửa (1)\n• 2 · Quạt kêu\n  TRẠNG THÁI: Chờ → Đang sửa\nXóa (1)\n• 1 · Chờ · Đèn hỏng");
        assert!(k.viet("Phiếu", &ZaloTuBao { sua: true, ..Default::default() }).join("\n").starts_with("PHIẾU\nSửa (1)"));
        // Chỉ đổi thứ tự dòng thì không báo
        let d = bang(&c, &[("2026-12", &[&["3", "Chờ", "Cửa kẹt"], &["1", "Chờ", "Đèn hỏng"], &["2", "Chờ", "Quạt kêu"]])]);
        assert!(so(&a, &d).viet("Phiếu", &tb()).is_empty());
    }

    #[test]
    fn khong_co_cot_ma_thi_ghep_dong_giong_nhau() {
        let c = ["Ngày", "Sảnh", "Tiệc"];
        let a = bang(&c, &[("", &[&["31/12/2026", "A", "Cưới"], &["31/12/2026", "B", "Hội nghị"], &["31/12/2026", "B", "Hội nghị"]])]);
        let b = bang(&c, &[("", &[&["31/12/2026", "C", "Cưới"], &["31/12/2026", "B", "Hội nghị"], &["01/01/2027", "D", "Sinh nhật"]])]);
        let k = so(&a, &b);
        assert_eq!((k.moi.len(), k.sua.len(), k.xoa.len()), (1, 1, 1), "hai dòng trùng nhau, bớt một thì vẫn là xóa: {k:?}");
        assert_eq!(k.sua[0].1[1], "C");
    }

    #[test]
    fn qua_thang_doi_cot_cot_tat_khong_bao() {
        let c = ["Ngày", "Việc"];
        let a = bang(&c, &[("2026-11", &[&["1/11", "x"]]), ("2026-12", &[&["1/12", "y"]])]);
        let b = bang(&c, &[("2026-12", &[&["1/12", "y"]]), ("2027-01", &[&["1/1", "z"]])]);
        assert!(so(&a, &b).viet("V", &tb()).is_empty(), "sang tháng: không báo mới, xóa");
        assert!(so_bang(&a, &bang(&["Ngày", "Tên"], &[("2026-12", &[])]), &Chon::default(), "").is_none(), "đổi cột");
        let d = bang(&["ID", "Việc", "Ghi chú"], &[("", &[&["1", "x", "a"]])]);
        let e = bang(&["ID", "Việc", "Ghi chú"], &[("", &[&["1", "x", "b"], &["2", "y", "kín"]])]);
        let k = so_bang(&d, &e, &Chon::bo(&["Ghi chú"]), "").unwrap();
        let t = k.viet("V", &tb()).join("\n");
        assert!(k.sua.is_empty() && t.contains("2 · y") && !t.contains("kín"), "{t}");
        // Bảng từ rỗng thành có dòng
        assert_eq!(so(&bang(&[], &[("", &[])]), &d).moi.len(), 1);
    }

    #[test]
    fn nhap_ca_file_thi_bao_so_dong() {
        let ds: Vec<Dong> = (0..500).map(|i| vec![i.to_string(), format!("việc {i}")]).collect();
        let m = |r: Vec<Dong>, ma: &str| Moc { cot: vec![ma.into(), "Việc".into()], so: vec![], ky: [(String::new(), r)].into() };
        let t = so(&m(vec![], "ID"), &m(ds.clone(), "ID")).viet("V", &tb());
        assert!(t[1] == "Mới (500)" && t.len() == 13 && t[12].contains("490"), "{t:?}");
        let khac: Vec<Dong> = ds.iter().map(|r| vec![r[0].clone(), format!("{} nữa", r[1])]).collect();
        assert_eq!(so(&m(ds.clone(), "ID"), &m(khac.clone(), "ID")).sua.len(), 500, "có mã thì vẫn ghép được");
        let t = so(&m(ds, "Tên"), &m(khac, "Tên")).viet("V", &tb());
        assert!(t.len() == 2 && t[1].contains("500 dòng mới hoặc vừa sửa"), "{t:?}");
    }

    #[test]
    fn beo_ke_cau_them_cau_bot() {
        let c = [COT_AN, "Ngày", "Tiệc", "Số khách", "Thực đơn"];
        let a = bang(&c, &[("2026-12", &[&["7", "31/12/2026", "Cưới", "200", "Súp cua\nCá hấp\nChè"]])]);
        let b = bang(&c, &[("2026-12", &[&["7", "31/12/2026", "Cưới", "250", "Súp cua\nCá chiên\nChè"], &["8", "31/12/2026", "Hội nghị", "50", ""]])]);
        let t = so(&a, &b).viet("Phiếu BEO", &tb()).join("\n");
        assert_eq!(t, "PHIẾU BEO\nMới (1)\n• 31/12/2026 · Hội nghị\n  Số khách: 50\nSửa (1)\n• 31/12/2026 · Cưới\n  Số khách: 200 → 250\n  Thực đơn:\n  − Cá hấp\n  + Cá chiên");
    }

    #[test]
    fn moi_nguoi_chi_thay_dong_cua_minh() {
        let c = ["MÃ PHIẾU", "MÔ TẢ"];
        let a = bang(&c, &[("", &[&["1", "cũ"], &["9", "bỏ"]])]);
        let b = bang(&c, &[("", &[&["1", "mới"], &["2", "của bếp"], &["3", "của bar"]])]);
        let k = so(&a, &b);
        let bep = k.loc(&bang(&c, &[("", &[&["2", "của bếp"]])]), &b);
        assert_eq!((bep.moi.len(), bep.sua.len(), bep.xoa.len()), (1, 0, 0));
        assert_eq!(k.loc(&b, &b), k);
    }
}
