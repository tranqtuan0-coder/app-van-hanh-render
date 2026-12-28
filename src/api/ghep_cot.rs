//! Ghép cột của một nguồn: người dùng chọn cột nào trong file là nội dung nào của app (28/12/2026: "không ép cứng bất kỳ 1 file nội dung nào ở trong code").

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// Khóa cột của app → tên cột trong file. Chuỗi rỗng = người dùng chọn không lấy cột này; `TINH` = app tự tính.
pub type Ghep = BTreeMap<String, String>;

/// File không có cột, app tự tính: "=TÍNH", kèm một số nếu cách tính cần ("=TÍNH 2.500").
pub const TINH: &str = "=TÍNH";

/// Phần số đi kèm khi nội dung này do app tính; `None` = không phải.
pub fn la_tinh(v: &str) -> Option<&str> {
    v.strip_prefix(TINH).map(str::trim)
}

/// Lấy từ một cột có thật trong file.
pub fn la_cot(v: &str) -> bool {
    !v.is_empty() && la_tinh(v).is_none()
}

/// Số gõ kiểu Việt Nam: "2.500" = 2500, "1,5" = 1.5. Chỉ nhận số lớn hơn 0.
pub fn so_viet(s: &str) -> Option<f64> {
    let s: String = s.chars().filter(|c| !c.is_whitespace()).collect();
    let nghin = s.contains(',') || s.split('.').skip(1).all(|p| p.len() == 3);
    let s = if nghin { s.replace('.', "").replace(',', ".") } else { s };
    s.parse::<f64>().ok().filter(|x| x.is_finite() && *x > 0.0)
}

/// Cách app tính một nội dung mà file không có.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CachTinh {
    /// "CHỈ SỐ MỚI trừ chỉ số hôm trước"
    pub cach: String,
    /// Khóa các nội dung dùng để tính
    pub tu: Vec<String>,
    /// Phải có đủ `tu`; không thì có một nội dung là tính được
    pub du: bool,
    /// Số người dùng phải nhập: (tên, số điền sẵn)
    pub so: Option<(String, String)>,
}

/// Một nội dung app cần.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct CotCan {
    pub khoa: String,
    pub ten: String,
    pub bat_buoc: bool,
    /// Tên khác hay gặp, để đoán cột
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub khac: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tinh: Option<CachTinh>,
}

/// Các cột của một file và cách ghép app đề nghị.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct GhepXem {
    /// Không đọc được file
    pub loi: String,
    pub can: Vec<CotCan>,
    pub tieu_de: Vec<String>,
    /// Ô có chữ đầu tiên của từng cột trong `tieu_de`
    pub mau: Vec<String>,
    pub ghep: Ghep,
    /// Các khóa app chỉ đoán theo tên gần giống
    pub doan: Vec<String>,
    /// Các khóa đã chọn cột mà cột đó không còn trong file
    pub mat: Vec<String>,
}

/// Một tab Google Sheet mà Admin chọn làm nguồn (Hồ sơ, Sửa chữa).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct NguonFile {
    pub sheet: String,
    pub tab: String,
    /// Hàng tiêu đề, đếm từ 1; 0 = app tự tìm
    pub hang: i32,
    /// `Ghep` dạng JSON; rỗng = theo tên cột quen
    pub ghep: String,
}

/// Các tab của file, hàng tiêu đề và các cột của tab đang chọn.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TabCotXem {
    pub tabs: Vec<String>,
    /// Tab đang chọn; rỗng = trong file không có tab đã ghi, phải chọn lại
    pub tab: String,
    pub hang: i32,
    pub xem: GhepXem,
}

impl GhepXem {
    /// Tên các nội dung bắt buộc chưa chọn cột, và nội dung chọn tính trên app mà chưa đủ số để tính.
    pub fn thieu(&self, g: &Ghep) -> Vec<String> {
        self.can.iter().filter(|c| (c.bat_buoc || g.get(&c.khoa).is_some_and(|v| la_tinh(v).is_some())) && !self.co(g, c)).map(|c| c.ten.clone()).collect()
    }

    /// Có cột trong file, hoặc tính được.
    pub fn co(&self, g: &Ghep, c: &CotCan) -> bool {
        let Some(v) = g.get(&c.khoa).filter(|v| !v.is_empty()) else { return false };
        let Some(so) = la_tinh(v) else { return true };
        let Some(t) = &c.tinh else { return false };
        let mut tu = t.tu.iter().map(|k| self.can.iter().find(|c| c.khoa == *k).is_some_and(|c| self.co(g, c)));
        (t.so.is_none() || so_viet(so).is_some()) && if t.tu.is_empty() || t.du { tu.all(|x| x) } else { tu.any(|x| x) }
    }

    pub fn so_ghep(&self, g: &Ghep) -> usize {
        self.can.iter().filter(|c| g.get(&c.khoa).is_some_and(|t| !t.is_empty())).count()
    }
}

/// Chọn cột `tieu_de` cho `khoa`. Một cột của file chỉ dùng cho một nội dung nên nơi đang giữ cột đó thành chưa chọn.
pub fn chon(g: &mut Ghep, khoa: &str, tieu_de: &str) {
    if la_cot(tieu_de) {
        g.values_mut().filter(|t| *t == tieu_de).for_each(String::clear);
    }
    g.insert(khoa.into(), tieu_de.into());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chon_cot_khong_dung_hai_lan() {
        let c = |k: &str, b| CotCan { khoa: k.into(), ten: k.to_lowercase(), bat_buoc: b, ..Default::default() };
        let x = GhepXem { can: vec![c("A", true), c("B", false)], ..Default::default() };
        let mut g = Ghep::new();
        assert_eq!(x.thieu(&g), ["a"]);
        chon(&mut g, "A", "Cột 1");
        assert!(x.thieu(&g).is_empty());
        chon(&mut g, "B", "Cột 1");
        assert_eq!((g["A"].as_str(), g["B"].as_str(), x.so_ghep(&g)), ("", "Cột 1", 1));
        assert_eq!(x.thieu(&g), ["a"]);
    }

    #[test]
    fn so_go_kieu_viet_nam() {
        assert_eq!(["2.500", "1,5", "1.234,5", "12.5", " 40 ", "1.234.567"].map(so_viet), [Some(2500.0), Some(1.5), Some(1234.5), Some(12.5), Some(40.0), Some(1234567.0)]);
        assert_eq!(["", "0", "-3", "x"].map(so_viet), [None; 4]);
    }

    #[test]
    fn tinh_tren_app_can_du_so() {
        let c = |k: &str, b, tinh| CotCan { khoa: k.into(), ten: k.into(), bat_buoc: b, tinh, ..Default::default() };
        let t = |tu: &[&str], du, so: Option<&str>| Some(CachTinh { tu: tu.iter().map(|s| s.to_string()).collect(), du, so: so.map(|s| (s.into(), String::new())), ..Default::default() });
        let x = GhepXem { can: vec![c("CS", false, None), c("TỔNG", true, t(&["CS"], false, None)), c("GIÁ", false, t(&[], false, Some("Đơn giá"))), c("TIỀN", false, t(&["TỔNG", "GIÁ"], true, None))], ..Default::default() };
        let mut g = Ghep::new();
        for k in ["TỔNG", "GIÁ", "TIỀN"] {
            chon(&mut g, k, TINH);
        }
        // Hai nội dung cùng tính trên app không đẩy nhau ra
        assert_eq!((g["TỔNG"].as_str(), x.thieu(&g)), (TINH, vec!["TỔNG".to_string(), "GIÁ".into(), "TIỀN".into()]));
        chon(&mut g, "CS", "Đồng hồ");
        assert_eq!(x.thieu(&g), ["GIÁ", "TIỀN"]);
        chon(&mut g, "GIÁ", "=TÍNH 15.700");
        assert!(x.thieu(&g).is_empty());
        chon(&mut g, "GIÁ", "");
        assert_eq!(x.thieu(&g), ["TIỀN"]);
        chon(&mut g, "TIỀN", "");
        assert!(x.thieu(&g).is_empty());
    }
}
