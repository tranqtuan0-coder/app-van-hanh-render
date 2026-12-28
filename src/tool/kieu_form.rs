//! Form tự tạo của mẫu QR: kiểu dữ liệu và luật kiểm, dùng chung cho máy chủ và giao diện.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::kieu_qr::{MucKiem, NguonQr};
use crate::components::ui::day::{parse_dmy, parse_iso};

pub const O_TOI_DA: usize = 40;
pub const NGUON_THEM_TOI_DA: usize = 4;
/// Số ảnh nhiều nhất của một ô ảnh.
pub const ANH_TOI_DA: usize = 3;
pub const CHU_TOI_DA: usize = 1000;
pub const DONG_LS_TOI_DA: usize = 20;
const COT_LS_TOI_DA: usize = 6;
const LUA_CHON_TOI_DA: usize = 50;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LoaiO {
    /// Chỉ xem: một cột của nguồn, theo mã vừa quét
    Hien,
    #[default]
    Chu,
    So,
    Ngay,
    Chon,
    Tick,
    Anh,
    /// Chỉ xem: nhiều dòng của nguồn, theo mã vừa quét
    LichSu,
}

impl LoaiO {
    pub const NHAP: [LoaiO; 6] = [LoaiO::Chu, LoaiO::So, LoaiO::Ngay, LoaiO::Chon, LoaiO::Tick, LoaiO::Anh];
    pub fn ten(self) -> &'static str {
        match self {
            LoaiO::Hien => "Hiện dữ liệu",
            LoaiO::Chu => "Chữ",
            LoaiO::So => "Số",
            LoaiO::Ngay => "Ngày",
            LoaiO::Chon => "Chọn danh sách",
            LoaiO::Tick => "Tick",
            LoaiO::Anh => "Ảnh",
            LoaiO::LichSu => "Bảng lịch sử",
        }
    }
    pub fn la_nhap(self) -> bool {
        !matches!(self, LoaiO::Hien | LoaiO::LichSu)
    }
}

/// Một ô của form, theo thứ tự trên điện thoại.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct O {
    /// Mã cố định của ô (dữ liệu đã gửi ghi theo mã này); máy chủ cấp khi lưu
    pub ma: String,
    pub ten: String,
    pub loai: LoaiO,
    pub bat_buoc: bool,
    /// Nguồn đọc (`NguonGhep::ma`); rỗng = nguồn mã của mẫu
    pub nguon: String,
    /// Hiện dữ liệu: cột
    pub cot: String,
    /// Bảng lịch sử: các cột, số dòng mới nhất, cột ngày để xếp
    pub cot_ls: Vec<String>,
    pub so_dong: usize,
    pub cot_ngay: String,
    /// Số: từ, đến; rỗng = không giới hạn
    pub tu: String,
    pub den: String,
    pub chon: Vec<String>,
}

/// Nguồn thêm, ghép với mã vừa quét qua `cot_ma`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct NguonGhep {
    pub ma: String,
    pub nguon: NguonQr,
    pub cot_ma: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CauHinhForm {
    pub nguon: Vec<NguonGhep>,
    pub o: Vec<O>,
    pub luu: Luu,
}

/// Dữ liệu gửi luôn có một bản trong app; ngoài ra ghi thêm vào đâu.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Noi {
    #[default]
    App,
    /// Bảng do Chuyển đổi dữ liệu tạo ra, Admin đã cho phép ghi
    Bang,
    Sheet,
}

impl Noi {
    pub const HET: [Noi; 3] = [Noi::App, Noi::Bang, Noi::Sheet];
    pub fn ten(self) -> &'static str {
        match self {
            Noi::App => "Trong app",
            Noi::Bang => "Bảng có sẵn",
            Noi::Sheet => "Google Sheet",
        }
    }
}

/// Nơi lưu và cách ghép ô với cột đang có. App chỉ thêm dòng, không thêm cột, không tạo trang tính (24/12/2026).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Luu {
    pub noi: Noi,
    pub nguon: NguonQr,
    /// Mã ô hoặc khóa trong `CHUNG` -> cột; `None` = không ghi ô này; thiếu = chưa chọn
    pub ghep: BTreeMap<String, Option<String>>,
    /// Google Sheet: ghi sau chừng này phút, 0 = ngay khi gửi
    pub phut: i32,
}

pub const TAN_SUAT: [(i32, &str); 4] = [(0, "Mọi lúc (ghi ngay khi gửi)"), (15, "15 phút"), (60, "1 giờ"), (1440, "1 ngày")];
/// Thông tin chung của một lần gửi: (khóa, tên)
pub const CHUNG: [(&str, &str); 4] = [("luc", "Thời gian gửi"), ("nguoi", "Người gửi"), ("ma", "Mã"), ("ten", "Tên")];

impl CauHinhForm {
    /// (khóa, tên) mọi thứ có thể ghi ra một dòng.
    pub fn cac_muc_ghi(&self) -> Vec<(String, String)> {
        CHUNG.iter().map(|c| (c.0.to_string(), c.1.to_string())).chain(self.o.iter().filter(|o| o.loai.la_nhap()).map(|o| (o.ma.clone(), o.ten.trim().to_string()))).collect()
    }

    /// Lỗi của cách ghép; `cot` = các cột đang có ở nơi lưu.
    pub fn loi_ghep(&self, cot: &[String]) -> Vec<String> {
        let mut ra = Vec::new();
        let muc = self.cac_muc_ghi();
        let chua: Vec<&str> = muc.iter().filter(|m| !self.luu.ghep.contains_key(&m.0)).map(|m| m.1.as_str()).collect();
        if !chua.is_empty() {
            ra.push(format!("Chưa ghép cột: {}.", chua.join(", ")));
        }
        let co: Vec<(&str, &str)> = muc.iter().filter_map(|m| Some((m.1.as_str(), self.luu.ghep.get(&m.0)?.as_deref()?))).collect();
        if co.is_empty() && chua.is_empty() {
            ra.push("Chưa ghi ô nào.".into());
        }
        for (i, (ten, c)) in co.iter().enumerate() {
            match cot.iter().filter(|x| x == c).count() {
                0 => ra.push(format!("“{ten}”: không có cột “{c}”.")),
                1 => {}
                n => ra.push(format!("“{ten}”: có {n} cột cùng tên “{c}”.")),
            }
            if let Some(k) = co[..i].iter().find(|x| x.1 == *c) {
                ra.push(format!("“{}” và “{ten}” cùng ghi vào cột “{c}”.", k.0));
            }
        }
        ra
    }

    /// Mô tả nơi lưu, để xem và so hai bản.
    pub fn mo_ta_luu(&self) -> Vec<(String, String)> {
        if self.luu.noi == Noi::App {
            return vec![("Nơi lưu".into(), Noi::App.ten().into())];
        }
        let mut ra = vec![("Nơi lưu".to_string(), format!("{} · {}", self.luu.noi.ten(), self.luu.nguon.ten))];
        if self.luu.noi == Noi::Sheet {
            ra.push(("Tần suất ghi".into(), TAN_SUAT.iter().find(|t| t.0 == self.luu.phut).map_or("", |t| t.1).into()));
        }
        ra.push(("Ghép cột".into(), self.cac_muc_ghi().iter().map(|(k, ten)| format!("{ten} → {}", self.luu.ghep.get(k).cloned().flatten().unwrap_or_else(|| "không ghi".into()))).collect::<Vec<_>>().join(" · ")));
        ra
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct FormDong {
    pub id: String,
    pub ten: String,
    pub ban: i32,
    pub nguoi: String,
    pub luc: String,
    pub so_gui: i64,
    /// Tên nơi lưu ngoài app; rỗng = chỉ lưu trong app
    pub noi: String,
    /// Số dòng đang giữ, chờ ghi ra nơi lưu ngoài
    pub cho: i64,
    /// Lỗi ghi gần nhất và mã tra cứu; rỗng = không lỗi
    pub loi: String,
    pub ma_loi: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct FormChiTiet {
    pub id: String,
    pub mau: String,
    pub ten_mau: String,
    pub ten: String,
    pub ban: i32,
    pub cau_hinh: CauHinhForm,
}

/// Một ô khi mở form: cài đặt và dữ liệu của mã.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct OMo {
    pub o: O,
    pub gia_tri: String,
    pub dong: Vec<Vec<String>>,
    /// Vì sao không đọc được dữ liệu; rỗng = đọc được
    pub loi: String,
    /// Đang đọc nguồn, trang lấy sau (`quet_du_lieu_form`)
    pub cho: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct MoForm {
    /// Vì sao không mở được; rỗng = được
    pub loi: String,
    pub can_dang_nhap: bool,
    pub form: String,
    pub ten_form: String,
    pub ma: String,
    pub ten: String,
    pub o: Vec<OMo>,
    /// Mã của lần gửi này: bấm Gửi hai lần vẫn chỉ ghi một dòng
    pub lan: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct KetGui {
    pub ok: bool,
    pub message: String,
    /// Mã ô -> lỗi của ô
    pub loi_o: BTreeMap<String, String>,
    /// Giờ gửi, dạng 14:52
    pub luc: String,
    /// Còn phải ghi ra nơi lưu ngoài app; chỉ máy chủ dùng
    #[serde(skip)]
    pub cho_ghi: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct KiemForm {
    pub muc: Vec<MucKiem>,
    pub dat: bool,
    /// Form của mã đầu tiên, để xem trước
    pub xem: MoForm,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct LocGui {
    pub form: String,
    pub tim: String,
    pub tu: String,
    pub den: String,
    pub trang: i64,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct DongGui {
    pub luc: String,
    pub nguoi: String,
    pub ma: String,
    pub ten: String,
    /// Theo thứ tự `TrangGui::cot`
    pub gia_tri: Vec<String>,
    /// (vị trí cột, id các ảnh đã nhận)
    pub anh: Vec<(usize, Vec<String>)>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct TrangGui {
    pub form: FormDong,
    pub mau: String,
    pub cot: Vec<String>,
    pub dong: Vec<DongGui>,
    pub tong: i64,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct BanForm {
    pub form: String,
    pub mau: String,
    pub ban: i32,
    pub ten: String,
    pub viec: String,
    pub tu_ban: String,
    pub cau_hinh: CauHinhForm,
    pub nguoi: String,
    pub luc: String,
}

/// Số nhập tay: `12`, `-3,5`, `12.5`. Có cả hai dấu, hoặc một dấu lặp lại thì không rõ là số nào nên không nhận.
pub fn doc_so(s: &str) -> Option<f64> {
    let s = s.trim();
    let than = s.strip_prefix('-').unwrap_or(s);
    if than.is_empty() || than.len() > 15 || !than.chars().all(|c| c.is_ascii_digit() || c == ',' || c == '.') || than.chars().filter(|c| !c.is_ascii_digit()).count() > 1 {
        return None;
    }
    if !than.starts_with(|c: char| c.is_ascii_digit()) || !than.ends_with(|c: char| c.is_ascii_digit()) {
        return None;
    }
    s.replace(',', ".").parse().ok()
}

/// Ngày ở đầu ô ("05/03/2026 14:20", "2026-03-05"), kèm phần còn lại, để xếp mới nhất trước.
pub fn khoa_ngay(s: &str) -> Option<(crate::components::ui::day::Day, String)> {
    let (n, con) = s.trim().split_once([' ', 'T']).unwrap_or((s.trim(), ""));
    parse_dmy(n).or_else(|| parse_iso(n)).map(|d| (d, con.trim().to_string()))
}

impl O {
    pub fn khoang(&self) -> String {
        match (self.tu.trim(), self.den.trim()) {
            ("", "") => String::new(),
            (a, "") => format!("từ {a}"),
            ("", b) => format!("đến {b}"),
            (a, b) => format!("từ {a} đến {b}"),
        }
    }

    /// Mô tả để xem và so hai bản.
    pub fn mo_ta(&self, c: &CauHinhForm) -> String {
        let nguon = c.nguon.iter().find(|n| n.ma == self.nguon).map_or("Nguồn mã", |n| n.nguon.ten.as_str());
        let mut s = match self.loai {
            LoaiO::Hien => format!("Hiện dữ liệu · {nguon} › {}", self.cot),
            LoaiO::LichSu => {
                let xep = if self.cot_ngay.is_empty() { String::new() } else { format!(" · xếp theo {}", self.cot_ngay) };
                format!("Bảng lịch sử · {nguon} · {} dòng mới nhất{xep} · cột {}", self.so_dong, self.cot_ls.join(", "))
            }
            LoaiO::So if !self.khoang().is_empty() => format!("Số · {}", self.khoang()),
            LoaiO::Chon => format!("Chọn: {}", self.chon.join(" / ")),
            l => l.ten().to_string(),
        };
        if self.bat_buoc {
            s += " · bắt buộc";
        }
        s
    }
}

impl CauHinhForm {
    /// Lỗi của các ô, chưa cần đọc nguồn.
    pub fn loi_o(&self) -> Vec<String> {
        let mut ra = Vec::new();
        let ten = |o: &O| o.ten.trim().to_lowercase();
        if !self.o.iter().any(|o| o.loai.la_nhap()) {
            ra.push("Cần ít nhất một ô nhập.".to_string());
        }
        if self.o.len() > O_TOI_DA {
            ra.push(format!("Tối đa {O_TOI_DA} ô."));
        }
        for (i, o) in self.o.iter().enumerate() {
            let goi = if o.ten.trim().is_empty() { format!("Ô thứ {}", i + 1) } else { format!("“{}”", o.ten.trim()) };
            let mut loi = |s: String| ra.push(format!("{goi}: {s}"));
            match o.ten.trim().chars().count() {
                0 => loi("chưa đặt tên.".into()),
                n if n > 100 => loi("tên dài quá 100 ký tự.".into()),
                _ if self.o[..i].iter().any(|x| ten(x) == ten(o)) => loi("trùng tên với ô khác.".into()),
                _ => {}
            }
            if !o.nguon.is_empty() && !o.loai.la_nhap() && !self.nguon.iter().any(|n| n.ma == o.nguon) {
                loi("nguồn đọc không còn, chọn lại.".into());
            }
            match o.loai {
                LoaiO::Hien if o.cot.is_empty() => loi("chưa chọn cột.".into()),
                LoaiO::LichSu => {
                    if o.cot_ls.is_empty() || o.cot_ls.len() > COT_LS_TOI_DA {
                        loi(format!("chọn từ 1 đến {COT_LS_TOI_DA} cột."));
                    }
                    if !(1..=DONG_LS_TOI_DA).contains(&o.so_dong) {
                        loi(format!("số dòng từ 1 đến {DONG_LS_TOI_DA}."));
                    }
                }
                LoaiO::So => {
                    let doc = |s: &str| if s.trim().is_empty() { Ok(None) } else { doc_so(s).map(Some).ok_or(()) };
                    match (doc(&o.tu), doc(&o.den)) {
                        (Ok(Some(a)), Ok(Some(b))) if a > b => loi("số “từ” lớn hơn số “đến”.".into()),
                        (Ok(_), Ok(_)) => {}
                        _ => loi("giới hạn phải là số.".into()),
                    }
                }
                LoaiO::Chon => {
                    if o.chon.len() < 2 || o.chon.len() > LUA_CHON_TOI_DA {
                        loi(format!("danh sách cần từ 2 đến {LUA_CHON_TOI_DA} mục."));
                    }
                    if o.chon.iter().enumerate().any(|(i, c)| c.chars().count() > 100 || o.chon[..i].contains(c)) {
                        loi("mục trong danh sách bị trùng hoặc dài quá 100 ký tự.".into());
                    }
                }
                _ => {}
            }
        }
        ra
    }
}

impl BanForm {
    pub fn cac_dong(&self) -> Vec<(String, String)> {
        let c = &self.cau_hinh;
        let mut ra = vec![("Tên form".to_string(), self.ten.clone())];
        ra.extend(c.nguon.iter().enumerate().map(|(i, n)| (format!("Nguồn thêm {}", i + 1), format!("{} · {} = mã vừa quét", n.nguon.ten, n.cot_ma))));
        ra.extend(c.o.iter().enumerate().map(|(i, o)| (format!("Ô {}", i + 1), format!("{} · {}", o.ten, o.mo_ta(c)))));
        ra.extend(c.mo_ta_luu());
        ra
    }
}

/// Kiểm các ô nhập trước khi gửi. `Ok` = giá trị đã làm gọn để ghi (ô ảnh: số ảnh). Ô không có trong form thì bỏ.
pub fn kiem_gui(o: &[O], gt: &BTreeMap<String, String>) -> Result<BTreeMap<String, String>, BTreeMap<String, String>> {
    let (mut ra, mut loi) = (BTreeMap::new(), BTreeMap::new());
    for o in o.iter().filter(|o| o.loai.la_nhap()) {
        let v = gt.get(&o.ma).map(|v| v.trim()).unwrap_or_default();
        let trong = v.is_empty() || (o.loai == LoaiO::Anh && v == "0");
        let kq = if trong {
            if o.bat_buoc { Err(match o.loai {
                LoaiO::Anh => "Cần chụp ít nhất một ảnh.".to_string(),
                LoaiO::Tick => "Cần tick ô này.".to_string(),
                LoaiO::Chon => "Chưa chọn.".to_string(),
                _ => "Chưa nhập.".to_string(),
            }) } else { continue }
        } else {
            match o.loai {
                LoaiO::So => match doc_so(v) {
                    None => Err("Chỉ nhập số, ví dụ 12 hoặc 12,5.".into()),
                    Some(n) if doc_so(&o.tu).is_some_and(|a| n < a) || doc_so(&o.den).is_some_and(|b| n > b) => Err(format!("Nhập số {}.", o.khoang())),
                    Some(_) => Ok(v.replace('.', ",")),
                },
                LoaiO::Ngay => parse_iso(v).map(|d| d.iso()).ok_or_else(|| "Ngày không hợp lệ.".into()),
                LoaiO::Chon if !o.chon.iter().any(|c| c == v) => Err("Chọn lại một mục trong danh sách.".into()),
                LoaiO::Tick if v != "1" => Err("Giá trị không hợp lệ.".into()),
                LoaiO::Anh if !v.parse::<usize>().is_ok_and(|n| n <= ANH_TOI_DA) => Err(format!("Tối đa {ANH_TOI_DA} ảnh.")),
                _ if v.chars().count() > CHU_TOI_DA => Err(format!("Dài quá {CHU_TOI_DA} ký tự.")),
                _ => Ok(v.to_string()),
            }
        };
        match kq {
            Ok(v) => ra.insert(o.ma.clone(), v),
            Err(m) => loi.insert(o.ma.clone(), m),
        };
    }
    if loi.is_empty() { Ok(ra) } else { Err(loi) }
}

/// Giá trị đã ghi, đổi sang chữ để hiện và xuất file.
pub fn hien_gia_tri(loai: LoaiO, v: &str) -> String {
    match loai {
        LoaiO::Ngay => parse_iso(v).map_or_else(|| v.to_string(), |d| d.dmy()),
        LoaiO::Tick if v == "1" => "✓".into(),
        LoaiO::Anh if !v.is_empty() => format!("{v} ảnh"),
        _ => v.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn o(ma: &str, loai: LoaiO, bat_buoc: bool) -> O {
        O { ma: ma.into(), ten: ma.into(), loai, bat_buoc, ..Default::default() }
    }

    #[test]
    fn doc_so_chi_nhan_so_ro_nghia() {
        assert_eq!(["12", "-3,5", "12.5", " 7 "].map(doc_so), [Some(12.0), Some(-3.5), Some(12.5), Some(7.0)]);
        for s in ["", "-", "1.234,5", "1.2.3", ",5", "5,", "1e5", "NaN", "12 độ"] {
            assert_eq!(doc_so(s), None, "{s}");
        }
    }

    #[test]
    fn kiem_truoc_khi_gui() {
        let ds = [
            O { tu: "0".into(), den: "50".into(), ..o("so", LoaiO::So, true) },
            O { chon: vec!["Tốt".into(), "Hỏng".into()], ..o("chon", LoaiO::Chon, true) },
            o("ngay", LoaiO::Ngay, false),
            o("tick", LoaiO::Tick, false),
            o("anh", LoaiO::Anh, true),
            o("chu", LoaiO::Chu, false),
            o("hien", LoaiO::Hien, true),
        ];
        let gt = |v: &[(&str, &str)]| v.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect::<BTreeMap<_, _>>();
        let r = kiem_gui(&ds, &gt(&[("so", " 12.5 "), ("chon", "Tốt"), ("anh", "2"), ("la", "x"), ("hien", "y")])).unwrap();
        assert_eq!(r, gt(&[("so", "12,5"), ("chon", "Tốt"), ("anh", "2")]), "bỏ ô lạ, ô chỉ xem, ô trống");
        let l = kiem_gui(&ds, &gt(&[("so", "51"), ("chon", "Khác"), ("ngay", "2026-02-30"), ("tick", "co"), ("anh", "0"), ("chu", &"a".repeat(1001))])).unwrap_err();
        assert_eq!(l.keys().map(String::as_str).collect::<Vec<_>>(), ["anh", "chon", "chu", "ngay", "so", "tick"]);
        assert!(l["so"].contains("từ 0 đến 50"));
        assert!(kiem_gui(&ds, &gt(&[("so", "1"), ("chon", "Tốt"), ("anh", "4")])).is_err());
    }

    #[test]
    fn loi_cua_cai_dat_o() {
        let c = |o: Vec<O>| CauHinhForm { o, ..Default::default() }.loi_o();
        assert!(c(vec![o("a", LoaiO::Chu, false)]).is_empty());
        assert_eq!(c(vec![]).len(), 1);
        assert_eq!(c(vec![o("a", LoaiO::Chu, false), o("A ", LoaiO::Tick, false)]).len(), 1, "trùng tên");
        assert_eq!(c(vec![o("", LoaiO::Chu, false)]).len(), 1);
        assert_eq!(c(vec![O { tu: "9".into(), den: "1".into(), ..o("a", LoaiO::So, false) }]).len(), 1);
        assert_eq!(c(vec![O { chon: vec!["x".into()], ..o("a", LoaiO::Chon, false) }]).len(), 1);
        assert_eq!(c(vec![o("a", LoaiO::Chu, false), O { nguon: "n9".into(), cot: "X".into(), ..o("b", LoaiO::Hien, false) }]).len(), 1);
        assert_eq!(c(vec![o("a", LoaiO::Chu, false), o("b", LoaiO::LichSu, false)]).len(), 2);
    }

    #[test]
    fn ghep_cot_noi_luu() {
        let cot = ["Lúc", "Mã", "Nhiệt độ", "Trùng", "Trùng"].map(String::from);
        let mut c = CauHinhForm { o: vec![o("o1", LoaiO::So, true), o("o2", LoaiO::Hien, false)], ..Default::default() };
        assert!(c.loi_ghep(&cot)[0].contains("Thời gian gửi, Người gửi, Mã, Tên, o1"));
        let g = |v: &[(&str, Option<&str>)]| v.iter().map(|(k, c)| (k.to_string(), c.map(String::from))).collect::<BTreeMap<_, _>>();
        c.luu.ghep = g(&[("luc", Some("Lúc")), ("nguoi", None), ("ma", Some("Mã")), ("ten", None), ("o1", Some("Nhiệt độ"))]);
        assert!(c.loi_ghep(&cot).is_empty());
        c.luu.ghep.extend(g(&[("nguoi", Some("Mã")), ("ten", Some("Lạ")), ("o1", Some("Trùng"))]));
        assert_eq!(c.loi_ghep(&cot).len(), 3);
        c.luu.ghep = g(&[("luc", None), ("nguoi", None), ("ma", None), ("ten", None), ("o1", None)]);
        assert_eq!(c.loi_ghep(&cot), ["Chưa ghi ô nào."]);
    }

    #[test]
    fn ngay_dau_o() {
        let k = |s| khoa_ngay(s).map(|k| k.0.iso());
        assert_eq!(k("05/03/2026 14:20").as_deref(), Some("2026-03-05"));
        assert_eq!(k("2026-03-05T01:02").as_deref(), Some("2026-03-05"));
        assert_eq!(k("hôm qua"), None);
        assert!(khoa_ngay("05/03/2026 14:20") > khoa_ngay("05/03/2026 09:00"));
    }
}
