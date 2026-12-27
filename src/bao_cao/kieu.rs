//! Kiểu dữ liệu của một báo cáo. `NoiDung` là cách dựng (lưu được, đổi kỳ là tính lại); `KetQua` là số đã tính của từng slide.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::ket_hop::KetHop;
pub use super::phan::*;
use crate::components::ui::day::{days_in_month, Day};
use crate::components::ui::period::{Ky, Period, YEAR_MAX, YEAR_MIN};

pub const SLIDE_TOI_DA: usize = 60;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum LoaiKy {
    Thang(u32),
    Quy(u32),
    Nam,
}

/// Kỳ báo cáo.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct KyBaoCao {
    pub loai: LoaiKy,
    pub nam: i32,
}

impl KyBaoCao {
    pub fn hop_le(&self) -> bool {
        (YEAR_MIN..=YEAR_MAX).contains(&self.nam)
            && match self.loai {
                LoaiKy::Thang(m) => (1..=12).contains(&m),
                LoaiKy::Quy(q) => (1..=4).contains(&q),
                LoaiKy::Nam => true,
            }
    }

    /// "t12", "q4", "nam"
    pub fn ma(&self) -> String {
        match self.loai {
            LoaiKy::Thang(m) => format!("t{m}"),
            LoaiKy::Quy(q) => format!("q{q}"),
            LoaiKy::Nam => "nam".into(),
        }
    }

    pub fn tu_ma(ma: &str, nam: i32) -> Option<Self> {
        let loai = match ma {
            "nam" => LoaiKy::Nam,
            _ => match Ky::parse(ma)? {
                Ky::Month(m) => LoaiKy::Thang(m),
                Ky::Quarter(q) => LoaiKy::Quy(q),
            },
        };
        Some(Self { loai, nam }).filter(Self::hop_le)
    }

    /// "Tháng 12/2026", "Quý 4/2026", "Năm 2026"
    pub fn ten(&self) -> String {
        match self.loai {
            LoaiKy::Thang(m) => format!("Tháng {m}/{}", self.nam),
            LoaiKy::Quy(q) => format!("Quý {q}/{}", self.nam),
            LoaiKy::Nam => format!("Năm {}", self.nam),
        }
    }

    pub fn thang(&self) -> std::ops::RangeInclusive<u32> {
        match self.loai {
            LoaiKy::Thang(m) => m..=m,
            LoaiKy::Quy(q) => (3 * q - 2)..=(3 * q),
            LoaiKy::Nam => 1..=12,
        }
    }

    pub fn la_thang(&self) -> bool {
        matches!(self.loai, LoaiKy::Thang(_))
    }

    /// Các tháng của kỳ, để đọc số từ thẻ (mỗi thẻ lọc theo tháng).
    pub fn tung_thang(&self) -> Vec<Period> {
        self.thang().map(|m| Period { ky: Ky::Month(m), year: self.nam }).collect()
    }

    /// Ngày đầu, ngày cuối.
    pub fn khoang(&self) -> (Day, Day) {
        let t = self.thang();
        let (a, b) = (*t.start(), *t.end());
        (Day { year: self.nam, month: a, day: 1 }, Day { year: self.nam, month: b, day: days_in_month(self.nam, b) })
    }

    /// So với tháng này: kỳ còn ở phía sau.
    pub fn chua_bat_dau(&self, nam: i32, thang: u32) -> bool {
        (self.nam, *self.thang().start()) > (nam, thang)
    }

    pub fn sau(&self) -> Self {
        let (loai, nam) = match self.loai {
            LoaiKy::Thang(12) => (LoaiKy::Thang(1), self.nam + 1),
            LoaiKy::Thang(m) => (LoaiKy::Thang(m + 1), self.nam),
            LoaiKy::Quy(4) => (LoaiKy::Quy(1), self.nam + 1),
            LoaiKy::Quy(q) => (LoaiKy::Quy(q + 1), self.nam),
            LoaiKy::Nam => (LoaiKy::Nam, self.nam + 1),
        };
        Self { loai, nam }
    }

    pub fn truoc(&self) -> Self {
        let (loai, nam) = match self.loai {
            LoaiKy::Thang(1) => (LoaiKy::Thang(12), self.nam - 1),
            LoaiKy::Thang(m) => (LoaiKy::Thang(m - 1), self.nam),
            LoaiKy::Quy(1) => (LoaiKy::Quy(4), self.nam - 1),
            LoaiKy::Quy(q) => (LoaiKy::Quy(q - 1), self.nam),
            LoaiKy::Nam => (LoaiKy::Nam, self.nam - 1),
        };
        Self { loai, nam }
    }

    pub fn so_voi(&self, v: SoVoi) -> Option<Self> {
        match v {
            SoVoi::Khong => None,
            SoVoi::KyTruoc => Some(self.truoc()),
            SoVoi::NamTruoc => Some(Self { nam: self.nam - 1, ..*self }),
        }
        .filter(Self::hop_le)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum SoVoi {
    Khong,
    #[default]
    KyTruoc,
    NamTruoc,
}

pub const SO_VOI: [(SoVoi, &str); 3] = [(SoVoi::KyTruoc, "Kỳ trước"), (SoVoi::NamTruoc, "Cùng kỳ năm trước"), (SoVoi::Khong, "Không so sánh")];

/// Cách hiển thị của một slide.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Hien {
    Bia,
    OSo,
    CotNhanXet,
    Cot,
    Duong,
    Vung,
    Tron,
    ThanhNgang,
    Bang,
    BangBieuDo,
    /// Nhiều biểu đồ trên một slide, thêm một hàng ô số
    Nhieu,
    /// Slide ảnh: ảnh trước, sau hoặc ảnh bất kỳ, kèm ghi chú
    TruocSau,
    /// Kế hoạch kỳ tiếp: danh sách việc đã chọn
    KeHoach,
    /// Chỉ có tiêu đề, người dùng tự thêm chữ, ảnh, bảng, biểu đồ
    Trong,
}

/// Các cách hiển thị cho chọn (bìa là slide riêng).
pub const HIEN: [(Hien, &str); 10] = [
    (Hien::CotNhanXet, "Cột + nhận xét"),
    (Hien::Cot, "Cột"),
    (Hien::Duong, "Đường"),
    (Hien::Vung, "Vùng"),
    (Hien::Tron, "Tròn"),
    (Hien::ThanhNgang, "Thanh ngang"),
    (Hien::Bang, "Bảng"),
    (Hien::BangBieuDo, "Bảng + biểu đồ"),
    (Hien::OSo, "Ô số"),
    (Hien::Nhieu, "Nhiều biểu đồ"),
];

/// Biểu đồ con trong slide Nhiều biểu đồ vẽ được các cách này.
pub const HIEN_CON: [Hien; 6] = [Hien::Cot, Hien::Duong, Hien::Vung, Hien::Tron, Hien::ThanhNgang, Hien::Bang];
pub const CON_TOI_DA: usize = 6;
/// Số ô trên hàng ô số của slide Nhiều biểu đồ.
pub const O_HANG: usize = 6;
/// Số kiểu slide, đánh số từ 1.
pub const SO_KIEU: u8 = 26;

impl Hien {
    pub fn ten(self) -> &'static str {
        HIEN.iter().find(|h| h.0 == self).map_or(
            match self {
                Hien::TruocSau => "Ảnh",
                Hien::KeHoach => "Kế hoạch",
                Hien::Trong => "Trống",
                _ => "Bìa",
            },
            |h| h.1,
        )
    }
    /// Cách vẽ tương ứng khi đứng trong slide Nhiều biểu đồ.
    pub fn thanh_con(self) -> Hien {
        match self {
            Hien::BangBieuDo => Hien::ThanhNgang,
            h if HIEN_CON.contains(&h) => h,
            _ => Hien::Cot,
        }
    }
    /// Slide không có số để tính.
    pub fn khong_so(self) -> bool {
        matches!(self, Hien::Bia | Hien::TruocSau | Hien::KeHoach | Hien::Trong)
    }
    /// Số ảnh đặt được trên slide.
    pub fn anh_toi_da(self) -> usize {
        match self {
            Hien::Nhieu | Hien::Trong => 0,
            Hien::TruocSau => 4,
            _ => 1,
        }
    }
    /// Slide này vẽ nhóm theo cột hay ngày (khác bảng liệt kê từng dòng).
    pub fn can_gop(self) -> bool {
        !self.khong_so() && !matches!(self, Hien::OSo | Hien::Bang | Hien::Nhieu)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Gop {
    #[default]
    Ngay,
    Thang,
    /// Theo từng giá trị của một cột
    Cot(String),
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Tinh {
    #[default]
    Dem,
    Tong,
    TrungBinh,
    /// Tổng cột số chia tổng cột `Slide::chia`, chỉ tính dòng có cả hai số
    TyLe,
}

impl Tinh {
    /// Cộng các phần lại ra được số của cả kỳ.
    pub fn cong_duoc(self) -> bool {
        matches!(self, Tinh::Dem | Tinh::Tong)
    }
}

pub const TINH: [(Tinh, &str); 4] = [(Tinh::Dem, "Đếm số dòng"), (Tinh::Tong, "Cộng"), (Tinh::TrungBinh, "Trung bình"), (Tinh::TyLe, "Chia cho cột khác")];

/// Chỉ lấy các dòng có cột `cot` bằng một trong `gia_tri`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct LocDong {
    pub cot: String,
    pub gia_tri: Vec<String>,
}

/// Một ô của slide Ô số.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct OChon {
    pub ten: String,
    pub bo: String,
    pub so: String,
    pub tinh: Tinh,
    /// Cột chia, khi cách tính là "Chia cho cột khác"
    pub chia: String,
    pub loc: Option<LocDong>,
    pub don_vi: String,
}

/// Năm màu của bảng màu, mã hex không có dấu #.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct BangMau {
    pub chinh: String,
    pub nhan: String,
    pub nhat: String,
    pub nhat_hon: String,
    pub dam: String,
}

impl BangMau {
    pub fn tu(m: [&str; 5]) -> Self {
        let [chinh, nhan, nhat, nhat_hon, dam] = m.map(String::from);
        Self { chinh, nhan, nhat, nhat_hon, dam }
    }
    pub fn mau(&self) -> [&str; 5] {
        [&self.chinh, &self.nhan, &self.nhat, &self.nhat_hon, &self.dam]
    }
    pub fn hop_le(&self) -> bool {
        self.mau().iter().all(|m| la_hex(m))
    }
}

pub fn la_hex(m: &str) -> bool {
    m.len() == 6 && m.bytes().all(|b| b.is_ascii_hexdigit())
}

/// Ảnh trên slide, nội dung giữ ở bảng `bao_cao_anh`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct AnhChen {
    pub id: String,
    pub rong: u32,
    pub cao: u32,
    pub chu: String,
}

impl AnhChen {
    pub fn duong(&self) -> String {
        format!("/bao-cao/anh/{}", self.id)
    }
    pub fn hop_le(&self) -> bool {
        self.id.len() == 36 && self.id.bytes().all(|b| b.is_ascii_hexdigit() || b == b'-') && self.rong > 0 && self.cao > 0 && self.chu.chars().count() <= 60
    }
    /// Máy chủ trả ảnh vừa nhận dạng "id rộng cao".
    pub fn tu_chu(s: &str) -> Option<Self> {
        let mut p = s.split(' ');
        let a = Self { id: p.next()?.into(), rong: p.next()?.parse().ok()?, cao: p.next()?.parse().ok()?, chu: String::new() };
        a.hop_le().then_some(a)
    }
}

/// Một việc trong kế hoạch kỳ tiếp.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ViecKH {
    pub viec: String,
    pub luc: String,
    pub ai: String,
    pub ghi: String,
    /// Bộ số của thẻ đưa việc này ra; rỗng = tự gõ
    pub bo: String,
}

impl ViecKH {
    fn hop_le(&self) -> bool {
        [&self.viec, &self.luc, &self.ai, &self.ghi].iter().all(|x| x.chars().count() <= 160) && self.bo.len() <= 60
    }
}

pub const VIEC_MOT_SLIDE: usize = 8;

/// Chia việc ra các slide kế hoạch giống `nen` (kiểu, màu, tên).
pub fn slide_ke_hoach(nen: &Slide, viec: Vec<ViecKH>) -> Vec<Slide> {
    let cac: Vec<Vec<ViecKH>> = if viec.is_empty() { vec![vec![]] } else { viec.chunks(VIEC_MOT_SLIDE).map(<[_]>::to_vec).collect() };
    cac.into_iter()
        .enumerate()
        .map(|(i, viec)| Slide { id: 0, hien: Hien::KeHoach, viec, tieu_de: if i == 0 { nen.tieu_de.clone() } else { format!("{} ({})", nen.tieu_de, i + 1) }, ..nen.clone() })
        .collect()
}

pub fn ten_ke_hoach(ky: KyBaoCao) -> String {
    format!("Kế hoạch {}", ky.sau().ten())
}

/// Bộ số của ảnh lấy từ phiếu sửa chữa: xem được bộ này mới xem được ảnh.
pub const BO_PHIEU: &str = "suachua.phieu";

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Slide {
    /// Số riêng trong báo cáo, không đổi khi xếp lại
    pub id: u32,
    pub hien: Hien,
    pub tieu_de: String,
    /// Dòng phụ của bìa
    pub phu: String,
    pub bo: String,
    pub gop: Gop,
    /// Cột số; rỗng = đếm dòng
    pub so: String,
    pub tinh: Tinh,
    pub chia: String,
    pub don_vi: String,
    pub loc: Option<LocDong>,
    /// Bảng: cột hiện, cột xếp, xếp giảm dần
    pub cot: Vec<String>,
    pub xep: String,
    pub giam: bool,
    pub so_sanh: bool,
    /// Tô cột ngày theo mức trung bình: xanh, vàng, đỏ
    pub ba_muc: bool,
    pub o: Vec<OChon>,
    /// Bìa: ảnh bìa. Slide ảnh: tối đa bốn ảnh. Slide khác: một ảnh bên phải
    pub anh: Vec<AnhChen>,
    pub viec: Vec<ViecKH>,
    /// Nhiều biểu đồ: từng biểu đồ là một slide con, có số `id` riêng
    pub con: Vec<Slide>,
    pub kieu: Option<u8>,
    pub mau: Option<BangMau>,
    /// Nhận xét sửa tay; `None` = câu tự tính
    pub nhan_xet: Option<Vec<String>>,
    /// Đã đổi kỳ sau khi sửa tay: số trong câu có thể là của kỳ cũ
    pub xem_lai: bool,
    /// Ẩn: không trình chiếu, Người theo dõi không thấy
    pub an: bool,
    /// Ghi chú người trình bày
    pub ghi_chu: String,
    /// Chữ, ảnh, bảng, biểu đồ tự thêm
    pub phan: Vec<PhanThem>,
    /// Chỗ của nội dung chính; `None` = cả vùng nội dung
    pub khung: Option<Cho>,
    pub mau_rieng: MauRieng,
}

impl Default for Slide {
    fn default() -> Self {
        Self {
            id: 0,
            hien: Hien::Cot,
            tieu_de: String::new(),
            phu: String::new(),
            bo: String::new(),
            gop: Gop::Ngay,
            so: String::new(),
            tinh: Tinh::Dem,
            chia: String::new(),
            anh: vec![],
            viec: vec![],
            don_vi: String::new(),
            loc: None,
            cot: Vec::new(),
            xep: String::new(),
            giam: false,
            so_sanh: false,
            ba_muc: false,
            o: Vec::new(),
            con: Vec::new(),
            kieu: None,
            mau: None,
            nhan_xet: None,
            xem_lai: false,
            an: false,
            ghi_chu: String::new(),
            phan: vec![],
            khung: None,
            mau_rieng: Default::default(),
        }
    }
}

impl Slide {
    /// Hai slide lấy số giống nhau (chỉ khác chữ, kiểu, màu) thì không phải tính lại.
    pub fn cung_so(&self, k: &Slide) -> bool {
        self.phan_so() == k.phan_so()
    }

    /// Cùng nguồn, cùng cách gộp và cách tính, chỉ khác cách vẽ.
    pub fn cung_bieu_do(&self, k: &Slide) -> bool {
        (&self.bo, &self.gop, &self.so, self.tinh, &self.chia, &self.loc) == (&k.bo, &k.gop, &k.so, k.tinh, &k.chia, &k.loc)
    }

    /// Slide chỉ còn phần quyết định số liệu.
    pub fn phan_so(&self) -> Slide {
        let phan = self.phan_so_lieu().map(|s| PhanThem { so: Some(Box::new(s.phan_so())), ..Default::default() }).collect();
        Slide { id: 0, tieu_de: String::new(), phu: String::new(), kieu: None, mau: None, nhan_xet: None, xem_lai: false, anh: vec![], viec: vec![], con: self.con.iter().map(Slide::phan_so).collect(), an: false, ghi_chu: String::new(), phan, khung: None, mau_rieng: Default::default(), ..self.clone() }
    }

    /// Chỉ phần lấy số, để đưa vào slide khác làm biểu đồ con.
    pub fn thanh_con(&self) -> Slide {
        Slide { tieu_de: self.tieu_de.clone(), hien: self.hien.thanh_con(), o: vec![], con: vec![], phan: vec![], ..self.phan_so() }
    }

    /// Cách hiển thị hợp với cách gộp đang chọn.
    pub fn nen_hien(&self) -> Hien {
        match (&self.gop, self.so_sanh) {
            _ if matches!(self.hien, Hien::OSo | Hien::Bang | Hien::Nhieu) => self.hien,
            (Gop::Cot(_), false) => Hien::Tron,
            (Gop::Cot(_), true) => Hien::BangBieuDo,
            (_, true) => Hien::Duong,
            (_, false) => Hien::CotNhanXet,
        }
    }

    /// Đổi cách hiển thị; sang Ô số thì lấy số đang có làm ô đầu, và ngược lại.
    pub fn doi_hien(&mut self, h: Hien) {
        if h == Hien::OSo && self.o.is_empty() {
            self.o = vec![OChon { ten: self.tieu_de.chars().take(60).collect(), bo: self.bo.clone(), so: self.so.clone(), tinh: self.tinh, chia: self.chia.clone(), loc: self.loc.clone(), don_vi: self.don_vi.clone() }];
        }
        // Nhiều biểu đồ: biểu đồ đang có thành biểu đồ đầu tiên
        if h == Hien::Nhieu && self.con.is_empty() && !self.bo.is_empty() {
            self.con = vec![self.thanh_con()];
        }
        if h == Hien::Nhieu && !matches!(self.hien, Hien::OSo | Hien::Nhieu) {
            self.o.clear();
        }
        if let Some(c) = self.con.first().filter(|_| self.bo.is_empty() && !matches!(h, Hien::OSo | Hien::Nhieu)).cloned() {
            *self = Slide { bo: c.bo, gop: c.gop, so: c.so, tinh: c.tinh, chia: c.chia, don_vi: c.don_vi, loc: c.loc, cot: c.cot, xep: c.xep, giam: c.giam, so_sanh: c.so_sanh, ba_muc: c.ba_muc, ..self.clone() };
        }
        if let Some(o) = self.o.first().filter(|_| self.bo.is_empty() && !matches!(h, Hien::OSo | Hien::Nhieu)).cloned() {
            (self.bo, self.so, self.tinh, self.chia, self.loc, self.don_vi) = (o.bo, o.so, o.tinh, o.chia, o.loc, o.don_vi);
        }
        self.hien = h;
    }

    /// Chọn bộ số khác: đặt lại cách gộp, cột theo bộ số đó.
    pub fn dung_bo(&mut self, b: &BoSo, ky_thang: bool) {
        let dau = |l: LoaiCot| b.cot.iter().find(|c| c.1 == l).map(|c| c.0.clone());
        self.gop = match dau(LoaiCot::Ngay) {
            Some(_) if ky_thang => Gop::Ngay,
            Some(_) => Gop::Thang,
            None => Gop::Cot(b.gia_tri.keys().next().cloned().or_else(|| dau(LoaiCot::Chu)).unwrap_or_default()),
        };
        // "Chỉ số" là số đồng hồ cộng dồn, cộng lại không có nghĩa: lấy cột số khác nếu có
        let dong_ho = |t: &str| t.to_lowercase().starts_with("chỉ số");
        self.so = b.cot.iter().find(|c| c.1 == LoaiCot::So && !dong_ho(&c.0)).map(|c| c.0.clone()).or_else(|| dau(LoaiCot::So)).unwrap_or_default();
        // Năng Lượng: lấy cột tổng của sổ
        let tong = crate::nang_luong::cot::FILES.iter().find(|f| f.feature == b.khoa).map(|f| (f.so[f.tong].ten, f.don_vi)).filter(|t| b.cot.iter().any(|c| c.0 == t.0));
        if let Some(t) = tong {
            self.so = t.0.into();
        }
        // Sổ Năng Lượng theo ngày: tô xanh, vàng, đỏ theo mức trung bình
        self.ba_muc = tong.is_some() && self.gop == Gop::Ngay;
        self.tinh = if self.so.is_empty() { Tinh::Dem } else { Tinh::Tong };
        self.chia.clear();
        self.cot = b.cot.iter().take(6).map(|c| c.0.clone()).collect();
        (self.don_vi, self.loc, self.xep, self.giam) = (tong.map_or("", |t| t.1).into(), None, String::new(), false);
        if self.tieu_de.trim().is_empty() || self.bo.is_empty() {
            self.tieu_de = b.ten.clone();
        }
        self.bo = b.khoa.clone();
    }

    /// `ngan`: kỳ cũ, kỳ mới có phải là một tháng.
    fn doi_ky(&mut self, cu: &str, moi: &str, ngan: (bool, bool)) {
        self.tieu_de = self.tieu_de.replace(cu, moi);
        self.phu = self.phu.replace(cu, moi);
        self.xem_lai |= self.nhan_xet.is_some();
        // Kỳ dài thì gộp theo tháng, kỳ một tháng thì gộp theo ngày
        match (&self.gop, ngan) {
            (Gop::Ngay, (true, false)) => self.gop = Gop::Thang,
            (Gop::Thang, (_, true)) => self.gop = Gop::Ngay,
            _ => {}
        }
    }

    /// Mọi bộ số slide này dùng (để xét quyền xem), tính cả bảng, biểu đồ tự thêm.
    pub fn cac_bo(&self) -> Vec<&str> {
        let mut v = self.bo_chinh();
        v.extend(self.phan_so_lieu().map(|s| s.bo.as_str()));
        v
    }

    /// Các bộ số của nội dung chính.
    pub fn bo_chinh(&self) -> Vec<&str> {
        match self.hien {
            Hien::Bia | Hien::Trong => vec![],
            Hien::KeHoach => self.viec.iter().map(|v| v.bo.as_str()).collect(),
            Hien::OSo => self.o.iter().map(|o| o.bo.as_str()).collect(),
            Hien::Nhieu => self.o.iter().map(|o| o.bo.as_str()).chain(self.con.iter().map(|c| c.bo.as_str())).collect(),
            _ => vec![self.bo.as_str()],
        }
    }
}

/// Cách dựng một báo cáo.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct NoiDung {
    pub ten: String,
    pub ky: KyBaoCao,
    pub so_voi: SoVoi,
    /// Khóa các bộ số đã chọn ở bước Nguồn
    pub nguon: Vec<String>,
    /// Nguồn bên ngoài, phần ghép, phần so sánh
    #[serde(default)]
    pub ket_hop: KetHop,
    pub kieu: u8,
    pub mau: Option<BangMau>,
    /// Kiểu riêng cho từng loại slide
    #[serde(default)]
    pub kieu_loai: BTreeMap<Hien, u8>,
    pub slide: Vec<Slide>,
}

impl NoiDung {
    pub fn kieu_cua(&self, s: &Slide) -> u8 {
        s.kieu.or_else(|| self.kieu_loai.get(&s.hien).copied()).unwrap_or(self.kieu)
    }
    pub fn mau_cua<'a>(&'a self, s: &'a Slide) -> Option<&'a BangMau> {
        s.mau.as_ref().or(self.mau.as_ref())
    }
    pub fn id_moi(&self) -> u32 {
        self.moi_so().max().unwrap_or(0) + 1
    }
    /// Mọi slide, biểu đồ con, bảng và biểu đồ tự thêm.
    pub fn moi_slide(&self) -> impl Iterator<Item = &Slide> {
        self.slide.iter().flat_map(|s| std::iter::once(s).chain(&s.con).chain(s.phan_so_lieu()))
    }
    /// Số riêng của mọi slide, biểu đồ con, phần tự thêm.
    fn moi_so(&self) -> impl Iterator<Item = u32> + '_ {
        self.slide.iter().flat_map(|s| std::iter::once(s.id).chain(s.con.iter().map(|c| c.id)).chain(s.phan.iter().map(|p| p.id)))
    }
    pub fn tim(&self, id: u32) -> Option<&Slide> {
        self.moi_slide().find(|s| s.id == id)
    }
    pub fn tim_mut(&mut self, id: u32) -> Option<&mut Slide> {
        self.slide.iter_mut().find_map(|s| if s.id == id { Some(s) } else { s.con.iter_mut().chain(s.phan.iter_mut().filter_map(|p| p.so.as_deref_mut())).find(|c| c.id == id) })
    }
    /// Bỏ một nguồn ngoài, phần ghép hoặc phần so sánh khỏi báo cáo.
    pub fn bo_nguon(&mut self, khoa: &str) {
        self.nguon.retain(|k| k != khoa);
        let k = &mut self.ket_hop;
        k.ngoai.retain(|x| x.khoa() != khoa);
        k.ghep.retain(|x| x.khoa() != khoa);
        k.cheo.retain(|x| x.khoa() != khoa);
    }

    /// Cột của một bộ số đổi tên: slide đang dùng tên cũ chuyển sang tên mới.
    pub fn doi_ten_cot(&mut self, bo: &str, doi: &[(String, String)]) {
        let sua = |t: &mut String| {
            if let Some(d) = doi.iter().find(|d| d.0 == *t) {
                *t = d.1.clone();
            }
        };
        let mot = |s: &mut Slide| {
            if s.bo == bo {
                [&mut s.so, &mut s.chia, &mut s.xep].into_iter().chain(&mut s.cot).for_each(sua);
                if let Gop::Cot(c) = &mut s.gop {
                    sua(c);
                }
                if let Some(l) = &mut s.loc {
                    sua(&mut l.cot);
                }
            }
            for o in s.o.iter_mut().filter(|o| o.bo == bo) {
                [&mut o.so, &mut o.chia].into_iter().for_each(sua);
                if let Some(l) = &mut o.loc {
                    sua(&mut l.cot);
                }
            }
        };
        self.slide.iter_mut().for_each(|s| {
            mot(s);
            s.con.iter_mut().chain(s.phan.iter_mut().filter_map(|p| p.so.as_deref_mut())).for_each(mot);
        });
    }

    /// Phần nguồn ngoài, ghép, so sánh mà slide này dùng: đổi phần này thì slide phải tính lại.
    pub fn phan_ket_hop(&self, s: &Slide) -> KetHop {
        self.ket_hop.phan_cua(s.cac_bo())
    }

    /// Slide dùng bộ số này, trực tiếp hoặc qua phần ghép, phần so sánh.
    pub fn so_slide_dung(&self, khoa: &str) -> usize {
        self.slide.iter().filter(|s| s.cac_bo().iter().any(|b| self.ket_hop.can(b).iter().any(|x| x == khoa))).count()
    }

    /// Slide, biểu đồ con, phần vừa thêm (số 0) thì cấp số riêng.
    pub fn danh_so(&mut self) {
        let mut moi = self.id_moi();
        let mut cap = |id: &mut u32| {
            if *id == 0 {
                *id = moi;
                moi += 1;
            }
        };
        for s in &mut self.slide {
            cap(&mut s.id);
            s.con.iter_mut().for_each(|c| cap(&mut c.id));
            for p in &mut s.phan {
                cap(&mut p.id);
                if let Some(s) = &mut p.so {
                    s.id = p.id;
                }
            }
        }
    }

    /// Đổi kỳ: giữ nguyên cách dựng. Câu đã sửa tay giữ lại và đánh dấu cần xem lại.
    pub fn doi_ky(&mut self, ky: KyBaoCao, so_voi: SoVoi) {
        if self.ky == ky && self.so_voi == so_voi {
            return;
        }
        let (cu, moi) = (self.ky.ten(), ky.ten());
        self.ten = self.ten.replace(&cu, &moi);
        let ngan = (self.ky.la_thang(), ky.la_thang());
        let (kh_cu, kh_moi) = (ten_ke_hoach(self.ky), ten_ke_hoach(ky));
        for s in &mut self.slide {
            s.doi_ky_phan(&cu, &moi);
            s.phan.iter_mut().filter_map(|p| p.so.as_deref_mut()).for_each(|c| c.doi_ky(&cu, &moi, ngan));
            if s.hien == Hien::KeHoach {
                // Tên có kỳ tiếp, không phải kỳ báo cáo
                s.tieu_de = s.tieu_de.replace(&kh_cu, &kh_moi);
                s.xem_lai = true;
                continue;
            }
            s.doi_ky(&cu, &moi, ngan);
            s.con.iter_mut().for_each(|c| c.doi_ky(&cu, &moi, ngan));
        }
        (self.ky, self.so_voi) = (ky, so_voi);
    }

    /// Bỏ phần của cách hiển thị cũ còn sót lại trước khi lưu: quyền xem chỉ xét theo cách đang dùng.
    pub fn don_thua(&mut self) {
        for s in &mut self.slide {
            s.anh.truncate(s.hien.anh_toi_da());
            if s.hien != Hien::KeHoach {
                s.viec.clear();
            }
            s.viec.retain(|v| !v.viec.trim().is_empty());
            if !matches!(s.hien, Hien::OSo | Hien::Nhieu) {
                s.o.clear();
            }
            if s.hien != Hien::Nhieu {
                s.con.clear();
            }
            if matches!(s.hien, Hien::Bia | Hien::Trong | Hien::OSo | Hien::Nhieu) {
                (s.bo, s.loc) = (String::new(), None);
            }
        }
    }

    /// Kiểm dữ liệu gửi từ trình duyệt.
    pub fn kiem(&self) -> Result<(), String> {
        let ten = self.ten.trim().chars().count();
        if ten == 0 || ten > 120 {
            return Err("Tên báo cáo từ 1 đến 120 ký tự.".into());
        }
        if !self.ky.hop_le() {
            return Err("Kỳ báo cáo không hợp lệ.".into());
        }
        if self.nguon.len() > 60 || self.nguon.iter().any(|n| n.len() > 60) {
            return Err("Chọn quá nhiều nguồn.".into());
        }
        self.ket_hop.kiem()?;
        if self.slide.is_empty() || self.slide.len() > SLIDE_TOI_DA {
            return Err(format!("Báo cáo có từ 1 đến {SLIDE_TOI_DA} slide."));
        }
        let mut ids: Vec<u32> = self.moi_so().collect();
        let n = ids.len();
        ids.sort_unstable();
        ids.dedup();
        if ids.len() != n {
            return Err("Danh sách slide bị trùng, tải lại trang rồi thử lại.".into());
        }
        let kieu_dung = |k: u8| (1..=SO_KIEU).contains(&k);
        let mau_dung = |m: &Option<BangMau>| m.as_ref().map_or(true, BangMau::hop_le);
        if !kieu_dung(self.kieu) || !self.kieu_loai.values().all(|k| kieu_dung(*k)) || !self.slide.iter().all(|s| s.kieu.map_or(true, kieu_dung)) {
            return Err("Kiểu slide không hợp lệ.".into());
        }
        if !mau_dung(&self.mau) || !self.slide.iter().all(|s| mau_dung(&s.mau)) {
            return Err("Màu không hợp lệ.".into());
        }
        let dai = |s: &str, n: usize| s.chars().count() > n;
        let qua = |s: &Slide| dai(&s.tieu_de, 120) || dai(&s.phu, 200) || s.o.len() > 8 || s.cot.len() > 8 || s.con.len() > CON_TOI_DA || s.nhan_xet.as_ref().is_some_and(|n| n.len() > 8 || n.iter().any(|c| dai(c, 300)));
        for (i, s) in self.slide.iter().enumerate() {
            if qua(s) || s.con.iter().chain(s.phan_so_lieu()).any(qua) {
                return Err(format!("Slide {} có nội dung quá dài: tiêu đề tối đa 120 ký tự, 8 ô số, 8 cột, {CON_TOI_DA} biểu đồ, 8 câu nhận xét, mỗi câu 300 ký tự.", i + 1));
            }
            if s.viec.len() > VIEC_MOT_SLIDE || !s.viec.iter().all(ViecKH::hop_le) {
                return Err(format!("Slide {}: mỗi slide tối đa {VIEC_MOT_SLIDE} việc, mỗi ô tối đa 160 ký tự.", i + 1));
            }
            if s.anh.len() > 4 || !s.anh.iter().all(AnhChen::hop_le) {
                return Err(format!("Slide {} có ảnh không hợp lệ, chọn lại ảnh.", i + 1));
            }
            if s.phan.len() > PHAN_THEM_TOI_DA || dai(&s.ghi_chu, 3000) || !s.phan.iter().all(PhanThem::hop_le) {
                return Err(format!("Slide {}: thêm tối đa {PHAN_THEM_TOI_DA} phần, mỗi ô chữ {CHU_TOI_DA} ký tự, cỡ chữ 10 đến 80, ghi chú 3000 ký tự.", i + 1));
            }
            if !s.mau_rieng.hop_le() || !s.khung.map_or(true, |k| k.hop_le()) {
                return Err(format!("Slide {}: màu hoặc khung không hợp lệ.", i + 1));
            }
            if s.con.iter().any(|c| !c.con.is_empty() || !HIEN_CON.contains(&c.hien)) {
                return Err(format!("Slide {} có biểu đồ không hợp lệ.", i + 1));
            }
        }
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum LoaiCot {
    Chu,
    So,
    Ngay,
}

/// Một bộ số chọn được ở bước Nguồn.
#[derive(Default, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BoSo {
    /// "nangluong.dien", "tt3.bang"
    pub khoa: String,
    /// Khóa thẻ
    pub the: String,
    pub ten_the: String,
    pub ten: String,
    pub cot: Vec<(String, LoaiCot)>,
    /// Cột chữ có ít giá trị: các giá trị, để chọn lọc
    pub gia_tri: BTreeMap<String, Vec<String>>,
    pub so_dong: usize,
    /// Số dòng của kỳ so sánh
    pub so_dong_truoc: usize,
    /// Mức đủ số liệu: khoảng ngày của nguồn ngoài, số dòng khớp và không khớp của phần ghép, so sánh
    pub bao: String,
    /// Không đọc được: lý do
    pub loi: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Chuoi {
    pub ten: String,
    pub so: Vec<Option<f64>>,
}

/// Một ô số đã tính.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct OKetQua {
    pub ten: String,
    pub so: String,
    /// "+4% so với Tháng 11/2026"
    pub phu: String,
}

/// Số đã tính của một slide. Báo cáo lưu kèm phần này nên số đứng yên tới khi cập nhật.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct KetQua {
    pub nhan: Vec<String>,
    pub chuoi: Vec<Chuoi>,
    pub don_vi: String,
    pub trung_binh: Option<f64>,
    /// (tên cột, là số)
    pub dau: Vec<(String, bool)>,
    pub dong: Vec<Vec<String>>,
    /// Tổng số dòng trước khi cắt bớt
    pub tong_dong: usize,
    pub o: Vec<OKetQua>,
    /// Số của từng biểu đồ con
    pub con: Vec<KetQua>,
    /// Số của từng bảng, biểu đồ tự thêm
    pub phan: Vec<KetQua>,
    pub nhan_xet: Vec<String>,
    /// Có chữ = chưa vẽ được, đây là lý do
    pub trong: String,
}

/// Biểu đồ con lấy từ các slide: mỗi bộ số một biểu đồ trước, còn chỗ mới lấy biểu đồ thứ hai.
pub fn con_tu(slide: &[Slide], toi_da: usize) -> Vec<Slide> {
    let mut lan = std::collections::HashMap::new();
    let mut v: Vec<(usize, Slide)> = Vec::new();
    for s in slide.iter().filter(|s| !s.hien.khong_so() && !matches!(s.hien, Hien::OSo | Hien::Nhieu | Hien::Bang)) {
        if v.iter().any(|c| c.1.cung_bieu_do(s)) {
            continue;
        }
        let n = lan.entry(s.bo.clone()).or_insert(0usize);
        v.push((*n, s.thanh_con()));
        *n += 1;
    }
    v.sort_by_key(|c| c.0);
    v.into_iter().take(toi_da).map(|c| c.1).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ky(ma: &str, nam: i32) -> KyBaoCao {
        KyBaoCao::tu_ma(ma, nam).unwrap()
    }

    #[test]
    fn ky_va_ky_so_sanh() {
        for (ma, nam, truoc) in [("t1", 2026, "Tháng 12/2025"), ("t12", 2026, "Tháng 11/2026"), ("q1", 2026, "Quý 4/2025"), ("nam", 2026, "Năm 2025")] {
            let k = ky(ma, nam);
            assert_eq!(k.truoc().ten(), truoc);
            assert_eq!(KyBaoCao::tu_ma(&k.ma(), k.nam), Some(k));
        }
        assert_eq!(ky("q4", 2026).so_voi(SoVoi::NamTruoc).unwrap().ten(), "Quý 4/2025");
        assert_eq!((ky("nam", 2026).tung_thang().len(), ky("q2", 2026).khoang().1.day), (12, 30));
        assert!(KyBaoCao::tu_ma("t13", 2026).is_none() && KyBaoCao::tu_ma("nam", 1800).is_none());
    }

    #[test]
    fn doi_ky_giu_cach_dung() {
        let mut n = NoiDung {
            ten: "Báo cáo Tháng 11/2026".into(),
            ky: ky("t11", 2026),
            so_voi: SoVoi::KyTruoc,
            nguon: vec!["nangluong.dien".into()],
            ket_hop: Default::default(),
            kieu: 2,
            mau: None,
            kieu_loai: Default::default(),
            slide: vec![Slide { id: 1, hien: Hien::Bia, phu: "Tháng 11/2026".into(), ..Default::default() }, Slide { id: 2, nhan_xet: Some(vec!["Câu sửa tay".into()]), kieu: Some(9), ..Default::default() }],
        };
        n.doi_ky(ky("q4", 2026), SoVoi::NamTruoc);
        assert_eq!((n.ten.as_str(), n.slide[0].phu.as_str()), ("Báo cáo Quý 4/2026", "Quý 4/2026"));
        assert_eq!((n.slide[1].gop.clone(), n.slide[1].xem_lai, n.slide[1].kieu), (Gop::Thang, true, Some(9)));
        assert_eq!(n.slide[1].nhan_xet.as_ref().unwrap()[0], "Câu sửa tay");
        assert!(!n.slide[0].xem_lai);
        n.doi_ky(ky("t12", 2026), SoVoi::KyTruoc);
        assert_eq!(n.slide[1].gop, Gop::Ngay);
        assert!(n.kiem().is_ok());
        // Sang nhiều biểu đồ rồi về lại: biểu đồ con đổi kỳ theo, số riêng không trùng
        n.slide[1].bo = "nangluong.dien".into();
        n.slide[1].doi_hien(Hien::Nhieu);
        n.danh_so();
        assert_eq!((n.slide[1].con.len(), n.slide[1].con[0].id, n.slide[1].con[0].hien), (1, 3, Hien::Cot));
        assert!(n.kiem().is_ok() && n.tim(3).is_some());
        n.doi_ky(ky("q4", 2026), SoVoi::KyTruoc);
        assert_eq!(n.slide[1].con[0].gop, Gop::Thang);
        n.slide[1].con[0].id = 1;
        assert!(n.kiem().is_err(), "trùng số slide");
    }
}
