//! Giờ chụp ghi trong ảnh JPEG (EXIF). Phải đọc trước khi nén: ảnh nén lại không còn thông tin này.

/// "2026:12:21 10:30:05" trong EXIF của ảnh JPEG; ưu tiên giờ chụp gốc, thiếu thì giờ số hóa, giờ sửa file.
pub fn doc(b: &[u8]) -> Option<String> {
    if !b.starts_with(&[0xFF, 0xD8]) {
        return None;
    }
    let mut i = 2;
    while *b.get(i)? == 0xFF {
        let m = *b.get(i + 1)?;
        // Tới dữ liệu ảnh mà chưa gặp thì là không có
        if m == 0xDA {
            return None;
        }
        let dai = u16::from_be_bytes([*b.get(i + 2)?, *b.get(i + 3)?]) as usize;
        let doan = b.get(i + 4..(i + 2 + dai).min(b.len()))?;
        if m == 0xE1 {
            if let Some(t) = doan.strip_prefix(b"Exif\0\0") {
                return tiff(t);
            }
        }
        i += 2 + dai;
    }
    None
}

fn tiff(t: &[u8]) -> Option<String> {
    let nho = match t.get(..2)? {
        b"II" => true,
        b"MM" => false,
        _ => return None,
    };
    let u16_ = |i: usize| t.get(i..i + 2).map(|x| if nho { u16::from_le_bytes([x[0], x[1]]) } else { u16::from_be_bytes([x[0], x[1]]) });
    let u32_ = |i: usize| t.get(i..i + 4).map(|x| [x[0], x[1], x[2], x[3]]).map(|x| if nho { u32::from_le_bytes(x) } else { u32::from_be_bytes(x) } as usize);
    // Vị trí ô giá trị của thẻ `the` trong bảng ở `ifd`
    let tim = |ifd: usize, the: u16| (0..u16_(ifd)? as usize).map(|k| ifd + 2 + k * 12).find(|e| u16_(*e) == Some(the)).map(|e| e + 8);
    let chu = |vt: Option<usize>| {
        let i = u32_(vt?)?;
        let s = std::str::from_utf8(t.get(i..i.checked_add(19)?)?).ok()?.to_string();
        let b = s.as_bytes();
        // Máy chưa đặt giờ thì ghi "0000:00:00 00:00:00"
        (b[4] == b':' && b[7] == b':' && b[..4].iter().all(u8::is_ascii_digit) && &b[..4] != b"0000").then_some(s)
    };
    let goc = u32_(4)?;
    let exif = tim(goc, 0x8769).and_then(u32_);
    exif.and_then(|e| chu(tim(e, 0x9003)).or_else(|| chu(tim(e, 0x9004)))).or_else(|| chu(tim(goc, 0x0132)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn anh(nho: bool, the_exif: u16, gio: &str) -> Vec<u8> {
        let (a, c): (fn(u16) -> [u8; 2], fn(u32) -> [u8; 4]) = if nho { (u16::to_le_bytes, u32::to_le_bytes) } else { (u16::to_be_bytes, u32::to_be_bytes) };
        let mut t = if nho { b"II".to_vec() } else { b"MM".to_vec() };
        t.extend(a(42));
        t.extend(c(8));
        // IFD0: một thẻ trỏ tới bảng EXIF ở 26
        t.extend(a(1));
        t.extend(a(0x8769));
        t.extend(a(4));
        t.extend(c(1));
        t.extend(c(26));
        t.extend(c(0));
        t.extend(a(1));
        t.extend(a(the_exif));
        t.extend(a(2));
        t.extend(c(20));
        t.extend(c(44));
        t.extend(c(0));
        t.extend(gio.as_bytes());
        t.push(0);
        let mut b = vec![0xFF, 0xD8, 0xFF, 0xE0, 0, 4, 1, 2, 0xFF, 0xE1];
        b.extend(((t.len() + 8) as u16).to_be_bytes());
        b.extend(b"Exif\0\0");
        b.extend(t);
        b
    }

    #[test]
    fn doc_gio_chup() {
        for nho in [true, false] {
            assert_eq!(doc(&anh(nho, 0x9003, "2026:12:21 10:30:05")).as_deref(), Some("2026:12:21 10:30:05"));
            assert_eq!(doc(&anh(nho, 0x9003, "0000:00:00 00:00:00")), None);
            assert_eq!(doc(&anh(nho, 0x9999, "2026:12:21 10:30:05")), None);
        }
        // File cụt, file lạ: không lỗi
        let b = anh(true, 0x9003, "2026:12:21 10:30:05");
        for i in 0..b.len() - 1 {
            assert_eq!(doc(&b[..i]), None);
        }
        assert_eq!(doc(b"khong phai anh"), None);
    }
}
