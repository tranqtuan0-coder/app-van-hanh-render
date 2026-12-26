//! Phần tính không cần database.

use crate::components::ui::text_fold::fold;

/// Vật tư: hết, sắp hết hay đủ. `con` = `None` là chưa kiểm kê lần nào.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Muc {
    ChuaKiem,
    Het,
    SapHet,
    Du,
}

impl Muc {
    pub fn cua(con: Option<f64>, toi_thieu: Option<f64>) -> Self {
        match (con, toi_thieu) {
            (None, _) => Muc::ChuaKiem,
            (Some(c), _) if c <= 0.0 => Muc::Het,
            (Some(c), Some(t)) if c <= t => Muc::SapHet,
            _ => Muc::Du,
        }
    }
    pub fn ten(self) -> &'static str {
        match self {
            Muc::ChuaKiem => "Chưa kiểm",
            Muc::Het => "Hết",
            Muc::SapHet => "Sắp hết",
            Muc::Du => "Đủ",
        }
    }
    /// Giá trị của ô lọc Tình trạng
    pub fn ma(self) -> &'static str {
        match self {
            Muc::ChuaKiem => "chua-kiem",
            Muc::Het => "het",
            Muc::SapHet => "sap-het",
            Muc::Du => "du",
        }
    }
    pub const ALL: [Muc; 4] = [Muc::Het, Muc::SapHet, Muc::Du, Muc::ChuaKiem];
}

/// "1.234,5": dấu chấm ngăn hàng nghìn, tối đa 3 số lẻ.
pub fn viet_so(v: f64) -> String {
    let nghin = (v.abs() * 1000.0).round() as i64;
    let (nguyen, le) = (nghin / 1000, nghin % 1000);
    let chu = crate::components::format::fmt_int(nguyen);
    let dau = if v < 0.0 && nghin > 0 { "-" } else { "" };
    if le == 0 {
        format!("{dau}{chu}")
    } else {
        format!("{dau}{chu},{}", format!("{le:03}").trim_end_matches('0'))
    }
}

/// Số người dùng gõ: "1.234,5", "2,5", "2.5", "12". Dấu chấm theo sau đúng 3 số là ngăn hàng nghìn.
/// `None` = trống, chữ, số âm hoặc quá lớn.
pub fn doc_so(s: &str) -> Option<f64> {
    let s = s.trim();
    if s.is_empty() || !s.chars().all(|c| c.is_ascii_digit() || c == '.' || c == ',') || s.matches(',').count() > 1 {
        return None;
    }
    let nhom_nghin = |p: &str| {
        let mut m = p.split('.');
        m.next().is_some_and(|d| (1..=3).contains(&d.len())) && m.all(|x| x.len() == 3)
    };
    let (nguyen, le) = s.split_once(',').unwrap_or((s, ""));
    let chu = if le.contains('.') {
        return None;
    } else if !nguyen.contains('.') || nhom_nghin(nguyen) {
        format!("{}.{le}", nguyen.replace('.', ""))
    } else if le.is_empty() && !s.contains(',') && nguyen.matches('.').count() == 1 {
        nguyen.to_string()
    } else {
        return None;
    };
    chu.parse::<f64>().ok().filter(|v| *v < 1e9)
}

/// So chữ khi tìm và khi đối chiếu tên: bỏ dấu, chữ thường, gọn khoảng trắng.
pub fn gon(s: &str) -> String {
    fold(s).split_whitespace().collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn muc_con() {
        assert_eq!(Muc::cua(None, Some(5.0)), Muc::ChuaKiem);
        assert_eq!(Muc::cua(Some(0.0), None), Muc::Het);
        assert_eq!(Muc::cua(Some(-1.0), None), Muc::Het);
        assert_eq!(Muc::cua(Some(5.0), Some(5.0)), Muc::SapHet);
        assert_eq!(Muc::cua(Some(6.0), Some(5.0)), Muc::Du);
        assert_eq!(Muc::cua(Some(1.0), None), Muc::Du);
    }

    #[test]
    fn so_go_va_so_hien() {
        for (s, v) in [("12", 12.0), (" 2,5 ", 2.5), ("2.5", 2.5), ("1.234", 1234.0), ("1.234,5", 1234.5), ("0", 0.0), ("0,125", 0.125), ("1.234.567", 1234567.0)] {
            assert_eq!(doc_so(s), Some(v), "{s}");
        }
        for s in ["", "-1", "abc", "1,2,3", "1.23.4", "1,2.3", "12 cái", "9999999999", ".", ","] {
            assert_eq!(doc_so(s), None, "{s}");
        }
        for (v, s) in [(1234.5, "1.234,5"), (0.0, "0"), (-2.0, "-2"), (0.125, "0,125"), (3.0, "3"), (-0.0001, "0")] {
            assert_eq!(viet_so(v), s);
        }
    }
}
