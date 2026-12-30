//! Cùng một thiết bị mà tên hoặc ID ghi khác Danh sách thiết bị: báo, đổi đồng loạt theo Danh sách, chấp nhận, trả lại như cũ
//! (người dùng, bảng "Phần 2 database" B1, B2: "nếu đúng mà tên, id khác thì cảnh báo và đề xuất đổi cho đồng loạt, hoặc nếu
//! người dùng chấp nhận thì vẫn có thể nhận biết dữ liệu này").
//!
//! Nơi có giữ tên riêng: Lịch sử sửa chữa, Mã QR, Dữ liệu chung. Các bảng khác lấy tên thẳng từ Danh sách nên không lệch.

use std::collections::{BTreeMap, HashMap, HashSet};

use serde::{Deserialize, Serialize};
use sqlx::types::{Json, Uuid};
use sqlx::PgPool;

use super::kiem::Tb;
use super::soan;
use crate::server::auth::users::AuthUser;
use crate::server::databases::lookup::{SUA_CHUA, THIET_BI};
use crate::server::databases::routing;
use crate::server::du_lieu_chung::{sua as dlc, NHOM};
use crate::server::ghi_sheet::{self, dong_sua::DongSua};
use crate::server::ma_thiet_bi::{self, BangMa, DANG_DOI};
use crate::tool::kieu::KetQua;
use crate::tool::kieu_doi_ma::{DongKhac, KhoaKhac, LanKhac, TrangKhac, MOI_TRANG};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Noi {
    SuaChua,
    MaQr,
    DuLieuChung,
}

impl Noi {
    fn ten(self) -> &'static str {
        match self {
            Noi::SuaChua => "Lịch sử sửa chữa",
            Noi::MaQr => "Mã QR",
            Noi::DuLieuChung => "Dữ liệu chung",
        }
    }
}

/// Một dòng dữ liệu có ghi tên thiết bị. `id`: dòng lịch sử, mẫu QR hoặc mục; `nguon`: nguồn của mục Dữ liệu chung (nơi khác: rỗng).
#[derive(Clone, Debug)]
struct Cho {
    noi: Noi,
    id: Uuid,
    nguon: Uuid,
    ma: String,
    ten: String,
}

/// Một chỗ đã đổi, giữ đủ để trả lại.
#[derive(Clone, Debug, Serialize, Deserialize)]
struct DaDoi {
    noi: Noi,
    #[serde(with = "uuid_chu")]
    id: Uuid,
    #[serde(with = "uuid_chu")]
    nguon: Uuid,
    ma_cu: String,
    ma_moi: String,
    ten_cu: String,
    ten_moi: String,
}

/// `Uuid` của sqlx không bật serde: lưu thành chữ.
mod uuid_chu {
    use serde::{de::Error, Deserialize, Deserializer, Serializer};
    use sqlx::types::Uuid;
    pub fn serialize<S: Serializer>(u: &Uuid, s: S) -> Result<S::Ok, S::Error> {
        s.collect_str(u)
    }
    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Uuid, D::Error> {
        Uuid::parse_str(&String::deserialize(d)?).map_err(D::Error::custom)
    }
}

/// Bỏ khoảng trắng thừa, không phân biệt hoa thường; dấu tiếng Việt vẫn phân biệt.
fn chuan(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase()
}

/// Gom các dòng khác Danh sách. `an` = ID (in hoa) của thiết bị đã ẩn: vẫn là thiết bị có thật, không phải ID lạ.
fn gom<'a>(ds: &'a [Tb], bang: &BangMa, an: &HashSet<String>, cho: Vec<Cho>) -> Vec<(KhoaKhac, &'a Tb, Vec<Cho>)> {
    let theo_ma: HashMap<String, &Tb> = ds.iter().map(|t| (t.ma.to_uppercase(), t)).collect();
    let mut theo_ten: HashMap<String, Vec<&Tb>> = HashMap::new();
    for t in ds {
        theo_ten.entry(chuan(&t.ten)).or_default().push(t);
    }
    let mut ra: BTreeMap<(String, String, String), (&Tb, Vec<Cho>)> = BTreeMap::new();
    for c in cho {
        let ten = chuan(&c.ten);
        if ten.is_empty() {
            continue;
        }
        let nay = bang.nay(&c.ma).to_uppercase();
        let (tb, ma_khac) = match theo_ma.get(&nay) {
            Some(t) if chuan(&t.ten) == ten => continue,
            Some(t) => (*t, String::new()),
            // ID lạ: chỉ Lịch sử sửa chữa (QR, Dữ liệu chung có ID của thứ khác), và chỉ khi đúng một thiết bị mang tên này
            None if c.noi == Noi::SuaChua && !an.contains(&nay) => match theo_ten.get(&ten).map(Vec::as_slice) {
                Some([t]) => (*t, c.ma.to_uppercase()),
                _ => continue,
            },
            None => continue,
        };
        ra.entry((tb.ma.clone(), ma_khac, ten)).or_insert_with(|| (tb, Vec::new())).1.push(c);
    }
    ra.into_iter().map(|((_, ma_khac, ten), (t, v))| (KhoaKhac { thiet_bi: t.id.to_string(), ma_khac, ten }, t, v)).collect()
}

struct Bo {
    ds: Vec<Tb>,
    bang: BangMa,
    an: HashSet<String>,
    cho: Vec<Cho>,
    nhan: HashSet<KhoaKhac>,
}

async fn doc(main: &PgPool) -> Result<Bo, sqlx::Error> {
    let (tb, sc, dl) = (routing::pool_or(THIET_BI, main), routing::pool_or(SUA_CHUA, main), routing::pool_or(NHOM, main));
    type Hang = (Uuid, Option<Uuid>, String, String);
    let ds = sqlx::query_as::<_, (Uuid, String, String, bool)>("SELECT id, code, name, deleted_at IS NOT NULL FROM equipment ORDER BY code").fetch_all(&tb);
    let sua = sqlx::query_as::<_, Hang>("SELECT id, NULL::uuid, equipment_code, title FROM repair_log_entries WHERE equipment_code IS NOT NULL AND btrim(equipment_code) <> ''").fetch_all(&sc);
    let qr = sqlx::query_as::<_, Hang>("SELECT m.mau_id, NULL::uuid, m.ma, m.ten FROM qr_ma m JOIN qr_mau q ON q.id = m.mau_id AND NOT q.da_xoa").fetch_all(main);
    let nhan = sqlx::query_as::<_, (Uuid, String, String)>("SELECT thiet_bi_id, ma_khac, ten FROM ten_khac_nhan").fetch_all(main);
    let cu = sqlx::query_scalar::<_, String>("SELECT ma FROM ma_thiet_bi").fetch_all(main);
    let (ds, sua, qr, nhan, cu, bang) = tokio::try_join!(ds, sua, qr, nhan, cu, BangMa::doc(main))?;
    let ma: Vec<String> = ds.iter().map(|d| d.1.clone()).chain(cu).collect();
    let muc = sqlx::query_as::<_, Hang>("SELECT id, source_id, ma, ten FROM dlc_muc WHERE NOT ngung AND ma = ANY($1)").bind(&ma).fetch_all(&dl).await?;
    let cac = |noi: Noi, v: Vec<Hang>| v.into_iter().map(move |(id, nguon, ma, ten)| Cho { noi, id, nguon: nguon.unwrap_or_default(), ma, ten });
    let cho = cac(Noi::SuaChua, sua).chain(cac(Noi::MaQr, qr)).chain(cac(Noi::DuLieuChung, muc)).collect();
    Ok(Bo {
        an: ds.iter().filter(|d| d.3).map(|d| d.1.to_uppercase()).collect(),
        ds: ds.into_iter().filter(|d| !d.3).map(|(id, ma, ten, _)| Tb { id, ma, ten, nhom: String::new(), loai: String::new(), vi_tri: String::new() }).collect(),
        bang,
        cho,
        nhan: nhan.into_iter().map(|(t, ma_khac, ten)| KhoaKhac { thiet_bi: t.to_string(), ma_khac, ten }).collect(),
    })
}

/// `da_nhan`: xem các dòng đã chấp nhận.
pub async fn trang(main: &PgPool, da_nhan: bool, trang: usize) -> Result<TrangKhac, sqlx::Error> {
    let b = doc(main).await?;
    let (nhan, cho): (Vec<_>, Vec<_>) = gom(&b.ds, &b.bang, &b.an, b.cho).into_iter().partition(|g| b.nhan.contains(&g.0));
    let (so_cho, so_nhan) = (cho.len(), nhan.len());
    let dong = if da_nhan { nhan } else { cho };
    let dong = dong
        .into_iter()
        .skip(trang.max(1).saturating_sub(1).saturating_mul(MOI_TRANG))
        .take(MOI_TRANG)
        .map(|(khoa, t, v)| {
            let mut noi: BTreeMap<Noi, usize> = BTreeMap::new();
            v.iter().for_each(|c| *noi.entry(c.noi).or_default() += 1);
            DongKhac { khoa, ma: t.ma.clone(), ten: t.ten.clone(), ten_khac: v[0].ten.trim().to_string(), noi: noi.into_iter().map(|(n, s)| (n.ten().to_string(), s)).collect() }
        })
        .collect();
    Ok(TrangKhac { dong, cho: so_cho, nhan: so_nhan })
}

/// Ghi `ma_moi`, `ten_moi` vào từng chỗ, chỉ khi chỗ đó còn đúng chữ cũ. `lan`: lần đổi cần trả lại; `None` = lần đổi mới.
/// Trả về (số chỗ đã ghi, số dòng sẽ ghi lên Sheet, các câu báo chỗ không ghi được).
async fn ghi(main: &PgPool, me: &AuthUser, ds: Vec<DaDoi>, lan: Option<Uuid>) -> Result<Result<(usize, usize, Vec<String>), String>, sqlx::Error> {
    if ma_thiet_bi::dang_do(main).await? {
        return Ok(Err(DANG_DOI.into()));
    }
    let kho = match routing::writer_with(SUA_CHUA, main) {
        Ok(k) => k,
        Err(m) => return Ok(Err(m)),
    };
    let (dl, cho): (Vec<DaDoi>, Vec<DaDoi>) = ds.into_iter().partition(|d| d.noi == Noi::DuLieuChung);
    let mut xong: Vec<DaDoi> = Vec::new();
    let mut bao: Vec<String> = Vec::new();

    // Dữ liệu chung đi qua đường sửa của nó: có lịch sử riêng, ghi lên Google Sheet
    let mut theo: BTreeMap<Uuid, Vec<DaDoi>> = BTreeMap::new();
    for d in dl {
        theo.entry(d.nguon).or_default().push(d);
    }
    for (nguon, v) in theo {
        let n = match dlc::mo_nguon(main, nguon).await? {
            Ok(n) => n,
            Err(m) => {
                bao.push(m);
                continue;
            }
        };
        let id: Vec<Uuid> = v.iter().map(|d| d.id).collect();
        let nay: HashMap<Uuid, String> =
            sqlx::query_as("SELECT id, ten FROM dlc_muc WHERE id = ANY($1) AND NOT ngung").bind(&id).fetch_all(&routing::pool_or(NHOM, main)).await?.into_iter().collect();
        let v: Vec<DaDoi> = v.into_iter().filter(|d| nay.get(&d.id) == Some(&d.ten_cu)).collect();
        if v.is_empty() {
            continue;
        }
        let viec = v.iter().map(|d| dlc::Doi::Sua(d.id, [("ten".to_string(), Some(d.ten_moi.clone()))].into())).collect();
        match dlc::ap(main, me.id, &n, "Đổi tên theo Danh sách thiết bị", viec).await? {
            Err(m) => bao.push(m),
            Ok(k) => {
                bao.extend(k.loi);
                let sau: HashMap<Uuid, String> = sqlx::query_as("SELECT id, ten FROM dlc_muc WHERE id = ANY($1)").bind(&id).fetch_all(&routing::pool_or(NHOM, main)).await?.into_iter().collect();
                let da: Vec<DaDoi> = v.into_iter().filter(|d| sau.get(&d.id) == Some(&d.ten_moi)).collect();
                let khoa: Vec<String> = da.iter().map(|d| dlc::khoa_viec(nguon, "ten", &d.ma_cu)).collect();
                sqlx::query("UPDATE sheet_cho_ghi SET da_duyet_boi = $1 WHERE kind = $2 AND viec = 'SUA' AND khoa = ANY($3) AND trang_thai = 'CHO_DUYET'").bind(me.id).bind(ghi_sheet::DU_LIEU_CHUNG).bind(&khoa).execute(main).await?;
                xong.extend(da);
            }
        }
    }

    // Dòng Sheet nhận ra bằng dấu vân tay: không xen với một lượt đồng bộ hoặc ghi Sheet
    let _khoa = ghi_sheet::khoa().await;
    let mut tx = main.begin().await?;
    let mut sc = kho.pool.begin().await?;
    for d in cho {
        let n = match d.noi {
            Noi::SuaChua => sqlx::query("UPDATE repair_log_entries SET equipment_code = $4, title = $5 WHERE id = $1 AND equipment_code = $2 AND title = $3").bind(d.id).bind(&d.ma_cu).bind(&d.ten_cu).bind(&d.ma_moi).bind(&d.ten_moi).execute(&mut *sc).await?,
            _ => sqlx::query("UPDATE qr_ma SET ten = $4 WHERE mau_id = $1 AND ma = $2 AND ten = $3").bind(d.id).bind(&d.ma_cu).bind(&d.ten_cu).bind(&d.ten_moi).execute(&mut *tx).await?,
        };
        if n.rows_affected() > 0 {
            xong.push(d);
        }
    }
    let sua: Vec<DongSua> = xong
        .iter()
        .filter(|d| d.noi == Noi::SuaChua)
        .map(|d| DongSua { id: d.id, ma_cu: d.ma_cu.clone(), ma_moi: d.ma_moi.clone(), ten_cu: d.ten_cu.clone(), ten_moi: d.ten_moi.clone() })
        .collect();
    let cho_sheet = ghi_sheet::dong_sua::cho_duyet(main, &mut tx, me.id, &sua).await? + xong.iter().filter(|d| d.noi == Noi::DuLieuChung).count();
    let so = xong.len();
    if so > 0 {
        match lan {
            None => sqlx::query("INSERT INTO ten_khac_lan (nguoi, dong) VALUES ($1, $2)").bind(&me.username).bind(Json(&xong)).execute(&mut *tx).await?,
            Some(id) => sqlx::query("UPDATE ten_khac_lan SET da_tra_lai = true WHERE id = $1").bind(id).execute(&mut *tx).await?,
        };
        let ke = xong.iter().map(ke_dong).collect::<HashSet<_>>().into_iter().take(5).collect::<Vec<_>>().join("; ");
        sqlx::query("INSERT INTO maintenance_history (user_id, entity_type, action, summary) VALUES ($1, 'equipment', 'UPDATE', $2)")
            .bind(me.id)
            .bind(format!("{} {so} chỗ theo Danh sách thiết bị: {ke}", if lan.is_some() { "Trả lại tên, ID của" } else { "Đổi tên, ID ở" }))
            .execute(&mut *tx)
            .await?;
    }
    // Ghi lại lần đổi trước: database kia lưu không được thì trả lại cũng không đụng nhầm (chỉ đổi chỗ còn đúng chữ)
    tx.commit().await?;
    sc.commit().await?;
    for kind in [ghi_sheet::SUA_CHUA, ghi_sheet::DU_LIEU_CHUNG] {
        ghi_sheet::ghi_nen(main, kind);
    }
    bao.sort();
    bao.dedup();
    Ok(Ok((so, cho_sheet, bao)))
}

fn ke_dong(d: &DaDoi) -> String {
    let ma = if d.ma_cu == d.ma_moi { d.ma_moi.clone() } else { format!("{} → {}", d.ma_cu, d.ma_moi) };
    if d.ten_cu == d.ten_moi {
        ma
    } else {
        format!("{ma}: {} → {}", d.ten_cu, d.ten_moi)
    }
}

fn cau_cho(n: usize) -> String {
    if n == 0 { String::new() } else { format!(" App đang ghi {n} dòng lên Google Sheet.") }
}

fn cau(dau: String, bao: &[String]) -> String {
    if bao.is_empty() {
        dau
    } else {
        format!("{dau} {}", bao.iter().take(3).cloned().collect::<Vec<_>>().join(" "))
    }
}

/// "Đổi theo Danh sách": mọi chỗ của các dòng đã chọn về đúng ID, tên trong Danh sách thiết bị.
pub async fn doi(main: &PgPool, me: &AuthUser, khoa: &[KhoaKhac]) -> Result<KetQua, sqlx::Error> {
    let chon: HashSet<&KhoaKhac> = khoa.iter().collect();
    let b = doc(main).await?;
    let mut ds = Vec::new();
    for (k, t, v) in gom(&b.ds, &b.bang, &b.an, b.cho) {
        if chon.contains(&k) {
            // Mã QR giữ nguyên mã: đó là khóa của tem đã in
            ds.extend(v.into_iter().map(|c| DaDoi { ma_moi: if c.noi == Noi::SuaChua { t.ma.clone() } else { c.ma.clone() }, noi: c.noi, id: c.id, nguon: c.nguon, ma_cu: c.ma, ten_cu: c.ten, ten_moi: t.ten.clone() }));
        }
    }
    Ok(match ghi(main, me, ds, None).await? {
        Err(m) => KetQua::loi(m),
        Ok((0, _, bao)) => KetQua::loi(cau("Chưa đổi được chỗ nào.".into(), &bao)),
        Ok((so, cho, bao)) => KetQua { ok: true, canh_bao: !bao.is_empty(), message: cau(format!("Đã đổi {so} chỗ.{}", cau_cho(cho)), &bao), ..Default::default() },
    })
}

/// Chấp nhận (hoặc thôi chấp nhận) các dòng đã chọn. Dữ liệu giữ nguyên.
pub async fn nhan(main: &PgPool, me: &AuthUser, khoa: &[KhoaKhac], nhan: bool) -> Result<KetQua, sqlx::Error> {
    let ds: Vec<(Uuid, &str, &str)> = khoa.iter().filter_map(|k| Some((Uuid::parse_str(&k.thiet_bi).ok()?, k.ma_khac.as_str(), k.ten.as_str()))).collect();
    let id: Vec<Uuid> = ds.iter().map(|d| d.0).collect();
    let ma: Vec<&str> = ds.iter().map(|d| d.1).collect();
    let ten: Vec<&str> = ds.iter().map(|d| d.2).collect();
    let sql = if nhan {
        "INSERT INTO ten_khac_nhan (thiet_bi_id, ma_khac, ten, nguoi) SELECT *, $4 FROM UNNEST($1::uuid[], $2::text[], $3::text[]) ON CONFLICT DO NOTHING"
    } else {
        "DELETE FROM ten_khac_nhan WHERE (thiet_bi_id, ma_khac, ten) IN (SELECT * FROM UNNEST($1::uuid[], $2::text[], $3::text[])) AND $4 <> ''"
    };
    let n = sqlx::query(sql).bind(&id).bind(&ma).bind(&ten).bind(&me.username).execute(main).await?.rows_affected();
    Ok(KetQua { ok: true, message: format!("{} {n} dòng.", if nhan { "Đã chấp nhận" } else { "Đã báo lại" }), ..Default::default() })
}

/// "Lấy tên này": điền vào ô Tên mới của bảng đang soạn; đổi thật thì vẫn qua Xem trước.
pub async fn lay_ten(main: &PgPool, me: &AuthUser, id: &str, ten: &str) -> Result<KetQua, sqlx::Error> {
    let Ok(tb) = Uuid::parse_str(id) else { return Ok(KetQua::loi("Không tìm thấy thiết bị này.")) };
    let ma: Option<String> = sqlx::query_scalar("SELECT ma_moi FROM doi_ma_nhap WHERE nguoi_id = $1 AND thiet_bi_id = $2").bind(me.id).bind(tb).fetch_optional(main).await?;
    let k = soan::sua(main, me.id, id, &ma.unwrap_or_default(), ten).await?;
    Ok(if k.ok { KetQua { message: "Đã điền Tên mới ở bảng phía trên. Bấm Xem trước và đổi để đổi.".into(), ..k } } else { k })
}

pub async fn cac_lan(main: &PgPool) -> Result<Vec<LanKhac>, sqlx::Error> {
    let r: Vec<(Uuid, String, String, Json<Vec<DaDoi>>, bool)> =
        sqlx::query_as("SELECT id, to_char(luc AT TIME ZONE 'Asia/Ho_Chi_Minh', 'DD/MM/YYYY HH24:MI'), nguoi, dong, da_tra_lai FROM ten_khac_lan ORDER BY luc DESC, id LIMIT 20").fetch_all(main).await?;
    Ok(r.into_iter()
        .map(|(id, luc, nguoi, dong, da_tra_lai)| {
            let mut ke: BTreeMap<String, usize> = BTreeMap::new();
            dong.0.iter().for_each(|d| *ke.entry(format!("{} · {}", ke_dong(d), d.noi.ten())).or_default() += 1);
            let du = ke.len().saturating_sub(100);
            let mut ke: Vec<String> = ke.into_iter().take(100).map(|(k, n)| format!("{k}: {n}")).collect();
            if du > 0 {
                ke.push(format!("Còn {du} dòng nữa."));
            }
            LanKhac { id: id.to_string(), luc, nguoi, so: dong.0.len(), da_tra_lai, ke }
        })
        .collect())
}

/// Trả lại một lần đổi. Chỗ đã sửa tiếp sau đó thì giữ nguyên.
pub async fn tra_lai(main: &PgPool, me: &AuthUser, id: &str) -> Result<KetQua, sqlx::Error> {
    let Ok(id) = Uuid::parse_str(id) else { return Ok(KetQua::loi("Không tìm thấy lần đổi này.")) };
    let r: Option<Json<Vec<DaDoi>>> = sqlx::query_scalar("SELECT dong FROM ten_khac_lan WHERE id = $1 AND NOT da_tra_lai").bind(id).fetch_optional(main).await?;
    let Some(Json(dong)) = r else { return Ok(KetQua::loi("Lần này đã trả lại rồi.")) };
    let tong = dong.len();
    let nguoc = dong.into_iter().map(|d| DaDoi { ma_cu: d.ma_moi, ma_moi: d.ma_cu, ten_cu: d.ten_moi, ten_moi: d.ten_cu, ..d }).collect();
    Ok(match ghi(main, me, nguoc, Some(id)).await? {
        Err(m) => KetQua::loi(m),
        Ok((0, _, bao)) => KetQua::loi(cau("Các chỗ này đã sửa tiếp, không còn gì để trả lại.".into(), &bao)),
        Ok((so, cho, bao)) => {
            let giu = if so < tong { format!(" Giữ nguyên {} chỗ đã sửa tiếp hoặc chưa sửa được.", tong - so) } else { String::new() };
            KetQua { ok: true, canh_bao: so < tong, message: cau(format!("Đã trả lại {so} chỗ.{giu}{}", cau_cho(cho)), &bao), ..Default::default() }
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gom_dung_cho_khac() {
        let tb = |n: u8, ma: &str, ten: &str| Tb { id: Uuid::from_bytes([n; 16]), ma: ma.into(), ten: ten.into(), nhom: String::new(), loai: String::new(), vi_tri: String::new() };
        let ds = [tb(1, "B1", "Bơm nước"), tb(2, "A2", "Quạt"), tb(3, "A3", "Loa"), tb(4, "A4", "Loa")];
        let bang = BangMa::thu(&[("A1", "B1", "A1"), ("B1", "B1", "A1")]);
        let c = |noi, ma: &str, ten: &str| Cho { noi, id: Uuid::nil(), nguon: Uuid::nil(), ma: ma.into(), ten: ten.into() };
        let cho = vec![
            c(Noi::SuaChua, "B1", " bơm  NƯỚC "),   // chỉ khác hoa thường, khoảng trắng
            c(Noi::SuaChua, "a1", "Bơm cũ"),        // ID cũ vẫn về đúng thiết bị
            c(Noi::MaQr, "B1", "bơm cũ"),
            c(Noi::SuaChua, "B1", ""),
            c(Noi::SuaChua, "X9", "quạt"),          // ID lạ, đúng một thiết bị mang tên này
            c(Noi::SuaChua, "X9", "Loa"),           // hai thiết bị cùng tên: không đoán
            c(Noi::SuaChua, "AN", "Quạt"),          // thiết bị đã ẩn
            c(Noi::MaQr, "X9", "Quạt"),             // tem của thứ khác
        ];
        let g = gom(&ds, &bang, &HashSet::from(["AN".to_string()]), cho);
        let v: Vec<(&str, &str, &str, usize)> = g.iter().map(|(k, t, v)| (t.ma.as_str(), k.ma_khac.as_str(), k.ten.as_str(), v.len())).collect();
        assert_eq!(v, [("A2", "X9", "quạt", 1), ("B1", "", "bơm cũ", 2)]);
    }
}
