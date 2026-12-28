//! Bản mô tả hình của một slide. Ảnh xem trước trên app (SVG) và file PowerPoint cùng vẽ từ đây nên giống nhau.
//! Đơn vị: inch, khổ 13,333 × 7,5. Màu: mã hex không có dấu #.

pub const RONG: f64 = 13.333;
pub const CAO: f64 = 7.5;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Khung {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

pub const fn k(x: f64, y: f64, w: f64, h: f64) -> Khung {
    Khung { x, y, w, h }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Can {
    #[default]
    Trai,
    Giua,
    Phai,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Doc {
    Tren,
    #[default]
    Giua,
    Duoi,
}

/// Ô chữ này là gì trong PowerPoint: tiêu đề và dòng phụ là ô có sẵn của bố cục.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum VaiTro {
    #[default]
    Thuong,
    TieuDe,
    Phu,
    SoTrang,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Nen {
    Mau(String),
    /// Chuyển màu, góc theo độ (0 = trái sang phải, 90 = trên xuống)
    Chuyen(Vec<String>, u32),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Doan {
    pub chu: String,
    pub co: f64,
    pub dam: bool,
    pub mau: String,
    /// Có dấu chấm đầu dòng
    pub cham: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Chu {
    pub o: Khung,
    pub doan: Vec<Doan>,
    pub can: Can,
    pub doc: Doc,
    pub vai: VaiTro,
}

#[derive(Clone, Debug, PartialEq)]
pub struct OBang {
    pub chu: String,
    pub dam: bool,
    pub mau: String,
    pub nen: Option<String>,
    pub can: Can,
}

#[derive(Clone, Debug, PartialEq)]
pub struct BangVe {
    pub o: Khung,
    pub cot: Vec<f64>,
    pub cao: f64,
    pub co: f64,
    pub dong: Vec<Vec<OBang>>,
    pub mau_vien: String,
    /// Kẻ đủ bốn cạnh; không thì chỉ kẻ dưới mỗi dòng
    pub vien_du: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KieuBieuDo {
    Cot,
    CotChong,
    Ngang,
    Duong,
    Vung,
    Tron,
}

#[derive(Clone, Debug, PartialEq)]
pub struct BieuDo {
    pub o: Khung,
    pub kieu: KieuBieuDo,
    pub nhan: Vec<String>,
    /// (tên, màu, giá trị). Tròn: một chuỗi, màu từng phần ở `mau_phan`
    pub chuoi: Vec<(String, String, Vec<Option<f64>>)>,
    pub mau_phan: Vec<String>,
    /// Đường ngang mức trung bình: (tên, màu, giá trị)
    pub duong: Option<(String, String, f64)>,
    pub chu_giai: bool,
    /// Ghi số trên từng cột
    pub so: bool,
    /// Cỡ chữ nhãn trục; chú giải lớn hơn một cỡ
    pub co: f64,
    /// Tròn: chỉ vẽ nửa trên (đồng hồ). Phần cuối có màu rỗng là nửa ẩn
    pub nua: bool,
    pub mau_chu: String,
    pub mau_mo: String,
    pub mau_luoi: String,
    pub mau_nen: String,
    pub vien: Option<String>,
    pub mo_ta: String,
}

impl BieuDo {
    /// Toàn số nguyên, lớn nhất tới 5: trục số chia từng đơn vị, chia nhỏ hơn thì nhãn lặp lại.
    pub fn nguyen_nho(&self) -> bool {
        self.kieu != KieuBieuDo::CotChong && self.chuoi.iter().flat_map(|c| &c.2).flatten().all(|v| v.fract() == 0.0 && (0.0..=5.0).contains(v))
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Hinh {
    O { o: Khung, nen: Option<Nen>, vien: Option<(String, f64)>, bo: f64, bong: bool },
    Elip { o: Khung, nen: Option<String>, vien: Option<(String, f64)> },
    Net { o: Khung, mau: String, day: f64, mui: bool },
    Chu(Chu),
    Bang(BangVe),
    BieuDo(BieuDo),
    Anh(AnhVe),
}

/// Ảnh; khung khác tỷ lệ ảnh thì cắt phần thừa hai bên, ảnh nằm giữa.
#[derive(Clone, Debug, PartialEq)]
pub struct AnhVe {
    pub o: Khung,
    pub id: String,
    pub rong: u32,
    pub cao: u32,
    pub mo_ta: String,
}

impl AnhVe {
    /// Phần cắt mỗi bên (ngang, dọc), theo tỷ lệ của ảnh gốc.
    #[cfg(feature = "ssr")]
    pub fn cat(&self) -> (f64, f64) {
        let (anh, khung) = (self.rong as f64 / self.cao as f64, self.o.w / self.o.h);
        if anh > khung { ((1.0 - khung / anh) / 2.0, 0.0) } else { (0.0, (1.0 - anh / khung) / 2.0) }
    }
}

/// Khung lớn nhất nằm giữa `o` mà ảnh hiện đủ, không cắt.
pub fn vua_khung(o: Khung, rong: u32, cao: u32) -> Khung {
    let t = (o.w / rong as f64).min(o.h / cao as f64);
    let (w, h) = (rong as f64 * t, cao as f64 * t);
    k(o.x + (o.w - w) / 2.0, o.y + (o.h - h) / 2.0, w, h)
}

/// Một slide đã xếp hình: `nen` và `bo_cuc` nằm ở bố cục (layout), `hinh` nằm trên slide.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Trang {
    pub nen: String,
    pub bo_cuc: Vec<Hinh>,
    pub hinh: Vec<Hinh>,
    pub bia: bool,
    pub an: bool,
    pub ghi_chu: String,
}

/// Thu nhỏ hình về phía góc (x, y), cả cỡ chữ.
pub fn thu_nho(hinh: &mut [Hinh], x: f64, y: f64, f: f64) {
    let r = |o: &mut Khung| *o = k(x + (o.x - x) * f, y + (o.y - y) * f, o.w * f, o.h * f);
    for h in hinh {
        match h {
            Hinh::O { o, bo, .. } => {
                r(o);
                *bo *= f;
            }
            Hinh::Elip { o, .. } | Hinh::Net { o, .. } => r(o),
            Hinh::Chu(c) => {
                r(&mut c.o);
                c.doan.iter_mut().for_each(|d| d.co *= f);
            }
            Hinh::Bang(b) => {
                r(&mut b.o);
                b.cot.iter_mut().for_each(|c| *c *= f);
                (b.cao, b.co) = (b.cao * f, b.co * f);
            }
            Hinh::BieuDo(b) => {
                r(&mut b.o);
                b.co *= f;
            }
            Hinh::Anh(a) => r(&mut a.o),
        }
    }
}

// ---- màu

fn kenh(m: &str) -> [f64; 3] {
    [0, 2, 4].map(|i| m.get(i..i + 2).and_then(|x| u8::from_str_radix(x, 16).ok()).unwrap_or(0) as f64)
}

pub fn do_sang(m: &str) -> f64 {
    let v = kenh(m).map(|c| c / 255.0).map(|x| if x <= 0.03928 { x / 12.92 } else { ((x + 0.055) / 1.055).powf(2.4) });
    0.2126 * v[0] + 0.7152 * v[1] + 0.0722 * v[2]
}

pub fn tuong_phan(a: &str, b: &str) -> f64 {
    let (a, b) = (do_sang(a), do_sang(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

pub fn tron(a: &str, b: &str, t: f64) -> String {
    let (a, b) = (kenh(a), kenh(b));
    (0..3).map(|i| format!("{:02X}", (a[i] * (1.0 - t) + b[i] * t).round() as u8)).collect()
}

/// Chữ trên nền `nen`: đậm hoặc trắng, bên nào rõ hơn.
pub fn chu_tren(nen: &str) -> String {
    if tuong_phan("16202A", nen) >= tuong_phan("FFFFFF", nen) { "16202A" } else { "FFFFFF" }.into()
}

/// Giữ màu nếu đọc rõ trên nền (từ 4,5 lần), không thì kéo dần về phía đậm hoặc trắng tới khi rõ.
pub fn doc_ro(mau: &str, nen: &str) -> String {
    let dich = chu_tren(nen);
    (0..=10).map(|i| tron(mau, &dich, i as f64 / 10.0)).find(|m| tuong_phan(m, nen) >= 4.5).unwrap_or(dich)
}

/// Chữ chính trên nền: giữ màu nếu đọc rõ, không thì đậm hẳn hoặc trắng.
pub fn chu_ro(mau: &str, nen: &str) -> String {
    if tuong_phan(mau, nen) >= 4.5 { mau.into() } else { chu_tren(nen) }
}

// ---- đo chữ (Arial, ước lượng)

/// Bề rộng chữ theo inch.
pub fn rong_chu(s: &str, co: f64, dam: bool) -> f64 {
    let em: f64 = s
        .chars()
        .map(|c| match c {
            'i' | 'j' | 'l' | '|' | '\'' | 'í' | 'ì' | 'ị' | 'ỉ' | 'ĩ' => 0.24,
            '.' | ',' | ':' | ';' | ' ' | 'f' | 't' | 'I' | '!' | '·' | '/' => 0.29,
            'r' | '-' | '(' | ')' => 0.34,
            'm' | 'M' | 'w' | '%' => 0.86,
            'W' => 0.95,
            '0'..='9' => 0.556,
            c if c.is_uppercase() => 0.71,
            _ => 0.55,
        })
        .sum();
    em * co / 72.0 * if dam { 1.06 } else { 1.0 }
}

/// Ngắt dòng theo từ trong bề rộng `w`.
pub fn ngat_dong(s: &str, co: f64, dam: bool, w: f64) -> Vec<String> {
    let mut ra: Vec<String> = Vec::new();
    for doan in s.split('\n') {
        let mut dong = String::new();
        for tu in doan.split_whitespace() {
            let moi = if dong.is_empty() { tu.to_string() } else { format!("{dong} {tu}") };
            if dong.is_empty() || rong_chu(&moi, co, dam) <= w {
                dong = moi;
            } else {
                ra.push(std::mem::replace(&mut dong, tu.to_string()));
            }
        }
        ra.push(dong);
    }
    ra
}

/// Cỡ chữ lớn nhất không quá `co` để chữ nằm gọn một dòng.
pub fn co_vua(s: &str, co: f64, dam: bool, w: f64) -> f64 {
    let r = rong_chu(s, co, dam);
    if r <= w { co } else { (co * w / r).floor().max(10.0) }
}

/// Cắt chữ cho vừa `dong` dòng, thêm "…".
pub fn cat_vua(s: &str, co: f64, dam: bool, w: f64, dong: usize) -> String {
    let d = ngat_dong(s, co, dam, w);
    if d.len() <= dong && d.iter().all(|x| rong_chu(x, co, dam) <= w * 1.02) {
        return s.to_string();
    }
    let mut c: Vec<char> = d.into_iter().take(dong).collect::<Vec<_>>().join(" ").chars().collect();
    while c.len() > 1 {
        let t = format!("{}…", c.iter().collect::<String>().trim_end());
        let n = ngat_dong(&t, co, dam, w);
        if n.len() <= dong && n.iter().all(|x| rong_chu(x, co, dam) <= w) {
            return t;
        }
        c.pop();
    }
    "…".into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chu_luon_doc_ro_tren_nen() {
        for nen in ["FFFFFF", "242424", "7B1E3A", "E0A526", "FBF5A3", "303030", "8E8E8E"] {
            assert!(tuong_phan(&chu_tren(nen), nen) >= 4.5, "{nen}");
            for mau in ["7B1E3A", "F04E30", "0F5F63", "FFD21F", "FFFFFF", "16202A"] {
                assert!(tuong_phan(&doc_ro(mau, nen), nen) >= 4.5, "{mau} trên {nen}");
            }
        }
        assert_eq!(doc_ro("0F5F63", "FFFFFF"), "0F5F63", "đã rõ thì giữ nguyên");
    }

    #[test]
    fn cat_chu_vua_khung() {
        let s = "Bơm nước cấp số 1 khu tầng hầm phía sau nhà để xe";
        let c = cat_vua(s, 14.0, false, 2.0, 1);
        assert!(c.ends_with('…') && rong_chu(&c, 14.0, false) <= 2.0);
        assert_eq!(cat_vua("Ngắn", 14.0, false, 2.0, 1), "Ngắn");
        assert!(ngat_dong(s, 14.0, false, 2.0).len() >= 2);
        assert!(co_vua("123.456.789 đ", 38.0, true, 2.0) < 38.0);
    }
}
