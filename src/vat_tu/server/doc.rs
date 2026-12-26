//! Đọc: số còn, danh sách, chi tiết, phiếu, kiểm kê, tổng quan.

use std::collections::{HashMap, HashSet};

use chrono::{DateTime, Datelike, NaiveDate, Utc};
use leptos::prelude::ServerFnError;
use sqlx::types::Uuid;
use sqlx::{PgConnection, PgPool};

use super::{du_lieu, loi_he_thong};
use crate::components::ui::day::Day;
use crate::components::ui::period::{Period, PeriodQuery};
use crate::server::auto_plan::today_vn;
use crate::vat_tu::api::*;
use crate::vat_tu::logic::{gon, Muc};

/// Số còn của từng vật tư ở từng kho = lần kiểm kê gần nhất + nhập - xuất sau đó. Kho chưa kiểm kê thì tính từ 0.
/// `$1` = NULL (mọi vật tư) hoặc id một vật tư.
const SO_CON: &str = "WITH goc AS ( \
       SELECT DISTINCT ON (vat_tu_id, kho_id) vat_tu_id, kho_id, luc, stt, so_luong FROM vat_tu_phieu \
       WHERE viec = 'KIEM' AND ($1::uuid IS NULL OR vat_tu_id = $1) ORDER BY vat_tu_id, kho_id, luc DESC, stt DESC), \
     doi AS ( \
       SELECT vat_tu_id, kho_id, luc, stt, CASE WHEN viec = 'NHAP' THEN so_luong ELSE -so_luong END AS so FROM vat_tu_phieu \
       WHERE viec <> 'KIEM' AND ($1::uuid IS NULL OR vat_tu_id = $1) \
       UNION ALL SELECT vat_tu_id, kho_den, luc, stt, so_luong FROM vat_tu_phieu WHERE viec = 'CHUYEN' AND ($1::uuid IS NULL OR vat_tu_id = $1)), \
     cap AS (SELECT vat_tu_id, kho_id FROM goc UNION SELECT vat_tu_id, kho_id FROM doi) \
     SELECT c.vat_tu_id, c.kho_id, (coalesce(max(g.so_luong), 0) + coalesce(sum(d.so), 0))::float8 AS con, max(g.luc) AS kiem \
     FROM cap c LEFT JOIN goc g USING (vat_tu_id, kho_id) \
     LEFT JOIN doi d ON d.vat_tu_id = c.vat_tu_id AND d.kho_id = c.kho_id AND (g.luc IS NULL OR (d.luc, d.stt) > (g.luc, g.stt)) \
     GROUP BY c.vat_tu_id, c.kho_id";

type DongCon = (Uuid, Uuid, f64, Option<DateTime<Utc>>);

/// Số còn ở một kho: `(số, đã kiểm kê ở kho nào đó chưa)`.
pub async fn con_o_kho(c: &mut PgConnection, vat_tu: Uuid, kho: Uuid) -> Result<(f64, bool), sqlx::Error> {
    let ds: Vec<DongCon> = sqlx::query_as(SO_CON).bind(Some(vat_tu)).fetch_all(c).await?;
    Ok((ds.iter().find(|d| d.1 == kho).map_or(0.0, |d| d.2), ds.iter().any(|d| d.3.is_some())))
}

fn gio_vn(t: DateTime<Utc>) -> chrono::NaiveDateTime {
    t.naive_utc() + chrono::Duration::hours(7)
}

type DongVatTu = (Uuid, String, String, String, String, String, String, Option<f64>, String, i32, Option<Uuid>);

/// Mọi vật tư (hoặc một), kèm số còn từng kho; xếp theo tên.
pub async fn tat_ca(p: &PgPool, mot: Option<Uuid>) -> Result<Vec<VatTu>, sqlx::Error> {
    let vt = sqlx::query_as::<_, DongVatTu>(
        "SELECT v.id, v.ma, v.ten, v.quy_cach, v.nhom, v.loai, v.dvt, v.toi_thieu::float8, v.ghi_chu, v.ban, a.id \
         FROM vat_tu v LEFT JOIN vat_tu_anh a ON a.vat_tu_id = v.id AND a.phieu_id IS NULL WHERE $1::uuid IS NULL OR v.id = $1",
    )
    .bind(mot)
    .fetch_all(p);
    let con = sqlx::query_as::<_, DongCon>(SO_CON).bind(mot).fetch_all(p);
    let kho = sqlx::query_as::<_, (Uuid, String)>("SELECT id, ten FROM vat_tu_kho").fetch_all(p);
    let (vt, con, kho) = futures_util::try_join!(vt, con, kho)?;
    let kho: HashMap<Uuid, String> = kho.into_iter().collect();
    let mut theo: HashMap<Uuid, Vec<ConKho>> = HashMap::new();
    for (v, k, con, kiem) in con {
        let kiem = kiem.map(|t| gio_vn(t).format("%d/%m/%Y").to_string()).unwrap_or_default();
        theo.entry(v).or_default().push(ConKho { kho_id: k.to_string(), kho: kho.get(&k).cloned().unwrap_or_default(), con, kiem });
    }
    let mut ra: Vec<VatTu> = vt
        .into_iter()
        .map(|(id, ma, ten, quy_cach, nhom, loai, dvt, toi_thieu, ghi_chu, ban, anh)| {
            let mut kho = theo.remove(&id).unwrap_or_default();
            kho.sort_by(|a, b| b.con.total_cmp(&a.con).then_with(|| a.kho.cmp(&b.kho)));
            let con = kho.iter().any(|k| !k.kiem.is_empty()).then(|| kho.iter().map(|k| k.con).sum());
            VatTu { id: id.to_string(), ma, ten, quy_cach, nhom, loai, dvt, toi_thieu, ghi_chu, anh: anh.map(|a| a.to_string()), con, kho, ban }
        })
        .collect();
    ra.sort_by_cached_key(|v| (gon(&v.ten), v.ma.clone()));
    Ok(ra)
}

/// Lọc như ô chọn trên trang; dùng chung cho danh sách và file xuất.
pub fn loc(ds: Vec<VatTu>, l: &Loc) -> Vec<VatTu> {
    let tu: Vec<String> = gon(&l.tim).split(' ').filter(|t| !t.is_empty()).map(String::from).collect();
    ds.into_iter()
        .filter(|v| {
            let chu = gon(&format!("{} {} {}", v.ma, v.ten, v.quy_cach));
            tu.iter().all(|t| chu.contains(t))
                && (l.loai.is_empty() || v.loai == l.loai)
                && (l.nhom.is_empty() || v.nhom == l.nhom)
                && (l.kho.is_empty() || v.kho.iter().any(|k| k.kho_id == l.kho && k.con != 0.0))
                && (l.muc.is_empty() || Muc::cua(v.con, v.toi_thieu).ma() == l.muc)
        })
        .collect()
}

pub async fn danh_sach(l: &Loc) -> Result<TrangVatTu, ServerFnError> {
    let ds = tat_ca(&du_lieu(), None).await.map_err(loi_he_thong)?;
    let tat_ca = ds.len();
    let ds = loc(ds, l);
    let tong = ds.len();
    let so_trang = tong.div_ceil(MOI_TRANG).max(1);
    let trang = l.trang.clamp(1, so_trang);
    Ok(TrangVatTu { dong: ds.into_iter().skip((trang - 1) * MOI_TRANG).take(MOI_TRANG).collect(), tong, trang, so_trang, tat_ca })
}

pub async fn lua_chon() -> Result<LuaChon, ServerFnError> {
    let p = du_lieu();
    let kho = sqlx::query_as::<_, (Uuid, String, i64)>("SELECT k.id, k.ten, (SELECT count(*) FROM vat_tu_phieu f WHERE f.kho_id = k.id OR f.kho_den = k.id) FROM vat_tu_kho k").fetch_all(&p);
    let nhom = sqlx::query_scalar::<_, String>("SELECT DISTINCT nhom FROM vat_tu WHERE nhom <> '' ORDER BY nhom").fetch_all(&p);
    let dvt = sqlx::query_scalar::<_, String>("SELECT dvt FROM vat_tu WHERE dvt <> '' GROUP BY dvt ORDER BY count(*) DESC, dvt LIMIT 30").fetch_all(&p);
    let (kho, nhom, dvt) = futures_util::try_join!(kho, nhom, dvt).map_err(loi_he_thong)?;
    let mut kho: Vec<Kho> = kho.into_iter().map(|(id, ten, so_phieu)| Kho { id: id.to_string(), ten, so_phieu }).collect();
    kho.sort_by_cached_key(|k| gon(&k.ten));
    Ok(LuaChon { kho, nhom, dvt })
}

#[derive(sqlx::FromRow)]
struct DongPhieu {
    id: Uuid,
    viec: String,
    vat_tu_id: Uuid,
    ma: String,
    ten: String,
    dvt: String,
    so_luong: f64,
    theo_so: Option<f64>,
    kho: String,
    kho_den: Option<String>,
    luc: DateTime<Utc>,
    dung_cho: String,
    tinh_trang: String,
    ghi_chu: String,
    nguoi_ten: String,
    anh: Vec<Uuid>,
}

const COT_PHIEU: &str = "SELECT f.id, f.viec, f.vat_tu_id, v.ma, v.ten, v.dvt, f.so_luong::float8 AS so_luong, f.theo_so::float8 AS theo_so, k.ten AS kho, d.ten AS kho_den, \
     f.luc, f.dung_cho, f.tinh_trang, f.ghi_chu, f.nguoi_ten, ARRAY(SELECT a.id FROM vat_tu_anh a WHERE a.phieu_id = f.id ORDER BY a.tao_luc) AS anh \
     FROM vat_tu_phieu f JOIN vat_tu v ON v.id = f.vat_tu_id JOIN vat_tu_kho k ON k.id = f.kho_id LEFT JOIN vat_tu_kho d ON d.id = f.kho_den";

/// Lượt đưa từ Sheet cũ chỉ ghi ngày thì không có giờ (lưu 00:00), chỉ hiện ngày.
fn ngay_gio(t: DateTime<Utc>) -> String {
    let t = gio_vn(t);
    t.format(if t.time() == chrono::NaiveTime::MIN { "%d/%m/%Y" } else { "%d/%m/%Y %H:%M" }).to_string()
}

fn sang_phieu(d: DongPhieu) -> Phieu {
    Phieu {
        id: d.id.to_string(),
        viec: d.viec,
        vat_tu_id: d.vat_tu_id.to_string(),
        ma: d.ma,
        ten: d.ten,
        dvt: d.dvt,
        so_luong: d.so_luong,
        theo_so: d.theo_so,
        kho: d.kho,
        kho_den: d.kho_den.unwrap_or_default(),
        luc: ngay_gio(d.luc),
        dung_cho: d.dung_cho,
        tinh_trang: d.tinh_trang,
        ghi_chu: d.ghi_chu,
        nguoi: d.nguoi_ten,
        anh: d.anh.into_iter().map(|a| a.to_string()).collect(),
    }
}

pub async fn chi_tiet(id: &str) -> Result<Option<ChiTiet>, ServerFnError> {
    let Ok(id) = Uuid::parse_str(id) else { return Ok(None) };
    let p = du_lieu();
    let ls = format!("{COT_PHIEU} WHERE f.vat_tu_id = $1 ORDER BY f.luc DESC, f.stt DESC LIMIT 200");
    let dem = sqlx::query_as::<_, (i64, i64)>("SELECT (SELECT count(*) FROM vat_tu_phieu WHERE vat_tu_id = $1), (SELECT count(*) FROM vat_tu_anh WHERE vat_tu_id = $1)").bind(id).fetch_one(&p);
    let ls = sqlx::query_as::<_, DongPhieu>(&ls).bind(id).fetch_all(&p);
    let (mut vt, ls, (so_phieu, so_anh)) = futures_util::try_join!(tat_ca(&p, Some(id)), ls, dem).map_err(loi_he_thong)?;
    Ok(vt.pop().map(|vat_tu| ChiTiet { vat_tu, lich_su: ls.into_iter().map(sang_phieu).collect(), so_phieu, so_anh }))
}

fn ky(k: Option<&str>, nam: Option<i32>) -> Period {
    PeriodQuery::from_raw(k, nam).resolve(Day::from(today_vn()))
}

/// Đầu và cuối (không gồm) của kỳ, theo giờ Việt Nam.
fn khoang(p: Period) -> (DateTime<Utc>, DateTime<Utc>) {
    let (a, b) = p.range();
    let ngay = |d: Day| d.to_naive().unwrap_or_default();
    (dau_ngay(ngay(a)), dau_ngay(ngay(b) + chrono::Duration::days(1)))
}

pub fn dau_ngay(d: NaiveDate) -> DateTime<Utc> {
    (d.and_time(chrono::NaiveTime::MIN) - chrono::Duration::hours(7)).and_utc()
}

/// Mọi phiếu của kỳ và bộ lọc, mới nhất trước.
pub async fn cac_phieu(p: &PgPool, l: &LocPhieu, tu: i64, toi_da: i64) -> Result<(Vec<Phieu>, i64), sqlx::Error> {
    let (a, b) = khoang(ky(l.ky.as_deref(), l.nam));
    let viec: Vec<&str> = if l.viec.is_empty() { vec!["NHAP", "XUAT", "CHUYEN"] } else { vec![&l.viec] };
    let kho = Uuid::parse_str(&l.kho).ok();
    // Tìm không phân biệt dấu: lấy trước các vật tư khớp chữ, phần còn lại lọc trong câu lệnh
    let tim = gon(&l.tim);
    let khop: Option<Vec<Uuid>> = if tim.is_empty() {
        None
    } else {
        let v: Vec<(Uuid, String, String)> = sqlx::query_as("SELECT id, ma, ten FROM vat_tu").fetch_all(p).await?;
        Some(v.into_iter().filter(|(_, ma, ten)| gon(&format!("{ma} {ten}")).contains(&tim)).map(|v| v.0).collect())
    };
    const LOC: &str = "f.luc >= $1 AND f.luc < $2 AND f.viec = ANY($3) AND ($4::uuid IS NULL OR f.kho_id = $4 OR f.kho_den = $4) \
         AND ($5::uuid[] IS NULL OR f.vat_tu_id = ANY($5) OR upper(f.dung_cho) LIKE '%' || upper($6) || '%')";
    let chu = l.tim.trim().replace(['%', '_', '\\'], "");
    // Chỉ có ký tự đặc biệt thì không so ô "Dùng cho" (chuỗi rỗng khớp mọi dòng)
    let chu = if chu.is_empty() { "\u{1}".to_string() } else { chu };
    let tong = format!("SELECT count(*) FROM vat_tu_phieu f WHERE {LOC}");
    let tong = sqlx::query_scalar::<_, i64>(&tong).bind(a).bind(b).bind(&viec).bind(kho).bind(&khop).bind(&chu).fetch_one(p);
    let ds = format!("{COT_PHIEU} WHERE {LOC} ORDER BY f.luc DESC, f.stt DESC OFFSET $7 LIMIT $8");
    let ds = sqlx::query_as::<_, DongPhieu>(&ds).bind(a).bind(b).bind(&viec).bind(kho).bind(&khop).bind(&chu).bind(tu).bind(toi_da).fetch_all(p);
    let (tong, ds) = futures_util::try_join!(tong, ds)?;
    Ok((ds.into_iter().map(sang_phieu).collect(), tong))
}

pub fn ten_ky(l: &LocPhieu) -> String {
    ky(l.ky.as_deref(), l.nam).label()
}

pub async fn phieu(l: &LocPhieu) -> Result<TrangPhieu, ServerFnError> {
    let moi = MOI_TRANG as i64;
    let trang = l.trang.clamp(1, 1_000_000);
    let (dong, tong) = cac_phieu(&du_lieu(), l, (trang - 1) * moi, moi).await.map_err(loi_he_thong)?;
    Ok(TrangPhieu { dong, tong, trang, so_trang: ((tong + moi - 1) / moi).max(1), ky: ten_ky(l) })
}

/// Vật tư thuộc một kho: đang có số khác 0 ở kho đó, hoặc đã được đếm ở đó trong tháng.
pub async fn kiem_ke(kho: &str, thang: &str) -> Result<BangKiem, ServerFnError> {
    let hom_nay = today_vn();
    let dau = NaiveDate::parse_from_str(&format!("{thang}-01"), "%Y-%m-%d").unwrap_or(hom_nay).with_day(1).unwrap_or(hom_nay);
    let thang_nay = (dau.year(), dau.month()) == (hom_nay.year(), hom_nay.month());
    let p = du_lieu();
    let cu: Vec<NaiveDate> =
        sqlx::query_scalar("SELECT DISTINCT date_trunc('month', luc AT TIME ZONE 'Asia/Ho_Chi_Minh')::date AS t FROM vat_tu_phieu WHERE viec = 'KIEM' ORDER BY t DESC").fetch_all(&p).await.map_err(loi_he_thong)?;
    let nay = hom_nay.with_day(1).unwrap_or(hom_nay);
    let cac_thang = std::iter::once(nay).chain(cu.into_iter().filter(|t| *t < nay)).map(|t| (t.format("%Y-%m").to_string(), format!("Tháng {}/{}", t.month(), t.year()))).collect();
    let Ok(id) = Uuid::parse_str(kho) else { return Ok(BangKiem { thang_nay, cac_thang, ..Default::default() }) };
    let sau = dau.checked_add_months(chrono::Months::new(1)).unwrap_or(dau);
    type Dem = (Uuid, f64, Option<f64>, String, String, DateTime<Utc>);
    let dem = sqlx::query_as::<_, Dem>(
        "SELECT DISTINCT ON (vat_tu_id) vat_tu_id, so_luong::float8, theo_so::float8, tinh_trang, nguoi_ten, luc FROM vat_tu_phieu \
         WHERE viec = 'KIEM' AND kho_id = $1 AND luc >= $2 AND luc < $3 ORDER BY vat_tu_id, luc DESC, stt DESC",
    )
    .bind(id)
    .bind(dau_ngay(dau))
    .bind(dau_ngay(sau))
    .fetch_all(&p);
    let ten = sqlx::query_scalar::<_, String>("SELECT ten FROM vat_tu_kho WHERE id = $1").bind(id).fetch_optional(&p);
    let (vt, dem, ten) = futures_util::try_join!(tat_ca(&p, None), dem, ten).map_err(loi_he_thong)?;
    let mut dem: HashMap<String, Dem> = dem.into_iter().map(|d| (d.0.to_string(), d)).collect();
    let dong = vt
        .into_iter()
        .filter_map(|v| {
            let con = v.kho.iter().find(|k| k.kho_id == kho).map(|k| k.con);
            let d = dem.remove(&v.id);
            // Tháng cũ: chỉ hiện lượt đã đếm, vì số theo sổ hiện tại không phải số của tháng đó
            if d.is_none() && (!thang_nay || con.is_none_or(|c| c == 0.0)) {
                return None;
            }
            let (theo_so, so, tinh_trang, nguoi, luc) = match d {
                Some((_, so, ts, tt, ng, luc)) => (ts, Some(so), tt, ng, ngay_gio(luc)),
                None => (con, None, String::new(), String::new(), String::new()),
            };
            Some(DongKiem { vat_tu_id: v.id, ma: v.ma, ten: v.ten, dvt: v.dvt, anh: v.anh, theo_so, dem: so, tinh_trang, nguoi, luc })
        })
        .collect();
    Ok(BangKiem { kho: ten.unwrap_or_default(), dong, thang_nay, cac_thang })
}

pub async fn tong_quan(k: Option<String>, nam: Option<i32>) -> Result<TongQuan, ServerFnError> {
    tong_quan_cua(&du_lieu(), ky(k.as_deref(), nam)).await.map_err(loi_he_thong)
}

pub async fn tong_quan_cua(p: &PgPool, ky: Period) -> Result<TongQuan, sqlx::Error> {
    let (a, b) = khoang(ky);
    let so_xuat = sqlx::query_scalar::<_, i64>("SELECT count(*) FROM vat_tu_phieu WHERE viec = 'XUAT' AND luc >= $1 AND luc < $2").bind(a).bind(b).fetch_one(p);
    let nhieu = sqlx::query_as::<_, (Uuid, String, String, f64)>(
        "SELECT v.id, v.ten, v.dvt, sum(f.so_luong)::float8 FROM vat_tu_phieu f JOIN vat_tu v ON v.id = f.vat_tu_id \
         WHERE f.viec = 'XUAT' AND f.luc >= $1 AND f.luc < $2 GROUP BY v.id ORDER BY sum(f.so_luong) DESC, v.ten LIMIT 10",
    )
    .bind(a)
    .bind(b)
    .fetch_all(p);
    let (ds, so_xuat, nhieu) = futures_util::try_join!(tat_ca(p, None), so_xuat, nhieu)?;
    let muc = |m: Muc| ds.iter().filter(|v| Muc::cua(v.con, v.toi_thieu) == m).count() as i64;
    let (het, sap_het, chua_kiem) = (muc(Muc::Het), muc(Muc::SapHet), muc(Muc::ChuaKiem));
    let so_vat_tu = ds.len() as i64;
    let mut can_mua: Vec<VatTu> = ds.into_iter().filter(|v| matches!(Muc::cua(v.con, v.toi_thieu), Muc::Het | Muc::SapHet)).collect();
    can_mua.sort_by_key(|v| Muc::cua(v.con, v.toi_thieu) == Muc::SapHet);
    Ok(TongQuan {
        so_vat_tu,
        het,
        sap_het,
        chua_kiem,
        so_xuat,
        ky: ky.label(),
        can_mua,
        dung_nhieu: nhieu.into_iter().map(|(id, ten, dvt, so)| (id.to_string(), ten, dvt, so)).collect(),
    })
}

/// Các mã đã có (viết hoa).
pub async fn cac_ma(c: &mut PgConnection) -> Result<HashSet<String>, sqlx::Error> {
    Ok(sqlx::query_scalar::<_, String>("SELECT upper(ma) FROM vat_tu").fetch_all(c).await?.into_iter().collect())
}
