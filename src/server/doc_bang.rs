//! Đọc file bảng tính (xlsx, xlsm, xls, ods) thành lưới chữ để trình xem file trong app hiện ra.
//! Chỉ đọc giá trị ô (không công thức, không định dạng). Bảng lớn bị cắt bớt và có cờ `cat_bot`.

use serde::Serialize;
use std::collections::HashSet;
use std::io::Cursor;

pub const MAX_SHEETS: usize = 30;
pub const MAX_ROWS: usize = 3000;
pub const MAX_COLS: usize = 80;

#[derive(Debug, Serialize, PartialEq)]
pub struct Trang {
    pub ten: String,
    pub dong: Vec<Vec<String>>,
    /// Bảng có nhiều hơn MAX_ROWS dòng hoặc MAX_COLS cột: phần thừa không hiện.
    pub cat_bot: bool,
    /// Dòng cuối và cột cuối có nội dung, tính cả phần bị cắt
    #[serde(skip)]
    pub dai: (usize, usize),
}

#[derive(Debug, Serialize, PartialEq)]
pub struct BangTinh {
    pub trang: Vec<Trang>,
    /// Có nhiều hơn MAX_SHEETS trang tính.
    pub cat_bot_trang: bool,
}

fn o_chu(d: &calamine::Data) -> String {
    use calamine::Data;
    match d {
        Data::Empty => String::new(),
        Data::Float(f) if f.fract() == 0.0 && f.abs() < 1e15 => format!("{}", *f as i64),
        Data::DateTime(dt) => match dt.as_datetime() {
            Some(x) if x.time() == chrono::NaiveTime::MIN => x.format("%d/%m/%Y").to_string(),
            Some(x) => x.format("%d/%m/%Y %H:%M").to_string(),
            None => d.to_string(),
        },
        Data::Error(_) => "#LỖI".to_string(),
        _ => d.to_string(),
    }
}

pub fn doc(bytes: Vec<u8>) -> Result<BangTinh, String> {
    doc_loc(bytes, MAX_ROWS, MAX_COLS, usize::MAX, None)
}

/// Đọc theo số ô (dòng × cột), không giới hạn riêng số dòng. Trang vượt mức thì `cat_bot`, không có dòng nào.
pub fn doc_theo_o(bytes: Vec<u8>, max_cols: usize, max_o: usize) -> Result<BangTinh, String> {
    doc_loc(bytes, usize::MAX, max_cols, max_o, None)
}

/// Chỉ đọc trang tên `ten`.
pub fn mot_trang(bytes: Vec<u8>, ten: &str, max_rows: usize, max_cols: usize) -> Result<Trang, String> {
    doc_loc(bytes, max_rows, max_cols, usize::MAX, Some(ten))?.trang.pop().ok_or_else(|| "Không đọc được trang này.".to_string())
}

/// Giá trị và công thức của mọi ô trong trang `ten` có như nhau ở hai file không; khác thì trả về ô đầu tiên khác (đếm từ 0).
pub fn o_khac_nhau(a: &[u8], b: &[u8], ten: &str, xoa: &[(u32, u32)]) -> Result<Option<(u32, u32)>, String> {
    use calamine::Reader;
    use std::collections::BTreeMap;
    let doc = |x: &[u8]| -> Result<BTreeMap<(u32, u32, bool), String>, String> {
        let loi = |_| "Không đọc được trang này.".to_string();
        let mut wb = calamine::open_workbook_auto_from_rs(Cursor::new(x)).map_err(loi)?;
        let gia_tri = wb.worksheet_range(ten).map_err(loi)?;
        let cong_thuc = wb.worksheet_formula(ten).map_err(loi)?;
        let (r0, c0) = gia_tri.start().unwrap_or_default();
        let mut ra: BTreeMap<_, _> = gia_tri.used_cells().map(|(r, c, d)| ((r as u32 + r0, c as u32 + c0, false), format!("{d:?}"))).collect();
        let (r0, c0) = cong_thuc.start().unwrap_or_default();
        ra.extend(cong_thuc.used_cells().map(|(r, c, d)| ((r as u32 + r0, c as u32 + c0, true), d.clone())));
        Ok(ra)
    };
    let (a, b) = (doc(a)?, doc(b)?);
    let khac = a.iter().find(|(k, v)| b.get(k) != Some(v) && !(xoa.contains(&(k.0, k.1)) && !b.contains_key(k))).or_else(|| b.iter().find(|(k, _)| !a.contains_key(k)));
    Ok(khac.map(|(k, _)| (k.0, k.1)))
}

/// Các ô có nội dung của trang `ten`: chữ (`None` = số, ngày... không phải chữ), và các ô có công thức. Vị trí đếm từ 0.
#[allow(clippy::type_complexity)]
pub fn chu_tung_o(b: &[u8], ten: &str) -> Result<(std::collections::HashMap<(u32, u32), Option<String>>, HashSet<(u32, u32)>), String> {
    use calamine::Reader;
    let loi = |_| "Không đọc được trang này.".to_string();
    let mut wb = calamine::open_workbook_auto_from_rs(Cursor::new(b)).map_err(loi)?;
    let gia_tri = wb.worksheet_range(ten).map_err(loi)?;
    let cong_thuc = wb.worksheet_formula(ten).map_err(loi)?;
    let (r0, c0) = gia_tri.start().unwrap_or_default();
    let chu = gia_tri.used_cells().map(|(r, c, d)| ((r as u32 + r0, c as u32 + c0), if let calamine::Data::String(s) = d { Some(s.to_string()) } else { None })).collect();
    let (r0, c0) = cong_thuc.start().unwrap_or_default();
    Ok((chu, cong_thuc.used_cells().filter(|x| !x.2.is_empty()).map(|(r, c, _)| (r as u32 + r0, c as u32 + c0)).collect()))
}

/// Chữ là tên hoặc đường dẫn một file ảnh: "ẢNH DỤNG CỤ/AT00002.LINK HINH.022202.jpg" (cách AppSheet lưu ảnh trong bảng).
pub fn la_file_anh(s: &str) -> bool {
    let s = s.trim();
    let duoi = s.rsplit_once('.').map(|x| x.1.to_ascii_lowercase()).unwrap_or_default();
    s.len() <= 400 && !s.contains("://") && !s.contains(['\n', '\r']) && matches!(duoi.as_str(), "jpg" | "jpeg" | "png" | "gif" | "webp" | "bmp")
}

/// Chữ và công thức của các ô có địa chỉ web hoặc đường dẫn file ảnh trong trang `ten`: (dòng, cột đếm từ 0, nội dung, là công thức).
pub fn o_co_link(b: &[u8], ten: &str, max_rows: u32, max_cols: u32) -> Result<Vec<(u32, u32, String, bool)>, String> {
    use calamine::Reader;
    let loi = |_| "Không đọc được trang này.".to_string();
    let mut wb = calamine::open_workbook_auto_from_rs(Cursor::new(b)).map_err(loi)?;
    let gia_tri = wb.worksheet_range(ten).map_err(loi)?;
    let cong_thuc = wb.worksheet_formula(ten).map_err(loi)?;
    let co = |s: &str| s.contains("://");
    let (r0, c0) = gia_tri.start().unwrap_or_default();
    let mut ra: Vec<_> = gia_tri.used_cells().filter_map(|(r, c, d)| match d {
        calamine::Data::String(s) if co(s) || la_file_anh(s) => Some((r as u32 + r0, c as u32 + c0, s.to_string(), false)),
        _ => None,
    }).collect();
    let (r0, c0) = cong_thuc.start().unwrap_or_default();
    ra.extend(cong_thuc.used_cells().filter(|x| co(x.2)).map(|(r, c, s)| (r as u32 + r0, c as u32 + c0, s.clone(), true)));
    ra.retain(|x| x.0 < max_rows && x.1 < max_cols);
    Ok(ra)
}

fn doc_loc(bytes: Vec<u8>, max_rows: usize, max_cols: usize, max_o: usize, chi: Option<&str>) -> Result<BangTinh, String> {
    use calamine::Reader;
    let mut wb = calamine::open_workbook_auto_from_rs(Cursor::new(bytes))
        .map_err(|_| "Không đọc được file bảng tính này (file hỏng hoặc định dạng không hỗ trợ).".to_string())?;
    let names = wb.sheet_names().to_vec();
    let mut trang = Vec::new();
    for ten in names.iter().filter(|n| chi.is_none_or(|c| c == n.as_str())).take(MAX_SHEETS) {
        let Ok(range) = wb.worksheet_range(ten) else {
            trang.push(Trang { ten: ten.clone(), dong: vec![], cat_bot: false, dai: (0, 0) });
            continue;
        };
        // Bắt đầu từ A1 để số dòng/cột khớp với Excel: `used_cells` đếm từ ô có dữ liệu đầu tiên, không phải từ A1
        let (r0, c0) = range.start().map_or((0, 0), |(r, c)| (r as usize, c as usize));
        // Dòng cuối, cột cuối có nội dung; công thức trả về chuỗi rỗng không tính
        let dai = range.used_cells().filter(|x| !matches!(x.2, calamine::Data::String(s) if s.trim().is_empty())).fold((0, 0), |d, (r, c, _)| (d.0.max(r + r0 + 1), d.1.max(c + c0 + 1)));
        let cat_bot = dai.0 > max_rows || dai.1 > max_cols || dai.0 * dai.1 > max_o;
        if cat_bot && max_o != usize::MAX {
            trang.push(Trang { ten: ten.clone(), dong: vec![], cat_bot, dai });
            continue;
        }
        let (h, w) = (dai.0.min(max_rows), dai.1.min(max_cols));
        let mut dong = vec![vec![String::new(); w]; h];
        for (r, c, d) in range.used_cells() {
            let (r, c) = (r + r0, c + c0);
            if r < h && c < w {
                dong[r][c] = o_chu(d);
            }
        }
        // Bỏ dòng trống ở cuối và cột trống ở bên phải
        while dong.last().is_some_and(|r| r.iter().all(|s| s.is_empty())) {
            dong.pop();
        }
        let rong = dong.iter().map(|r| r.iter().rposition(|s| !s.is_empty()).map_or(0, |i| i + 1)).max().unwrap_or(0);
        for r in dong.iter_mut() {
            r.truncate(rong);
        }
        trang.push(Trang { ten: ten.clone(), dong, cat_bot, dai });
    }
    Ok(BangTinh { trang, cat_bot_trang: names.len() > MAX_SHEETS })
}

/// CSV: dấu phẩy, chấm phẩy hoặc tab (chọn dấu có nhiều nhất ở dòng đầu); ô có thể nằm trong ngoặc kép.
pub fn doc_csv(d: &[u8], dong_toi_da: usize) -> Result<Vec<Vec<String>>, String> {
    let s = std::str::from_utf8(d.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(d)).map_err(|_| "File CSV không phải chữ UTF-8. Mở bằng Excel, lưu lại dạng .xlsx hoặc “CSV UTF-8”.".to_string())?;
    let dau = s.lines().find(|l| !l.trim().is_empty()).unwrap_or_default();
    let cach = [',', ';', '\t'].into_iter().rev().max_by_key(|c| dau.matches(*c).count()).unwrap_or(',');
    let (mut ra, mut dong, mut o, mut trong_ngoac) = (Vec::new(), Vec::new(), String::new(), false);
    let mut ky = s.chars().peekable();
    while let Some(c) = ky.next() {
        match c {
            '"' if trong_ngoac && ky.peek() == Some(&'"') => {
                ky.next();
                o.push('"');
            }
            '"' if trong_ngoac => trong_ngoac = false,
            '"' if o.is_empty() => trong_ngoac = true,
            c if c == cach && !trong_ngoac => dong.push(std::mem::take(&mut o)),
            '\r' if !trong_ngoac => {}
            '\n' if !trong_ngoac => {
                dong.push(std::mem::take(&mut o));
                ra.push(std::mem::take(&mut dong));
                if ra.len() > dong_toi_da + 1 {
                    return Err(format!("File quá lớn. Tối đa {dong_toi_da} dòng."));
                }
            }
            c => o.push(c),
        }
    }
    if !o.is_empty() || !dong.is_empty() {
        dong.push(o);
        ra.push(dong);
    }
    Ok(ra)
}

/// Vị trí dòng tiêu đề (từ 0): dòng có nhiều chữ khác nhau nhất trong các dòng đầu.
pub fn dong_tieu_de(bang: &[Vec<String>]) -> usize {
    let diem = |r: &Vec<String>| r.iter().filter(|c| !c.trim().is_empty() && so(c).is_none()).collect::<HashSet<_>>().len();
    let mut tot = (0, 0);
    for (i, r) in bang.iter().take(10).enumerate() {
        let d = diem(r);
        if d > tot.1 {
            tot = (i, d);
        }
    }
    tot.0
}

/// "1.234,5", "12", "12.0" → số. `None` = không phải số.
pub fn so(s: &str) -> Option<f64> {
    let s = s.trim();
    if s.is_empty() || !s.chars().all(|c| c.is_ascii_digit() || matches!(c, '.' | ',' | '-')) {
        return None;
    }
    let s = if s.contains(',') {
        s.replace('.', "").replacen(',', ".", 1)
    } else if s.split('.').skip(1).all(|p| p.len() == 3) {
        s.replace('.', "")
    } else {
        s.to_string()
    };
    s.parse().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn xlsx() -> Vec<u8> {
        let mut wb = rust_xlsxwriter::Workbook::new();
        let ws = wb.add_worksheet();
        ws.set_name("Thiết bị").unwrap();
        ws.write(0, 0, "Tên").unwrap();
        ws.write(0, 1, "Số lượng").unwrap();
        ws.write(1, 0, "Máy bơm <b>").unwrap();
        ws.write(1, 1, 3).unwrap();
        ws.write(2, 1, 2.5).unwrap();
        let ws2 = wb.add_worksheet();
        ws2.set_name("Trống").unwrap();
        wb.save_to_buffer().unwrap()
    }

    #[test]
    fn reads_every_sheet_as_text() {
        let b = doc(xlsx()).unwrap();
        assert_eq!(b.trang.len(), 2);
        assert_eq!(b.trang[0].ten, "Thiết bị");
        assert_eq!(b.trang[0].dong, vec![vec!["Tên", "Số lượng"], vec!["Máy bơm <b>", "3"], vec!["", "2.5"]]);
        assert!(!b.trang[0].cat_bot);
        assert!(b.trang[1].dong.is_empty());
        assert!(!b.cat_bot_trang);
    }

    #[test]
    fn dong_dau_trong_van_dung_so_dong() {
        let mut wb = rust_xlsxwriter::Workbook::new();
        let ws = wb.add_worksheet();
        ws.write(2, 1, "Mã").unwrap();
        ws.write(3, 2, "A").unwrap();
        let t = mot_trang(wb.save_to_buffer().unwrap(), "Sheet1", 10, 10).unwrap();
        assert_eq!((t.dong.len(), t.dong[2][1].as_str(), t.dong[3][2].as_str()), (4, "Mã", "A"));
    }

    #[test]
    fn cuts_rows_beyond_the_limit() {
        let mut wb = rust_xlsxwriter::Workbook::new();
        let ws = wb.add_worksheet();
        ws.write((MAX_ROWS + 5) as u32, 0, "cuối").unwrap();
        ws.write(0, 0, "đầu").unwrap();
        let b = doc(wb.save_to_buffer().unwrap()).unwrap();
        assert!(b.trang[0].cat_bot);
        assert_eq!(b.trang[0].dong.len(), 1);
    }

    #[test]
    fn rejects_garbage() {
        assert!(doc(b"khong phai excel".to_vec()).is_err());
    }

    #[test]
    fn csv_ngoac_kep_va_cac_dau_cach() {
        let d = |s: &str| doc_csv(s.as_bytes(), 100).unwrap();
        assert_eq!(d("\u{feff}ID,Tên\r\nA1,\"Bơm, số \"\"1\"\"\"\r\nA2,\"hai\ndòng\""), [["ID", "Tên"], ["A1", "Bơm, số \"1\""], ["A2", "hai\ndòng"]]);
        assert_eq!(d("ID;Giá\nA1;1,5\n"), [["ID", "Giá"], ["A1", "1,5"]]);
        assert_eq!(d("ID\tTên\nA1\tx"), [["ID", "Tên"], ["A1", "x"]]);
        assert!(doc_csv(&[b'I', 0xD0, b'\n'], 100).is_err());
    }
}
