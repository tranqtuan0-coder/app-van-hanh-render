//! Đọc: số còn, danh sách, chi tiết, phiếu, kiểm kê, tổng quan.

use std::collections::{BTreeSet, HashMap, HashSet};

use chrono::{DateTime, Datelike, NaiveDate, Utc};
use leptos::prelude::ServerFnError;
use sqlx::types::Uuid;
use sqlx::{PgConnection, PgPool};

use super::{du_lieu, loi_he_thong};
use crate::components::ui::day::Day;
use crate::components::ui::period::{Period, PeriodQuery};
use crate::api::auth::feature_allowed;
use crate::server::auth::users::AuthUser;
use crate::server::auto_plan::today_vn;
use crate::server::han_sua;
use crate::vat_tu::api::*;
use crate::vat_tu::logic::{gon, Muc};

/// Số còn của từng vật tư ở từng kho = số đã chốt ở lần kiểm kê gần nhất + nhập - xuất sau đó. Kho chưa kiểm kê thì tính từ 0.
/// Ba cách tính tồn chỉ khác nhau ở số được chốt lúc kiểm kê (`ghi::ghi_phieu`), nên đổi cách tính không làm đổi số cũ.
/// `$1` = NULL (mọi vật tư) hoặc id một vật tư; `$2` = NULL (bây giờ) hoặc chỉ tính các lượt trước lúc đó.
const SO_CON: &str = "WITH goc AS ( \
       SELECT DISTINCT ON (vat_tu_id, kho_id) vat_tu_id, kho_id, luc, stt, CASE chot WHEN 'DEM' THEN so_luong ELSE theo_so END AS so_luong, \
       CASE chot WHEN 'THIEU' THEN so_luong - theo_so ELSE 0 END AS lech FROM vat_tu_phieu \
       WHERE viec = 'KIEM' AND ($1::uuid IS NULL OR vat_tu_id = $1) AND ($2::timestamptz IS NULL OR luc < $2) ORDER BY vat_tu_id, kho_id, luc DESC, stt DESC), \
     doi AS ( \
       SELECT vat_tu_id, kho_id, luc, stt, CASE WHEN viec = 'NHAP' THEN so_luong ELSE -so_luong END AS so FROM vat_tu_phieu \
       WHERE viec <> 'KIEM' AND ($1::uuid IS NULL OR vat_tu_id = $1) AND ($2::timestamptz IS NULL OR luc < $2) \
       UNION ALL SELECT vat_tu_id, kho_den, luc, stt, so_luong FROM vat_tu_phieu WHERE viec = 'CHUYEN' AND ($1::uuid IS NULL OR vat_tu_id = $1) AND ($2::timestamptz IS NULL OR luc < $2)), \
     cap AS (SELECT vat_tu_id, kho_id FROM goc UNION SELECT vat_tu_id, kho_id FROM doi) \
     SELECT c.vat_tu_id, c.kho_id, (coalesce(max(g.so_luong), 0) + coalesce(sum(d.so), 0))::float8 AS con, max(g.luc) AS kiem, coalesce(max(g.lech), 0)::float8 AS lech \
     FROM cap c LEFT JOIN goc g USING (vat_tu_id, kho_id) \
     LEFT JOIN doi d ON d.vat_tu_id = c.vat_tu_id AND d.kho_id = c.kho_id AND (g.luc IS NULL OR (d.luc, d.stt) > (g.luc, g.stt)) \
     GROUP BY c.vat_tu_id, c.kho_id";

type DongCon = (Uuid, Uuid, f64, Option<DateTime<Utc>>, f64);

/// Cách tính đang áp dụng: riêng vật tư → nhóm → loại → mặc định (vật tư theo kiểm kê, dụng cụ theo số ban đầu).
const CACH_DUNG: &str = "coalesce(nullif(v.cach, ''), (SELECT c.cach FROM vat_tu_cach c WHERE c.loai = v.loai AND c.nhom = v.nhom), \
     (SELECT c.cach FROM vat_tu_cach c WHERE c.loai = v.loai AND c.nhom = ''), CASE v.loai WHEN 'DC' THEN 'CHUAN' ELSE 'KIEM' END)";

pub async fn cach_cua(c: &mut PgConnection, vat_tu: Uuid) -> Result<String, sqlx::Error> {
    sqlx::query_scalar(&format!("SELECT {CACH_DUNG} FROM vat_tu v WHERE v.id = $1")).bind(vat_tu).fetch_one(c).await
}

/// Số còn ở một kho (`None` = kho này chưa có lượt nào của vật tư) và vật tư đã kiểm kê ở kho nào đó chưa.
pub async fn con_o_kho(c: &mut PgConnection, vat_tu: Uuid, kho: Uuid) -> Result<(Option<f64>, bool), sqlx::Error> {
    let ds: Vec<DongCon> = sqlx::query_as(SO_CON).bind(Some(vat_tu)).bind(None::<DateTime<Utc>>).fetch_all(c).await?;
    Ok((ds.iter().find(|d| d.1 == kho).map(|d| d.2), ds.iter().any(|d| d.3.is_some())))
}

fn gio_vn(t: DateTime<Utc>) -> chrono::NaiveDateTime {
    t.naive_utc() + chrono::Duration::hours(7)
}

type DongVatTu = (Uuid, String, String, String, String, String, String, Option<f64>, String, i32, Option<Uuid>, String, String);

/// Mọi vật tư (hoặc một), kèm số còn từng kho; xếp theo tên.
pub async fn tat_ca(p: &PgPool, mot: Option<Uuid>) -> Result<Vec<VatTu>, sqlx::Error> {
    let cau = format!(
        "SELECT v.id, v.ma, v.ten, v.quy_cach, v.nhom, v.loai, v.dvt, v.toi_thieu::float8, v.ghi_chu, v.ban, a.id, v.cach, {CACH_DUNG} \
         FROM vat_tu v LEFT JOIN vat_tu_anh a ON a.vat_tu_id = v.id AND a.phieu_id IS NULL WHERE $1::uuid IS NULL OR v.id = $1",
    );
    let vt = sqlx::query_as::<_, DongVatTu>(&cau).bind(mot)
    .fetch_all(p);
    let con = sqlx::query_as::<_, DongCon>(SO_CON).bind(mot).bind(None::<DateTime<Utc>>).fetch_all(p);
    let kho = sqlx::query_as::<_, (Uuid, String)>("SELECT id, ten FROM vat_tu_kho").fetch_all(p);
    let (vt, con, kho) = futures_util::try_join!(vt, con, kho)?;
    let kho: HashMap<Uuid, String> = kho.into_iter().collect();
    let mut theo: HashMap<Uuid, Vec<ConKho>> = HashMap::new();
    for (v, k, con, kiem, lech) in con {
        let kiem = kiem.map(|t| gio_vn(t).format("%d/%m/%Y").to_string()).unwrap_or_default();
        theo.entry(v).or_default().push(ConKho { kho_id: k.to_string(), kho: kho.get(&k).cloned().unwrap_or_default(), con, kiem, lech });
    }
    let mut ra: Vec<VatTu> = vt
        .into_iter()
        .map(|(id, ma, ten, quy_cach, nhom, loai, dvt, toi_thieu, ghi_chu, ban, anh, cach, cach_dung)| {
            let mut kho = theo.remove(&id).unwrap_or_default();
            kho.sort_by(|a, b| b.con.total_cmp(&a.con).then_with(|| a.kho.cmp(&b.kho)));
            let con = kho.iter().any(|k| !k.kiem.is_empty()).then(|| kho.iter().map(|k| k.con).sum());
            VatTu { id: id.to_string(), ma, ten, quy_cach, nhom, loai, dvt, toi_thieu, ghi_chu, anh: anh.map(|a| a.to_string()), con, kho, cach, cach_dung, ban }
        })
        .collect();
    ra.sort_by_cached_key(|v| (gon(&v.ten), v.ma.clone()));
    Ok(ra)
}

pub fn co_lech(v: &VatTu) -> bool {
    v.kho.iter().any(|k| k.lech != 0.0)
}

fn cac_tu(tim: &str) -> Vec<String> {
    gon(tim).split(' ').filter(|t| !t.is_empty()).map(String::from).collect()
}

/// Lọc như ô chọn trên trang; dùng chung cho danh sách và file xuất.
pub fn loc(ds: Vec<VatTu>, l: &Loc) -> Vec<VatTu> {
    let tu = cac_tu(&l.tim);
    ds.into_iter().filter(|v| khop(v, &tu, l)).collect()
}

fn khop(v: &VatTu, tu: &[String], l: &Loc) -> bool {
    let chu = || gon(&format!("{} {} {}", v.ma, v.ten, v.quy_cach));
    (l.loai.is_empty() || v.loai == l.loai)
        && (l.nhom.is_empty() || v.nhom == l.nhom)
        && (l.kho.is_empty() || v.kho.iter().any(|k| k.kho_id == l.kho && k.con != 0.0))
        && (l.muc.is_empty() || if l.muc == "lech" { co_lech(v) } else { Muc::cua(v.con, v.toi_thieu).ma() == l.muc })
        && (tu.is_empty() || { let chu = chu(); tu.iter().all(|t| chu.contains(t)) })
}

/// Giá trị còn chọn được của từng ô lọc: theo ô tìm và các ô khác, không theo chính ô đó.
pub fn con_loc(ds: &[VatTu], l: &Loc) -> ConLoc {
    let tim = Loc { tim: l.tim.clone(), ..Default::default() };
    let tu = cac_tu(&l.tim);
    let ds: Vec<&VatTu> = ds.iter().filter(|v| khop(v, &tu, &tim)).collect();
    let bo = |bo: fn(&mut Loc)| {
        let mut l = l.clone();
        bo(&mut l);
        ds.iter().copied().filter(move |v| khop(v, &[], &l))
    };
    let mut kho: Vec<(String, String)> = bo(|l| l.kho.clear()).flat_map(|v| &v.kho).filter(|k| k.con != 0.0).map(|k| (k.kho_id.clone(), k.kho.clone())).collect::<BTreeSet<_>>().into_iter().collect();
    kho.sort_by_cached_key(|k| gon(&k.1));
    let mut muc = BTreeSet::new();
    for v in bo(|l| l.muc.clear()) {
        muc.insert(Muc::cua(v.con, v.toi_thieu).ma().to_string());
        if co_lech(v) {
            muc.insert("lech".into());
        }
    }
    ConLoc {
        loai: bo(|l| l.loai.clear()).map(|v| v.loai.clone()).collect::<BTreeSet<_>>().into_iter().collect(),
        nhom: bo(|l| l.nhom.clear()).map(|v| v.nhom.clone()).filter(|n| !n.is_empty()).collect::<BTreeSet<_>>().into_iter().collect(),
        kho,
        muc: muc.into_iter().collect(),
        viec: Vec::new(),
    }
}

pub async fn danh_sach(l: &Loc) -> Result<TrangVatTu, ServerFnError> {
    let ds = tat_ca(&du_lieu(), None).await.map_err(loi_he_thong)?;
    let tat_ca = ds.len();
    let con = con_loc(&ds, l);
    let ds = loc(ds, l);
    let tong = ds.len();
    let so_trang = tong.div_ceil(MOI_TRANG).max(1);
    let trang = l.trang.clamp(1, so_trang);
    Ok(TrangVatTu { dong: ds.into_iter().skip((trang - 1) * MOI_TRANG).take(MOI_TRANG).collect(), tong, trang, so_trang, tat_ca, con })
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
    chot: String,
    kho: String,
    kho_den: Option<String>,
    kho_id: Uuid,
    kho_den_id: Option<Uuid>,
    luc: DateTime<Utc>,
    dung_cho: String,
    tinh_trang: String,
    ghi_chu: String,
    nguoi_ten: String,
    anh: Vec<Uuid>,
}

const COT_PHIEU: &str = "SELECT f.id, f.viec, f.vat_tu_id, v.ma, v.ten, v.dvt, f.so_luong::float8 AS so_luong, f.theo_so::float8 AS theo_so, f.chot, k.ten AS kho, d.ten AS kho_den, f.kho_id, f.kho_den AS kho_den_id, \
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
        chot: d.chot,
        kho: d.kho,
        kho_den: d.kho_den.unwrap_or_default(),
        luc: ngay_gio(d.luc),
        dung_cho: d.dung_cho,
        tinh_trang: d.tinh_trang,
        ghi_chu: d.ghi_chu,
        nguoi: d.nguoi_ten,
        anh: d.anh.into_iter().map(|a| a.to_string()).collect(),
        kho_id: d.kho_id.to_string(),
        kho_den_id: d.kho_den_id.map(|k| k.to_string()).unwrap_or_default(),
        editable: false,
    }
}

/// Đánh dấu các lượt người này sửa được. Lượt đưa từ Sheet, Excel vào không có người nhập nên chỉ Người quản trị trở lên sửa.
pub async fn sua_duoc(u: &AuthUser, ds: &mut [Phieu]) -> Result<(), ServerFnError> {
    if ds.is_empty() || !feature_allowed(u, "vattu.phieu_sua").await? {
        return Ok(());
    }
    let ids: Vec<Uuid> = ds.iter().filter_map(|p| p.id.parse().ok()).collect();
    if u.role.can_edit() {
        // Lượt của nguồn đồng bộ thì sửa trên Sheet
        let sheet: Vec<String> = sqlx::query_scalar("SELECT id::text FROM vat_tu_phieu WHERE id = ANY($1) AND nguon IS NOT NULL").bind(&ids).fetch_all(&du_lieu()).await.map_err(loi_he_thong)?;
        ds.iter_mut().for_each(|p| p.editable = !sheet.contains(&p.id));
        return Ok(());
    }
    let cua: Vec<String> = sqlx::query_scalar("SELECT id::text FROM vat_tu_phieu WHERE id = ANY($1) AND nguoi_id = $2 AND tao_luc >= $3 AND khoa_nhap IS NULL")
        .bind(&ids)
        .bind(u.id)
        .bind(han_sua::tu_luc())
        .fetch_all(&du_lieu())
        .await
        .map_err(loi_he_thong)?;
    ds.iter_mut().for_each(|p| p.editable = cua.contains(&p.id));
    Ok(())
}

pub async fn chi_tiet(id: &str) -> Result<Option<ChiTiet>, ServerFnError> {
    let Ok(id) = Uuid::parse_str(id) else { return Ok(None) };
    let p = du_lieu();
    let ls = format!("{COT_PHIEU} WHERE f.vat_tu_id = $1 ORDER BY f.luc DESC, f.stt DESC LIMIT 200");
    let dem = sqlx::query_as::<_, (i64, i64)>("SELECT (SELECT count(*) FROM vat_tu_phieu WHERE vat_tu_id = $1), (SELECT count(*) FROM vat_tu_anh WHERE vat_tu_id = $1)").bind(id).fetch_one(&p);
    let ls = sqlx::query_as::<_, DongPhieu>(&ls).bind(id).fetch_all(&p);
    let (mut vt, ls, (so_phieu, so_anh)) = futures_util::try_join!(tat_ca(&p, Some(id)), ls, dem).map_err(loi_he_thong)?;
    Ok(vt.pop().map(|vat_tu| ChiTiet { vat_tu, lich_su: ls.into_iter().map(sang_phieu).collect(), so_phieu, so_anh, editable: false }))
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

/// Điều kiện lọc phiếu: $1, $2 kỳ · $3 việc · $4 kho · $5, $6 ô tìm (`tim_phieu`).
const LOC: &str = "f.luc >= $1 AND f.luc < $2 AND f.viec = ANY($3) AND ($4::uuid IS NULL OR f.kho_id = $4 OR f.kho_den = $4) \
     AND ($5::uuid[] IS NULL OR f.vat_tu_id = ANY($5) OR upper(f.dung_cho) LIKE '%' || upper($6) || '%')";

/// Tìm không phân biệt dấu: lấy trước các vật tư khớp chữ, phần còn lại lọc trong câu lệnh.
async fn tim_phieu(p: &PgPool, l: &LocPhieu) -> Result<(Option<Vec<Uuid>>, String), sqlx::Error> {
    let tim = gon(&l.tim);
    let khop = if tim.is_empty() {
        None
    } else {
        let v: Vec<(Uuid, String, String)> = sqlx::query_as("SELECT id, ma, ten FROM vat_tu").fetch_all(p).await?;
        Some(v.into_iter().filter(|(_, ma, ten)| gon(&format!("{ma} {ten}")).contains(&tim)).map(|v| v.0).collect())
    };
    let chu = l.tim.trim().replace(['%', '_', '\\'], "");
    // Chỉ có ký tự đặc biệt thì không so ô "Dùng cho" (chuỗi rỗng khớp mọi dòng)
    Ok((khop, if chu.is_empty() { "\u{1}".to_string() } else { chu }))
}

/// Việc và kho còn có lượt trong kỳ, mỗi ô theo ô kia và ô tìm.
pub async fn con_loc_phieu(p: &PgPool, l: &LocPhieu) -> Result<ConLoc, sqlx::Error> {
    let (a, b) = khoang(ky(l.ky.as_deref(), l.nam));
    let (khop, chu) = tim_phieu(p, l).await?;
    let viec: Vec<&str> = if l.viec.is_empty() { vec!["NHAP", "XUAT", "CHUYEN"] } else { vec![&l.viec] };
    let cau_viec = format!("SELECT DISTINCT f.viec FROM vat_tu_phieu f WHERE {LOC}");
    let cau_viec = sqlx::query_scalar::<_, String>(&cau_viec).bind(a).bind(b).bind(["NHAP", "XUAT", "CHUYEN", "KIEM"]).bind(Uuid::parse_str(&l.kho).ok()).bind(&khop).bind(&chu).fetch_all(p);
    let cau_kho = format!("SELECT k.id, k.ten FROM vat_tu_kho k WHERE EXISTS (SELECT 1 FROM vat_tu_phieu f WHERE (f.kho_id = k.id OR f.kho_den = k.id) AND {LOC})");
    let cau_kho = sqlx::query_as::<_, (Uuid, String)>(&cau_kho).bind(a).bind(b).bind(viec).bind(None::<Uuid>).bind(&khop).bind(&chu).fetch_all(p);
    let (viec, kho) = futures_util::try_join!(cau_viec, cau_kho)?;
    let mut kho: Vec<(String, String)> = kho.into_iter().map(|(id, ten)| (id.to_string(), ten)).collect();
    kho.sort_by_cached_key(|k| gon(&k.1));
    Ok(ConLoc { viec, kho, ..Default::default() })
}

/// Mọi phiếu của kỳ và bộ lọc, mới nhất trước.
pub async fn cac_phieu(p: &PgPool, l: &LocPhieu, tu: i64, toi_da: i64) -> Result<(Vec<Phieu>, i64), sqlx::Error> {
    let (a, b) = khoang(ky(l.ky.as_deref(), l.nam));
    let (khop, chu) = tim_phieu(p, l).await?;
    let viec: Vec<&str> = if l.viec.is_empty() { vec!["NHAP", "XUAT", "CHUYEN"] } else { vec![&l.viec] };
    let kho = Uuid::parse_str(&l.kho).ok();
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
    let p = du_lieu();
    let ((dong, tong), con) = futures_util::try_join!(cac_phieu(&p, l, (trang - 1) * moi, moi), con_loc_phieu(&p, l)).map_err(loi_he_thong)?;
    Ok(TrangPhieu { dong, tong, trang, so_trang: ((tong + moi - 1) / moi).max(1), ky: ten_ky(l), con })
}

/// Vật tư thuộc một kho: đang có số khác 0 ở kho đó, hoặc đã được đếm ở đó trong tháng.
pub async fn kiem_ke(kho: &str, thang: &str) -> Result<BangKiem, ServerFnError> {
    let hom_nay = today_vn();
    let dau = NaiveDate::parse_from_str(&format!("{thang}-01"), "%Y-%m-%d").unwrap_or(hom_nay).with_day(1).unwrap_or(hom_nay);
    let thang_nay = (dau.year(), dau.month()) == (hom_nay.year(), hom_nay.month());
    let p = du_lieu();
    let cu: Vec<NaiveDate> =
        sqlx::query_scalar("SELECT DISTINCT date_trunc('month', luc AT TIME ZONE 'Asia/Ho_Chi_Minh')::date AS t FROM vat_tu_phieu ORDER BY t DESC").fetch_all(&p).await.map_err(loi_he_thong)?;
    let nay = hom_nay.with_day(1).unwrap_or(hom_nay);
    let cac_thang = std::iter::once(nay).chain(cu.into_iter().filter(|t| *t < nay)).map(|t| (t.format("%Y-%m").to_string(), format!("Tháng {}/{}", t.month(), t.year()))).collect();
    let Ok(id) = Uuid::parse_str(kho) else { return Ok(BangKiem { thang_nay, cac_thang, ..Default::default() }) };
    let (kho, dong) = bang_kiem(&p, id, dau).await.map_err(loi_he_thong)?;
    Ok(BangKiem { kho, dong, thang_nay, cac_thang })
}

/// Bảng kiểm kê một kho trong tháng bắt đầu từ `dau`.
pub async fn bang_kiem(p: &PgPool, id: Uuid, dau: NaiveDate) -> Result<(String, Vec<DongKiem>), sqlx::Error> {
    let (tu, den) = (dau_ngay(dau), dau_ngay(dau.checked_add_months(chrono::Months::new(1)).unwrap_or(dau)));
    type Dem = (Uuid, f64, Option<f64>, String, String, String, DateTime<Utc>);
    let dem = sqlx::query_as::<_, Dem>(
        "SELECT DISTINCT ON (vat_tu_id) vat_tu_id, so_luong::float8, theo_so::float8, chot, tinh_trang, nguoi_ten, luc FROM vat_tu_phieu \
         WHERE viec = 'KIEM' AND kho_id = $1 AND luc >= $2 AND luc < $3 ORDER BY vat_tu_id, luc DESC, stt DESC",
    )
    .bind(id)
    .bind(tu)
    .bind(den)
    .fetch_all(p);
    // Tính theo kiểm kê mà tháng này không đếm: kỳ kế tiếp có đếm
    let sau = sqlx::query_as::<_, (Uuid, f64, DateTime<Utc>)>(
        "SELECT DISTINCT ON (vat_tu_id) vat_tu_id, so_luong::float8, luc FROM vat_tu_phieu WHERE viec = 'KIEM' AND kho_id = $1 AND luc >= $2 ORDER BY vat_tu_id, luc, stt DESC",
    )
    .bind(id)
    .bind(den)
    .fetch_all(p);
    let doi = sqlx::query_as::<_, (Uuid, f64, f64)>(
        "SELECT vat_tu_id, coalesce(sum(so_luong) FILTER (WHERE viec = 'NHAP' OR kho_den = $1), 0)::float8, \
         coalesce(sum(so_luong) FILTER (WHERE viec IN ('XUAT', 'CHUYEN') AND kho_id = $1), 0)::float8 \
         FROM vat_tu_phieu WHERE viec <> 'KIEM' AND (kho_id = $1 OR kho_den = $1) AND luc >= $2 AND luc < $3 GROUP BY vat_tu_id",
    )
    .bind(id)
    .bind(tu)
    .bind(den)
    .fetch_all(p);
    let con = |luc: DateTime<Utc>| sqlx::query_as::<_, DongCon>(SO_CON).bind(None::<Uuid>).bind(Some(luc)).fetch_all(p);
    let ten = sqlx::query_scalar::<_, String>("SELECT ten FROM vat_tu_kho WHERE id = $1").bind(id).fetch_optional(p);
    let (vt, dem, sau, doi, con_dau, con_cuoi, ten) = futures_util::try_join!(tat_ca(p, None), dem, sau, doi, con(tu), con(den), ten)?;
    let ngay = |t: DateTime<Utc>| gio_vn(t).format("%d/%m/%Y").to_string();
    let o_kho = |ds: Vec<DongCon>| ds.into_iter().filter(|d| d.1 == id).map(|d| (d.0.to_string(), (d.2, d.3))).collect::<HashMap<_, _>>();
    let (con_dau, con_cuoi) = (o_kho(con_dau), o_kho(con_cuoi));
    let mut dem: HashMap<String, Dem> = dem.into_iter().map(|d| (d.0.to_string(), d)).collect();
    let sau: HashMap<String, (f64, String)> = sau.into_iter().map(|d| (d.0.to_string(), (d.1, ngay(d.2)))).collect();
    let doi: HashMap<String, (f64, f64)> = doi.into_iter().map(|d| (d.0.to_string(), (d.1, d.2))).collect();
    let dong = vt
        .into_iter()
        .filter_map(|v| {
            let d = dem.remove(&v.id);
            let truoc = con_dau.get(&v.id).map(|c| c.0);
            let cuoi = con_cuoi.get(&v.id).copied();
            let (nhap, xuat) = doi.get(&v.id).copied().unwrap_or_default();
            let theo_kiem = d.is_none() && v.cach_dung == "KIEM";
            // Kỳ kế tiếp có đếm; chưa có thì kỳ trước gần nhất (sau đó không nhập xuất thì hai số bằng nhau)
            let lay_ky = theo_kiem.then(|| sau.get(&v.id).cloned().or_else(|| cuoi.and_then(|(so, kiem)| Some((so, ngay(kiem?)))))).flatten();
            let trong = [truoc, cuoi.map(|c| c.0), lay_ky.as_ref().map(|l| l.0)].into_iter().flatten().all(|c| c == 0.0);
            if d.is_none() && trong && nhap == 0.0 && xuat == 0.0 {
                return None;
            }
            let (theo_so, so, chot, tinh_trang, nguoi, luc) = match d {
                Some((_, so, ts, ch, tt, ng, luc)) => (ts, Some(so), ch, tt, ng, ngay_gio(luc)),
                None => (cuoi.map(|c| c.0), None, String::new(), String::new(), String::new(), String::new()),
            };
            Some(DongKiem { vat_tu_id: v.id, ma: v.ma, ten: v.ten, dvt: v.dvt, anh: v.anh, cach: v.cach_dung, truoc, nhap, xuat, theo_so, dem: so, chot, lay_ky, tinh_trang, nguoi, luc })
        })
        .collect();
    Ok((ten.unwrap_or_default(), dong))
}

/// Đề xuất cách tính cho một loại, một nhóm. `ghi` = số lượt nhập, xuất, chuyển trong 90 ngày.
pub fn de_xuat(loai: &str, ghi: i64) -> (&'static str, String) {
    match (loai, ghi) {
        ("DC", _) => ("CHUAN", "Đồ dùng lại nhiều lần, thiếu thì phải tìm".into()),
        (_, 0) => ("KIEM", "90 ngày qua chưa ghi nhập, xuất".into()),
        (_, n) => ("SO", format!("90 ngày qua có {n} lượt nhập, xuất")),
    }
}

pub async fn cach_tinh() -> Result<Vec<DongCach>, ServerFnError> {
    cach_tinh_cua(&du_lieu()).await.map_err(loi_he_thong)
}

pub async fn cach_tinh_cua(p: &PgPool) -> Result<Vec<DongCach>, sqlx::Error> {
    let nhom = sqlx::query_as::<_, (String, String, i64, i64)>(
        "SELECT v.loai, v.nhom, count(DISTINCT v.id), count(f.id) FROM vat_tu v \
         LEFT JOIN vat_tu_phieu f ON f.vat_tu_id = v.id AND f.viec <> 'KIEM' AND f.luc > now() - interval '90 days' GROUP BY v.loai, v.nhom ORDER BY v.nhom",
    )
    .fetch_all(p);
    let chon = sqlx::query_as::<_, (String, String, String)>("SELECT loai, nhom, cach FROM vat_tu_cach").fetch_all(p);
    let (nhom, chon) = futures_util::try_join!(nhom, chon)?;
    let da_chon = |l: &str, n: &str| chon.iter().find(|c| c.0 == l && c.1 == n).map(|c| c.2.clone()).unwrap_or_default();
    let mut ra = Vec::new();
    for (loai, _) in LOAI {
        let cua: Vec<_> = nhom.iter().filter(|n| n.0 == loai).collect();
        let chung = Some(da_chon(loai, "")).filter(|c| !c.is_empty()).unwrap_or_else(|| if loai == "DC" { "CHUAN" } else { "KIEM" }.to_string());
        let mut them = |nhom: &str, so: i64, ghi: i64| {
            let cach = da_chon(loai, nhom);
            let (dx, ly_do) = de_xuat(loai, ghi);
            ra.push(DongCach { loai: loai.into(), nhom: nhom.into(), so_vat_tu: so, dung: if cach.is_empty() { chung.clone() } else { cach.clone() }, cach, de_xuat: dx.into(), ly_do });
        };
        them("", cua.iter().map(|n| n.2).sum(), cua.iter().map(|n| n.3).sum());
        for n in cua.iter().filter(|n| !n.1.is_empty()) {
            them(&n.1, n.2, n.3);
        }
    }
    Ok(ra)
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
    let lech = ds.iter().filter(|v| co_lech(v)).count() as i64;
    let so_vat_tu = ds.len() as i64;
    let mut can_mua: Vec<VatTu> = ds.into_iter().filter(|v| matches!(Muc::cua(v.con, v.toi_thieu), Muc::Het | Muc::SapHet)).collect();
    can_mua.sort_by_key(|v| Muc::cua(v.con, v.toi_thieu) == Muc::SapHet);
    Ok(TongQuan {
        so_vat_tu,
        het,
        sap_het,
        chua_kiem,
        lech,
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
