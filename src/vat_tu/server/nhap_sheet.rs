//! Đưa dữ liệu từ Google Sheet, file Excel vào app một lần (Admin; làm lại không ghi trùng). App chỉ đọc file.
//! Đồng bộ theo lịch dùng chung phần nhận cột, đọc dòng ở đây: xem `dong_bo.rs`.
//! Chọn nhiều file, nhiều tab một lượt (`server/nhieu_bang.rs`); mỗi tab tự nhận theo tiêu đề cột (`kieu_bang`), rồi gộp theo mã vật tư:
//! - Danh mục: có cột mã và tên.
//! - Kiểm kê: thêm cột số đếm, ngày, kho.
//! - Nhập, Xuất: mã, số lượng, ngày, kho. Có cột SL nhập, SL xuất; hoặc cột việc; hoặc tên tab có chữ Nhập, Xuất.
//!
//! Mã chưa có trong app thì thêm theo tab danh mục, không có thì theo dòng mới nhất.
//! Dòng thiếu mã, số, kho hoặc mâu thuẫn thì không đưa vào và ghi rõ tab, số dòng, lý do; app không tự đoán.

use std::collections::btree_map::Entry;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use chrono::{DateTime, NaiveDateTime, Utc};
use leptos::prelude::ServerFnError;
use sqlx::types::Uuid;
use sqlx::{PgConnection, PgPool};

use super::{doc, ghi, loi_he_thong, NHOM};
use crate::server::auth::users::AuthUser;
use crate::server::databases::routing;
use crate::server::import::text::{clean, khoa_id, SoId};
use crate::api::sheet_sources::VAT_TU;
use crate::api::nhieu_bang::{TabXem, TepXem};
use crate::server::nhieu_bang;
use crate::server::sheets::GoogleApp;
use crate::vat_tu::api::{HaiTen, KetQuaDoc, TabVao, LOAI, TINH_TRANG};
use crate::vat_tu::logic::{doc_so, gon};

const TAB_TOI_DA: usize = 30;
const KHOA: GoogleApp = GoogleApp::VatTu;

#[derive(Clone, Debug, PartialEq)]
pub struct Muc {
    pub ma: String,
    pub ten: String,
    pub quy_cach: String,
    pub nhom: String,
    pub dvt: String,
    pub ghi_chu: String,
    pub loai: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Luot {
    pub tab: String,
    pub dong: usize,
    /// KIEM, NHAP, XUAT
    pub viec: &'static str,
    pub muc: Muc,
    pub kho: String,
    pub luc: NaiveDateTime,
    pub so: f64,
    pub tinh_trang: String,
    pub dung_cho: String,
    pub ghi_chu: String,
    pub nguoi: String,
}

#[derive(Debug, Default, PartialEq)]
pub struct Bang {
    pub muc: Vec<Muc>,
    pub luot: Vec<Luot>,
    pub bo: Vec<(String, usize, String)>,
}

#[derive(Default)]
pub struct Cot {
    ma: Option<usize>,
    ten: Option<usize>,
    quy_cach: Option<usize>,
    nhom: Option<usize>,
    dvt: Option<usize>,
    ghi_chu: Option<usize>,
    so_dem: Option<usize>,
    so_nhap: Option<usize>,
    so_xuat: Option<usize>,
    so_luong: Option<usize>,
    viec: Option<usize>,
    dung_cho: Option<usize>,
    ngay: Option<usize>,
    kho: Option<usize>,
    tinh_trang: Option<usize>,
    nguoi: Option<usize>,
}

impl Cot {
    /// Các cột đã nhận ra: (tên, vị trí).
    pub fn ds(&self) -> Vec<(&'static str, usize)> {
        [
            ("Mã", self.ma),
            ("Tên", self.ten),
            ("Quy cách", self.quy_cach),
            ("Nhóm", self.nhom),
            ("Đơn vị tính", self.dvt),
            ("Ghi chú", self.ghi_chu),
            ("Số đếm", self.so_dem),
            ("SL nhập", self.so_nhap),
            ("SL xuất", self.so_xuat),
            ("Số lượng", self.so_luong),
            ("Nhập/Xuất", self.viec),
            ("Dùng cho", self.dung_cho),
            ("Ngày", self.ngay),
            ("Kho", self.kho),
            ("Tình trạng", self.tinh_trang),
            ("Người", self.nguoi),
        ]
        .into_iter()
        .filter_map(|(t, k)| k.map(|k| (t, k)))
        .collect()
    }
}

fn cot(dong: &[String]) -> Cot {
    let t: Vec<String> = dong.iter().map(|c| khoa_id(&gon(c))).collect();
    let tim = |khoa: &str| crate::server::ghep_cot::COT_VAT_TU.iter().find(|c| c.0 == khoa).and_then(|c| c.2.iter().find_map(|d| t.iter().position(|c| *c == khoa_id(d))));
    Cot {
        ma: tim("ID HANG"),
        ten: tim("TÊN VẬT TƯ"),
        quy_cach: tim("QUY CÁCH"),
        nhom: tim("NHÓM"),
        dvt: tim("DVT"),
        ghi_chu: tim("GHI CHÚ"),
        so_dem: tim("SL KIỂM KÊ"),
        so_nhap: tim("SL NHẬP"),
        so_xuat: tim("SL XUẤT"),
        so_luong: tim("SỐ LƯỢNG"),
        viec: tim("NHẬP/XUẤT"),
        dung_cho: tim("DÙNG CHO"),
        ngay: tim("NGÀY KIỂM KÊ"),
        kho: tim("VỊ TRÍ KHO"),
        tinh_trang: tim("TÌNH TRẠNG"),
        nguoi: tim("USER NHẬP"),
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

/// "Nhập", "Xuất" theo chữ (tên tab, ô việc); không rõ hoặc có cả hai thì `None`.
fn nhap_hay_xuat(chu: &str) -> Option<&'static str> {
    let c = gon(chu);
    match (c.contains("nhap"), c.contains("xuat")) {
        (true, false) => Some("NHAP"),
        (false, true) => Some("XUAT"),
        _ => None,
    }
}

/// Dòng tiêu đề (trong 15 dòng đầu), các cột và kiểu bảng. `Err` = vì sao không lấy được tab này.
pub fn kieu_bang(tab: &str, luoi: &[Vec<String>]) -> Result<(usize, Cot, &'static str), String> {
    let (dau, c) = luoi
        .iter()
        .take(15)
        .enumerate()
        .map(|(i, d)| (i, cot(d)))
        .find(|(_, c)| c.ma.is_some() && (c.ten.is_some() || c.ngay.is_some()))
        .ok_or("Chọn cột cho Mã vật tư và Tên vật tư.")?;
    let du = c.ngay.is_some() && c.kho.is_some();
    let kieu = if c.so_dem.is_some() {
        if !du || c.ten.is_none() {
            return Err("Bảng kiểm kê cần chọn đủ cột: Tên vật tư, Số đếm, Ngày, Kho.".into());
        }
        "Kiểm kê"
    } else if c.ngay.is_some() && (c.so_nhap.or(c.so_xuat).is_some() || c.so_luong.is_some()) {
        if c.kho.is_none() {
            return Err("Bảng nhập, xuất cần chọn cột Kho.".into());
        }
        let ten_ngay = c.ngay.and_then(|n| luoi[dau].get(n)).map(String::as_str).unwrap_or_default();
        match (c.so_nhap, c.so_xuat) {
            (Some(_), Some(_)) => "Nhập, xuất",
            (Some(_), None) => "Nhập",
            (None, Some(_)) => "Xuất",
            _ if c.viec.is_some() => "Nhập, xuất",
            _ => match nhap_hay_xuat(tab).or_else(|| nhap_hay_xuat(ten_ngay)) {
                Some("NHAP") => "Nhập",
                Some(_) => "Xuất",
                None => return Err("Không rõ là nhập hay xuất: cần cột SL nhập, SL xuất, hoặc tên tab có chữ Nhập, Xuất.".into()),
            },
        }
    } else if c.ten.is_some() {
        "Danh mục"
    } else {
        return Err("Chọn cột cho Tên vật tư hoặc Số lượng.".into());
    };
    Ok((dau, c, kieu))
}

/// Gợi ý loại cho vật tư mới, theo tên tab rồi tên cột.
fn goi_y_loai(tab: &str, dau: &[String]) -> &'static str {
    let theo = |c: &str| {
        if c.contains("vat tu") {
            Some("VT")
        } else {
            ["thiet bi", "dung cu", "ccdc", "tai san"].iter().any(|x| c.contains(x)).then_some("DC")
        }
    };
    theo(&gon(tab)).or_else(|| dau.iter().map(|c| gon(c)).filter(|c| c.starts_with("ten ")).find_map(|c| theo(&c))).unwrap_or("VT")
}

/// Loại của vật tư mới lấy từ tab này.
pub fn loai_cua(tab: &str, luoi: &[Vec<String>]) -> &'static str {
    kieu_bang(tab, luoi).map_or("VT", |(dau, ..)| goi_y_loai(tab, &luoi[dau]))
}

pub fn nhan_tab(tab: &str, luoi: &[Vec<String>]) -> TabXem {
    use crate::server::ghep_cot;
    let can = ghep_cot::cot_can(VAT_TU);
    match kieu_bang(tab, luoi) {
        Ok((dau, _, kieu)) => TabXem {
            ten: tab.into(),
            kieu: kieu.into(),
            hang: dau + 1,
            kem: BTreeMap::from([
                ("loai".to_string(), goi_y_loai(tab, &luoi[dau]).to_string()),
                ("cot".to_string(), serde_json::to_string(&ghep_cot::xem(can, VAT_TU, luoi, dau + 1, &Default::default())).unwrap_or_default()),
            ]),
            ..Default::default()
        },
        // Tên cột khác tên quen: người dùng chọn cột
        Err(_) => {
            let mut x = crate::server::xem_tab_nguon::nhan_ghep(VAT_TU, &can, tab, luoi);
            if x.loi.is_empty() {
                x.kem.insert("loai".into(), goi_y_loai(tab, &luoi[x.hang - 1]).into());
            }
            x
        }
    }
}

const CHUA_CO_DONG: &str = "Bảng này chưa có dòng nào.";

/// Tab chỉ có hàng tiêu đề, chọn chung với tab khác: ghi vào danh sách bỏ qua kèm lý do, các tab còn lại vẫn đưa vào được.
fn bo_tab_trong(tab: &str, hang: usize, loi: &str, so_tab: usize) -> Option<Bang> {
    (so_tab > 1 && loi == CHUA_CO_DONG).then(|| Bang { bo: vec![(tab.to_string(), hang.max(1), loi.to_string())], ..Default::default() })
}

/// Đọc lưới chữ của một tab. `loai`: loại của vật tư mới. `Err` = câu báo.
pub fn phan_tich(tab: &str, loai: &str, luoi: &[Vec<String>], hom_nay: chrono::NaiveDate) -> Result<Bang, String> {
    let (dau, c, kieu) = kieu_bang(tab, luoi)?;
    if let Some(m) = nhieu_bang::qua_muc(nhieu_bang::co(luoi)) {
        return Err(m);
    }
    let (danh_muc, kiem_ke) = (kieu == "Danh mục", kieu == "Kiểm kê");
    let mut b = Bang::default();
    let mut da_thay: HashMap<String, String> = HashMap::new();
    for (i, d) in luoi.iter().enumerate().skip(dau + 1) {
        let o = |k: Option<usize>, dai: usize| k.and_then(|k| d.get(k)).map(|v| clean(v).chars().take(dai).collect::<String>()).filter(|v| !v.starts_with('#')).unwrap_or_default();
        let (ma, ten) = (o(c.ma, 60), o(c.ten, 200));
        if ma.is_empty() && ten.is_empty() {
            continue;
        }
        let so_dong = i + 1;
        let mut bo = |ly_do: String| b.bo.push((tab.to_string(), so_dong, ly_do));
        // Bảng nhập, xuất được thiếu tên: lấy theo mã ở danh mục
        if ma.is_empty() || (ten.is_empty() && (danh_muc || kiem_ke)) {
            bo(if ma.is_empty() { format!("Thiếu mã: {ten}") } else { format!("Mã {ma} thiếu tên") });
            continue;
        }
        let ghi_chu = o(c.ghi_chu, 500);
        let muc = Muc { ma: ma.clone(), ten: ten.clone(), quy_cach: o(c.quy_cach, 300), nhom: o(c.nhom, 60), dvt: o(c.dvt, 30), ghi_chu: if danh_muc { ghi_chu.clone() } else { String::new() }, loai: loai.into() };
        if danh_muc {
            match da_thay.get(&khoa_id(&ma)) {
                Some(truoc) => bo(format!("Mã {ma} đã có ở dòng trên ({truoc})")),
                None => {
                    da_thay.insert(khoa_id(&ma), ten.clone());
                    b.muc.push(muc);
                }
            }
            continue;
        }
        let nhan = if ten.is_empty() { ma.clone() } else { format!("{ma} · {ten}") };
        let (ngay, kho) = (o(c.ngay, 40), o(c.kho, 60).to_uppercase());
        // Một dòng có thể vừa nhập vừa xuất
        let cac_so: Vec<(&'static str, String)> = if kiem_ke {
            vec![("KIEM", o(c.so_dem, 40))]
        } else if c.so_nhap.or(c.so_xuat).is_some() {
            [("NHAP", c.so_nhap), ("XUAT", c.so_xuat)].into_iter().map(|(v, k)| (v, o(k, 40))).filter(|(_, so)| !so.is_empty() && doc_so(so) != Some(0.0)).collect()
        } else {
            let viec = if c.viec.is_some() { nhap_hay_xuat(&o(c.viec, 60)) } else if kieu == "Nhập" { Some("NHAP") } else { Some("XUAT") };
            let Some(viec) = viec else {
                bo(format!("{nhan}: không rõ nhập hay xuất"));
                continue;
            };
            vec![(viec, o(c.so_luong, 40))]
        };
        let sai = cac_so.iter().find(|(_, so)| !so.is_empty() && doc_so(so).is_none());
        let loi = if cac_so.is_empty() || cac_so.iter().any(|(_, so)| so.is_empty()) {
            Some("thiếu số lượng".to_string())
        } else if let Some((_, so)) = sai {
            Some(format!("số lượng \"{so}\" không phải số"))
        } else if !kiem_ke && cac_so.iter().any(|(_, so)| doc_so(so) == Some(0.0)) {
            Some("số lượng bằng 0".to_string())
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
            bo(format!("{nhan}: {l}"));
            continue;
        }
        let tt = gon(&o(c.tinh_trang, 60));
        for (viec, so) in cac_so {
            b.luot.push(Luot {
                tab: tab.into(),
                dong: so_dong,
                viec,
                muc: muc.clone(),
                kho: kho.clone(),
                luc: ngay_gio(&ngay).unwrap_or_default(),
                so: doc_so(&so).unwrap_or_default(),
                tinh_trang: TINH_TRANG.iter().find(|t| kiem_ke && gon(t) == tt).map(|t| t.to_string()).unwrap_or_default(),
                dung_cho: if kiem_ke { String::new() } else { o(c.dung_cho, 200) },
                ghi_chu: ghi_chu.clone(),
                // Sheet ghi email: chỉ giữ phần trước @
                nguoi: o(c.nguoi, 120).split('@').next().unwrap_or_default().to_string(),
            });
        }
    }
    if b.muc.is_empty() && b.luot.is_empty() && b.bo.is_empty() {
        return Err(CHUA_CO_DONG.into());
    }
    Ok(b)
}

/// Gộp các tab thành một bảng.
pub fn gop(ds: Vec<Bang>) -> Bang {
    let mut ra = Bang::default();
    for mut b in ds {
        ra.muc.append(&mut b.muc);
        ra.luot.append(&mut b.luot);
        ra.bo.append(&mut b.bo);
    }
    ra
}

/// Mã viết khác khoảng trắng ("vt - 01" và "VT-01") là một món: đưa về mã đang có trong app, chưa có thì về cách viết gặp trước.
pub fn quy_ma<'a>(b: &mut Bang, co: impl Iterator<Item = &'a String>) {
    let mut so = SoId::default();
    co.for_each(|m| so.them(m));
    for ma in b.muc.iter_mut().map(|m| &mut m.ma).chain(b.luot.iter_mut().map(|l| &mut l.muc.ma)) {
        match so.tim(ma) {
            Some(x) => *ma = x.to_string(),
            None => so.them(ma),
        }
    }
}

/// Bỏ các lượt chưa rõ; trả về các mã có hai tên. `ten_co`: mã viết hoa → tên đang có trong app; `cung`: mã Admin đã xác nhận là cùng một món.
///
/// Mã chưa rõ thì bỏ **mọi** lượt của mã đó để vật tư ở trạng thái "Chưa kiểm". Nếu chỉ bỏ dòng lạ rồi cộng phần còn lại,
/// số còn sẽ thiếu mà không ai biết.
pub fn doi_chieu(b: &mut Bang, ten_co: &HashMap<String, String>, cung: &HashSet<String>) -> Vec<HaiTen> {
    let ma_cua = |l: &Luot| l.muc.ma.to_uppercase();
    // Tên theo mã ở danh mục, rồi ở các lượt: điền cho dòng nhập, xuất chỉ có mã
    let mut ten_dm: HashMap<String, Vec<String>> = HashMap::new();
    for m in &b.muc {
        ten_dm.entry(m.ma.to_uppercase()).or_default().push(m.ten.clone());
    }
    let mut biet: HashMap<String, String> = b.luot.iter().filter(|l| !l.muc.ten.is_empty()).map(|l| (ma_cua(l), l.muc.ten.clone())).collect();
    biet.extend(ten_dm.iter().map(|(ma, t)| (ma.clone(), t[0].clone())));
    biet.extend(ten_co.iter().map(|(ma, t)| (ma.clone(), t.clone())));
    let mut la = Vec::new();
    b.luot.retain_mut(|l| {
        if l.muc.ten.is_empty() {
            match biet.get(&ma_cua(l)) {
                Some(t) => l.muc.ten = t.clone(),
                None => {
                    la.push((l.tab.clone(), l.dong, format!("Mã {} chưa có trong danh mục", l.muc.ma)));
                    return false;
                }
            }
        }
        true
    });
    b.bo.append(&mut la);
    // Vật tư vẫn thêm đủ, theo thông tin của lượt mới nhất
    let mut moi_nhat: Vec<&Luot> = b.luot.iter().collect();
    moi_nhat.sort_by(|a, c| c.luc.cmp(&a.luc));
    let mut ten: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for l in &moi_nhat {
        let ma = ma_cua(l);
        let ds = ten.entry(ma.clone()).or_default();
        for t in ten_co.get(&ma).into_iter().chain(ten_dm.get(&ma).into_iter().flatten()).chain([&l.muc.ten]) {
            if !ds.iter().any(|x| gon(x) == gon(t)) {
                ds.push(t.clone());
            }
        }
    }
    let mut muc: Vec<Muc> = moi_nhat.iter().map(|l| l.muc.clone()).collect();
    b.muc.append(&mut muc);
    let hai_ten: Vec<HaiTen> = ten.into_iter().filter(|(_, ds)| ds.len() > 1).map(|(ma, ten)| HaiTen { ma, ten }).collect();

    // Kiểm kê cùng mã, kho, giờ mà hai số khác nhau (nhập, xuất thì hai lượt cùng ngày là bình thường)
    let mut so: HashMap<(String, String, NaiveDateTime), Vec<f64>> = HashMap::new();
    let mut moi: HashMap<(String, String), NaiveDateTime> = HashMap::new();
    for l in b.luot.iter().filter(|l| l.viec == "KIEM") {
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
        } else if l.viec == "KIEM" && lech(&ma, &l.kho, l.luc) {
            format!("{} cùng ngày ghi hai số khác nhau", l.kho)
        } else if so_chua_ro.contains(&ma) {
            "lượt mới nhất của mã này chưa rõ số".to_string()
        } else {
            return true;
        };
        bo.push((l.tab.clone(), l.dong, format!("{} · {}: {ly_do}", l.muc.ma, l.muc.ten)));
        false
    });
    b.bo.append(&mut bo);
    b.bo.sort();
    hai_ten
}

fn gio_utc(d: NaiveDateTime) -> DateTime<Utc> {
    (d - chrono::Duration::hours(7)).and_utc()
}

/// Khóa chống ghi trùng khi đưa lại. Kiểm kê: dòng lặp y hệt chỉ vào một lần. Nhập, xuất: hai dòng giống nhau là hai lượt, `lan` = thứ mấy.
pub fn khoa_nhap(l: &Luot, dem: &mut HashMap<String, usize>) -> String {
    let goc = format!("{}|{}|{}|{}", l.muc.ma.to_uppercase(), l.kho, l.luc, l.so);
    if l.viec == "KIEM" {
        return goc;
    }
    let goc = format!("{}|{goc}|{}", l.viec, l.dung_cho);
    let lan = dem.entry(goc.clone()).or_insert(0);
    *lan += 1;
    format!("{goc}|{lan}")
}

/// Xem trước hoặc ghi, trong một giao dịch.
pub async fn chay(pool: &PgPool, mut b: Bang, cung: &[String], ghi: bool) -> Result<KetQuaDoc, sqlx::Error> {
    let mut c = nhieu_bang::ket_noi_rieng(pool).await?;
    let mut tx = sqlx::Connection::begin(&mut *c).await?;
    if ghi {
        sqlx::query("SELECT pg_advisory_xact_lock(hashtextextended('vat_tu_ma', 0))").execute(&mut *tx).await?;
    }
    let ten_co: HashMap<String, String> = sqlx::query_as::<_, (String, String)>("SELECT upper(ma), ten FROM vat_tu").fetch_all(&mut *tx).await?.into_iter().collect();
    quy_ma(&mut b, ten_co.keys());
    let cung: HashSet<String> = cung.iter().map(|m| m.to_uppercase()).collect();
    let hai_ten = doi_chieu(&mut b, &ten_co, &cung);
    let co = doc::cac_ma(&mut tx).await?;
    let mut muc: BTreeMap<String, Muc> = BTreeMap::new();
    let mut luot: Vec<&Luot> = b.luot.iter().collect();
    for m in &b.muc {
        match muc.entry(m.ma.to_uppercase()) {
            Entry::Vacant(v) => {
                v.insert(m.clone());
            }
            // Cùng món ở tab khác: điền thêm ô còn trống
            Entry::Occupied(mut co) if gon(&co.get().ten) == gon(&m.ten) => {
                let co = co.get_mut();
                for (a, b) in [(&mut co.quy_cach, &m.quy_cach), (&mut co.nhom, &m.nhom), (&mut co.dvt, &m.dvt), (&mut co.ghi_chu, &m.ghi_chu)] {
                    if a.is_empty() {
                        a.clone_from(b);
                    }
                }
            }
            Entry::Occupied(_) => {}
        }
    }
    let tong = muc.len();
    let moi: Vec<Muc> = muc.into_iter().filter(|(ma, _)| !co.contains(ma)).map(|(_, m)| m).collect();
    // Cũ trước để `stt` cùng thứ tự với thời gian; cùng lúc thì nhập, xuất trước, kiểm kê sau (đếm là số cuối ngày)
    luot.sort_by_key(|l| (l.luc, l.viec == "KIEM"));
    let (mut thay, mut dem) = (HashSet::new(), HashMap::new());
    let luot: Vec<(String, &Luot)> = luot.into_iter().map(|l| (khoa_nhap(l, &mut dem), l)).filter(|(k, _)| thay.insert(k.clone())).collect();
    let da_nhap: HashSet<String> =
        sqlx::query_scalar::<_, String>("SELECT khoa_nhap FROM vat_tu_phieu WHERE khoa_nhap IS NOT NULL").fetch_all(&mut *tx).await?.into_iter().collect();
    let tong_luot = luot.len();
    let luot: Vec<_> = luot.into_iter().filter(|(k, _)| !da_nhap.contains(k)).collect();
    let kho: BTreeSet<&str> = b.luot.iter().map(|l| l.kho.as_str()).collect();
    let so = |viec: &str| luot.iter().filter(|(_, l)| l.viec == viec).count();
    let kq = KetQuaDoc {
        ok: true,
        message: String::new(),
        them: moi.len(),
        da_co: tong - moi.len(),
        kiem: so("KIEM"),
        nhap: so("NHAP"),
        xuat: so("XUAT"),
        luot_da_co: tong_luot - luot.len(),
        kho: kho.iter().map(|k| k.to_string()).collect(),
        bo: b.bo.clone(),
        hai_ten,
        da_ghi: ghi,
    };
    if !ghi {
        return Ok(kq);
    }
    them_muc(&mut tx, &moi).await?;
    them_luot(&mut tx, &luot, None).await?;
    tx.commit().await?;
    Ok(kq)
}

pub async fn them_muc(c: &mut PgConnection, moi: &[Muc]) -> Result<(), sqlx::Error> {
    let lay = |f: fn(&Muc) -> &String| moi.iter().map(|m| f(m).clone()).collect::<Vec<String>>();
    sqlx::query("INSERT INTO vat_tu (ma, ten, quy_cach, nhom, dvt, ghi_chu, loai) SELECT * FROM unnest($1::text[], $2::text[], $3::text[], $4::text[], $5::text[], $6::text[], $7::text[])")
        .bind(lay(|m| &m.ma))
        .bind(lay(|m| &m.ten))
        .bind(lay(|m| &m.quy_cach))
        .bind(lay(|m| &m.nhom))
        .bind(lay(|m| &m.dvt))
        .bind(lay(|m| &m.ghi_chu))
        .bind(lay(|m| &m.loai))
        .execute(c)
        .await?;
    Ok(())
}

/// Thêm các lượt (khóa, lượt), theo đúng thứ tự; kho chưa có thì thêm. Vật tư phải có sẵn. `nguon` = nguồn đồng bộ, nếu có.
pub async fn them_luot(c: &mut PgConnection, luot: &[(String, &Luot)], nguon: Option<Uuid>) -> Result<(), sqlx::Error> {
    let kho: BTreeSet<&str> = luot.iter().map(|(_, l)| l.kho.as_str()).collect();
    sqlx::query("INSERT INTO vat_tu_kho (ten) SELECT unnest($1::text[]) ON CONFLICT DO NOTHING").bind(kho.into_iter().collect::<Vec<_>>()).execute(&mut *c).await?;
    let id: HashMap<String, Uuid> = sqlx::query_as::<_, (String, Uuid)>("SELECT upper(ma), id FROM vat_tu").fetch_all(&mut *c).await?.into_iter().collect();
    let id_kho: HashMap<String, Uuid> = sqlx::query_as::<_, (String, Uuid)>("SELECT upper(ten), id FROM vat_tu_kho").fetch_all(&mut *c).await?.into_iter().collect();
    let cot = |f: &dyn Fn(&Luot) -> String| luot.iter().map(|(_, l)| f(l)).collect::<Vec<String>>();
    sqlx::query(
        "INSERT INTO vat_tu_phieu (vat_tu_id, so_luong, kho_id, luc, tinh_trang, ghi_chu, nguoi_ten, khoa_nhap, viec, dung_cho, nguon) \
         SELECT v, s::numeric, k, l, t, g, n, h, w, d, $11 FROM unnest($1::uuid[], $2::float8[], $3::uuid[], $4::timestamptz[], $5::text[], $6::text[], $7::text[], $8::text[], $9::text[], $10::text[]) \
         WITH ORDINALITY AS x(v, s, k, l, t, g, n, h, w, d, i) ORDER BY i",
    )
    .bind(luot.iter().map(|(_, l)| id[&l.muc.ma.to_uppercase()]).collect::<Vec<_>>())
    .bind(luot.iter().map(|(_, l)| l.so).collect::<Vec<_>>())
    .bind(luot.iter().map(|(_, l)| id_kho[&l.kho]).collect::<Vec<_>>())
    .bind(luot.iter().map(|(_, l)| gio_utc(l.luc)).collect::<Vec<_>>())
    .bind(cot(&|l| l.tinh_trang.clone()))
    .bind(cot(&|l| l.ghi_chu.clone()))
    .bind(cot(&|l| l.nguoi.clone()))
    .bind(luot.iter().map(|(k, _)| k.clone()).collect::<Vec<_>>())
    .bind(cot(&|l| l.viec.to_string()))
    .bind(cot(&|l| l.dung_cho.clone()))
    .bind(nguon)
    .execute(c)
    .await?;
    Ok(())
}

pub async fn xem_tab(user: &AuthUser, links: &str) -> Vec<TepXem> {
    nhieu_bang::xem(crate::server::db::pool(), KHOA, user.id, links, |_, t, l| nhan_tab(t, l)).await
}

/// Các cột hỏi khi thêm nguồn ở mục Kiểm kê: bỏ cột của nhập, xuất; đủ cột bắt buộc mới thêm được.
fn can_kiem_ke() -> Vec<crate::api::ghep_cot::CotCan> {
    let mut can = crate::server::ghep_cot::cot_can(VAT_TU);
    can.retain(|c| !["SL NHẬP", "SL XUẤT", "SỐ LƯỢNG", "NHẬP/XUẤT", "DÙNG CHO"].contains(&c.khoa.as_str()));
    for c in &mut can {
        c.bat_buoc = ["ID HANG", "TÊN VẬT TƯ", "SL KIỂM KÊ", "NGÀY KIỂM KÊ", "VỊ TRÍ KHO"].contains(&c.khoa.as_str());
    }
    can
}

/// Tab nào dùng làm nguồn đồng bộ được.
pub async fn nguon_tab(user: &AuthUser, links: &str, kiem_ke: bool) -> Result<Vec<TepXem>, ServerFnError> {
    use crate::server::xem_tab_nguon::{nguon_voi, nhan_ghep};
    let can = if kiem_ke { can_kiem_ke() } else { crate::server::ghep_cot::cot_can(VAT_TU) };
    let nhan = |tab: &str, luoi: &[Vec<String>]| nhan_ghep(crate::api::sheet_sources::VAT_TU, &can, tab, luoi);
    nguon_voi(crate::server::db::pool(), user.id, crate::api::sheet_sources::VAT_TU, links, nhan).await.map_err(loi_he_thong)
}

pub async fn doc(user: &AuthUser, chon: &[TabVao], cung: &[String], ghi: bool) -> Result<KetQuaDoc, ServerFnError> {
    let hong = |message: String| Ok(KetQuaDoc { message, ..Default::default() });
    if chon.is_empty() || chon.len() > TAB_TOI_DA {
        return hong(format!("Chọn từ 1 đến {TAB_TOI_DA} tab."));
    }
    if chon.iter().any(|t| !LOAI.iter().any(|x| x.0 == t.loai)) {
        return hong("Chọn loại.".into());
    }
    let nhieu_file = chon.iter().any(|c| c.link != chon[0].link);
    let (mut ds, mut cac_ten) = (Vec::new(), Vec::new());
    for (k, TabVao { link, tab, loai, hang, ghep }) in chon.iter().enumerate() {
        crate::server::tien_do::bao(&format!("Đang đọc tab {tab}"), k, chon.len());
        let (file, luoi) = match nhieu_bang::doc(crate::server::db::pool(), KHOA, user.id, link, tab).await {
            Ok(x) => x,
            Err(e) => return hong(e),
        };
        let ten = if nhieu_file { format!("{file} › {tab}") } else { tab.clone() };
        let luoi = match crate::server::ghep_cot::ap(luoi, VAT_TU, *hang, ghep) {
            Ok(l) => l,
            Err(_) => return hong(format!("Tab {ten}: cột đã chọn không còn trong file. Bỏ file rồi đưa lại để chọn cột.")),
        };
        match phan_tich(tab, loai, &luoi, crate::server::auto_plan::today_vn()) {
            Ok(mut b) => {
                b.bo.iter_mut().for_each(|x| x.0 = ten.clone());
                b.luot.iter_mut().for_each(|x| x.tab = ten.clone());
                ds.push(b);
            }
            Err(e) => match bo_tab_trong(&ten, *hang as usize, &e, chon.len()) {
                Some(b) => ds.push(b),
                None => return hong(format!("Tab {ten}: {e}")),
            },
        }
        cac_ten.push(ten);
    }
    let ten_tab = cac_ten.join(", ");
    let w = routing::writer(NHOM).map_err(ServerFnError::new)?;
    let mut kq = chay(&w.pool, gop(ds), cung, ghi).await.map_err(loi_he_thong)?;
    drop(w);
    if ghi {
        kq.message = format!("Đã đưa vào {} vật tư mới, {} lượt kiểm kê, {} lượt nhập, {} lượt xuất.", kq.them, kq.kiem, kq.nhap, kq.xuat);
        ghi::nhat_ky_nhap(user, &ten_tab, &kq).await;
    }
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

    /// Người dùng 29/12/2026: "Vật tư có 2 mục, 1 là danh sách, 2 là kiểm kê. Kiểu như bảo trì".
    #[test]
    fn them_nguon_o_muc_kiem_ke() {
        let doc = |l: &[Vec<String>]| {
            let t = crate::server::xem_tab_nguon::nhan_ghep(VAT_TU, &can_kiem_ke(), "Sheet1", l);
            serde_json::from_str::<crate::api::ghep_cot::GhepXem>(&t.kem["cot"]).unwrap()
        };
        let g = doc(&luoi(&[&["Mã hàng", "Tên", "Số lượng", "Ngày", "Kho"], &["A1", "Bơm", "3", "01/12/2026", "B1"]]));
        assert_eq!(g.thieu(&g.ghep), ["Số đếm"], "cột Số lượng không tự nhận là số đếm, người dùng chọn");
        let mut ghep = g.ghep.clone();
        crate::api::ghep_cot::chon(&mut ghep, "SL KIỂM KÊ", "Số lượng");
        assert!(g.thieu(&ghep).is_empty());
        assert_eq!(crate::api::sheet_sources::muc_vat_tu(&ghep, "Sheet1"), crate::api::sheet_sources::VT_KIEM_KE);
        let l = crate::server::ghep_cot::ap(luoi(&[&["Mã hàng", "Tên", "Số lượng", "Ngày", "Kho"], &["A1", "Bơm", "3", "01/12/2026", "B1"]]), VAT_TU, 1, &ghep).unwrap();
        let b = phan_tich("Sheet1", "VT", &l, nay()).unwrap();
        assert_eq!((b.luot.len(), b.luot[0].viec, b.luot[0].so), (1, "KIEM", 3.0));
    }

    /// Một tab rỗng không được chặn các tab tốt đã tick chung.
    #[test]
    fn tab_rong_khong_chan_tab_khac() {
        let loi = phan_tich("Trống", "VT", &luoi(&[&["ID HANG", "TÊN VẬT TƯ"]]), nay()).unwrap_err();
        let b = gop(vec![bo_tab_trong("Trống", 1, &loi, 2).unwrap(), phan_tich("DM", "VT", &luoi(&[&["ID HANG", "TÊN VẬT TƯ"], &["A1", "Ổ cắm"]]), nay()).unwrap()]);
        assert_eq!((b.muc.len(), b.bo), (1, vec![("Trống".to_string(), 1, CHUA_CO_DONG.to_string())]));
        assert!(bo_tab_trong("Trống", 1, &loi, 1).is_none(), "chọn mỗi tab đó thì báo lỗi");
        assert!(bo_tab_trong("DM", 1, "Chọn cột cho Mã vật tư", 2).is_none(), "lỗi khác vẫn phải sửa");
    }

    #[test]
    fn danh_muc() {
        let b = phan_tich(
            "DM",
            "VT",
            &luoi(&[&["KHO 2026"], &["ID HANG", "MÃ BP", "TÊN VẬT TƯ", "QUY CÁCH", "HÌNH", "DVT"], &["A1", "D", "Ổ  cắm", "S18", "#REF!", "Cái"], &["", "", ""], &["a1", "D", "Khác"], &["", "D", "Không mã"], &["A2", "N", ""]]),
            nay(),
        )
        .unwrap();
        assert!(b.luot.is_empty());
        assert_eq!(b.muc, [Muc { ma: "A1".into(), ten: "Ổ cắm".into(), quy_cach: "S18".into(), nhom: "D".into(), dvt: "Cái".into(), ghi_chu: String::new(), loai: "VT".into() }]);
        assert_eq!(b.bo.iter().map(|x| x.1).collect::<Vec<_>>(), [5, 6, 7]);
        assert!(phan_tich("DM", "VT", &luoi(&[&["TÊN THIẾT BỊ", "DVT"], &["Loa", "Cái"]]), nay()).is_err(), "không có cột mã");
    }

    #[test]
    fn kiem_ke_bo_dong_thieu_va_mau_thuan() {
        let mut b = phan_tich(
            "KK",
            "VT",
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
        assert_eq!(b.bo.iter().map(|x| x.1).collect::<Vec<_>>(), [4, 5, 6, 7, 8, 9, 10, 11, 12]);
        assert!(["T1", "T2", "T3"].iter().all(|m| b.muc.iter().any(|x| x.ma == *m)), "vật tư vẫn thêm đủ");
        // Admin xác nhận T3 là cùng một món
        (b.luot, b.bo) = dau;
        doi_chieu(&mut b, &HashMap::new(), &HashSet::from(["T3".to_string()]));
        assert_eq!(b.luot.iter().filter(|l| l.muc.ma == "T3").map(|l| l.so).sum::<f64>(), 10.0);
        // Tên trong app khác tên trên Sheet cũng phải hỏi
        assert_eq!(doi_chieu(&mut b, &HashMap::from([("T1".to_string(), "Ampli".to_string())]), &HashSet::new()).iter().map(|h| h.ma.as_str()).collect::<Vec<_>>(), ["T1", "T3"]);
    }

    #[test]
    fn nhan_kieu_tung_tab() {
        let kieu = |tab: &str, dau: &[&str]| { let t = nhan_tab(tab, &luoi(&[dau])); (t.kieu, t.kem["loai"].clone()) };
        let co = |k: &str, l: &str| (k.to_string(), l.to_string());
        assert_eq!(kieu("DM VẬT TƯ", &["ID HANG", "TÊN VẬT TƯ", "SỐ LƯỢNG"]), co("Danh mục", "VT"));
        assert_eq!(kieu("BSTONGKHO", &["ID HANG", "TÊN THIẾT BỊ"]), co("Danh mục", "DC"));
        assert_eq!(kieu("KK", &["ID HANG", "TÊN VẬT TƯ", "SL KIỂM KÊ", "NGÀY KIỂM KÊ", "VỊ TRÍ KHO"]), co("Kiểm kê", "VT"));
        assert_eq!(kieu("NHẬP KHO", &["MÃ", "NGÀY", "SỐ LƯỢNG", "KHO"]).0, "Nhập");
        assert_eq!(kieu("Phiếu", &["MÃ", "NGÀY XUẤT", "SL", "KHO"]).0, "Xuất");
        assert_eq!(kieu("Sổ", &["MÃ", "NGÀY", "SL NHẬP", "SL XUẤT", "KHO"]).0, "Nhập, xuất");
        assert_eq!(kieu("Sổ", &["MÃ", "NGÀY", "VIỆC", "SL", "KHO"]).0, "Nhập, xuất");
        for (tab, dau) in [("NHẬP XUẤT", &["MÃ", "NGÀY", "SL", "KHO"][..]), ("NHẬP", &["MÃ", "NGÀY", "SL"][..]), ("X", &["TÊN VẬT TƯ"][..])] {
            assert!(!nhan_tab(tab, &luoi(&[dau])).loi.is_empty());
        }
    }

    /// Tên cột đặt kiểu nào cũng lấy được khi người dùng đã chọn cột; cột không chọn thì không đọc nhầm.
    #[test]
    fn ten_cot_rieng_thi_chon_cot() {
        let l = luoi(&[&["Danh sách 2026"], &["Ký hiệu", "Món đồ", "Ghi chú", "ID"], &["B-1", "Ổ cắm", "để tủ 3", "99"]]);
        let t = nhan_tab("Tổng hợp", &l);
        assert_eq!((t.loi.as_str(), t.hang, t.kem["loai"].as_str(), t.kem.contains_key("cot")), ("", 2, "VT", true));
        let ghep: crate::api::ghep_cot::Ghep = [("ID HANG", "Ký hiệu"), ("TÊN VẬT TƯ", "Món đồ"), ("GHI CHÚ", "")].map(|(a, b)| (a.to_string(), b.to_string())).into();
        let b = phan_tich("Tổng hợp", "VT", &crate::server::ghep_cot::ap(l, VAT_TU, 2, &ghep).unwrap(), nay()).unwrap();
        assert_eq!((b.muc.len(), b.muc[0].ma.as_str(), b.muc[0].ten.as_str(), b.muc[0].ghi_chu.as_str()), (1, "B-1", "Ổ cắm", ""));
    }

    #[test]
    fn nhap_xuat_chi_co_ma() {
        let b = phan_tich(
            "SỔ",
            "VT",
            &luoi(&[
                &["MÃ", "NGÀY", "SL NHẬP", "SL XUẤT", "KHO", "DÙNG CHO"],
                &["T1", "01/12/2026", "5", "2", "Nora", "Sảnh"],
                &["T1", "02/12/2026", "", "0", "Nora", ""],
                &["T9", "02/12/2026", "", "1", "Nora", ""],
            ]),
            nay(),
        )
        .unwrap();
        let mut b = gop(vec![phan_tich("DM", "DC", &luoi(&[&["MÃ", "TÊN"], &["t1", "Loa"]]), nay()).unwrap(), b]);
        assert_eq!(doi_chieu(&mut b, &HashMap::new(), &HashSet::new()), []);
        assert_eq!(b.luot.iter().map(|l| (l.viec, l.so, l.muc.ten.as_str(), l.dung_cho.as_str())).collect::<Vec<_>>(), [("NHAP", 5.0, "Loa", "Sảnh"), ("XUAT", 2.0, "Loa", "Sảnh")]);
        assert_eq!(b.bo.iter().map(|x| (x.0.as_str(), x.1)).collect::<Vec<_>>(), [("SỔ", 3), ("SỔ", 4)]);
        assert_eq!(b.muc[0].loai, "DC", "theo tab danh mục");
    }
}
