//! Ghép cột của nguồn Google Sheet: các nội dung app cần, đoán cột theo tên, và đổi tiêu đề theo cách ghép ngay khi đọc.
//! Phần đồng bộ, ghi Sheet phía sau vẫn tìm cột theo tên chuẩn nên không phải biết gì về ghép cột. File của người dùng không bị sửa.

use serde_json::Value;
use sqlx::types::{Json, Uuid};
use sqlx::PgPool;

use super::import::text::{clean, khoa_id};
use super::sheet_sources::SheetSourceRow;
use super::sheet_sync::parse::{expected_headers, norm_header, parse_date, Kind, NOT_EQUIPMENT_HEADERS};
use super::sheets::{column_letter, SheetError};
use crate::api::ghep_cot::{la_cot, la_tinh, CachTinh, CotCan, Ghep, GhepXem, NguonFile, TabCotXem, TINH};
use crate::api::sheet_sources::VAT_TU;
use crate::components::ui::text_fold::fold;
use crate::nang_luong::cot::{self as nl, CachSo, FileNangLuong};

pub const BANQUET: &str = "banquet";
/// (khóa, vị trí cột mà phần đọc lịch dùng, bắt buộc)
const COT_BANQUET: [(&str, usize, bool); 5] = [("NGÀY", 2, true), ("GIỜ", 3, false), ("SỰ KIỆN", 4, true), ("SỐ KHÁCH", 5, false), ("SẢNH", 6, true)];

/// Vật tư: (khóa, tên hiện, các tên nhận ra; tên đầu là khóa).
pub const COT_VAT_TU: [(&str, &str, &[&str]); 16] = [
    ("ID HANG", "Mã vật tư", &["id hang", "ma vat tu", "id vat tu", "ma hang", "ma", "id"]),
    ("TÊN VẬT TƯ", "Tên vật tư", &["ten vat tu", "ten thiet bi", "ten hang", "ten hang muc", "ten"]),
    ("QUY CÁCH", "Quy cách", &["quy cach", "model/quy cach", "model"]),
    ("NHÓM", "Nhóm", &["nhom", "ma bp"]),
    ("DVT", "Đơn vị tính", &["dvt", "don vi tinh", "don vi"]),
    ("GHI CHÚ", "Ghi chú", &["ghi chu"]),
    ("SL KIỂM KÊ", "Số đếm", &["sl kiem ke", "so luong kiem ke", "so dem"]),
    ("SL NHẬP", "SL nhập", &["sl nhap", "so luong nhap"]),
    ("SL XUẤT", "SL xuất", &["sl xuat", "so luong xuat"]),
    ("SỐ LƯỢNG", "Số lượng", &["so luong", "sl"]),
    ("NHẬP/XUẤT", "Nhập/Xuất", &["nhap/xuat", "nhap xuat", "loai phieu", "loai giao dich", "viec"]),
    ("DÙNG CHO", "Dùng cho", &["dung cho", "muc dich", "noi su dung", "noi dung", "ly do"]),
    ("NGÀY KIỂM KÊ", "Ngày", &["ngay kiem ke", "ngay", "ngay nhap", "ngay xuat", "ngay nhap xuat"]),
    ("VỊ TRÍ KHO", "Kho", &["vi tri kho", "kho", "ten kho", "kho nhap", "kho xuat"]),
    ("TÌNH TRẠNG", "Tình trạng", &["tinh trang"]),
    ("USER NHẬP", "Người", &["user nhap", "nguoi kiem ke", "nguoi kiem", "nguoi nhap", "nguoi xuat"]),
];

/// Tên khác hay gặp của các cột còn lại (không dấu), chỉ để đoán rồi người dùng xem lại.
const TEN_KHAC: &[(&str, &[&str])] = &[
    ("ID THIẾT BỊ", &["id", "ma id", "id tb"]),
    ("NHÓM THIẾT BỊ", &["nhom", "phan nhom", "he thong", "danh muc", "hang muc"]),
    ("LOẠI", &["loai thiet bi", "chung loai"]),
    ("TÊN THIẾT BỊ", &["ten", "ten tb", "ten may", "thiet bi"]),
    ("VỊ TRÍ", &["khu vuc", "khu", "noi dat", "vi tri lap dat"]),
    ("MODEL", &["ma tai san"]),
    ("TẦN SUẤT BẢO TRÌ", &["tan suat", "chu ky", "chu ky bao tri"]),
    ("NGÀY BẢO TRÌ", &["ngay", "ngay thuc hien"]),
    ("NỘI DUNG BẢO TRÌ", &["noi dung", "noi dung thuc hien"]),
    ("NGƯỜI THỰC HIỆN", &["nguoi lam", "nhan vien"]),
    ("NGÀY GHI NHẬN", &["ngay", "ngay bao", "ngay phat hien"]),
    ("TÌNH TRẠNG/ MÃ LỖI", &["tinh trang", "ma loi", "loi"]),
    ("NGÀY", &["date", "ngay to chuc"]),
    ("GIỜ", &["time", "thoi gian", "gio to chuc"]),
    ("SỰ KIỆN", &["ten su kien", "event", "tiec", "noi dung"]),
    ("SỐ KHÁCH", &["khach", "so luong khach", "pax", "guests"]),
    ("SẢNH", &["ten sanh", "hall", "dia diem"]),
];

fn can(khoa: &str, ten: &str, bat_buoc: bool) -> CotCan {
    let khac = TEN_KHAC.iter().find(|t| t.0 == khoa).map(|t| t.1.iter().map(|s| s.to_string()).collect()).unwrap_or_default();
    CotCan { khoa: khoa.into(), ten: ten.into(), bat_buoc, khac, tinh: None }
}

/// Cách app tính một cột của Năng Lượng khi file không có cột đó.
fn tinh_nang_luong(f: &FileNangLuong, khoa: &str) -> Option<CachTinh> {
    let ten = |k: &usize| f.so[*k].sheet.to_string();
    let t = |cach: String, tu: &[usize], so: Option<(&str, &str)>| CachTinh { cach, tu: tu.iter().map(ten).collect(), du: false, so: so.map(|s| (s.0.into(), s.1.into())) };
    if khoa == nl::COT_SU_KIEN {
        return Some(t("Lấy từ Lịch tiệc".into(), &[], None));
    }
    Some(match f.cach_so(f.so.iter().position(|c| c.sheet == khoa)?)? {
        CachSo::Chenh(k) => t(format!("{} hôm nay trừ hôm trước, nhân hệ số", ten(&k)), &[k], Some(("Hệ số nhân", "1"))),
        CachSo::Cong(ds) => t(format!("Cộng {}", ds.iter().map(ten).collect::<Vec<_>>().join(", ")), ds, None),
        CachSo::NhanGia(k) => t(format!("{} nhân đơn giá", ten(&k)), &[k], Some(("Đơn giá", ""))),
        CachSo::MotGia => t("Một đơn giá cho mọi ngày".into(), &[], Some(("Đơn giá", ""))),
        CachSo::Nhan(a, b) => CachTinh { du: true, ..t(format!("{} nhân {}", ten(&a), ten(&b)), &[a, b], None) },
        CachSo::LichTiec => t("Lấy từ Lịch tiệc".into(), &[], None),
    })
}

/// Các nội dung app cần của một loại nguồn. Thẻ tự tạo: `the_nguon::cot_can`. Rỗng = loại này ghép cột ở nơi khác.
pub fn cot_can(kind: &str) -> Vec<CotCan> {
    if kind == BANQUET {
        return COT_BANQUET.iter().map(|c| can(c.0, c.0, c.2)).collect();
    }
    if kind == VAT_TU {
        return COT_VAT_TU.iter().map(|c| CotCan { khoa: c.0.into(), ten: c.1.into(), bat_buoc: c.0 == "ID HANG", khac: c.2.iter().map(|s| s.to_string()).collect(), tinh: None }).collect();
    }
    if let Some(f) = nl::theo_kind(kind) {
        return f.cot_sheet().into_iter().map(|(t, b)| CotCan { tinh: tinh_nang_luong(f, t), ..can(t, t, b) }).collect();
    }
    Kind::parse(kind).map(expected_headers).unwrap_or_default().into_iter().map(|(t, b)| can(t, t, b)).collect()
}

fn gon(s: &str) -> String {
    khoa_id(&fold(s)).to_lowercase()
}

/// Tên từng cột để chọn: tiêu đề của cột; cột không có tiêu đề là "Cột H"; tiêu đề lặp lại thì kèm chữ cột.
/// Lịch Banquet có thể không có hàng tiêu đề: hàng đó đã có ngày thì gọi theo chữ cột.
fn ten_cot(hang: &[String], rong: usize, kind: &str) -> Vec<String> {
    let la_du_lieu = kind == BANQUET && hang.iter().any(|c| parse_date(c).is_some());
    let mut ra: Vec<String> = Vec::with_capacity(rong);
    for i in 0..rong.max(hang.len()) {
        let t = hang.get(i).filter(|_| !la_du_lieu).map(|c| clean(c)).unwrap_or_default();
        let lap = ra.iter().any(|x| norm_header(x) == norm_header(&t));
        ra.push(match (t.is_empty(), lap) {
            (true, _) => format!("Cột {}", column_letter(i)),
            (_, true) => format!("{t} (cột {})", column_letter(i)),
            _ => t,
        });
    }
    ra
}

/// Các cột của file ở hàng tiêu đề `hang` (đếm từ 1) và cách ghép đề nghị. `luu` = cách ghép đang lưu của nguồn.
pub fn xem(can: Vec<CotCan>, kind: &str, luoi: &[Vec<String>], hang: usize, luu: &Ghep) -> GhepXem {
    let rong = luoi.iter().map(Vec::len).max().unwrap_or(0);
    let Some(dau) = hang.checked_sub(1).and_then(|h| luoi.get(h)) else { return GhepXem { can, ..Default::default() } };
    let ten = ten_cot(dau, rong, kind);
    let o_dau = |i: usize| luoi.iter().skip(hang).filter_map(|r| r.get(i)).map(|c| clean(c)).find(|c| !c.is_empty()).unwrap_or_default();
    // Cột không tiêu đề, không dữ liệu thì không đưa ra chọn
    let (tieu_de, mau): (Vec<String>, Vec<String>) =
        ten.iter().enumerate().map(|(i, t)| (t.clone(), o_dau(i).chars().take(60).collect::<String>())).filter(|(t, m)| !m.is_empty() || dau.iter().any(|d| clean(d) == *t)).unzip();
    let (mut ghep, mut doan) = (Ghep::new(), Vec::new());
    let mut mat = Vec::new();
    let con = |g: &Ghep, t: &String| !g.values().any(|x| x == t);
    for c in &can {
        match luu.get(&c.khoa) {
            Some(t) if !la_cot(t) => { ghep.insert(c.khoa.clone(), t.clone()); }
            Some(t) => {
                if let Some(co) = tieu_de.iter().find(|x| norm_header(x) == norm_header(t)) {
                    ghep.insert(c.khoa.clone(), co.clone());
                } else {
                    mat.push(c.khoa.clone());
                }
            }
            None => {}
        }
    }
    if kind == BANQUET && luu.is_empty() && luoi.iter().any(|r| r.get(2).is_some_and(|c| parse_date(c).is_some())) {
        // Cách đọc cũ: theo vị trí cột C đến G
        ghep.extend(COT_BANQUET.iter().filter_map(|c| ten.get(c.1).filter(|t| tieu_de.contains(t)).map(|t| (c.0.to_string(), t.clone()))));
    }
    type Hop = fn(&CotCan, &str) -> bool;
    let chac: Hop = |c, t| norm_header(t) == norm_header(&c.khoa) || norm_header(t) == norm_header(&c.ten);
    let ten_khac: Hop = |c, t| c.khac.iter().any(|k| gon(k) == gon(t));
    let chua: Hop = |c, t| {
        let (a, b) = (gon(&c.ten), gon(t));
        b.chars().count() >= 3 && (a.contains(&b) || b.contains(&a))
    };
    for (k, hop) in [chac, ten_khac, chua].into_iter().enumerate() {
        for c in &can {
            if ghep.contains_key(&c.khoa) {
                continue;
            }
            // Vật tư: các tên khác là tên app vẫn nhận xưa nay, không phải đoán
            let hay = if k == 1 && kind == VAT_TU { c.khac.iter().find_map(|a| tieu_de.iter().find(|t| gon(t) == gon(a) && con(&ghep, t))) } else { tieu_de.iter().find(|t| hop(c, t) && con(&ghep, t)) };
            if let Some(t) = hay {
                ghep.insert(c.khoa.clone(), t.clone());
                if k == 2 || (k == 1 && kind != VAT_TU) {
                    doan.push(c.khoa.clone());
                }
            }
        }
    }
    let mut x = GhepXem { loi: String::new(), can, tieu_de, mau, ghep, doan, mat };
    // File không có cột mà app tính được từ các cột đang có: đề nghị tính, người dùng đổi thành bỏ qua được
    for c in x.can.clone() {
        let Some(t) = c.tinh.as_ref().filter(|_| !x.ghep.contains_key(&c.khoa)) else { continue };
        let so = t.so.as_ref().map_or(String::new(), |s| format!(" {}", s.1));
        x.ghep.insert(c.khoa.clone(), format!("{TINH}{so}").trim_end().to_string());
        if x.co(&x.ghep, &c) {
            x.doan.push(c.khoa);
        } else {
            x.ghep.remove(&c.khoa);
        }
    }
    x
}

/// Hàng tiêu đề (đếm từ 1) khớp nhiều cột nhất trong các dòng đầu; không hàng nào có cột quen thì `mac_dinh`.
pub fn tim_hang(can: &[CotCan], kind: &str, luoi: &[Vec<String>], mac_dinh: usize) -> usize {
    if kind == BANQUET {
        let ngay = luoi.iter().position(|r| r.iter().any(|c| parse_date(c).is_some()));
        return ngay.map_or(mac_dinh, |d| d.max(1));
    }
    let diem = |h: usize| {
        let x = xem(can.to_vec(), kind, &luoi[h - 1..], 1, &Ghep::new());
        let cot = |ds: &mut dyn Iterator<Item = &String>| ds.filter(|k| la_cot(&x.ghep[*k])).count();
        let (co, doan) = (cot(&mut x.ghep.keys()), cot(&mut x.doan.iter()));
        (co - doan) * 100 + doan
    };
    (1..=luoi.len()).map(|h| (diem(h), h)).filter(|x| x.0 > 0).max_by_key(|x| (x.0, std::cmp::Reverse(x.1))).map_or(mac_dinh, |x| x.1)
}

const DAU_MAT: &str = "Không thấy cột đã chọn trong file: ";
const CUOI_MAT: &str = ". Có thể tên cột đã đổi. Mở Cài đặt dữ liệu, bấm Sửa ở nguồn này rồi chọn lại cột ở mục Ghép cột. Chưa ghi gì.";

/// Tên các nội dung bị mất cột trong câu báo của `ap`.
pub fn cot_mat(cau: &str) -> Option<Vec<String>> {
    let ds = cau.strip_prefix(DAU_MAT)?.strip_suffix(CUOI_MAT)?;
    Some(ds.split("; ").map(|c| c.split(" ← ").next().unwrap_or(c).to_string()).collect())
}

/// Ô chữ hoặc ô gốc của Google.
pub trait O: Clone + Default {
    fn doc(&self) -> String;
    fn tu(s: String) -> Self;
}

impl O for String {
    fn doc(&self) -> String {
        self.clone()
    }
    fn tu(s: String) -> Self {
        s
    }
}

impl O for Value {
    fn doc(&self) -> String {
        match self {
            Value::Null => String::new(),
            Value::String(s) => s.clone(),
            v => v.to_string(),
        }
    }
    fn tu(s: String) -> Self {
        Value::String(s)
    }
}

/// Đổi tiêu đề vừa đọc sang tên chuẩn theo cách ghép của nguồn. Cột đã chọn mà không còn trong file thì dừng:
/// coi như trống thì dữ liệu đang có trong app bị xóa mất.
pub fn ap<T: O>(mut luoi: Vec<Vec<T>>, kind: &str, header_row: i32, ghep: &Ghep) -> Result<Vec<Vec<T>>, SheetError> {
    let Some(h) = usize::try_from(header_row - 1).ok().filter(|h| *h < luoi.len() && !ghep.is_empty()) else { return Ok(luoi) };
    let rong = luoi.iter().map(Vec::len).max().unwrap_or(0);
    let ten = ten_cot(&luoi[h].iter().map(O::doc).collect::<Vec<_>>(), rong, kind);
    let tim = |t: &str| ten.iter().position(|x| norm_header(x) == norm_header(t));
    let chon: Vec<(&String, &String)> = ghep.iter().filter(|g| la_cot(g.1)).collect();
    let mut cot: Vec<(usize, &str)> = chon.iter().filter_map(|(k, t)| tim(t).map(|i| (i, k.as_str()))).collect();
    let mut mat = Vec::new();
    for (k, t) in chon {
        if cot.iter().any(|c| c.1 == k) {
            continue;
        }
        // Người dùng đổi tiêu đề về đúng tên chuẩn
        match tim(k).filter(|i| !cot.iter().any(|c| c.0 == *i)) {
            Some(i) => cot.push((i, k)),
            None => mat.push(format!("{k} ← {t}")),
        }
    }
    if !mat.is_empty() {
        return Err(SheetError::MatCot(format!("{DAU_MAT}{}{CUOI_MAT}", mat.join("; "))));
    }
    if kind == BANQUET {
        let vi_tri: Vec<(usize, usize)> = COT_BANQUET.iter().filter_map(|b| cot.iter().find(|c| c.1 == b.0).map(|c| (b.1, c.0))).collect();
        return Ok(luoi
            .into_iter()
            .map(|r| {
                let mut moi = vec![T::default(); 7];
                for (den, tu) in &vi_tri {
                    moi[*den] = r.get(*tu).cloned().unwrap_or_default();
                }
                moi
            })
            .collect());
    }
    // Cột không được chọn mà tên trùng tên app nhận ra: đổi tên để không bị lấy nhầm
    let biet = cot_can(kind);
    let ten_rieng = |t: &str| {
        ghep.keys().any(|k| norm_header(k) == norm_header(t) || biet.iter().any(|c| c.khoa == *k && kind == VAT_TU && c.khac.iter().any(|k| gon(k) == gon(t))))
            || (kind == "equipment" && NOT_EQUIPMENT_HEADERS.iter().any(|x| norm_header(x) == norm_header(t)))
    };
    let dau = &mut luoi[h];
    let can_dai = cot.iter().map(|c| c.0 + 1).max().unwrap_or(0).max(dau.len());
    dau.resize(can_dai, T::default());
    for (i, o) in dau.iter_mut().enumerate() {
        if let Some((_, k)) = cot.iter().find(|c| c.0 == i) {
            *o = T::tu(k.to_string());
        } else if ten_rieng(&o.doc()) {
            *o = T::tu(format!("{} (không lấy)", clean(&o.doc())));
        }
    }
    Ok(luoi)
}

/// `ap` theo nguồn.
pub fn ap_nguon<T: O>(luoi: Vec<Vec<T>>, src: &SheetSourceRow) -> Result<Vec<Vec<T>>, SheetError> {
    ap(luoi, &src.kind, src.header_row, &src.ghep_cot)
}

/// Nguồn thêm từ trước khi có ghép cột: lượt đồng bộ tốt thì nhớ các cột đang khớp, để lần sau ai đổi tên cột thì app dừng lại báo.
pub async fn nho(pool: &PgPool, src: &SheetSourceRow, luoi: &[Vec<String>]) {
    if !src.ghep_cot.is_empty() || src.kind == BANQUET || src.header_row < 1 {
        return;
    }
    let mut x = xem(cot_can(&src.kind), &src.kind, luoi, src.header_row as usize, &Ghep::new());
    x.ghep.retain(|k, v| !x.doan.contains(k) && la_tinh(v).is_none());
    if x.ghep.is_empty() {
        return;
    }
    let r = sqlx::query("UPDATE sheet_sources SET ghep_cot = $2 WHERE id = $1 AND ghep_cot = '{}'").bind(src.id).bind(Json(&x.ghep)).execute(pool).await;
    let nap = match r {
        Ok(_) => super::giao_dien::nap(pool).await,
        Err(e) => Err(e),
    };
    if let Err(e) = nap {
        tracing::warn!("chưa nhớ được cách ghép cột của nguồn: {e}");
    }
}

/// Đọc các cột của một nguồn đang sửa để người dùng chọn lại.
pub async fn doc(pool: &PgPool, id: Option<Uuid>, input: &crate::api::sheet_sources::SheetSourceInput) -> Result<GhepXem, sqlx::Error> {
    use super::sheets::{self, GoogleApp};
    let loi = |loi: String| Ok(GhepXem { loi, ..Default::default() });
    let c = match super::sheet_sources::clean_input(input) {
        Ok(c) => c,
        Err(m) => return loi(m),
    };
    let can = match crate::the_tu_tao::so_cua(&c.kind) {
        Some(so) => super::the_tu_tao::mot(pool, so).await?.map(|t| super::the_nguon::cot_can(&t.the)).unwrap_or_default(),
        None => cot_can(&c.kind),
    };
    let luu = match id {
        Some(id) => super::sheet_sources::get(pool, id).await?.map(|s| s.ghep_cot.0).unwrap_or_default(),
        None => Ghep::new(),
    };
    let hang = c.header_row.max(1) as usize;
    let app = GoogleApp::from_source_kind(&c.kind);
    let vung = sheets::preview_range(&c.sheet_range, hang + 60);
    match sheets::fetch_values(app, &c.sheet_id, &vung).await {
        Ok(l) if l.len() < hang => loi(format!("Sheet không có dòng {hang} để làm hàng tiêu đề.")),
        Ok(l) => Ok(xem(can, &c.kind, &l, hang, &luu)),
        Err(e) => loi(sheets::user_message(&e, &c.sheet_id, &c.sheet_range, sheets::service_account_email(app).as_deref())),
    }
}

/// Nguồn là một tab do Admin chọn, đã kiểm (Hồ sơ, Sửa chữa).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Nguon {
    pub sheet_id: String,
    pub tab: String,
    pub hang: i32,
    pub ghep: Ghep,
}

impl Nguon {
    pub fn gui(&self) -> NguonFile {
        NguonFile { sheet: self.sheet_id.clone(), tab: self.tab.clone(), hang: self.hang, ghep: if self.ghep.is_empty() { String::new() } else { serde_json::to_string(&self.ghep).unwrap_or_default() } }
    }
}

pub fn sheet_id(o: &str) -> Result<String, String> {
    if o.trim().is_empty() { Ok(String::new()) } else { super::sheets::parse_sheet_input(o) }
}

/// Kiểm ô nhập của một nguồn. `ten` đứng đầu câu báo.
pub fn kiem_nguon(ten: &str, o: &NguonFile, can: &[CotCan]) -> Result<Nguon, String> {
    let tab: String = o.tab.chars().filter(|c| !c.is_control()).collect::<String>().trim().to_string();
    if tab.chars().count() > 100 {
        return Err(format!("{ten}: tên tab không dài quá 100 ký tự."));
    }
    let ghep: Ghep = if o.ghep.is_empty() { Ghep::new() } else { serde_json::from_str(&o.ghep).map_err(|_| "Cách ghép cột không hợp lệ.".to_string())? };
    if !(0..=1000).contains(&o.hang) || (o.hang == 0 && !ghep.is_empty()) {
        return Err(format!("{ten}: hàng tiêu đề phải là số từ 1 đến 1000."));
    }
    let thieu: Vec<&str> = can.iter().filter(|c| c.bat_buoc && !ghep.is_empty() && !ghep.get(&c.khoa).is_some_and(|t| la_cot(t))).map(|c| c.ten.as_str()).collect();
    if !thieu.is_empty() {
        return Err(format!("{ten}: chưa chọn cột cho {}.", thieu.join(", ")));
    }
    Ok(Nguon { sheet_id: sheet_id(&o.sheet)?, tab, hang: o.hang, ghep })
}

/// Số dòng đầu của tab dùng để tìm hàng tiêu đề
const DAU: usize = 20;

/// (hàng tiêu đề, cách ghép đề nghị). `hang` = 0: tự tìm.
pub fn de_nghi(can: Vec<CotCan>, kind: &str, luoi: &[Vec<String>], hang: i32, luu: &Ghep) -> (i32, GhepXem) {
    let hang = if hang > 0 { hang as usize } else { tim_hang(&can, kind, &luoi[..luoi.len().min(DAU)], 1) };
    if luoi.len() < hang {
        let loi = if luoi.is_empty() { "Tab đang trống.".into() } else { format!("Tab không có dòng {hang}.") };
        return (hang as i32, GhepXem { loi, ..Default::default() });
    }
    (hang as i32, xem(can, kind, luoi, hang, luu))
}

/// Các tab của file và cột của tab đang chọn; lỗi nằm trong `xem.loi`.
pub async fn doc_cot(app: super::sheets::GoogleApp, kind: &str, can: Vec<CotCan>, n: &NguonFile) -> TabCotXem {
    use super::sheets;
    let hong = |tabs: Vec<String>, loi: String| TabCotXem { tabs, xem: GhepXem { loi, ..Default::default() }, ..Default::default() };
    let id = match sheet_id(&n.sheet) {
        Ok(id) if id.is_empty() => return hong(vec![], "Chưa có link Google Sheet.".into()),
        Ok(id) => id,
        Err(m) => return hong(vec![], m),
    };
    let email = sheets::service_account_email(app);
    let so_dong = match sheets::tabs(app, &id).await {
        Ok(t) => t,
        Err(e) => return hong(vec![], sheets::user_message(&e, &id, "", email.as_deref())),
    };
    let tabs: Vec<String> = so_dong.iter().map(|t| t.0.clone()).collect();
    let tab = match tabs.iter().find(|t| **t == n.tab).or_else(|| tabs.iter().find(|t| !n.tab.trim().is_empty() && gon(t) == gon(&n.tab))) {
        Some(t) => t.clone(),
        None if tabs.len() == 1 => tabs[0].clone(),
        None => return hong(tabs, String::new()),
    };
    let co = so_dong.iter().find(|t| t.0 == tab).map_or(0, |t| t.1).max(1);
    let vung = format!("'{}'!1:{}", tab.replace('\'', "''"), co.min(n.hang.max(DAU as i32) as usize + 60));
    match sheets::fetch_values(app, &id, &vung).await {
        Ok(luoi) => {
            let (hang, xem) = de_nghi(can, kind, &luoi, n.hang, &serde_json::from_str(&n.ghep).unwrap_or_default());
            TabCotXem { tabs, tab, hang, xem }
        }
        Err(e) => TabCotXem { tab: tab.clone(), ..hong(tabs, sheets::user_message(&e, &id, &tab, email.as_deref())) },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn l(d: &[&[&str]]) -> Vec<Vec<String>> {
        d.iter().map(|r| r.iter().map(|c| c.to_string()).collect()).collect()
    }

    fn g(d: &[(&str, &str)]) -> Ghep {
        d.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect()
    }

    #[test]
    fn doi_ten_cot_van_nhan_va_danh_dau_cot_doan() {
        let t = l(&[&["ID THIẾT BỊ", "NHÓM", "TÊN THIẾT BỊ", "KHU VỰC", "Lạ"], &["A1", "NƯỚC", "Bơm", "B1", "x"]]);
        let x = xem(cot_can("equipment"), "equipment", &t, 1, &Ghep::new());
        assert_eq!((x.ghep["NHÓM THIẾT BỊ"].as_str(), x.ghep["VỊ TRÍ"].as_str(), x.ghep["ID THIẾT BỊ"].as_str()), ("NHÓM", "KHU VỰC", "ID THIẾT BỊ"));
        assert_eq!(x.doan, ["NHÓM THIẾT BỊ", "VỊ TRÍ"]);
        assert_eq!(x.mau, ["A1", "NƯỚC", "Bơm", "B1", "x"]);
        // Không đoán mã tài sản thành ID
        let x = xem(cot_can("equipment"), "equipment", &l(&[&["MÃ THIẾT BỊ", "TÊN"], &["1", "2"]]), 1, &Ghep::new());
        assert_eq!(x.thieu(&x.ghep), ["ID THIẾT BỊ"]);
        // Hoa thường, khoảng trắng thừa, ký tự ẩn: vẫn là cột đó, không phải đoán
        let x = xem(cot_can("equipment"), "equipment", &l(&[&["id  thiết bị\u{200b}", " Tên Thiết  Bị ", "x"]]), 1, &g(&[("LOẠI", "X ")]));
        assert_eq!((x.thieu(&x.ghep).len(), x.doan.len(), x.ghep["LOẠI"].as_str()), (0, 0, "x"));
        // Chọn không lấy thì lần sau vẫn không lấy
        let x = xem(cot_can("equipment"), "equipment", &t, 1, &g(&[("VỊ TRÍ", "")]));
        assert_eq!(x.ghep["VỊ TRÍ"], "");
    }

    #[test]
    fn doi_tieu_de_theo_cach_ghep() {
        let t = l(&[&["CODE", "LOẠI", "KIỂU", "", "Ghi", "Ghi"], &["A1", "cũ", "mới", "hở", "1", "2"]]);
        let r = ap(t.clone(), "equipment", 1, &g(&[("ID THIẾT BỊ", "CODE"), ("LOẠI", "KIỂU"), ("MODEL", "Cột D"), ("VỊ TRÍ", "Ghi (cột F)")])).unwrap();
        assert_eq!(r[0], ["ID THIẾT BỊ", "LOẠI (không lấy)", "LOẠI", "MODEL", "Ghi", "VỊ TRÍ"]);
        assert_eq!(r[1], t[1]);
        assert_eq!(ap(t.clone(), "equipment", 1, &Ghep::new()).unwrap(), t);
        let r = ap(t.clone(), "equipment", 1, &g(&[("LOẠI", "")])).unwrap();
        assert_eq!(r[0][1], "LOẠI (không lấy)");
        // Đổi chỗ hai cột
        let r = ap(l(&[&["TÊN THIẾT BỊ", "VỊ TRÍ"]]), "equipment", 1, &g(&[("TÊN THIẾT BỊ", "VỊ TRÍ"), ("VỊ TRÍ", "TÊN THIẾT BỊ")])).unwrap();
        assert_eq!(r[0], ["VỊ TRÍ", "TÊN THIẾT BỊ"]);
    }

    #[test]
    fn cot_da_chon_bi_doi_ten_thi_dung_lai() {
        let cach = g(&[("ID THIẾT BỊ", "CODE"), ("VỊ TRÍ", "KHU VỰC")]);
        let Err(SheetError::MatCot(m)) = ap(l(&[&["CODE", "NƠI ĐẶT"]]), "equipment", 1, &cach) else { panic!() };
        assert_eq!(cot_mat(&m).unwrap(), ["VỊ TRÍ"]);
        assert_eq!(cot_mat("Không kết nối được Google"), None);
        // Đổi về tên chuẩn thì vẫn đọc được
        assert!(ap(l(&[&["CODE", "VỊ TRÍ"]]), "equipment", 1, &cach).is_ok());
    }

    #[test]
    fn banquet_chon_cot_nao_cung_duoc() {
        let t = l(&[&["Sảnh tiệc", "Tên tiệc", "Ngày", "Giờ", "Khách"], &["A", "Cưới", "05/01/2026", "18:00", "100"]]);
        let cach = g(&[("NGÀY", "Ngày"), ("GIỜ", "Giờ"), ("SỰ KIỆN", "Tên tiệc"), ("SỐ KHÁCH", "Khách"), ("SẢNH", "Sảnh tiệc")]);
        assert_eq!(ap(t, BANQUET, 1, &cach).unwrap()[1], ["", "", "05/01/2026", "18:00", "Cưới", "100", "A"]);
        // Không có hàng tiêu đề: gọi theo chữ cột, vị trí cũ C đến G
        let t = l(&[&["", "", "05/01/2026", "18:00", "Tiệc", "100", "A"], &["", "", "06/01/2026", "18:00", "Tiệc 2", "80", "B"]]);
        let x = xem(cot_can(BANQUET), BANQUET, &t, tim_hang(&cot_can(BANQUET), BANQUET, &t, 1), &Ghep::new());
        assert_eq!((x.ghep["NGÀY"].as_str(), x.ghep["SẢNH"].as_str()), ("Cột C", "Cột G"));
        assert_eq!(ap(t.clone(), BANQUET, 1, &x.ghep).unwrap(), t);
    }

    #[test]
    fn tim_hang_tieu_de_da_doi_ten() {
        let t = l(&[&["DANH SÁCH"], &["Mã ID", "Nhóm", "Tên"], &["A1", "NƯỚC", "Bơm"]]);
        assert_eq!(tim_hang(&cot_can("equipment"), "equipment", &t, 1), 2);
        assert_eq!(tim_hang(&cot_can("equipment"), "equipment", &l(&[&["x", "y"], &["1", "2"]]), 1), 1);
    }

    #[test]
    fn file_khong_co_cot_thi_de_nghi_tinh() {
        // Đúng như ảnh người dùng gửi 28/12/2026: file Điện không có SỰ KIỆN, SỐ LINE SẢNH
        let f = &nl::FILES[nl::DIEN];
        let dau: Vec<&str> = f.cot_sheet().iter().map(|c| c.0).filter(|c| *c != "SỰ KIỆN" && *c != "SỐ LINE SẢNH").collect();
        let x = xem(cot_can(f.kind), f.kind, &l(&[&dau]), 1, &Ghep::new());
        assert_eq!((x.thieu(&x.ghep).len(), x.ghep["SỰ KIỆN"].as_str(), x.ghep["SỐ LINE SẢNH"].as_str()), (0, TINH, TINH));
        // Chỉ có ngày và chỉ số: lượng và tổng tính được, tiền thì phải có đơn giá nên để trống
        let x = xem(cot_can(f.kind), f.kind, &l(&[&["NGÀY", "CHỈ SỐ THẤP ĐIỂM"]]), 1, &Ghep::new());
        assert_eq!((x.ghep["CHỈ SỐ TIÊU THỤ THẤP ĐIỂM"].as_str(), x.ghep["TỔNG KW"].as_str()), ("=TÍNH 1", TINH));
        assert!(!x.ghep.contains_key("TỔNG TIỀN") && !x.ghep.contains_key("CHỈ SỐ TIÊU THỤ CAO ĐIỂM") && x.thieu(&x.ghep).is_empty());
        // Đã chọn bỏ qua thì giữ
        let x = xem(cot_can(f.kind), f.kind, &l(&[&dau]), 1, &g(&[("NGÀY", "NGÀY"), ("SỰ KIỆN", ""), ("TỔNG KW", "=TÍNH")]));
        assert_eq!((x.ghep["SỰ KIỆN"].as_str(), x.ghep["TỔNG KW"].as_str()), ("", TINH));
        // Hàng tiêu đề vẫn tìm theo cột có thật
        assert_eq!(tim_hang(&cot_can(f.kind), f.kind, &l(&[&["SỔ ĐIỆN"], &["NGÀY", "TỔNG KW"]]), 1), 2);
        // Cột trong file trùng tên mà người dùng chọn tính trên app: không lấy cột đó
        let r = ap(l(&[&["NGÀY", "TỔNG KW"]]), f.kind, 1, &g(&[("NGÀY", "NGÀY"), ("TỔNG KW", TINH)])).unwrap();
        assert_eq!(r[0], ["NGÀY", "TỔNG KW (không lấy)"]);
    }

    #[test]
    fn cot_da_chon_bi_doi_ten_thi_bao_ro() {
        let luu: Ghep = [("ID THIẾT BỊ", "Mã máy"), ("TÊN THIẾT BỊ", "Tên máy"), ("VỊ TRÍ", "Khu đặt máy")].map(|(a, b)| (a.to_string(), b.to_string())).into();
        let l = vec![vec!["Mã máy".to_string(), "Tên máy".into(), "Nơi để".into()], vec!["A1".into(), "Quạt".into(), "Kho".into()]];
        assert_eq!(xem(cot_can("equipment"), "equipment", &l, 1, &luu).mat, ["VỊ TRÍ"]);
    }

    #[test]
    fn o_goc_cua_google_cung_doi_duoc() {
        let t = vec![vec![Value::from("Ngày đọc"), Value::from(2026)], vec![Value::from(46000), Value::from(5)]];
        let r = ap(t, "energy_water", 1, &g(&[("NGÀY", "Ngày đọc"), ("X", "2026")])).unwrap();
        assert_eq!(r, vec![vec![Value::from("NGÀY"), Value::from("X")], vec![Value::from(46000), Value::from(5)]]);
    }
}
