//! Thẻ tự tạo (Cài đặt dữ liệu › Thêm thẻ): kiểu dữ liệu, luật kiểm và phép tính, dùng chung cho máy chủ và giao diện.
//!
//! Một thẻ = một cấu hình (`TheTuTao`) + nhiều dòng (`Dong`: mã ô → chữ). Giá trị luôn lưu ở dạng chuẩn:
//! số dùng dấu chấm, ngày `YYYY-MM-DD`, giờ `HH:MM`, tick `1`; đổi sang cách viết Việt Nam lúc hiện.

pub mod mau;
pub mod tinh;
pub mod tu_bang;

use std::collections::{BTreeMap, HashSet};

use serde::{Deserialize, Serialize};

use crate::components::ui::day::{parse_dmy, parse_iso};

/// Khóa thẻ tự tạo trong `app_settings`, đường dẫn và màu: `tt` + số, không trùng khóa thẻ viết trong code.
pub const DAU_KHOA: &str = "tt";
pub const TEN_DAI: usize = crate::giao_dien::TEN_DAI;
pub const O_TOI_DA: usize = 30;
pub const TINH_TOI_DA: usize = 20;
pub const CHON_TOI_DA: usize = 50;
pub const CHU_TOI_DA: usize = 2000;
/// Số ảnh, file nhiều nhất của một ô.
pub const TEP_TOI_DA: usize = 4;

/// Khóa thẻ của số `so` trong bảng `the_tu_tao`.
pub fn khoa(so: i32) -> String {
    format!("{DAU_KHOA}{so}")
}

/// Số của thẻ từ khóa `tt<số>`.
pub fn so_cua(khoa: &str) -> Option<i32> {
    la_khoa(khoa).then(|| khoa[DAU_KHOA.len()..].parse().ok()).flatten()
}

pub fn la_khoa(khoa: &str) -> bool {
    khoa.strip_prefix(DAU_KHOA).is_some_and(|s| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()))
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LoaiO {
    #[default]
    Chu,
    So,
    Ngay,
    Gio,
    Chon,
    Tick,
    /// Tên người, điền sẵn người đang nhập
    Nguoi,
    /// Chọn từ Danh sách thiết bị của Bảo trì
    ThietBi,
    Anh,
    Tep,
}

impl LoaiO {
    pub const HET: [LoaiO; 10] = [LoaiO::Chu, LoaiO::So, LoaiO::Ngay, LoaiO::Gio, LoaiO::Chon, LoaiO::Tick, LoaiO::Nguoi, LoaiO::ThietBi, LoaiO::Anh, LoaiO::Tep];

    pub fn ten(self) -> &'static str {
        match self {
            LoaiO::Chu => "Chữ",
            LoaiO::So => "Số",
            LoaiO::Ngay => "Ngày",
            LoaiO::Gio => "Giờ",
            LoaiO::Chon => "Chọn danh sách",
            LoaiO::Tick => "Tick",
            LoaiO::Nguoi => "Người",
            LoaiO::ThietBi => "Thiết bị",
            LoaiO::Anh => "Ảnh",
            LoaiO::Tep => "File",
        }
    }

    /// Ví dụ cho người tạo thẻ biết khi nào dùng kiểu này.
    pub fn vi_du(self) -> &'static str {
        match self {
            LoaiO::Chu => "Nội dung gõ tự do. Ví dụ: Thay bóng đèn hành lang",
            LoaiO::So => "Số để cộng, tính trung bình. Ví dụ: 12,5",
            LoaiO::Ngay => "Dùng để lọc theo tháng. Ví dụ: 25/12/2026",
            LoaiO::Gio => "Hai ô giờ trừ nhau ra số giờ. Ví dụ: 08:00",
            LoaiO::Chon => "Chọn một trong vài mục có sẵn. Ví dụ: Xong, Chưa xong",
            LoaiO::Tick => "Có hoặc không. Ví dụ: Đã kiểm tra",
            LoaiO::Nguoi => "Tự điền tên người đang nhập, sửa được",
            LoaiO::ThietBi => "Chọn từ Danh sách thiết bị của Bảo trì, không phải gõ tay",
            LoaiO::Anh => "Chụp hoặc chọn ảnh",
            LoaiO::Tep => "Đính kèm PDF, Word, Excel",
        }
    }

    pub fn la_tep(self) -> bool {
        matches!(self, LoaiO::Anh | LoaiO::Tep)
    }
}

/// Điều kiện "ô này = giá trị này".
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Khi {
    pub o: String,
    pub la: String,
}

impl Khi {
    pub fn dung(&self, d: &Dong) -> bool {
        d.get(&self.o).is_some_and(|v| *v == self.la)
    }
}

/// Một ô nhập = một cột của bảng.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct O {
    /// Mã cố định (`o1`, `o2`…): dữ liệu ghi theo mã này nên đổi tên ô không mất dữ liệu
    pub ma: String,
    pub ten: String,
    pub loai: LoaiO,
    pub bat_buoc: bool,
    pub chon: Vec<String>,
    /// Chỉ hiện khi một ô khác có giá trị này
    pub khi: Option<Khi>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Phep {
    Cong,
    #[default]
    Tru,
    Nhan,
    Chia,
}

impl Phep {
    pub const HET: [Phep; 4] = [Phep::Cong, Phep::Tru, Phep::Nhan, Phep::Chia];
    pub fn dau(self) -> &'static str {
        match self {
            Phep::Cong => "+",
            Phep::Tru => "−",
            Phep::Nhan => "×",
            Phep::Chia => "÷",
        }
    }
}

/// Ô tự tính trên từng dòng: `a phép b`. Hai ô giờ trừ nhau ra số giờ, hai ô ngày trừ nhau ra số ngày.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TinhDong {
    pub ma: String,
    pub ten: String,
    pub a: String,
    pub phep: Phep,
    pub b: String,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Cach {
    #[default]
    Dem,
    Cong,
    TrungBinh,
    LonNhat,
    NhoNhat,
    /// Số dòng đúng điều kiện chia tổng số dòng
    TyLe,
}

impl Cach {
    pub const HET: [Cach; 6] = [Cach::Dem, Cach::Cong, Cach::TrungBinh, Cach::LonNhat, Cach::NhoNhat, Cach::TyLe];
    pub fn ten(self) -> &'static str {
        match self {
            Cach::Dem => "Đếm dòng",
            Cach::Cong => "Cộng",
            Cach::TrungBinh => "Trung bình",
            Cach::LonNhat => "Lớn nhất",
            Cach::NhoNhat => "Nhỏ nhất",
            Cach::TyLe => "Tỷ lệ %",
        }
    }
    pub fn can_o_so(self) -> bool {
        !matches!(self, Cach::Dem | Cach::TyLe)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Ky {
    #[default]
    Thang,
    HomNay,
    TatCa,
}

impl Ky {
    pub const HET: [Ky; 3] = [Ky::Thang, Ky::HomNay, Ky::TatCa];
    pub fn ten(self) -> &'static str {
        match self {
            Ky::Thang => "Tháng đang chọn",
            Ky::HomNay => "Hôm nay",
            Ky::TatCa => "Từ trước đến nay",
        }
    }
}

/// Số lấy từ thẻ có sẵn của app.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TrangKhac {
    BaoTri,
    SuaXong,
    Tiec,
    Dien,
}

impl TrangKhac {
    pub const HET: [TrangKhac; 4] = [TrangKhac::BaoTri, TrangKhac::SuaXong, TrangKhac::Tiec, TrangKhac::Dien];
    pub fn ten(self) -> &'static str {
        match self {
            TrangKhac::BaoTri => "Lần bảo trì",
            TrangKhac::SuaXong => "Yêu cầu sửa chữa đã xong",
            TrangKhac::Tiec => "Số tiệc",
            TrangKhac::Dien => "Điện dùng (Kw)",
        }
    }
    /// Thẻ lấy số và quyền phải có mới được xem số đó.
    pub fn the(self) -> (&'static str, &'static str) {
        match self {
            TrangKhac::BaoTri => ("maintenance", "maintenance.overview"),
            TrangKhac::SuaXong => ("suachua", "suachua.overview"),
            TrangKhac::Tiec => ("events", "events.overview"),
            TrangKhac::Dien => ("nangluong", "nangluong.overview"),
        }
    }
}

/// Một số ở trang Tổng quan.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TinhSo {
    pub ten: String,
    pub cach: Cach,
    /// Ô số hoặc ô tự tính
    pub o: String,
    pub khi: Option<Khi>,
    pub ky: Ky,
    /// Có thì bỏ qua các mục trên, lấy số của thẻ khác
    pub trang_khac: Option<TrangKhac>,
    /// Hiện ở thẻ trên Trang chủ
    pub trang_chu: bool,
}

/// Số ô nhiều nhất ở thẻ trên Trang chủ.
pub const TRANG_CHU_TOI_DA: usize = 3;

/// Dữ liệu của thẻ nằm ở đâu.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum KieuNoi {
    #[default]
    App,
    /// App là bản chính, mỗi dòng mới ghi thêm vào Sheet
    GhiSheet,
    /// Mọi người nhập trên Sheet, app chỉ đọc
    DocSheet,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Noi {
    pub kieu: KieuNoi,
    /// ID Google Sheet
    pub link: String,
    pub tab: String,
    /// Mã ô → tiêu đề cột trên Sheet. App chỉ dùng cột đang có, không thêm cột
    pub ghep: BTreeMap<String, String>,
    /// Đọc Sheet: bao nhiêu phút một lần (`CHU_KY`)
    pub phut: i32,
}

/// Chu kỳ đọc Google Sheet: (phút, tên).
pub const CHU_KY: [(i32, &str); 4] = [(15, "15 phút một lần"), (60, "Mỗi giờ"), (360, "6 giờ một lần"), (1440, "Mỗi ngày")];

impl Noi {
    pub fn co_sheet(&self) -> bool {
        self.kieu != KieuNoi::App
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TheTuTao {
    pub ten: String,
    /// Chữ trên nút và mục con: "báo cáo" → "+ Nhập báo cáo"
    pub goi: String,
    pub o: Vec<O>,
    pub tinh_dong: Vec<TinhDong>,
    pub so: Vec<TinhSo>,
    /// Bảng "mỗi … một dòng" ở Tổng quan: mã ô để gom; rỗng = không có bảng này
    pub gom: String,
    pub noi: Noi,
}

/// Mã ô → giá trị ở dạng chuẩn. Ô ảnh, file: các mã file cách nhau bằng dấu phẩy.
pub type Dong = BTreeMap<String, String>;

fn gon(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

impl TheTuTao {
    pub fn o(&self, ma: &str) -> Option<&O> {
        self.o.iter().find(|o| o.ma == ma)
    }

    /// Tên của một ô nhập hoặc ô tự tính.
    pub fn ten_o(&self, ma: &str) -> &str {
        self.o(ma).map(|o| o.ten.as_str()).or_else(|| self.tinh_dong.iter().find(|t| t.ma == ma).map(|t| t.ten.as_str())).unwrap_or("")
    }

    /// Ô ngày dùng để lọc theo tháng: ô Ngày đầu tiên. Không có thì theo lúc nhập.
    pub fn o_ngay(&self) -> Option<&O> {
        self.o.iter().find(|o| o.loai == LoaiO::Ngay)
    }

    /// (mã, tên) các ô cộng được: ô Số và ô tự tính.
    pub fn o_so(&self) -> Vec<(String, String)> {
        let nhap = self.o.iter().filter(|o| o.loai == LoaiO::So).map(|o| (o.ma.clone(), o.ten.clone()));
        nhap.chain(self.tinh_dong.iter().map(|t| (t.ma.clone(), t.ten.clone()))).collect()
    }

    /// Mã mới chưa dùng, kể cả mã của ô vừa bỏ trong lần sửa này (`cu`).
    pub fn ma_moi(&self, dau: &str, cu: &[String]) -> String {
        let so = |m: &str| m.strip_prefix(dau).and_then(|s| s.parse::<usize>().ok());
        let lon = self.o.iter().map(|o| o.ma.as_str()).chain(self.tinh_dong.iter().map(|t| t.ma.as_str())).chain(cu.iter().map(|s| s.as_str())).filter_map(so).max().unwrap_or(0);
        format!("{dau}{}", lon + 1)
    }

    /// Thêm ô vào cuối, tự cấp mã.
    pub fn them_o(&mut self, o: O) {
        let ma = self.ma_moi("o", &[]);
        self.o.push(O { ma, ..o });
    }

    /// Bỏ một ô thì bỏ luôn phép tính, điều kiện dùng ô đó.
    pub fn bo_o(&mut self, ma: &str) {
        self.o.retain(|o| o.ma != ma);
        self.tinh_dong.retain(|t| t.ma != ma && t.a != ma && t.b != ma);
        let con: HashSet<String> = self.o.iter().map(|o| o.ma.clone()).chain(self.tinh_dong.iter().map(|t| t.ma.clone())).collect();
        self.so.retain(|s| s.trang_khac.is_some() || ((s.o.is_empty() || con.contains(&s.o)) && s.khi.as_ref().is_none_or(|k| con.contains(&k.o))));
        for o in &mut self.o {
            if o.khi.as_ref().is_some_and(|k| !con.contains(&k.o)) {
                o.khi = None;
            }
        }
        if !con.contains(&self.gom) {
            self.gom.clear();
        }
        self.noi.ghep.remove(ma);
    }

    /// Dọn khoảng trắng rồi kiểm. Lỗi viết cho người tạo thẻ đọc và sửa được.
    pub fn sach(mut self) -> Result<Self, String> {
        self.ten = gon(&self.ten);
        self.goi = gon(&self.goi);
        if self.ten.is_empty() {
            return Err("Chưa đặt tên thẻ.".into());
        }
        if self.goi.is_empty() {
            self.goi = "dữ liệu".into();
        }
        let dai = |t: &str| t.chars().count() > TEN_DAI || t.chars().any(char::is_control);
        if dai(&self.ten) || dai(&self.goi) {
            return Err(format!("Tên tối đa {TEN_DAI} ký tự."));
        }
        if self.o.iter().all(|o| o.loai.la_tep()) {
            return Err("Thẻ cần ít nhất một ô không phải ảnh, file.".into());
        }
        if self.o.len() > O_TOI_DA || self.tinh_dong.len() + self.so.len() > TINH_TOI_DA {
            return Err(format!("Tối đa {O_TOI_DA} ô và {TINH_TOI_DA} phép tính."));
        }
        let (mut ma, mut ten) = (HashSet::new(), HashSet::new());
        for o in &mut self.o {
            o.ten = gon(&o.ten);
            // Ảnh, file gửi sau khi dòng đã lưu nên không bắt buộc được
            o.bat_buoc &= !o.loai.la_tep();
            o.chon = o.chon.iter().map(|c| gon(c)).filter(|c| !c.is_empty()).collect();
            let mut da = HashSet::new();
            o.chon.retain(|c| da.insert(c.to_lowercase()));
            if o.ten.is_empty() {
                return Err("Có ô chưa đặt tên.".into());
            }
            if o.loai != LoaiO::Chon {
                o.chon.clear();
            } else if o.chon.is_empty() {
                return Err(format!("Ô \"{}\" chưa có mục để chọn.", o.ten));
            } else if o.chon.len() > CHON_TOI_DA || o.chon.iter().any(|c| c.chars().count() > 100) {
                return Err(format!("Ô \"{}\": tối đa {CHON_TOI_DA} mục, mỗi mục 100 ký tự.", o.ten));
            }
        }
        for t in &mut self.tinh_dong {
            t.ten = gon(&t.ten);
        }
        let hop_le = |m: &str| (1..=8).contains(&m.len()) && m.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit());
        for (m, t) in self.o.iter().map(|o| (&o.ma, &o.ten)).chain(self.tinh_dong.iter().map(|t| (&t.ma, &t.ten))) {
            if t.is_empty() {
                return Err("Có ô tự tính chưa đặt tên.".into());
            }
            if dai(t) {
                return Err(format!("Tên ô tối đa {TEN_DAI} ký tự."));
            }
            if !hop_le(m) || !ma.insert(m.clone()) {
                return Err("Mã ô không hợp lệ. Hãy tải lại trang.".into());
            }
            if !ten.insert(t.to_lowercase()) {
                return Err(format!("Hai ô cùng tên \"{t}\"."));
            }
        }
        for s in &mut self.so {
            s.ten = gon(&s.ten);
        }
        let dieu_kien = |k: &Khi| self.o(&k.o).is_some_and(|o| match o.loai {
            LoaiO::Chon => o.chon.contains(&k.la),
            LoaiO::Tick => k.la == "1",
            _ => false,
        });
        for (i, o) in self.o.iter().enumerate() {
            // Chỉ theo ô đứng trước: không thể có hai ô chờ lẫn nhau
            if o.khi.as_ref().is_some_and(|k| !dieu_kien(k) || !self.o[..i].iter().any(|t| t.ma == k.o)) {
                return Err(format!("Ô \"{}\": điều kiện hiện phải theo một ô chọn hoặc tick đứng trước nó.", o.ten));
            }
        }
        for t in &self.tinh_dong {
            let loai = |m: &str| self.o(m).map(|o| o.loai);
            let duoc = match (loai(&t.a), loai(&t.b)) {
                (Some(LoaiO::So), Some(LoaiO::So)) => true,
                (Some(LoaiO::Gio), Some(LoaiO::Gio)) | (Some(LoaiO::Ngay), Some(LoaiO::Ngay)) => t.phep == Phep::Tru,
                _ => false,
            };
            if !duoc {
                return Err(format!("\"{}\": chọn hai ô số, hoặc hai ô giờ, hai ô ngày với phép trừ.", t.ten));
            }
        }
        let so_duoc: HashSet<String> = self.o_so().into_iter().map(|(m, _)| m).collect();
        for s in &self.so {
            if s.ten.is_empty() || dai(&s.ten) {
                return Err(format!("Số ở Tổng quan: tên từ 1 đến {TEN_DAI} ký tự."));
            }
            if s.trang_khac.is_some() {
                continue;
            }
            if s.cach.can_o_so() && !so_duoc.contains(&s.o) {
                return Err(format!("\"{}\": chưa chọn ô số để tính.", s.ten));
            }
            if s.cach == Cach::TyLe && s.khi.is_none() {
                return Err(format!("\"{}\": tỷ lệ cần một điều kiện, ví dụ Tình trạng = Xong.", s.ten));
            }
            if s.khi.as_ref().is_some_and(|k| !dieu_kien(k)) {
                return Err(format!("\"{}\": điều kiện không còn đúng với các ô.", s.ten));
            }
        }
        if self.so.iter().filter(|s| s.trang_chu).count() > TRANG_CHU_TOI_DA {
            return Err(format!("Thẻ ở Trang chủ hiện tối đa {TRANG_CHU_TOI_DA} số."));
        }
        if !self.gom.is_empty() && !self.o(&self.gom).is_some_and(|o| matches!(o.loai, LoaiO::Nguoi | LoaiO::Chon | LoaiO::ThietBi)) {
            return Err("Bảng gom theo ô Người, Chọn danh sách hoặc Thiết bị.".into());
        }
        if !self.noi.co_sheet() {
            self.noi = Noi::default();
        } else {
            if self.noi.link.is_empty() || self.noi.tab.is_empty() {
                return Err("Chưa chọn tab của Google Sheet.".into());
            }
            if !CHU_KY.iter().any(|c| c.0 == self.noi.phut) {
                self.noi.phut = 60;
            }
            let ghep = std::mem::take(&mut self.noi.ghep);
            self.noi.ghep = ghep.into_iter().map(|(o, c)| (o, gon(&c))).filter(|(o, c)| !c.is_empty() && self.o(o).is_some_and(|o| !o.loai.la_tep())).collect();
            if self.noi.ghep.is_empty() {
                return Err("Chưa ghép ô nào với cột của Google Sheet.".into());
            }
            let mut da = HashSet::new();
            if let Some(c) = self.noi.ghep.values().find(|c| !da.insert(c.to_lowercase())) {
                return Err(format!("Hai ô cùng ghép vào cột \"{c}\"."));
            }
        }
        Ok(self)
    }

    /// Kiểm một dòng người dùng gửi và đổi về dạng chuẩn. Ô ảnh, file kiểm ở máy chủ.
    pub fn doc_dong(&self, vao: &Dong) -> Result<Dong, String> {
        let mut ra = Dong::new();
        for o in self.o.iter() {
            // Ô đang ẩn thì không giữ giá trị gõ dở
            if o.khi.as_ref().is_some_and(|k| !k.dung(&ra)) {
                continue;
            }
            let v = vao.get(&o.ma).map(|v| v.trim()).unwrap_or("");
            if v.is_empty() || (o.loai == LoaiO::Tick && v != "1") {
                if o.bat_buoc {
                    return Err(if o.loai == LoaiO::Tick { format!("Chưa tick \"{}\".", o.ten) } else { format!("Chưa nhập \"{}\".", o.ten) });
                }
                continue;
            }
            let sai = |vi_du: &str| format!("\"{}\" chưa đúng. Ví dụ: {vi_du}", o.ten);
            let chuan = match o.loai {
                LoaiO::So => tinh::doc_so(v).map(|s| s.to_string()).ok_or_else(|| sai("12,5"))?,
                LoaiO::Ngay => parse_iso(v).or_else(|| parse_dmy(v)).map(|d| d.iso()).ok_or_else(|| sai("25/12/2026"))?,
                LoaiO::Gio => tinh::doc_gio(v).map(|p| format!("{:02}:{:02}", p / 60, p % 60)).ok_or_else(|| sai("08:00"))?,
                LoaiO::Chon if !o.chon.iter().any(|c| c == v) => return Err(format!("\"{}\": mục này không có trong danh sách.", o.ten)),
                _ if v.chars().count() > CHU_TOI_DA => return Err(format!("\"{}\" tối đa {CHU_TOI_DA} ký tự.", o.ten)),
                _ => v.to_string(),
            };
            ra.insert(o.ma.clone(), chuan);
        }
        if ra.is_empty() {
            return Err("Chưa nhập gì.".into());
        }
        Ok(ra)
    }

    /// Đổi một hàng của bảng ngoài (Sheet, Excel) thành dòng của thẻ. `cot`: (mã ô, vị trí cột). Chữ không đúng kiểu ô thì
    /// để trống và ghi tên ô vào `sai`, không bỏ cả dòng. `None` = hàng trống.
    pub fn tu_hang(&self, cot: &[(String, usize)], hang: &[String], sai: &mut BTreeMap<String, usize>) -> Option<Dong> {
        let mut d = Dong::new();
        for (ma, i) in cot {
            let (Some(o), Some(v)) = (self.o(ma), hang.get(*i).map(|v| v.trim()).filter(|v| !v.is_empty())) else { continue };
            // "24/12/2026 08:15:00", "08:15:00": Sheet hay kèm phần không cần
            let dau = v.split_whitespace().next().unwrap_or(v);
            let chuan = match o.loai {
                LoaiO::So => tinh::doc_so(v.trim_end_matches(['đ', '%']).trim()).map(|s| s.to_string()),
                LoaiO::Ngay => parse_iso(dau).or_else(|| parse_dmy(dau)).map(|d| d.iso()),
                LoaiO::Gio => {
                    let gio = v.split_whitespace().last().unwrap_or(v);
                    tinh::doc_gio(&gio.split(':').take(2).collect::<Vec<_>>().join(":")).map(|p| format!("{:02}:{:02}", p / 60, p % 60))
                }
                LoaiO::Chon => o.chon.iter().find(|c| c.to_lowercase() == v.to_lowercase()).cloned(),
                LoaiO::Tick => {
                    if matches!(v.to_lowercase().as_str(), "false" | "0" | "không" | "-") {
                        continue;
                    }
                    Some("1".into())
                }
                LoaiO::Anh | LoaiO::Tep => None,
                _ => Some(v.chars().take(CHU_TOI_DA).collect()),
            };
            match chuan {
                Some(c) => {
                    d.insert(ma.clone(), c);
                }
                None => *sai.entry(o.ten.clone()).or_default() += 1,
            }
        }
        (!d.is_empty()).then_some(d)
    }

    /// Giá trị của một ô (nhập hoặc tự tính) theo cách viết Việt Nam.
    pub fn hien(&self, ma: &str, d: &Dong) -> String {
        if let Some(t) = self.tinh_dong.iter().find(|t| t.ma == ma) {
            return tinh::tinh_dong(self, t, d).map(tinh::viet_so).unwrap_or_default();
        }
        let (Some(o), Some(v)) = (self.o(ma), d.get(ma)) else { return String::new() };
        match o.loai {
            LoaiO::So => v.parse().map(tinh::viet_so).unwrap_or_else(|_| v.clone()),
            LoaiO::Ngay => parse_iso(v).map(|d| d.dmy()).unwrap_or_else(|| v.clone()),
            LoaiO::Tick => "✓".into(),
            LoaiO::Anh | LoaiO::Tep => {
                let n = v.split(',').filter(|s| !s.is_empty()).count();
                format!("{n} {}", if o.loai == LoaiO::Anh { "ảnh" } else { "file" })
            }
            _ => v.clone(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn khoa_the() {
        assert!(la_khoa("tt1") && la_khoa("tt25"));
        assert!(!la_khoa("tt") && !la_khoa("tool") && !la_khoa("tt1x") && !la_khoa("events"));
        assert!(crate::apps::APPS.iter().all(|a| !la_khoa(a.key)));
    }

    #[test]
    fn moi_mau_deu_luu_duoc() {
        for m in mau::MAU {
            let t = (m.tao)();
            let s = t.clone().sach().unwrap_or_else(|e| panic!("{}: {e}", m.ten));
            assert_eq!(s, t, "{}: mẫu phải sạch sẵn", m.ten);
            for g in mau::goi_y_o(&t) {
                let mut them = t.clone();
                them.them_o(g.o.clone());
                them.sach().unwrap_or_else(|e| panic!("{} + {}: {e}", m.ten, g.o.ten));
            }
            for g in mau::goi_y_tinh(&t) {
                let mut them = t.clone();
                g.them(&mut them);
                them.sach().unwrap_or_else(|e| panic!("{} + {}: {e}", m.ten, g.ten));
            }
        }
    }

    #[test]
    fn bo_o_keo_theo_phep_tinh() {
        let mut t = (mau::MAU[0].tao)();
        let gio = t.o.iter().find(|o| o.loai == LoaiO::Gio).unwrap().ma.clone();
        t.bo_o(&gio);
        assert!(t.tinh_dong.is_empty());
        assert!(t.so.iter().all(|s| s.cach != Cach::Cong), "số cộng theo ô tự tính cũng bỏ");
        t.sach().unwrap();
    }

    #[test]
    fn doc_dong_kiem_va_doi_ve_dang_chuan() {
        let o = |ma: &str, loai, bat_buoc| O { ma: ma.into(), ten: ma.into(), loai, bat_buoc, ..Default::default() };
        let t = TheTuTao {
            ten: "Thử".into(),
            o: vec![
                o("o1", LoaiO::Ngay, true),
                o("o2", LoaiO::So, false),
                o("o3", LoaiO::Gio, false),
                O { chon: vec!["Xong".into(), "Chưa xong".into()], ..o("o4", LoaiO::Chon, true) },
                O { khi: Some(Khi { o: "o4".into(), la: "Chưa xong".into() }), ..o("o5", LoaiO::Chu, true) },
            ],
            ..Default::default()
        }
        .sach()
        .unwrap();
        let d = |v: &[(&str, &str)]| v.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect::<Dong>();
        let ra = t.doc_dong(&d(&[("o1", "25/12/2026"), ("o2", "1.234,5"), ("o3", "8:05"), ("o4", "Xong"), ("o5", "gõ dở"), ("la", "x")])).unwrap();
        assert_eq!(ra, d(&[("o1", "2026-12-25"), ("o2", "1234.5"), ("o3", "08:05"), ("o4", "Xong")]));
        assert_eq!((t.hien("o1", &ra), t.hien("o2", &ra)), ("25/12/2026".into(), "1.234,5".into()));
        assert!(t.doc_dong(&d(&[("o1", "25/12/2026"), ("o4", "Chưa xong")])).unwrap_err().contains("o5"), "ô hiện ra thì phải nhập");
        assert!(t.doc_dong(&d(&[("o1", "32/12/2026"), ("o4", "Xong")])).is_err());
        assert!(t.doc_dong(&d(&[("o1", "25/12/2026"), ("o4", "Khác")])).is_err());
    }

    #[test]
    fn cau_hinh_sai_bi_chan() {
        let t = (mau::MAU[0].tao)();
        let sua = |f: &dyn Fn(&mut TheTuTao)| {
            let mut c = t.clone();
            f(&mut c);
            c.sach()
        };
        assert!(sua(&|c| c.ten = "  ".into()).is_err());
        assert!(sua(&|c| c.o.clear()).is_err());
        assert!(sua(&|c| c.o[1].ten = c.o[0].ten.to_uppercase()).unwrap_err().contains("cùng tên"));
        assert!(sua(&|c| c.o[1].ma = c.o[0].ma.clone()).is_err());
        assert!(sua(&|c| c.tinh_dong[0].phep = Phep::Nhan).is_err(), "giờ nhân giờ không có nghĩa");
        assert!(sua(&|c| c.gom = c.o[0].ma.clone()).is_err());
        assert!(sua(&|c| c.o[0].khi = Some(Khi { o: c.o[5].ma.clone(), la: "Xong".into() })).is_err(), "điều kiện theo ô đứng sau");
    }
}
