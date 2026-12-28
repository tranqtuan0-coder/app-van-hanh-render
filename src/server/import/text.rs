use unicode_normalization::UnicodeNormalization;

/// Chuẩn hóa văn bản từ CSV: Unicode NFC, bỏ khoảng trắng đầu/cuối, gộp khoảng trắng liên tiếp.
/// `split_whitespace` cũng xử lý được khoảng trắng không ngắt dòng mà Excel hay chèn vào.
pub fn clean(s: &str) -> String {
    let normalized: String = s.nfc().collect();
    normalized.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Như `clean`, nhưng chuỗi rỗng thành `None` (sẽ lưu NULL trong database).
pub fn clean_opt(s: &str) -> Option<String> {
    let cleaned = clean(s);
    if cleaned.is_empty() {
        None
    } else {
        Some(cleaned)
    }
}

/// Khóa để so sánh: đã chuẩn hóa và không phân biệt hoa thường.
pub fn key(s: &str) -> String {
    clean(s).to_uppercase()
}

/// Khóa so ID: không phân biệt hoa thường, bỏ mọi khoảng trắng và ký tự ẩn hay dính theo khi chép ("ac - 01" = "AC-01").
pub fn khoa_id(s: &str) -> String {
    key(s).chars().filter(|c| !c.is_whitespace() && !matches!(c, '\u{200B}'..='\u{200F}' | '\u{2060}' | '\u{FEFF}' | '\u{00AD}')).collect()
}

/// Các ID đang có trong app, để ID gõ khác khoảng trắng trong file về đúng một ID.
#[derive(Debug, Default, Clone)]
pub struct SoId(std::collections::HashMap<String, Vec<String>>);

impl SoId {
    pub fn them(&mut self, id: &str) {
        let v = self.0.entry(khoa_id(id)).or_default();
        if !v.iter().any(|x| key(x) == key(id)) {
            v.push(id.to_string());
        }
    }

    /// ID trong app của `id`. Trùng nguyên chữ thì lấy đúng ID đó; hai ID chỉ khác khoảng trắng mà không trùng ID nào thì không đoán.
    pub fn tim(&self, id: &str) -> Option<&str> {
        let v = self.0.get(&khoa_id(id))?;
        v.iter().find(|x| key(x) == key(id)).or_else(|| v.first().filter(|_| v.len() == 1)).map(String::as_str)
    }
}

/// "6 tháng" -> 6, "1 năm" -> 12. Không hiểu hoặc ngoài khoảng 1..=12 thì trả `None`.
pub fn parse_frequency(label: &str) -> Option<i32> {
    let lower = clean(label).to_lowercase();
    let mut parts = lower.split(' ');
    let n: i32 = parts.next()?.parse().ok()?;
    let months = match parts.next()? {
        "tháng" => n,
        "năm" => n.checked_mul(12)?,
        _ => return None,
    };
    (1..=12).contains(&months).then_some(months)
}

/// Số tháng bảo trì mong đợi trong một năm, nếu chu kỳ chia hết 12 tháng.
pub fn expected_marks(months: i32) -> Option<usize> {
    if months > 0 && 12 % months == 0 {
        Some((12 / months) as usize)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frequency_is_parsed() {
        assert_eq!(parse_frequency("6 tháng"), Some(6));
        assert_eq!(parse_frequency(" 3  Tháng "), Some(3));
        assert_eq!(parse_frequency("1 năm"), Some(12));
        assert_eq!(parse_frequency("13 tháng"), None);
        assert_eq!(parse_frequency("hàng quý"), None);
    }

    #[test]
    fn expected_marks_per_year() {
        assert_eq!(expected_marks(6), Some(2));
        assert_eq!(expected_marks(3), Some(4));
        assert_eq!(expected_marks(1), Some(12));
        assert_eq!(expected_marks(12), Some(1));
        assert_eq!(expected_marks(5), None);
    }

    #[test]
    fn text_is_cleaned() {
        assert_eq!(clean("  Dàn   lạnh \u{a0}01 "), "Dàn lạnh 01");
        assert_eq!(key("Điện lạnh"), key("ĐIỆN LẠNH"));
        assert_eq!(clean_opt("   "), None);
    }
}
#[cfg(test)]
mod so_id_tests {
    use super::*;

    #[test]
    fn id_khong_phan_biet_hoa_thuong_va_khoang_trang() {
        for x in ["AC-01", " ac-01 ", "Ac - 01", "AC\u{a0}-01", "AC-01\u{200b}"] {
            assert_eq!(khoa_id(x), "AC-01", "{x:?}");
        }
        let mut s = SoId::default();
        s.them("AC 01");
        assert_eq!((s.tim("ac01"), s.tim("AC-01")), (Some("AC 01"), None));
        // Đã có hai ID chỉ khác khoảng trắng: đúng chữ mới nhận
        s.them("AC01");
        assert_eq!((s.tim("ac01"), s.tim("AC 01"), s.tim("A C01")), (Some("AC01"), Some("AC 01"), None));
    }
}
