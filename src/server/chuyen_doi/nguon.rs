//! Đọc một nguồn thành lưới chữ: Google Sheet (một tab), Excel (một tab), Database (bảng tự tạo hoặc dữ liệu của app).
//! Bảng tài khoản, nhật ký, khóa không nằm trong danh sách nên không đọc được (người dùng chốt 3a, 23/12/2026).

use serde_json::{json, Value};
use sqlx::types::{Json, Uuid};
use sqlx::PgPool;

use super::cot::dong_tieu_de;
use super::tinh::Nguon;
use crate::api::du_lieu_chung::LocMuc;
use crate::api::export::ExportParams;
use crate::server::auth::users::AuthUser;
use crate::server::ban_sao::{self, BanSao};
use crate::server::du_lieu_chung as dlc;
use crate::server::export::data::{self, ExportError};
use crate::server::export::Table;
use crate::api::nhieu_bang::DAU_TAM;
use crate::server::nhieu_bang;
use crate::server::sheets::{self, GoogleApp};
use crate::tool::kieu::{BangDb, Loai};

pub const DONG_TOI_DA: usize = 20_000;
pub const COT_TOI_DA: usize = 100;
/// Số ô tối đa của một nguồn, để máy chủ không hết bộ nhớ.
const O_TOI_DA: usize = 400_000;
pub const NGUON_TOI_DA: usize = 20;
/// Số ô của mọi nguồn trong một bản nháp cộng lại.
pub const O_PHIEN: usize = 6 * O_TOI_DA;
/// Số tab nối được thành một bảng.
const TAB_NOI: usize = 30;
/// Khóa Google dùng cho tool này (chọn ở Quản trị › Google).
pub const KHOA: GoogleApp = GoogleApp::CommonData;

const THIET_BI: &str = "app:thiet_bi";
const BAO_TRI: &str = "app:lich_su_bao_tri";
const SUA_CHUA: &str = "app:lich_su_sua_chua";
const VAT_TU: &str = "app:vat_tu";
/// (mã, tên, quyền xem của người đang dùng phải có)
const CUA_APP: [(&str, &str, &str); 4] = [
    (THIET_BI, "Bảo trì › Danh sách thiết bị", "maintenance.equipment_view"),
    (BAO_TRI, "Bảo trì › Lịch sử bảo trì (năm nay)", "maintenance.history_view"),
    (SUA_CHUA, "Bảo trì › Lịch sử sửa chữa (năm nay)", "maintenance.repairs"),
    (VAT_TU, "Vật tư › Danh sách vật tư", "vattu.view"),
];

pub fn loi_db(e: sqlx::Error) -> String {
    tracing::error!("chuyển đổi dữ liệu: {e}");
    "Không đọc được dữ liệu. Thử lại sau.".into()
}

/// Mọi dòng cùng số ô, bỏ khoảng trắng thừa ở hai đầu, bỏ dòng trống ở cuối.
fn lam_deu(mut luoi: Vec<Vec<String>>) -> Result<Vec<Vec<String>>, String> {
    for r in &mut luoi {
        for c in r.iter_mut() {
            if c.trim().len() != c.len() {
                *c = c.trim().to_string();
            }
        }
    }
    while luoi.last().is_some_and(|r| r.iter().all(String::is_empty)) {
        luoi.pop();
    }
    let rong = luoi.iter().map(|r| r.iter().rposition(|c| !c.is_empty()).map_or(0, |i| i + 1)).max().unwrap_or(0);
    if luoi.len() < 2 || rong == 0 {
        return Err("Bảng này chưa có dữ liệu.".into());
    }
    if luoi.len() > DONG_TOI_DA || rong > COT_TOI_DA || luoi.len() * rong > O_TOI_DA {
        return Err(format!("Bảng quá lớn ({} dòng, {rong} cột). Tối đa {DONG_TOI_DA} dòng, {COT_TOI_DA} cột, {O_TOI_DA} ô.", luoi.len()));
    }
    luoi.iter_mut().for_each(|r| r.resize(rong, String::new()));
    Ok(luoi)
}

/// Mã ngẫu nhiên cho nguồn mới.
pub fn ma_moi() -> Uuid {
    use argon2::password_hash::rand_core::{OsRng, RngCore};
    let mut b = [0u8; 16];
    OsRng.fill_bytes(&mut b);
    Uuid::from_bytes(b)
}

fn nguon(loai: Loai, ten: String, dia_chi: Value, luoi: Vec<Vec<String>>) -> Result<Nguon, String> {
    let luoi = lam_deu(luoi)?;
    let tieu_de = if loai == Loai::Db { 0 } else { dong_tieu_de(&luoi) };
    Ok(Nguon { id: ma_moi(), loai, ten, dia_chi, tieu_de, luoi, ..Default::default() })
}

/// Các dòng có thể khác số ô.
fn luoi_deu(mut luoi: Vec<Vec<String>>) -> Vec<Vec<String>> {
    let rong = luoi.iter().map(Vec::len).max().unwrap_or(0).min(COT_TOI_DA + 1);
    luoi.iter_mut().for_each(|r| r.resize(rong, String::new()));
    luoi
}

/// Lưới đã đọc sẵn từ một file.
pub fn tu_luoi(ten: &str, dia_chi: Value, luoi: Vec<Vec<String>>) -> Result<Nguon, String> {
    nguon(Loai::Excel, ten.into(), dia_chi, luoi_deu(luoi))
}

fn tu_sheet(id: &str, b: BanSao) -> Result<Nguon, String> {
    let ten = if b.ten_file.is_empty() { b.ten_tab.clone() } else { format!("{} › {}", b.ten_file, b.ten_tab) };
    nguon(Loai::Sheet, ten, json!({ "sheet": id, "tab": b.ten_tab }), b.luoi)
}

/// Một tab của Google Sheet hoặc của file đang giữ tạm (`tam:…`).
pub async fn doc_tab(pool: &PgPool, me: Uuid, link: &str, tab: &str) -> Result<Nguon, String> {
    if !link.starts_with(DAU_TAM) {
        let id = sheets::parse_sheet_input(link)?;
        return tu_sheet(&id, ban_sao::doc_google(&id, tab, false).await?);
    }
    let (file, luoi) = nhieu_bang::doc(pool, KHOA, me, link, tab).await?;
    tu_luoi(&format!("{} › {tab}", file.chars().take(80).collect::<String>()), json!({ "file": file, "tab": tab }), luoi)
}

/// Như `doc_tab` nhưng Google Sheet lấy bản đã đồng bộ trong database. `dong_bo`: mở Sheet lấy bản mới trước.
async fn doc_tab_db(pool: &PgPool, me: Uuid, link: &str, tab: &str, dong_bo: bool) -> Result<Nguon, String> {
    if link.starts_with(DAU_TAM) {
        return doc_tab(pool, me, link, tab).await;
    }
    let id = sheets::parse_sheet_input(link)?;
    if dong_bo {
        ban_sao::dong_bo(pool, &id, tab, false).await?;
    }
    tu_sheet(&id, ban_sao::hoac_dong_bo(pool, &id, tab, false).await?)
}

/// Nhiều tab, nhiều file nối thành một bảng; một tab thì giữ nguyên.
pub async fn doc_nhieu(pool: &PgPool, me: Uuid, chon: &[(String, String)]) -> Result<Nguon, String> {
    nhieu(chon, |l, t| doc_tab(pool, me, l, t)).await
}

/// Như `doc_nhieu`, đọc trong database (nguồn của mã QR, form).
pub async fn doc_nhieu_db(pool: &PgPool, me: Uuid, chon: &[(String, String)], dong_bo: bool) -> Result<Nguon, String> {
    nhieu(chon, |l, t| doc_tab_db(pool, me, l, t, dong_bo)).await
}

async fn nhieu<'a, F: std::future::Future<Output = Result<Nguon, String>>>(chon: &'a [(String, String)], doc: impl Fn(&'a str, &'a str) -> F) -> Result<Nguon, String> {
    if chon.is_empty() || chon.len() > TAB_NOI {
        return Err(format!("Chọn từ 1 đến {TAB_NOI} tab."));
    }
    let mut ds = Vec::new();
    let mut o = 0;
    for (link, tab) in chon {
        let n = doc(link, tab).await?;
        o += n.luoi.len() * n.rong();
        if o > O_TOI_DA {
            return Err(format!("Các tab cộng lại quá lớn. Tối đa {O_TOI_DA} ô."));
        }
        ds.push(n);
    }
    noi(ds)
}

/// Cột app thêm khi nối nhiều tab: dòng này lấy từ file, tab nào.
pub const COT_TU: &str = "Lấy từ";

/// Nối dòng của nhiều bảng, ghép cột theo tên (không phân biệt hoa thường). Bảng không chung cột nào với bảng đầu thì không nối.
pub fn noi(mut ds: Vec<Nguon>) -> Result<Nguon, String> {
    if ds.len() < 2 {
        return ds.pop().ok_or_else(|| "Chưa chọn tab.".to_string());
    }
    let khoa = |t: &str| t.trim().to_lowercase();
    let mut cot: Vec<String> = (0..ds[0].rong()).map(|j| ds[0].ten_cot(j)).collect();
    let so_dau = cot.len();
    let mut dong: Vec<Vec<String>> = Vec::new();
    for n in &ds {
        // Hai cột cùng tên trong một bảng: cột sau đứng thành cột riêng, không đè cột trước
        let mut vi_tri: Vec<usize> = Vec::new();
        for j in 0..n.rong() {
            let t = n.ten_cot(j);
            let k = (0..cot.len()).find(|k| khoa(&cot[*k]) == khoa(&t) && !vi_tri.contains(k));
            vi_tri.push(k.unwrap_or_else(|| {
                cot.push(t);
                cot.len() - 1
            }));
        }
        if !vi_tri.iter().any(|k| *k < so_dau) {
            return Err(format!("“{}” không có cột nào cùng tên với “{}” nên không nối được.", n.ten, ds[0].ten));
        }
        for r in n.luoi[n.tieu_de + 1..].iter().filter(|r| r.iter().any(|c| !c.is_empty())) {
            let mut d = vec![String::new(); cot.len()];
            vi_tri.iter().zip(r).for_each(|(k, c)| d[*k] = c.clone());
            d.push(n.ten.clone());
            dong.push(d);
        }
    }
    let rong = cot.len();
    for d in &mut dong {
        let tu = d.pop().unwrap_or_default();
        d.resize(rong, String::new());
        d.push(tu);
    }
    cot.push(COT_TU.into());
    let ten = format!("{} và {} tab khác", ds[0].ten, ds.len() - 1);
    let tab: Vec<&String> = ds.iter().map(|n| &n.ten).collect();
    let dia_chi = json!({ "file": ten, "noi": tab });
    let mut n = nguon(Loai::Excel, ten, dia_chi, std::iter::once(cot).chain(dong).collect())?;
    n.tieu_de = 0;
    Ok(n)
}

/// Các bảng trên Database mà người này đọc được.
pub async fn cac_bang(pool: &PgPool, quyen: &[String]) -> Result<Vec<BangDb>, sqlx::Error> {
    let tu_tao: Vec<(Uuid, String, bool, i64)> =
        sqlx::query_as("SELECT b.id, b.ten, b.cho_ghi, (SELECT count(*) FROM cd_bang_dong d WHERE d.bang_id = b.id) FROM cd_bang b ORDER BY lower(b.ten)").fetch_all(pool).await?;
    let mut ra: Vec<BangDb> = tu_tao.into_iter().map(|(id, ten, cho_ghi, so_dong)| BangDb { ma: format!("bang:{id}"), ten, so_dong, tu_tao: true, cho_ghi }).collect();
    ra.extend(CUA_APP.iter().filter(|b| quyen.iter().any(|q| q == b.2)).map(|b| BangDb { ma: b.0.into(), ten: b.1.into(), so_dong: -1, ..Default::default() }));
    ra.extend(dlc::danh_sach::tat_ca(pool).await?.into_iter().map(|d| BangDb { ma: format!("dlc:{}", d.id), ten: format!("Dữ liệu chung › {}", d.ten), so_dong: d.so_muc, ..Default::default() }));
    Ok(ra)
}

fn tu_bang(t: Table) -> Vec<Vec<String>> {
    std::iter::once(t.headers).chain(t.rows).collect()
}

pub async fn doc_db(pool: &PgPool, ma: &str, me: &AuthUser, quyen: &[String]) -> Result<Nguon, String> {
    let khong_co = || "Không tìm thấy bảng này.".to_string();
    let cau = |e: ExportError| match e {
        ExportError::Invalid(m) => m,
        ExportError::TooMany => format!("Bảng quá lớn (hơn {} dòng).", data::MAX_ROWS),
        ExportError::Db(e) => loi_db(e),
    };
    if let Some(id) = ma.strip_prefix("bang:") {
        let id = Uuid::parse_str(id).map_err(|_| khong_co())?;
        let (dau, dong): (Option<(String, Json<Vec<CotBang>>)>, Vec<(i32, Json<Vec<String>>)>) = tokio::try_join!(
            sqlx::query_as("SELECT ten, cot FROM cd_bang WHERE id = $1").bind(id).fetch_optional(pool),
            sqlx::query_as("SELECT stt, o FROM cd_bang_dong WHERE bang_id = $1 ORDER BY stt LIMIT $2").bind(id).bind(DONG_TOI_DA as i64 + 1).fetch_all(pool)
        )
        .map_err(loi_db)?;
        let (ten, cot) = dau.ok_or_else(khong_co)?;
        // Vị trí trong lưới → số thứ tự dòng trong bảng (dòng đã trả lại thì số bị bỏ trống)
        let stt: Vec<i32> = dong.iter().map(|d| d.0).collect();
        let luoi = std::iter::once(cot.0.into_iter().map(|c| c.ten).collect()).chain(dong.into_iter().map(|d| d.1 .0)).collect();
        return nguon(Loai::Db, ten, json!({ "bang": id.to_string(), "stt": stt }), luoi);
    }
    if let Some(id) = ma.strip_prefix("dlc:") {
        let loc = LocMuc { ds: id.into(), ..Default::default() };
        let (ds, muc) = dlc::muc::tat_ca(pool, &loc, DONG_TOI_DA as i64 + 1).await.map_err(loi_db)?.ok_or_else(khong_co)?;
        return nguon(Loai::Db, format!("Dữ liệu chung › {}", ds.ten), json!({ "ma": ma }), tu_bang(dlc::xuat_file::bang(&ds, muc)));
    }
    let b = CUA_APP.iter().find(|b| b.0 == ma).ok_or_else(khong_co)?;
    if !quyen.iter().any(|q| q == b.2) {
        tracing::warn!("chuyển đổi dữ liệu: {} không có quyền xem {}", me.username, b.0);
        return Err("Tài khoản này chưa có quyền xem bảng này.".into());
    }
    let nam = chrono::Datelike::year(&crate::server::auto_plan::today(pool).await.map_err(loi_db)?);
    let p = ExportParams::default();
    let t = match b.0 {
        THIET_BI => data::equipment(pool, &p).await,
        BAO_TRI => data::history(pool, nam, &p).await,
        VAT_TU => data::vat_tu(pool).await,
        _ => data::repairs(pool, nam, &p).await,
    }
    .map_err(cau)?;
    nguon(Loai::Db, b.1.into(), json!({ "ma": ma }), tu_bang(t))
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CotBang {
    pub ten: String,
    pub la_so: bool,
}

/// Vì sao không ghi được vào nguồn này (rỗng = ghi được). File Excel thì app xuất ra file mới nên không chặn.
pub fn khong_ghi(n: &Nguon, cho_ghi: &[Uuid]) -> String {
    match (n.loai, bang_id(n)) {
        (Loai::Sheet | Loai::Excel, _) => String::new(),
        (Loai::Db, Some(id)) if cho_ghi.contains(&id) => String::new(),
        (Loai::Db, Some(_)) => "Admin chưa cho phép ghi vào bảng này".into(),
        (Loai::Db, None) => "Bảng này của app, tool chỉ đọc".into(),
    }
}

pub fn bang_id(n: &Nguon) -> Option<Uuid> {
    n.dia_chi["bang"].as_str().and_then(|s| Uuid::parse_str(s).ok())
}

pub async fn cho_ghi(pool: &PgPool) -> Result<Vec<Uuid>, sqlx::Error> {
    sqlx::query_scalar("SELECT id FROM cd_bang WHERE cho_ghi").fetch_all(pool).await
}

pub async fn dat_cho_ghi(pool: &PgPool, ma: &str, co: bool) -> Result<(), sqlx::Error> {
    let Some(id) = ma.strip_prefix("bang:").and_then(|s| Uuid::parse_str(s).ok()) else { return Ok(()) };
    sqlx::query("UPDATE cd_bang SET cho_ghi = $2 WHERE id = $1").bind(id).bind(co).execute(pool).await.map(|_| ())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn luoi_deu_nhau_va_co_gioi_han() {
        let r = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert_eq!(lam_deu(vec![r(&[" Tên ", "", ""]), r(&["Quạt", "4 "]), r(&["", ""])]).unwrap(), vec![r(&["Tên", ""]), r(&["Quạt", "4"])]);
        assert!(lam_deu(vec![r(&["Tên"])]).is_err());
        assert!(lam_deu(vec![r(&["x"]); DONG_TOI_DA + 1]).unwrap_err().contains("quá lớn"));
    }

    fn bang(ten: &str, d: &[&[&str]]) -> Nguon {
        tu_luoi(ten, json!({}), d.iter().map(|r| r.iter().map(|c| c.to_string()).collect()).collect()).unwrap()
    }

    #[test]
    fn noi_nhieu_tab_theo_ten_cot() {
        let a = bang("T11", &[&["BÁO CÁO"], &["Mã", "Tên", "SL"], &["A1", "Bơm", "2"], &["", "", ""], &["A2", "Van", "3"]]);
        let n = noi(vec![a.clone(), bang("T12", &[&["SL", "MÃ", "Ghi chú"], &["9", "A1", "mới"]])]).unwrap();
        assert_eq!(n.luoi, [
            ["Mã", "Tên", "SL", "Ghi chú", "Lấy từ"],
            ["A1", "Bơm", "2", "", "T11"],
            ["A2", "Van", "3", "", "T11"],
            ["A1", "", "9", "mới", "T12"],
        ]);
        assert_eq!((n.tieu_de, n.loai), (0, Loai::Excel));
        let e = noi(vec![a.clone(), bang("Điện", &[&["Ngày", "Kw"], &["1/1", "5"]])]).unwrap_err();
        assert!(e.contains("Điện"), "{e}");
        assert_eq!(noi(vec![a.clone()]).unwrap().luoi, a.luoi, "một tab thì giữ nguyên");
    }

    #[test]
    fn noi_khong_de_len_cot_cung_ten() {
        let a = bang("A", &[&["Mã", "Ngày", "Ngày"], &["1", "x", "y"]]);
        assert_eq!(noi(vec![a.clone(), a]).unwrap().luoi[2], ["1", "x", "y", "A"]);
    }
}
