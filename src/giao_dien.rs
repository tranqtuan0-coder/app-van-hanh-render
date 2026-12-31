//! Giao diện Admin tự đặt (Cài đặt › Cài đặt giao diện): tên app, logo, màu, tên thẻ, tên mục, thứ tự thẻ.
//!
//! Đọc được ngay ở mọi nơi, không phải chờ máy chủ: máy chủ giữ bản đang dùng trong bộ nhớ và nhúng vào mỗi trang
//! (`<script id="giao-dien">`), trình duyệt đọc lại trước khi dựng trang nên hai bên khớp nhau. Lưu xong thì tải lại trang.

use std::collections::{BTreeMap, HashSet};
use std::sync::{Arc, LazyLock, Mutex, RwLock};

use leptos::prelude::*;
use serde::{Deserialize, Serialize};

pub const TEN_DAI: usize = 40;
pub const MAU_GOC: &str = "#0f5f63";

/// Màu mặc định của thẻ, đúng `.mau-<khóa>` trong `style/tailwind.css`.
pub fn mau_goc(khoa: &str) -> &'static str {
    match khoa {
        "suachua" => "#b4410c",
        "events" => "#4b4f9c",
        "hoso" => "#1d5fa3",
        "nangluong" => "#1d7a46",
        "vattu" => "#8a5a1f",
        "baocao" => "#a1466b",
        k if crate::the_tu_tao::la_khoa(k) => MAU_THE_MOI[k[2..].parse::<usize>().unwrap_or(1).wrapping_sub(1) % MAU_THE_MOI.len()],
        _ => MAU_GOC,
    }
}

/// Trường trống hoặc không có = dùng mặc định trong code.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct GiaoDien {
    pub ten_app: String,
    /// Màu chính "#rrggbb"
    pub mau: String,
    /// Dấu thời gian của logo đang dùng; 0 = logo mặc định. Không lưu trong cấu hình.
    pub logo: i64,
    /// Dấu thời gian của biểu tượng trên màn hình điện thoại; 0 = chưa đặt riêng. Không lưu trong cấu hình.
    pub bieu_tuong: i64,
    /// Khóa thẻ (`apps::APPS`) hoặc đường dẫn mục (`/equipment`) → tên
    pub ten: BTreeMap<String, String>,
    /// Khóa thẻ → màu "#rrggbb"
    pub mau_the: BTreeMap<String, String>,
    pub thu_tu: Vec<String>,
    /// Các thẻ tự tạo đang có (Cài đặt dữ liệu › Thêm thẻ), lấy từ bảng `the_tu_tao`. Không lưu trong cấu hình.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub the_moi: Vec<TheMoi>,
    /// "<loại nguồn>:<nội dung>" → tên cột trong file của người dùng, chỉ khi khác tên trong app. Không lưu trong cấu hình.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub cot: BTreeMap<String, String>,
}

/// Phần của một thẻ tự tạo mà menu, Trang chủ và quyền cần biết ngay.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct TheMoi {
    /// `tt` + số
    pub khoa: String,
    pub ten: String,
    /// Chữ trên nút và mục con: "báo cáo"
    pub goi: String,
}

/// Màu lúc mới tạo của thẻ tự tạo: khác màu các thẻ có sẵn, xoay vòng theo số của thẻ.
pub const MAU_THE_MOI: [&str; 6] = ["#6b3fa0", "#9d2463", "#0b6b8a", "#7a4a12", "#4d6b1f", "#8a2f2f"];

static DANG: LazyLock<RwLock<Arc<GiaoDien>>> = LazyLock::new(Default::default);

pub fn dang() -> Arc<GiaoDien> {
    DANG.read().unwrap_or_else(|e| e.into_inner()).clone()
}

pub fn dat(g: GiaoDien) {
    *DANG.write().unwrap_or_else(|e| e.into_inner()) = Arc::new(g);
}

static LAN: LazyLock<ArcRwSignal<u32>> = LazyLock::new(|| ArcRwSignal::new(0));

/// Menu, logo, tên app gọi hàm này trong khối tự vẽ lại: Admin lưu giao diện thì đổi ngay, không tải lại trang.
pub fn theo_doi() {
    if cfg!(feature = "hydrate") {
        LAN.track();
    }
}

/// Trình duyệt: vừa lưu giao diện mới. Màu nằm trong thẻ `<style id="mau-rieng">` ở đầu trang.
pub fn dat_moi(g: GiaoDien) {
    #[cfg(feature = "hydrate")]
    if let Some(s) = document().get_element_by_id("mau-rieng") {
        s.set_text_content(Some(&g.css()));
    }
    dat(g);
    LAN.update(|l| *l += 1);
}

/// Giữ một bản của mỗi tên đã dùng để trả về `&'static str` như các hằng tên trong code. Số tên chỉ tăng khi Admin đổi tên.
pub fn giu(s: &str) -> &'static str {
    static TEN: LazyLock<Mutex<HashSet<&'static str>>> = LazyLock::new(Default::default);
    let mut t = TEN.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(c) = t.get(s) {
        return c;
    }
    let c: &'static str = Box::leak(s.to_string().into_boxed_str());
    t.insert(c);
    c
}

/// Biểu tượng khi thêm app vào màn hình chính. Số bản đổi theo mỗi lần đổi biểu tượng hoặc logo, để máy không dùng ảnh cũ.
pub fn dia_chi_bieu_tuong() -> String {
    let g = dang();
    format!("/bieu-tuong?v={}-{}", g.bieu_tuong, g.logo)
}

pub fn ten_app() -> &'static str {
    match dang().ten_app.as_str() {
        "" => crate::home::config::APP_NAME,
        t => giu(t),
    }
}

/// Tên Admin đã đặt cho một thẻ hoặc một mục.
pub fn ten_rieng(khoa: &str) -> Option<&'static str> {
    dang().ten.get(khoa).filter(|t| !t.is_empty()).map(|t| giu(t))
}

/// Tên một mục (theo đường dẫn), chưa đổi thì là `goc`.
pub fn ten_muc(href: &str, goc: &'static str) -> &'static str {
    ten_rieng(href).unwrap_or(goc)
}

/// Các nội dung có bộ lọc: nhãn bộ lọc và đầu cột ghi theo tên cột trong file.
pub const NHOM: &str = "equipment:NHÓM THIẾT BỊ";
pub const LOAI: &str = "equipment:LOẠI";
pub const VI_TRI: &str = "equipment:VỊ TRÍ";
pub const TAN_SUAT: &str = "equipment:TẦN SUẤT BẢO TRÌ";
pub const NHOM_VAT_TU: &str = "vat_tu:NHÓM";
pub const LOAI_HO_SO: &str = "hoso:Loại hồ sơ";
pub const NHOM_HUONG_DAN: &str = "huongdan:Nhóm";
pub const THIET_BI_HUONG_DAN: &str = "huongdan:Mã thiết bị";

/// Tên cột trong file (file ghi "Bộ phận" thì là "Bộ phận"); file dùng đúng tên của app thì là `goc`.
pub fn ten_cot(khoa: &str, goc: &'static str) -> &'static str {
    dang().cot.get(khoa).map_or(goc, |t| giu(t))
}

/// Đầu cột, nhãn ô nhập theo tên cột trong file: Danh sách thiết bị, Vật tư, Hồ sơ, Hướng dẫn. `khoa` là tên ở phần ghép cột.
pub fn cot_tb(khoa: &str, goc: &'static str) -> &'static str {
    ten_cot(&format!("equipment:{khoa}"), goc)
}
pub fn cot_vt(khoa: &str, goc: &'static str) -> &'static str {
    ten_cot(&format!("vat_tu:{khoa}"), goc)
}
pub fn cot_hs(khoa: &str, goc: &'static str) -> &'static str {
    ten_cot(&format!("hoso:{khoa}"), goc)
}
pub fn cot_hd(khoa: &str, goc: &'static str) -> &'static str {
    ten_cot(&format!("huongdan:{khoa}"), goc)
}

/// Nhãn kèm phần đuôi: "Tên máy *".
pub fn them(ten: &str, duoi: &str) -> &'static str {
    giu(&format!("{ten}{duoi}"))
}

/// Đầu cột của file Excel / CSV tải về. `doi`: (đầu cột của app, khóa ghép cột).
pub fn dau_tai_ve(dau: &mut [String], doi: &[(&str, &str)]) {
    for d in dau {
        if let Some(t) = doi.iter().find(|x| x.0 == d).and_then(|x| dang().cot.get(x.1).cloned()) {
            *d = t;
        }
    }
}

/// Mục đầu của ô lọc: "Tất cả bộ phận".
pub fn tat_ca(khoa: &str, goc: &'static str) -> &'static str {
    dang().cot.get(khoa).map_or(goc, |t| {
        let mut c = t.chars();
        let dau = c.next().map(|c| c.to_lowercase().to_string()).unwrap_or_default();
        // Chữ viết tắt ("ID máy", "BP") giữ nguyên
        giu(&if c.clone().next().is_some_and(char::is_uppercase) { format!("Tất cả {t}") } else { format!("Tất cả {dau}{}", c.as_str()) })
    })
}

/// Chữ in hoa cho menu.
pub fn hoa(s: &str) -> &'static str {
    giu(&s.to_uppercase())
}

pub fn doc_mau(s: &str) -> Option<[u8; 3]> {
    let h = s.strip_prefix('#').filter(|h| h.len() == 6 && h.is_ascii())?;
    let so = |i: usize| u8::from_str_radix(&h[i..i + 2], 16).ok();
    Some([so(0)?, so(2)?, so(4)?])
}

fn viet_mau(m: [u8; 3]) -> String {
    format!("#{:02x}{:02x}{:02x}", m[0], m[1], m[2])
}

/// Trộn `phan` phần trăm của `a` với phần còn lại của `b`.
fn tron(a: [u8; 3], b: [u8; 3], phan: u32) -> [u8; 3] {
    std::array::from_fn(|i| ((a[i] as u32 * phan + b[i] as u32 * (100 - phan) + 50) / 100) as u8)
}

fn do_sang(m: [u8; 3]) -> f64 {
    let k = m.map(|c| {
        let c = c as f64 / 255.0;
        if c <= 0.03928 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
    });
    0.2126 * k[0] + 0.7152 * k[1] + 0.0722 * k[2]
}

fn tuong_phan(a: [u8; 3], b: [u8; 3]) -> f64 {
    let (x, y) = (do_sang(a), do_sang(b));
    (x.max(y) + 0.05) / (x.min(y) + 0.05)
}

const TRANG: [u8; 3] = [255; 3];
const DEN: [u8; 3] = [0; 3];

/// Làm đậm dần cho tới khi chữ trắng trên màu này (và chữ màu này trên nền trắng) đọc được: tương phản từ 4,5.
fn du_dam(mut m: [u8; 3]) -> [u8; 3] {
    while tuong_phan(m, TRANG) < 4.5 {
        m = tron(m, DEN, 94);
    }
    m
}

/// Ba biến màu của một thẻ, đã chỉnh cho đọc được chữ.
pub fn bien_mau(mau: &str) -> Option<String> {
    let m = du_dam(doc_mau(mau)?);
    Some(format!("--app:{};--app-bg:{};--app-on:#ffffff", viet_mau(m), viet_mau(tron(m, TRANG, 7))))
}

impl GiaoDien {
    /// CSS thay các biến màu trong `style/tailwind.css`. Rỗng khi chưa đổi màu nào.
    pub fn css(&self) -> String {
        let mut css = String::new();
        if let Some(m) = doc_mau(&self.mau) {
            let m = du_dam(m);
            let (chinh, dam, toi) = (viet_mau(m), viet_mau(tron(m, DEN, 83)), viet_mau(tron(m, DEN, 60)));
            let (nen, nhat) = (viet_mau(tron(m, TRANG, 12)), viet_mau(tron(m, TRANG, 6)));
            css += &format!(
                ":root{{--color-ui-accent:{dam};--color-ui-accent-2:{chinh};--color-ui-accent-dark:{toi};--color-ui-accent-bg:{nen};\
                 --color-ui-accent-bg-soft:{nhat};--color-cyan-100:{toi};--color-cyan-200:{toi};--color-cyan-300:{dam};\
                 --color-cyan-400:{chinh};--color-cyan-500:{chinh}}}"
            );
        }
        // Thẻ tự tạo không có màu trong `style/tailwind.css`: chưa đặt màu thì dùng màu lúc mới tạo
        let moi = self.the_moi.iter().filter(|t| !self.mau_the.contains_key(&t.khoa)).map(|t| (t.khoa.as_str(), mau_goc(&t.khoa)));
        for (khoa, mau) in self.mau_the.iter().map(|(k, m)| (k.as_str(), m.as_str())).chain(moi) {
            if let Some(bien) = bien_mau(mau).filter(|_| khoa.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')) {
                css += &format!(".mau-{khoa}{{{bien}}}");
            }
        }
        css
    }

    /// Kiểm và dọn trước khi lưu: cắt khoảng trắng, bỏ tên trùng mặc định, báo lỗi tên trùng nhau và màu sai.
    pub fn sach(mut self) -> Result<Self, String> {
        use crate::components::nav::{card_keys, card_name_goc, muc_goc};
        let the = card_keys();
        let gon = |s: &str| s.split_whitespace().collect::<Vec<_>>().join(" ");
        self.logo = 0;
        self.bieu_tuong = 0;
        self.the_moi.clear();
        self.cot.clear();
        self.ten_app = gon(&self.ten_app);
        if self.ten_app == crate::home::config::APP_NAME {
            self.ten_app.clear();
        }
        let mut ten = BTreeMap::new();
        for (k, v) in &self.ten {
            let v = gon(v);
            let goc = if k.starts_with('/') { muc_goc(k) } else { the.iter().find(|c| *c == k).map(|c| card_name_goc(c)) };
            let Some(goc) = goc else { return Err("Có mục không còn trong app. Hãy tải lại trang.".into()) };
            if !v.is_empty() && v != goc {
                ten.insert(k.clone(), v);
            }
        }
        self.ten = ten;
        if self.ten.values().chain([&self.ten_app]).any(|t| t.chars().count() > TEN_DAI || t.chars().any(char::is_control)) {
            return Err(format!("Tên tối đa {TEN_DAI} ký tự."));
        }
        let mut da = HashSet::new();
        for k in the.iter().copied() {
            let t = self.ten.get(k).map_or(card_name_goc(k), |t| t.as_str());
            if !da.insert(t.to_lowercase()) {
                return Err(format!("Hai thẻ cùng tên \"{t}\"."));
            }
        }
        self.mau_the.retain(|_, m| !m.is_empty());
        if self.mau_the.keys().any(|k| !the.contains(&k.as_str())) || self.thu_tu.iter().any(|k| !the.contains(&k.as_str())) {
            return Err("Có thẻ không còn trong app. Hãy tải lại trang.".into());
        }
        if self.mau_the.values().chain((!self.mau.is_empty()).then_some(&self.mau)).any(|m| doc_mau(m).is_none()) {
            return Err("Màu không hợp lệ.".into());
        }
        Ok(self)
    }

    /// Nội dung thẻ `<script id="giao-dien">`. Dấu `<` viết thoát để tên không đóng được thẻ script.
    ///
    /// `da_vao`: người mở trang đã đăng nhập. Chưa thì bỏ thẻ tự tạo, tên thẻ là việc nội bộ.
    pub fn nhung(&self, da_vao: bool) -> String {
        if !da_vao {
            let mut g = self.clone();
            g.the_moi.clear();
            g.cot.clear();
            g.mau_the.retain(|k, _| !crate::the_tu_tao::la_khoa(k));
            g.thu_tu.retain(|k| !crate::the_tu_tao::la_khoa(k));
            return g.nhung(true);
        }
        leptos::serde_json::to_string(self).unwrap_or_default().replace('<', "\\u003c")
    }
}

/// Trình duyệt: đọc bản máy chủ nhúng trong trang. Gọi trước khi dựng trang.
#[cfg(feature = "hydrate")]
pub fn nap_tu_trang() {
    let chu = leptos::prelude::document().get_element_by_id("giao-dien").and_then(|e| e.text_content());
    if let Some(g) = chu.and_then(|c| leptos::serde_json::from_str(&c).ok()) {
        dat(g);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mau_sang_van_doc_duoc_chu_trang() {
        for m in ["#ffff00", "#ffffff", "#0f5f63", "#ff8800"] {
            let d = du_dam(doc_mau(m).unwrap());
            assert!(tuong_phan(d, TRANG) >= 4.5, "{m}");
        }
        assert_eq!(viet_mau(du_dam(doc_mau(MAU_GOC).unwrap())), MAU_GOC, "màu đủ đậm thì giữ nguyên");
        for m in ["", "0f5f63", "#0f5f6", "#0f5f6g", "#éééé"] {
            assert!(doc_mau(m).is_none(), "{m}");
        }
    }

    #[test]
    fn nhan_loc_theo_ten_cot_trong_file() {
        let cu = dang();
        dat(GiaoDien { cot: [(NHOM.to_string(), "Bộ phận".to_string()), (LOAI.into(), "ID máy".into())].into(), ..Default::default() });
        assert_eq!((ten_cot(NHOM, "Nhóm thiết bị"), tat_ca(NHOM, "Tất cả nhóm")), ("Bộ phận", "Tất cả bộ phận"));
        assert_eq!((ten_cot(VI_TRI, "Vị trí"), tat_ca(VI_TRI, "Tất cả vị trí")), ("Vị trí", "Tất cả vị trí"));
        assert_eq!(tat_ca(LOAI, "Tất cả loại"), "Tất cả ID máy");
        assert!(!dang().nhung(false).contains("Bộ phận"), "chưa đăng nhập thì không lộ tên cột");
        assert!(dang().nhung(true).contains("Bộ phận"));
        dat((*cu).clone());
    }

    #[test]
    fn mau_goc_dung_voi_css() {
        let css = include_str!("../style/tailwind.css");
        for k in crate::components::nav::CARD_KEYS {
            assert!(css.contains(&format!(".mau-{k} {{ --app: {};", mau_goc(k))), "{k}");
        }
    }

    #[test]
    fn css_chi_co_mau_da_dat() {
        assert_eq!(GiaoDien::default().css(), "");
        let g = GiaoDien { mau_the: [("events".to_string(), "#4b4f9c".to_string()), ("x}{".into(), "#4b4f9c".into())].into(), ..Default::default() };
        assert_eq!(g.css(), ".mau-events{--app:#4b4f9c;--app-bg:#f2f3f8;--app-on:#ffffff}");
    }

    #[test]
    fn kiem_ten_truoc_khi_luu() {
        let g = |ds: &[(&str, &str)]| GiaoDien { ten: ds.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect(), ..Default::default() };
        let ra = g(&[("hoso", "  Tài liệu   kỹ thuật "), ("events", "Lịch tiệc"), ("/equipment", "")]).sach().unwrap();
        assert_eq!(ra.ten, [("hoso".to_string(), "Tài liệu kỹ thuật".to_string())].into());
        assert!(g(&[("hoso", "lịch tiệc")]).sach().unwrap_err().contains("cùng tên"));
        assert!(g(&[("hoso", &"x".repeat(41))]).sach().is_err());
        assert!(g(&[("/khong-co", "x")]).sach().is_err());
        // Đổi chỗ tên hai thẻ cho nhau thì được
        assert!(g(&[("hoso", "Lịch tiệc"), ("events", "Hồ sơ")]).sach().is_ok());
        assert!(GiaoDien { mau: "red".into(), ..Default::default() }.sach().is_err());
    }

    #[test]
    fn ten_khong_dong_duoc_the_script() {
        let g = GiaoDien { ten_app: "</script><b>".into(), ..Default::default() };
        assert!(!g.nhung(true).contains('<'));
        assert_eq!(serde_json::from_str::<GiaoDien>(&g.nhung(true)).unwrap(), g);
    }
}
