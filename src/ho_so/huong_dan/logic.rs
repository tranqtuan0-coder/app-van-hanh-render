//! Lõi thuần của trang Hướng dẫn vận hành: đọc bảng hướng dẫn, lọc theo nhóm / thiết bị / ô tìm,
//! đếm theo nhóm thiết bị, kế hoạch ghi ô. Không gọi Google, không đụng database; biên dịch được cả cho trình duyệt.

use crate::api::ghep_cot::CotCan;
use crate::ho_so::logic::{can_cua, drive_file_id, fold, Cell, CellValue, CellWrite, CotHoSo, Ymd, tim_cot, CHO_CHON};

use super::api::HdRow;

/// Thư mục app tự tạo trong thư mục gốc của Hồ sơ khi Admin không chọn thư mục riêng cho hướng dẫn.
pub const FOLDER: &str = "Huong dan van hanh";

/// Thứ tự cột: tên, nhóm, thiết bị, phiên bản, ngày, file, ghi chú.
const COT: [CotHoSo; 7] = [
    ("Tên hướng dẫn", true, &["ten huong dan", "huong dan"]),
    ("Nhóm", false, &["nhom", "nhom thiet bi"]),
    ("Mã thiết bị", false, &["ma thiet bi", "thiet bi", "id thiet bi"]),
    ("Phiên bản", false, &["phien ban"]),
    ("Ngày cập nhật", false, &["ngay cap nhat", "cap nhat"]),
    ("File", true, &["file", "tep"]),
    ("Ghi chú", false, &["ghi chu"]),
];

/// Các nội dung app cần, để người dùng ghép cột.
pub fn cot_can() -> Vec<CotCan> {
    can_cua(&COT)
}

/// Giá trị của nút lọc "ô nhóm để trống".
pub const OTHER: &str = "~khac";

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Cols {
    pub name: usize,
    pub group: Option<usize>,
    pub device: Option<usize>,
    pub version: Option<usize>,
    pub updated: Option<usize>,
    pub file: usize,
    pub note: Option<usize>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct GuideRow {
    /// Số dòng trong Sheet (từ 1).
    pub row: usize,
    pub name: String,
    pub group: String,
    pub device: String,
    pub version: String,
    pub updated: Option<Ymd>,
    pub updated_text: String,
    /// Link file: chip Drive, hoặc link dán dạng chữ.
    pub file_uri: Option<String>,
    pub note: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Guides {
    pub cols: Cols,
    pub rows: Vec<GuideRow>,
    /// Dòng cuối (từ 1) có tên hướng dẫn; dòng mới ghi vào dòng kế tiếp.
    pub last_row: usize,
}

/// Đọc cột theo tên tiêu đề (bỏ dấu, không phân biệt hoa thường).
pub fn read_columns(headers: &[String], dung_ten: bool) -> Result<Cols, Vec<&'static str>> {
    match COT.map(|c| tim_cot(headers, c.2, dung_ten)) {
        [Some(name), group, device, version, updated, Some(file), note] => Ok(Cols { name, group, device, version, updated, file, note }),
        c => Err(COT.iter().zip(&c).filter(|(n, v)| n.1 && v.is_none()).map(|(n, _)| n.0).collect()),
    }
}

fn cell(grid: &[Vec<Cell>], r: usize, c: usize) -> Cell {
    grid.get(r).and_then(|row| row.get(c)).cloned().unwrap_or_default()
}

fn thieu(cot: &[&str]) -> String {
    format!("Chưa nhận ra cột: {}. {CHO_CHON} cột.", cot.join(", "))
}

/// Đọc bảng mà người dùng đã ghép cột: tiêu đề ở hàng `hang` (đếm từ 1) đã đổi sang tên chuẩn.
pub fn parse_ghep(grid: &[Vec<Cell>], hang: usize) -> Result<Guides, String> {
    let dau = hang.checked_sub(1).and_then(|h| grid.get(h)).ok_or_else(|| format!("Tab không có dòng {hang}. {CHO_CHON} hàng tiêu đề."))?;
    let headers: Vec<String> = dau.iter().map(|c| c.text.clone()).collect();
    read_columns(&headers, true).map(|cols| build(grid, hang - 1, cols)).map_err(|m| thieu(&m))
}

/// Đọc bảng chưa ghép cột: dòng tiêu đề là dòng đầu tiên (trong 10 dòng đầu) có đủ cột bắt buộc; dòng không có tên bị bỏ qua.
pub fn parse(grid: &[Vec<Cell>]) -> Result<Guides, String> {
    let mut con_thieu: Option<Vec<&'static str>> = None;
    for h in 0..grid.len().min(10) {
        let headers: Vec<String> = grid[h].iter().map(|c| c.text.clone()).collect();
        match read_columns(&headers, false) {
            Ok(cols) => return Ok(build(grid, h, cols)),
            Err(m) if m.len() < 2 => con_thieu = Some(m),
            Err(_) => {}
        }
    }
    Err(match con_thieu {
        Some(m) => thieu(&m),
        None if grid.iter().all(|r| r.iter().all(|c| c.text.trim().is_empty())) => format!("Tab đang trống. {CHO_CHON} tab khác."),
        None => format!("Không nhận ra dòng tiêu đề. {CHO_CHON} hàng tiêu đề và cột."),
    })
}

fn build(grid: &[Vec<Cell>], h: usize, cols: Cols) -> Guides {
    let mut rows = Vec::new();
    let mut last_row = h + 1;
    for r in h + 1..grid.len() {
        let name = cell(grid, r, cols.name).text.trim().to_string();
        if name.is_empty() {
            continue;
        }
        last_row = r + 1;
        let get = |c: Option<usize>| c.map(|c| cell(grid, r, c)).unwrap_or_default();
        let file = cell(grid, r, cols.file);
        let upd = get(cols.updated);
        let file_uri = file.chip_uri.clone().or_else(|| {
            let t = file.text.trim();
            (t.starts_with("http") && drive_file_id(t).is_some()).then(|| t.to_string())
        });
        rows.push(GuideRow {
            row: r + 1,
            name,
            group: get(cols.group).text.trim().to_string(),
            device: get(cols.device).text.trim().to_string(),
            version: get(cols.version).text.trim().to_string(),
            updated: upd.number.and_then(Ymd::from_serial).or_else(|| Ymd::parse(&upd.text)),
            updated_text: upd.text.trim().to_string(),
            file_uri,
            note: get(cols.note).text.trim().to_string(),
        });
    }
    Guides { cols, rows, last_row }
}

/// Khóa của dòng (dùng cho nút "+ File"): số dòng trong Sheet.
pub fn key_of(row: usize) -> String {
    format!("r{row}")
}

/// Tên trong `ds` cùng nghĩa với `value` (bỏ dấu, không phân biệt hoa thường); không có = `None`.
pub fn match_group<'a>(ds: &'a [String], value: &str) -> Option<&'a String> {
    let f = fold(value);
    (!f.is_empty()).then(|| ds.iter().find(|g| fold(g) == f)).flatten()
}

/// Dòng hiển thị. `names`: (mã, tên) thiết bị đọc từ Danh sách thiết bị. Ngày dạng dd/mm/yyyy.
/// Nhóm để lọc là chữ ghi trong file; cùng một nhóm gõ nhiều kiểu hoa thường thì theo cách gõ gặp đầu tiên.
pub fn to_rows(g: &Guides, names: &[(String, String)]) -> Vec<HdRow> {
    let mut nhom: Vec<String> = Vec::new();
    g.rows
        .iter()
        .map(|r| {
            let device_name = names.iter().find(|(c, _)| c.eq_ignore_ascii_case(&r.device)).map(|(_, n)| n.clone()).unwrap_or_default();
            let group_key = match match_group(&nhom, &r.group) {
                Some(g) => g.clone(),
                None if r.group.is_empty() => OTHER.to_string(),
                None => {
                    nhom.push(r.group.clone());
                    r.group.clone()
                }
            };
            HdRow {
                key: key_of(r.row),
                name: r.name.clone(),
                group: r.group.clone(),
                group_key,
                device: r.device.clone(),
                device_name,
                version: r.version.clone(),
                updated: r.updated.map(|d| d.vn()).unwrap_or_else(|| r.updated_text.clone()),
                file_id: r.file_uri.as_deref().and_then(drive_file_id),
                note: r.note.clone(),
            }
        })
        .collect()
}

/// Số hướng dẫn theo từng nhóm có trong file, xếp theo tên, và số hướng dẫn để trống ô nhóm.
pub fn group_counts(rows: &[HdRow]) -> (Vec<(String, usize)>, usize) {
    let mut counts: Vec<(String, usize)> = Vec::new();
    for r in rows.iter().filter(|r| r.group_key != OTHER) {
        match counts.iter_mut().find(|c| c.0 == r.group_key) {
            Some(c) => c.1 += 1,
            None => counts.push((r.group_key.clone(), 1)),
        }
    }
    counts.sort_by_key(|c| fold(&c.0));
    (counts, rows.iter().filter(|r| r.group_key == OTHER).count())
}

/// Thiết bị có trong các hướng dẫn (cho ô chọn Thiết bị): (mã, chữ hiện), không trùng, theo chữ hiện.
pub fn device_options(rows: &[HdRow]) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    for r in rows.iter().filter(|r| !r.device.is_empty()) {
        if !out.iter().any(|(c, _)| c.eq_ignore_ascii_case(&r.device)) {
            out.push((r.device.clone(), device_label(r)));
        }
    }
    out.sort_by_key(|(_, l)| fold(l));
    out
}

/// Chữ hiện cho thiết bị: tên trong Danh sách thiết bị, không có thì mã.
pub fn device_label(r: &HdRow) -> String {
    if r.device_name.is_empty() { r.device.clone() } else { r.device_name.clone() }
}

/// Lọc: `group` rỗng = tất cả; `device` rỗng = tất cả; ô tìm khớp tên, nhóm, thiết bị (mã, tên), phiên bản, ghi chú.
pub fn filter<'a>(rows: &'a [HdRow], group: &str, device: &str, q: &str) -> Vec<&'a HdRow> {
    let needle = fold(q);
    rows.iter()
        .filter(|r| group.is_empty() || r.group_key == group)
        .filter(|r| device.is_empty() || r.device.eq_ignore_ascii_case(device))
        .filter(|r| needle.is_empty() || fold(&format!("{} {} {} {} {} {}", r.name, r.group, r.device, r.device_name, r.version, r.note)).contains(&needle))
        .collect()
}

/// Ô ghi cho hướng dẫn mới (mọi cột có trong tab).
pub fn new_row_cells(c: &Cols, name: &str, group: &str, device: &str, version: &str, today: Ymd, note: &str, file_uri: &str) -> Vec<CellWrite> {
    let mut out = vec![CellWrite { col: c.name, value: CellValue::Text(name.to_string()) }];
    for (col, v) in [(c.group, group), (c.device, device), (c.version, version), (c.note, note)] {
        if let (Some(col), false) = (col, v.is_empty()) {
            out.push(CellWrite { col, value: CellValue::Text(v.to_string()) });
        }
    }
    if let Some(col) = c.updated {
        out.push(CellWrite { col, value: CellValue::Number(today.serial()) });
    }
    out.push(CellWrite { col: c.file, value: CellValue::Chip(file_uri.to_string()) });
    out
}

/// Ô ghi khi thêm file mới cho hướng dẫn có sẵn: File, Ngày cập nhật, Phiên bản (chỉ khi có nhập).
pub fn new_file_cells(c: &Cols, version: &str, today: Ymd, file_uri: &str) -> Vec<CellWrite> {
    let mut out = Vec::new();
    if let (Some(col), false) = (c.version, version.is_empty()) {
        out.push(CellWrite { col, value: CellValue::Text(version.to_string()) });
    }
    if let Some(col) = c.updated {
        out.push(CellWrite { col, value: CellValue::Number(today.serial()) });
    }
    out.push(CellWrite { col: c.file, value: CellValue::Chip(file_uri.to_string()) });
    out
}

/// Kiểm chữ nhập (tên, phiên bản, ghi chú): bỏ ký tự điều khiển, gộp khoảng trắng, giới hạn độ dài.
pub fn clean_text(label: &str, s: &str, max: usize) -> Result<String, String> {
    let t = s.chars().filter(|c| !c.is_control()).collect::<String>().split_whitespace().collect::<Vec<_>>().join(" ");
    if t.chars().count() > max {
        return Err(format!("{label} dài quá {max} ký tự."));
    }
    Ok(t)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn t(s: &str) -> Cell {
        Cell { text: s.into(), ..Default::default() }
    }
    fn heads(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn columns_are_read_by_header_name_without_accents_or_case() {
        let c = read_columns(&heads(&["GHI CHÚ", "file", "ten huong dan", "NHÓM", "Mã Thiết Bị", "Phiên bản", "ngày cập nhật"]), false).unwrap();
        assert_eq!((c.name, c.group, c.device, c.version, c.updated, c.file, c.note), (2, Some(3), Some(4), Some(5), Some(6), 1, Some(0)));
        assert_eq!(read_columns(&heads(&["Tên hướng dẫn", "Phiên bản"]), false).unwrap_err(), vec!["File"]);
        // Đã ghép cột thì chỉ nhận tên chuẩn
        assert_eq!(read_columns(&heads(&["Hướng dẫn", "File"]), true).unwrap_err(), vec!["Tên hướng dẫn"]);
    }

    #[test]
    fn table_finds_header_skips_empty_names_and_reads_dates_and_links() {
        let grid = vec![
            vec![t("Danh sách hướng dẫn")],
            vec![t("Tên hướng dẫn"), t("Nhóm"), t("Mã thiết bị"), t("Phiên bản"), t("Ngày cập nhật"), t("File"), t("Ghi chú")],
            vec![t("Vận hành máy A"), t("Điện"), t("MPD-01"), t("v3"), Cell { text: "02/12/2026".into(), number: Some(Ymd::new(2026, 12, 2).unwrap().serial()), chip_uri: None },
                 Cell { text: "a.pdf".into(), number: None, chip_uri: Some("https://drive.google.com/file/d/FILEAAAA0001/view".into()) }, t("")],
            vec![t(""), t("Nước")],
            vec![t("Bơm nước"), t("nuoc"), t(""), t(""), t("5/1/2026"), t("https://drive.google.com/open?id=FILEBBBB0002"), t("ca đêm")],
        ];
        let g = parse(&grid).unwrap();
        assert_eq!(g.rows.len(), 2);
        assert_eq!(g.last_row, 5);
        assert_eq!(g.rows[0].row, 3);
        assert_eq!(g.rows[0].updated, Ymd::new(2026, 12, 2));
        assert_eq!(g.rows[1].updated, Ymd::new(2026, 1, 5));
        assert_eq!(drive_file_id(g.rows[1].file_uri.as_deref().unwrap()).as_deref(), Some("FILEBBBB0002"));
        // tab trống / thiếu cột: câu báo có tên cột
        assert!(parse(&[]).unwrap_err().contains("đang trống"));
        assert!(parse(&[vec![t("Tên hướng dẫn"), t("Nhóm")]]).unwrap_err().contains("Chưa nhận ra cột: File. Admin vào Cài đặt"));
    }

    fn row(name: &str, group: &str, key: &str, dev: &str, dev_name: &str) -> HdRow {
        HdRow { key: name.into(), name: name.into(), group: group.into(), group_key: key.into(), device: dev.into(), device_name: dev_name.into(), version: "v1".into(), updated: String::new(), file_id: None, note: String::new() }
    }

    #[test]
    fn nhom_dung_chu_trong_file() {
        let grid = vec![
            vec![t("Tên hướng dẫn"), t("Nhóm"), t("Mã thiết bị"), t("Ngày cập nhật"), t("File")],
            vec![t("A"), t("dien"), t("mpd-01"), t("2026-12-22"), t("")],
            vec![t("B"), t("Bếp"), t(""), t(""), t("")],
            vec![t("C"), t("ĐIỆN"), t(""), t(""), t("")],
            vec![t("D"), t(""), t(""), t(""), t("")],
        ];
        let rows = to_rows(&parse(&grid).unwrap(), &[("MPD-01".into(), "Máy phát 1".into())]);
        assert_eq!((rows[0].group_key.as_str(), rows[0].device_name.as_str(), rows[0].updated.as_str(), rows[0].key.as_str()), ("dien", "Máy phát 1", "22/12/2026", "r2"));
        assert_eq!(group_counts(&rows), (vec![("Bếp".to_string(), 1), ("dien".into(), 2)], 1));
    }

    #[test]
    fn filters_combine_group_device_and_search() {
        let rows = vec![row("Vận hành máy phát", "Điện", "Điện", "MPD-01", "Máy phát 1"), row("Bơm", "Nước", "Nước", "B-02", ""), row("Chuyển ATS", "Điện", "Điện", "", "")];
        let names = |v: Vec<&HdRow>| v.iter().map(|r| r.name.clone()).collect::<Vec<_>>();
        assert_eq!(filter(&rows, "", "", "").len(), 3);
        assert_eq!(names(filter(&rows, "Điện", "", "")), vec!["Vận hành máy phát", "Chuyển ATS"]);
        assert_eq!(names(filter(&rows, "", "mpd-01", "")), vec!["Vận hành máy phát"]);
        assert_eq!(names(filter(&rows, "Điện", "", "may phat")), vec!["Vận hành máy phát"]);
        assert_eq!(names(filter(&rows, "", "", "MAY PHAT 1")), vec!["Vận hành máy phát"]);
        assert!(filter(&rows, "Nước", "MPD-01", "").is_empty());
        // STT 1, 2, 3 theo danh sách đang hiển thị
        let shown = filter(&rows, "Điện", "", "");
        let stt: Vec<usize> = shown.iter().enumerate().map(|(i, _)| i + 1).collect();
        assert_eq!(stt, vec![1, 2]);
        assert_eq!(device_options(&rows), vec![("B-02".to_string(), "B-02".to_string()), ("MPD-01".to_string(), "Máy phát 1".to_string())]);
    }

    #[test]
    fn writes_touch_only_known_columns() {
        let c = read_columns(&heads(&["Tên hướng dẫn", "Nhóm", "Mã thiết bị", "Phiên bản", "Ngày cập nhật", "File", "Ghi chú"]), false).unwrap();
        let d = Ymd::new(2026, 12, 22).unwrap();
        let w = new_row_cells(&c, "A", "Điện", "", "v1", d, "", "U");
        let cols: Vec<usize> = w.iter().map(|x| x.col).collect();
        assert_eq!(cols, vec![0, 1, 3, 4, 5]);
        assert_eq!(w[3].value, CellValue::Number(d.serial()));
        let w = new_file_cells(&c, "", d, "U");
        assert_eq!(w.iter().map(|x| x.col).collect::<Vec<_>>(), vec![4, 5]);
        let w = new_file_cells(&c, "v2", d, "U");
        assert_eq!(w[0], CellWrite { col: 3, value: CellValue::Text("v2".into()) });
        assert_eq!(clean_text("Tên", "  a \n b ", 10).unwrap(), "a b");
        assert!(clean_text("Tên", "abcdef", 3).is_err());
    }
}
