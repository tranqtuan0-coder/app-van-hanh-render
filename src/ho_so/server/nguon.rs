//! Nguồn Google Sheet của Hồ sơ do Admin chọn: đọc tab, đổi tiêu đề theo cách ghép cột, đề nghị cách ghép.

use super::google::{Google, Grid};
use crate::api::ghep_cot::CotCan;
use crate::ho_so::logic::{Cell, CHO_CHON};
use crate::server::ghep_cot::{self, Nguon, O};
use crate::server::sheets;

/// Tên loại nguồn khi dùng phần ghép cột chung
pub const LOAI: &str = "hoso";

impl O for Cell {
    fn doc(&self) -> String {
        self.text.clone()
    }
    fn tu(text: String) -> Self {
        Cell { text, ..Default::default() }
    }
}

/// Mở Google Sheet đọc tab của nguồn: chỉ dùng khi app sắp ghi một dòng và khi Kiểm tra kết nối.
pub async fn doc(g: &Google, sheet_id: &str, n: &Nguon) -> Result<(Grid, Option<usize>), String> {
    ap(super::ban_sao::doc_google(g, sheet_id, &n.tab).await?, sheet_id, n)
}

/// Bản trong database của tab. Các trang chỉ dùng hàm này.
pub async fn doc_kho(chinh: &sqlx::PgPool, sheet_id: &str, n: &Nguon) -> Result<(Grid, Option<usize>), String> {
    ap(super::ban_sao::lay(chinh, sheet_id, &n.tab).await?, sheet_id, n)
}

/// Đã ghép cột thì tiêu đề được đổi sang tên chuẩn; trả kèm hàng tiêu đề (`None` = chưa ghép, tự tìm).
fn ap(mut grid: Grid, sheet_id: &str, n: &Nguon) -> Result<(Grid, Option<usize>), String> {
    if n.ghep.is_empty() {
        return Ok((grid, None));
    }
    grid.rows = ghep_cot::ap(grid.rows, LOAI, n.hang, &n.ghep).map_err(|e| {
        let m = sheets::user_message(&e, sheet_id, &n.tab, None);
        match ghep_cot::cot_mat(&m) {
            Some(c) => format!("Không thấy cột đã chọn cho: {}. Có thể tên cột trong file đã đổi. {CHO_CHON} lại cột.", c.join(", ")),
            None => m,
        }
    })?;
    Ok((grid, Some(n.hang.max(1) as usize)))
}

pub fn can(huong_dan: bool) -> Vec<CotCan> {
    if huong_dan { crate::ho_so::huong_dan::cot_can() } else { crate::ho_so::logic::cot_can() }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::api::ghep_cot::{Ghep, GhepXem};
    use crate::ho_so::logic::parse_table_ghep;

    fn luoi(r: &[&[&str]]) -> Vec<Vec<Cell>> {
        r.iter().map(|r| r.iter().map(|t| Cell::tu(t.to_string())).collect()).collect()
    }

    fn de_nghi(can: Vec<CotCan>, l: &[Vec<Cell>], hang: i32, luu: &Ghep) -> (i32, GhepXem) {
        ghep_cot::de_nghi(can, LOAI, &l.iter().map(|r| r.iter().map(O::doc).collect()).collect::<Vec<Vec<String>>>(), hang, luu)
    }

    /// File của người dùng đặt tên cột khác hẳn, lại có một cột trùng tên quen mà không được chọn.
    #[test]
    fn danh_muc_doc_theo_cot_da_chon() {
        let l = luoi(&[&["Theo dõi giấy tờ 2026"], &["Hạng mục", "Tên giấy tờ", "Phân loại", "Hết hiệu lực", "Đính kèm"], &["X", "Hệ thống gaz", "Kiểm định", "01/02/2027", ""]]);
        let (hang, x) = de_nghi(can(false), &l, 2, &Ghep::new());
        assert_eq!((hang, x.tieu_de.len()), (2, 5));
        let ghep: Ghep = [("Danh mục", "Tên giấy tờ"), ("Loại hồ sơ", "Phân loại"), ("Ngày kết thúc", "Hết hiệu lực"), ("File", "Đính kèm"), ("Ghi chú", "")].map(|(a, b)| (a.to_string(), b.to_string())).into();
        let t = parse_table_ghep(&ghep_cot::ap(l, LOAI, 2, &ghep).unwrap(), 2).unwrap();
        assert_eq!((t.rows[0].name.as_str(), t.rows[0].kind.as_str(), t.cols.file, t.rows[0].row), ("Hệ thống gaz", "Kiểm định", 4, 3));
        assert_eq!(t.rows[0].end.unwrap().vn(), "01/02/2027");
    }

    /// Tiêu đề đúng như file danh mục người dùng gửi 28/12/2026, chưa có dòng nào: app đề nghị đủ cột.
    #[test]
    fn file_danh_muc_cua_nguoi_dung() {
        let l = luoi(&[&["STT", "Tên", "Loại", "Phiên bản", "Ngày cập nhật", "Hiệu lực", "file"]]);
        let (hang, x) = de_nghi(can(false), &l, 0, &Ghep::new());
        assert_eq!((hang, x.ghep.get("Danh mục").map(String::as_str), x.ghep["Loại hồ sơ"].as_str(), x.ghep["File"].as_str()), (1, Some("Tên"), "Loại", "file"));
        assert_eq!(x.ghep["Ngày kết thúc"], "Hiệu lực");
        assert!(x.thieu(&x.ghep).is_empty());
        assert!(parse_table_ghep(&ghep_cot::ap(l, LOAI, 1, &x.ghep).unwrap(), 1).unwrap().rows.is_empty());
    }

    #[test]
    fn huong_dan_tu_tim_hang_tieu_de_va_doan_cot() {
        let l = luoi(&[&["Tài liệu vận hành"], &["Hướng dẫn", "Tệp", "Phiên bản"], &["Bơm", "", "v1"]]);
        let (hang, x) = de_nghi(can(true), &l, 0, &Ghep::new());
        assert_eq!((hang, x.ghep["Tên hướng dẫn"].as_str(), x.ghep["File"].as_str()), (2, "Hướng dẫn", "Tệp"));
        assert!(x.thieu(&x.ghep).is_empty());
        assert_eq!(de_nghi(can(true), &[], 0, &Ghep::new()).1.loi, "Tab đang trống.");
    }
}
