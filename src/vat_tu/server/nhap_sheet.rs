//! Đưa dữ liệu từ Google Sheet cũ vào app (Admin, làm một lần; làm lại không ghi trùng). App chỉ đọc Sheet.
//! Hai kiểu bảng, tự nhận theo tiêu đề cột:
//! - Danh mục: có cột mã và tên.
//! - Kiểm kê: thêm cột số đếm, ngày, kho. Mã chưa có trong app thì thêm theo tên ghi ở dòng mới nhất.
//!
//! Dòng thiếu mã, số, kho hoặc mâu thuẫn thì không đưa vào và ghi rõ số dòng, lý do; app không tự đoán.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use chrono::{DateTime, NaiveDateTime, Utc};
use leptos::prelude::ServerFnError;
use sqlx::types::Uuid;
use sqlx::PgPool;

use super::{doc, ghi, loi_he_thong, NHOM};
use crate::server::auth::users::AuthUser;
use crate::server::databases::routing;
use crate::server::import::text::clean;
use crate::server::sheets::{self, GoogleApp};
use crate::vat_tu::api::{HaiTen, KetQuaDoc, LOAI, TINH_TRANG};
use crate::vat_tu::logic::{doc_so, gon};

const DONG_TOI_DA: usize = 20_000;
/// Khóa Google của Dữ liệu chung: Sheet kho chưa có khóa riêng.
const KHOA: GoogleApp = GoogleApp::CommonData;

#[derive(Clone, Debug, PartialEq)]
pub struct Muc {
    pub ma: String,
    pub ten: String,
    pub quy_cach: String,
    pub nhom: String,
    pub dvt: String,
    pub ghi_chu: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Luot {
    pub dong: usize,
    pub muc: Muc,
    pub kho: String,
    pub luc: NaiveDateTime,
    pub so: f64,
    pub tinh_trang: String,
    pub ghi_chu: String,
    pub nguoi: String,
}

#[derive(Debug, Default, PartialEq)]
pub struct Bang {
    pub kiem_ke: bool,
    pub muc: Vec<Muc>,
    pub luot: Vec<Luot>,
    pub bo: Vec<(usize, String)>,
}

#[derive(Default)]
struct Cot {
    ma: Option<usize>,
    ten: Option<usize>,
    quy_cach: Option<usize>,
    nhom: Option<usize>,
    dvt: Option<usize>,
    ghi_chu: Option<usize>,
    so: Option<usize>,
    ngay: Option<usize>,
    kho: Option<usize>,
    tinh_trang: Option<usize>,
    nguoi: Option<usize>,
}

fn cot(dong: &[String]) -> Cot {
    let t: Vec<String> = dong.iter().map(|c| gon(c)).collect();
    let tim = |ds: &[&str]| ds.iter().find_map(|d| t.iter().position(|c| c == d));
    Cot {
        ma: tim(&["id hang", "ma vat tu", "id vat tu", "ma hang", "ma", "id"]),
        ten: tim(&["ten vat tu", "ten thiet bi", "ten hang", "ten hang muc", "ten"]),
        quy_cach: tim(&["quy cach", "model/quy cach", "model"]),
        nhom: tim(&["nhom", "ma bp"]),
        dvt: tim(&["dvt", "don vi tinh", "don vi"]),
        ghi_chu: tim(&["ghi chu"]),
        so: tim(&["sl kiem ke", "so luong kiem ke", "so dem"]),
        ngay: tim(&["ngay kiem ke", "ngay"]),
        kho: tim(&["vi tri kho", "kho"]),
        tinh_trang: tim(&["tinh trang"]),
        nguoi: tim(&["user nhap", "nguoi kiem ke", "nguoi kiem"]),
    }
}

/// "13/04/2026 17:03:17", "13/04/2026 17:03", "13/04/2026" (không có giờ thì tính từ đầu ngày).
fn ngay_gio(s: &str) -> Option<NaiveDateTime> {
    let s = s.trim();
    ["%d/%m/%Y %H:%M:%S", "%d/%m/%Y %H:%M"]
        .iter()
        .find_map(|f| NaiveDateTime::parse_from_str(s, f).ok())
        .or_else(|| chrono::NaiveDate::parse_from_str(s, "%d/%m/%Y").ok().map(|d| d.and_time(chrono::NaiveTime::MIN)))
        .filter(|d| (2000..2100).contains(&chrono::Datelike::year(d)))
}

/// Đọc lưới chữ của một tab. `Err` = câu báo.
pub fn phan_tich(luoi: &[Vec<String>], hom_nay: chrono::NaiveDate) -> Result<Bang, String> {
    let (dau, c) = luoi
        .iter()
        .take(15)
        .enumerate()
        .map(|(i, d)| (i, cot(d)))
        .find(|(_, c)| c.ma.is_some() && c.ten.is_some())
        .ok_or("Không thấy cột mã (ID HANG, Mã vật tư) và cột tên (Tên vật tư, Tên thiết bị) trong 15 dòng đầu.")?;
    if luoi.len() - dau > DONG_TOI_DA {
        return Err(format!("Bảng quá lớn (hơn {DONG_TOI_DA} dòng)."));
    }
    let kiem_ke = c.so.is_some() && c.ngay.is_some() && c.kho.is_some();
    if c.so.is_some() && !kiem_ke {
        return Err("Bảng kiểm kê phải có đủ cột số đếm, ngày kiểm kê và vị trí kho.".into());
    }
    let mut b = Bang { kiem_ke, ..Default::default() };
    let mut da_thay: HashMap<String, String> = HashMap::new();
    for (i, d) in luoi.iter().enumerate().skip(dau + 1) {
        let o = |k: Option<usize>, dai: usize| k.and_then(|k| d.get(k)).map(|v| clean(v).chars().take(dai).collect::<String>()).filter(|v| !v.starts_with('#')).unwrap_or_default();
        let (ma, ten) = (o(c.ma, 60), o(c.ten, 200));
        if ma.is_empty() && ten.is_empty() {
            continue;
        }
        let so_dong = i + 1;
        if ma.is_empty() || ten.is_empty() {
            b.bo.push((so_dong, if ma.is_empty() { format!("Thiếu mã: {ten}") } else { format!("Mã {ma} thiếu tên") }));
            continue;
        }
        let ghi_chu = o(c.ghi_chu, 500);
        let muc = Muc { ma: ma.clone(), ten: ten.clone(), quy_cach: o(c.quy_cach, 300), nhom: o(c.nhom, 60), dvt: o(c.dvt, 30), ghi_chu: if kiem_ke { String::new() } else { ghi_chu.clone() } };
        if !kiem_ke {
            match da_thay.insert(ma.to_uppercase(), ten.clone()) {
                None => b.muc.push(muc),
                Some(truoc) => {
                    da_thay.insert(ma.to_uppercase(), truoc.clone());
                    b.bo.push((so_dong, format!("Mã {ma} đã có ở dòng trên ({truoc})")));
                }
            }
            continue;
        }
        let (so, ngay, kho) = (o(c.so, 40), o(c.ngay, 40), o(c.kho, 60).to_uppercase());
        let loi = if so.is_empty() {
            Some("thiếu số lượng".to_string())
        } else if doc_so(&so).is_none() {
            Some(format!("số lượng \"{so}\" không phải số"))
        } else if kho.is_empty() {
            Some("thiếu vị trí kho".to_string())
        } else {
            match ngay_gio(&ngay) {
                None => Some(format!("ngày \"{ngay}\" không đọc được")),
                Some(n) if n.date() > hom_nay => Some(format!("ngày {ngay} chưa tới")),
                _ => None,
            }
        };
        if let Some(l) = loi {
            b.bo.push((so_dong, format!("{ma} · {ten}: {l}")));
            continue;
        }
        let tt = gon(&o(c.tinh_trang, 60));
        b.luot.push(Luot {
            dong: so_dong,
            muc,
            kho,
            luc: ngay_gio(&ngay).unwrap_or_default(),
            so: doc_so(&so).unwrap_or_default(),
            tinh_trang: TINH_TRANG.iter().find(|t| gon(t) == tt).map(|t| t.to_string()).unwrap_or_default(),
            ghi_chu,
            // Sheet ghi email: chỉ giữ phần trước @
            nguoi: o(c.nguoi, 120).split('@').next().unwrap_or_default().to_string(),
        });
    }
    if b.muc.is_empty() && b.luot.is_empty() && b.bo.is_empty() {
        return Err("Bảng này chưa có dòng nào.".into());
    }
    Ok(b)
}

/// Bỏ các lượt chưa rõ; trả về các mã có hai tên. `ten_co`: mã viết hoa → tên đang có trong app; `cung`: mã Admin đã xác nhận là cùng một món.
///
/// Mã chưa rõ thì bỏ **mọi** lượt của mã đó để vật tư ở trạng thái "Chưa kiểm". Nếu chỉ bỏ dòng lạ rồi cộng phần còn lại,
/// số còn sẽ thiếu mà không ai biết.
pub fn doi_chieu(b: &mut Bang, ten_co: &HashMap<String, String>, cung: &HashSet<String>) -> Vec<HaiTen> {
    let ma_cua = |l: &Luot| l.muc.ma.to_uppercase();
    // Vật tư vẫn thêm đủ, theo thông tin của lượt mới nhất
    let mut moi_nhat: Vec<&Luot> = b.luot.iter().collect();
    moi_nhat.sort_by(|a, c| c.luc.cmp(&a.luc));
    let mut ten: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for l in &moi_nhat {
        let ma = ma_cua(l);
        let ds = ten.entry(ma.clone()).or_insert_with(|| ten_co.get(&ma).cloned().into_iter().collect());
        if !ds.iter().any(|t| gon(t) == gon(&l.muc.ten)) {
            ds.push(l.muc.ten.clone());
        }
    }
    let mut muc: Vec<Muc> = moi_nhat.iter().map(|l| l.muc.clone()).collect();
    b.muc.append(&mut muc);
    let hai_ten: Vec<HaiTen> = ten.into_iter().filter(|(_, ds)| ds.len() > 1).map(|(ma, ten)| HaiTen { ma, ten }).collect();

    // Cùng mã, kho, giờ mà hai số khác nhau
    let mut so: HashMap<(String, String, NaiveDateTime), Vec<f64>> = HashMap::new();
    let mut moi: HashMap<(String, String), NaiveDateTime> = HashMap::new();
    for l in &b.luot {
        so.entry((ma_cua(l), l.kho.clone(), l.luc)).or_default().push(l.so);
        let m = moi.entry((ma_cua(l), l.kho.clone())).or_insert(l.luc);
        *m = (*m).max(l.luc);
    }
    let lech = |ma: &str, kho: &str, luc: NaiveDateTime| so.get(&(ma.into(), kho.into(), luc)).is_some_and(|v| v.iter().any(|x| *x != v[0]));
    let so_chua_ro: HashSet<&String> = moi.iter().filter(|((ma, kho), luc)| lech(ma, kho, **luc)).map(|((ma, _), _)| ma).collect();
    let ten_chua_ro: HashSet<&String> = hai_ten.iter().map(|h| &h.ma).filter(|m| !cung.contains(*m)).collect();
    let mut bo = Vec::new();
    b.luot.retain(|l| {
        let ma = ma_cua(l);
        let ly_do = if ten_chua_ro.contains(&ma) {
            "mã này có hai tên".to_string()
        } else if lech(&ma, &l.kho, l.luc) {
            format!("{} cùng ngày ghi hai số khác nhau", l.kho)
        } else if so_chua_ro.contains(&ma) {
            "lượt mới nhất của mã này chưa rõ số".to_string()
        } else {
            return true;
        };
        bo.push((l.dong, format!("{} · {}: {ly_do}", l.muc.ma, l.muc.ten)));
        false
    });
    b.bo.append(&mut bo);
    b.bo.sort();
    hai_ten
}

fn gio_utc(d: NaiveDateTime) -> DateTime<Utc> {
    (d - chrono::Duration::hours(7)).and_utc()
}

/// Dòng lặp y hệt trên Sheet chung một khóa nên chỉ vào một lần.
fn khoa_nhap(l: &Luot) -> String {
    format!("{}|{}|{}|{}", l.muc.ma.to_uppercase(), l.kho, l.luc, l.so)
}

/// Xem trước hoặc ghi, trong một giao dịch.
pub async fn chay(pool: &PgPool, mut b: Bang, loai: &str, cung: &[String], ghi: bool) -> Result<KetQuaDoc, sqlx::Error> {
    let mut tx = pool.begin().await?;
    if ghi {
        sqlx::query("SELECT pg_advisory_xact_lock(hashtextextended('vat_tu_ma', 0))").execute(&mut *tx).await?;
    }
    let ten_co: HashMap<String, String> = sqlx::query_as::<_, (String, String)>("SELECT upper(ma), ten FROM vat_tu").fetch_all(&mut *tx).await?.into_iter().collect();
    let cung: HashSet<String> = cung.iter().map(|m| m.to_uppercase()).collect();
    let hai_ten = doi_chieu(&mut b, &ten_co, &cung);
    let co = doc::cac_ma(&mut tx).await?;
    let mut muc: BTreeMap<String, Muc> = BTreeMap::new();
    let mut luot: Vec<&Luot> = b.luot.iter().collect();
    for m in &b.muc {
        muc.entry(m.ma.to_uppercase()).or_insert_with(|| m.clone());
    }
    let tong = muc.len();
    let moi: Vec<Muc> = muc.into_iter().filter(|(ma, _)| !co.contains(ma)).map(|(_, m)| m).collect();
    // Cũ trước để `stt` cùng thứ tự với thời gian
    luot.sort_by_key(|l| l.luc);
    let mut thay = HashSet::new();
    let luot: Vec<(String, &Luot)> = luot.into_iter().map(|l| (khoa_nhap(l), l)).filter(|(k, _)| thay.insert(k.clone())).collect();
    let da_nhap: HashSet<String> =
        sqlx::query_scalar::<_, String>("SELECT khoa_nhap FROM vat_tu_phieu WHERE khoa_nhap IS NOT NULL").fetch_all(&mut *tx).await?.into_iter().collect();
    let tong_luot = luot.len();
    let luot: Vec<_> = luot.into_iter().filter(|(k, _)| !da_nhap.contains(k)).collect();
    let kho: BTreeSet<&str> = b.luot.iter().map(|l| l.kho.as_str()).collect();
    let kq = KetQuaDoc {
        ok: true,
        message: String::new(),
        tab: Vec::new(),
        kieu: if b.kiem_ke { "Kiểm kê" } else { "Danh mục" }.into(),
        them: moi.len(),
        da_co: tong - moi.len(),
        luot: luot.len(),
        luot_da_co: tong_luot - luot.len(),
        kho: kho.iter().map(|k| k.to_string()).collect(),
        bo: b.bo.clone(),
        hai_ten,
        da_ghi: ghi,
    };
    if !ghi {
        return Ok(kq);
    }
    let lay = |f: fn(&Muc) -> &String| moi.iter().map(|m| f(m).clone()).collect::<Vec<String>>();
    sqlx::query("INSERT INTO vat_tu (ma, ten, quy_cach, nhom, dvt, ghi_chu, loai) SELECT *, $7 FROM unnest($1::text[], $2::text[], $3::text[], $4::text[], $5::text[], $6::text[])")
        .bind(lay(|m| &m.ma))
        .bind(lay(|m| &m.ten))
        .bind(lay(|m| &m.quy_cach))
        .bind(lay(|m| &m.nhom))
        .bind(lay(|m| &m.dvt))
        .bind(lay(|m| &m.ghi_chu))
        .bind(loai)
        .execute(&mut *tx)
        .await?;
    sqlx::query("INSERT INTO vat_tu_kho (ten) SELECT unnest($1::text[]) ON CONFLICT DO NOTHING").bind(&kq.kho).execute(&mut *tx).await?;
    let id: HashMap<String, Uuid> = sqlx::query_as::<_, (String, Uuid)>("SELECT upper(ma), id FROM vat_tu").fetch_all(&mut *tx).await?.into_iter().collect();
    let id_kho: HashMap<String, Uuid> = sqlx::query_as::<_, (String, Uuid)>("SELECT upper(ten), id FROM vat_tu_kho").fetch_all(&mut *tx).await?.into_iter().collect();
    let cot = |f: &dyn Fn(&Luot) -> String| luot.iter().map(|(_, l)| f(l)).collect::<Vec<String>>();
    sqlx::query(
        "INSERT INTO vat_tu_phieu (vat_tu_id, viec, so_luong, kho_id, luc, tinh_trang, ghi_chu, nguoi_ten, khoa_nhap) \
         SELECT v, 'KIEM', s::numeric, k, l, t, g, n, h FROM unnest($1::uuid[], $2::float8[], $3::uuid[], $4::timestamptz[], $5::text[], $6::text[], $7::text[], $8::text[]) \
         WITH ORDINALITY AS x(v, s, k, l, t, g, n, h, i) ORDER BY i",
    )
    .bind(luot.iter().map(|(_, l)| id[&l.muc.ma.to_uppercase()]).collect::<Vec<_>>())
    .bind(luot.iter().map(|(_, l)| l.so).collect::<Vec<_>>())
    .bind(luot.iter().map(|(_, l)| id_kho[&l.kho]).collect::<Vec<_>>())
    .bind(luot.iter().map(|(_, l)| gio_utc(l.luc)).collect::<Vec<_>>())
    .bind(cot(&|l| l.tinh_trang.clone()))
    .bind(cot(&|l| l.ghi_chu.clone()))
    .bind(cot(&|l| l.nguoi.clone()))
    .bind(luot.iter().map(|(k, _)| k.clone()).collect::<Vec<_>>())
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(kq)
}

pub async fn doc(user: &AuthUser, link: &str, tab: &str, loai: &str, cung: &[String], ghi: bool) -> Result<KetQuaDoc, ServerFnError> {
    let hong = |message: String| Ok(KetQuaDoc { message, ..Default::default() });
    if !LOAI.iter().any(|l| l.0 == loai) {
        return hong("Chọn loại.".into());
    }
    let id = match sheets::parse_sheet_input(link) {
        Ok(id) => id,
        Err(e) => return hong(e),
    };
    let ten_tab = |t: &str| format!("'{}'", t.replace('\'', "''"));
    let cau = |e: sheets::SheetError, t: &str| sheets::user_message(&e, &id, &ten_tab(t), sheets::service_account_email(KHOA).as_deref());
    let tabs = match sheets::tabs(KHOA, &id).await {
        Ok(t) => t,
        Err(e) => return hong(cau(e, tab)),
    };
    let chon = match (tabs.iter().find(|t| t.0 == tab), &tabs[..]) {
        (Some(t), _) => t.0.clone(),
        (None, [mot]) => mot.0.clone(),
        _ => return Ok(KetQuaDoc { ok: true, tab: tabs.into_iter().map(|t| t.0).collect(), ..Default::default() }),
    };
    let luoi = match sheets::fetch_values(KHOA, &id, &ten_tab(&chon)).await {
        Ok(l) => l,
        Err(e) => return hong(cau(e, &chon)),
    };
    let b = match phan_tich(&luoi, crate::server::auto_plan::today_vn()) {
        Ok(b) => b,
        Err(e) => return hong(e),
    };
    let w = routing::writer(NHOM).map_err(ServerFnError::new)?;
    let mut kq = chay(&w.pool, b, loai, cung, ghi).await.map_err(loi_he_thong)?;
    drop(w);
    if ghi {
        kq.message = format!("Đã đưa vào {} vật tư mới, {} lượt kiểm kê.", kq.them, kq.luot);
        ghi::nhat_ky_nhap(user, &chon, &kq).await;
    }
    kq.tab = tabs.into_iter().map(|t| t.0).collect();
    Ok(kq)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn luoi(d: &[&[&str]]) -> Vec<Vec<String>> {
        d.iter().map(|r| r.iter().map(|c| c.to_string()).collect()).collect()
    }
    fn nay() -> chrono::NaiveDate {
        chrono::NaiveDate::from_ymd_opt(2026, 12, 26).unwrap()
    }

    #[test]
    fn danh_muc() {
        let b = phan_tich(
            &luoi(&[&["KHO 2026"], &["ID HANG", "MÃ BP", "TÊN VẬT TƯ", "QUY CÁCH", "HÌNH", "DVT"], &["A1", "D", "Ổ  cắm", "S18", "#REF!", "Cái"], &["", "", ""], &["a1", "D", "Khác"], &["", "D", "Không mã"], &["A2", "N", ""]]),
            nay(),
        )
        .unwrap();
        assert!(!b.kiem_ke);
        assert_eq!(b.muc, [Muc { ma: "A1".into(), ten: "Ổ cắm".into(), quy_cach: "S18".into(), nhom: "D".into(), dvt: "Cái".into(), ghi_chu: String::new() }]);
        assert_eq!(b.bo.iter().map(|x| x.0).collect::<Vec<_>>(), [5, 6, 7]);
        assert!(phan_tich(&luoi(&[&["TÊN THIẾT BỊ", "DVT"], &["Loa", "Cái"]]), nay()).is_err(), "không có cột mã");
    }

    #[test]
    fn kiem_ke_bo_dong_thieu_va_mau_thuan() {
        let mut b = phan_tich(
            &luoi(&[
                &["ID KIỂM KÊ", "NGÀY KIỂM KÊ", "ID HANG", "TÊN THIẾT BỊ", "DVT", "SL KIỂM KÊ", "TÌNH TRẠNG", "VỊ TRÍ KHO", "USER NHẬP"],
                &["1", "13/04/2026 17:03:17", "T1", "Loa", "Cái", "4", "ĐANG LƯU KHO", "Phòng IT", "ai@congty.vn"],
                &["2", "13/03/2026", "T1", "Loa", "Cái", "3", "", "PHÒNG IT", ""],
                &["3", "13/03/2026", "T1", "Loa", "Cái", "", "", "PHÒNG IT", ""],
                &["4", "13/03/2026", "T1", "Loa", "Cái", "3", "", "", ""],
                &["5", "32/03/2026", "T1", "Loa", "Cái", "3", "", "NORA", ""],
                &["6", "01/01/2027", "T1", "Loa", "Cái", "3", "", "NORA", ""],
                // Mã T2: lượt mới nhất ở một kho có hai số khác nhau, cả mã không đưa vào
                &["7", "13/03/2026", "T2", "Đèn", "Cái", "1", "", "NORA", ""],
                &["8", "13/03/2026", "T2", "Đèn", "Cái", "2", "", "NORA", ""],
                &["9", "01/01/2026", "T2", "Đèn", "Cái", "9", "", "BOH 6", ""],
                // Cùng mã khác tên
                &["10", "01/01/2026", "T3", "Micro", "Cái", "9", "", "NORA", ""],
                &["11", "01/02/2026", "T3", "Micro Shure", "Cái", "1", "", "BOH 6", ""],
            ]),
            nay(),
        )
        .unwrap();
        let dau = (b.luot.clone(), b.bo.clone());
        let hai = doi_chieu(&mut b, &HashMap::new(), &HashSet::new());
        assert_eq!(hai, [HaiTen { ma: "T3".into(), ten: vec!["Micro Shure".into(), "Micro".into()] }]);
        assert_eq!(b.luot.iter().map(|l| (l.dong, l.kho.as_str(), l.so)).collect::<Vec<_>>(), [(2, "PHÒNG IT", 4.0), (3, "PHÒNG IT", 3.0)]);
        assert_eq!((b.luot[0].tinh_trang.as_str(), b.luot[0].nguoi.as_str()), ("Đang lưu kho", "ai"));
        assert_eq!(b.bo.iter().map(|x| x.0).collect::<Vec<_>>(), [4, 5, 6, 7, 8, 9, 10, 11, 12]);
        assert!(["T1", "T2", "T3"].iter().all(|m| b.muc.iter().any(|x| x.ma == *m)), "vật tư vẫn thêm đủ");
        // Admin xác nhận T3 là cùng một món
        (b.luot, b.bo) = dau;
        doi_chieu(&mut b, &HashMap::new(), &HashSet::from(["T3".to_string()]));
        assert_eq!(b.luot.iter().filter(|l| l.muc.ma == "T3").map(|l| l.so).sum::<f64>(), 10.0);
        // Tên trong app khác tên trên Sheet cũng phải hỏi
        assert_eq!(doi_chieu(&mut b, &HashMap::from([("T1".to_string(), "Ampli".to_string())]), &HashSet::new()).iter().map(|h| h.ma.as_str()).collect::<Vec<_>>(), ["T1", "T3"]);
    }
}
