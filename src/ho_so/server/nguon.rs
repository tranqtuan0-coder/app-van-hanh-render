//! Nguồn Google Sheet của Hồ sơ do Admin chọn: đọc tab, đổi tiêu đề theo cách ghép cột, đề nghị cách ghép.

use super::google::{GErr, Google, Grid};
use super::service::sa_email;
use super::store::{self, Nguon};
use crate::api::ghep_cot::{CotCan, Ghep, GhepXem};
use crate::ho_so::api::{CotHoSoXem, NguonHoSo};
use crate::ho_so::logic::{Cell, CHO_CHON};
use crate::server::ghep_cot::{self, O};
use crate::server::sheets::{self, GoogleApp};

/// Tên loại nguồn khi dùng phần ghép cột chung
const LOAI: &str = "hoso";
/// Số dòng đầu của tab dùng để tìm hàng tiêu đề
const DAU: usize = 20;

impl O for Cell {
    fn doc(&self) -> String {
        self.text.clone()
    }
    fn tu(text: String) -> Self {
        Cell { text, ..Default::default() }
    }
}

/// Đọc tab của nguồn. Đã ghép cột thì tiêu đề được đổi sang tên chuẩn; trả kèm hàng tiêu đề (`None` = chưa ghép, tự tìm).
pub async fn doc(g: &Google, sheet_id: &str, n: &Nguon) -> Result<(Grid, Option<usize>), String> {
    let mut grid = g.grid(sheet_id, &n.tab).await.map_err(|e| match e {
        GErr::BadRange => format!("Trong file không có tab \"{}\". {CHO_CHON} tab.", n.tab),
        e => e.message(sa_email().as_deref()),
    })?;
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

/// (hàng tiêu đề, cách ghép đề nghị). `hang` = 0: tự tìm.
pub fn de_nghi(can: Vec<CotCan>, rows: &[Vec<Cell>], hang: i32, luu: &Ghep) -> (i32, GhepXem) {
    let luoi: Vec<Vec<String>> = rows.iter().take(hang.max(0) as usize + 60).map(|r| r.iter().map(|c| c.text.clone()).collect()).collect();
    let hang = if hang > 0 { hang as usize } else { ghep_cot::tim_hang(&can, LOAI, &luoi[..luoi.len().min(DAU)], 1) };
    if luoi.len() < hang {
        let loi = if luoi.is_empty() { "Tab đang trống.".into() } else { format!("Tab không có dòng {hang}.") };
        return (hang as i32, GhepXem { loi, ..Default::default() });
    }
    (hang as i32, ghep_cot::xem(can, LOAI, &luoi, hang, luu))
}

/// Các tab của file và cột của tab đang chọn; lỗi nằm trong `xem.loi`.
pub async fn doc_cot(huong_dan: bool, n: &NguonHoSo) -> CotHoSoXem {
    let hong = |tabs: Vec<String>, loi: String| CotHoSoXem { tabs, xem: GhepXem { loi, ..Default::default() }, ..Default::default() };
    let id = match store::sheet_id(&n.sheet) {
        Ok(id) if id.is_empty() => return hong(vec![], "Chưa có link Google Sheet.".into()),
        Ok(id) => id,
        Err(m) => return hong(vec![], m),
    };
    let email = sa_email();
    let tabs: Vec<String> = match sheets::tabs(GoogleApp::HoSo, &id).await {
        Ok(t) => t.into_iter().map(|t| t.0).collect(),
        Err(e) => return hong(vec![], sheets::user_message(&e, &id, "", email.as_deref())),
    };
    let tab = match tabs.iter().find(|t| **t == n.tab) {
        Some(t) => t.clone(),
        None if tabs.len() == 1 => tabs[0].clone(),
        None => return hong(tabs, String::new()),
    };
    let doc = async { Google::connect().await?.grid(&id, &tab).await };
    match doc.await {
        Ok(grid) => {
            let (hang, xem) = de_nghi(can(huong_dan), &grid.rows, n.hang, &serde_json::from_str(&n.ghep).unwrap_or_default());
            CotHoSoXem { tabs, tab, hang, xem }
        }
        Err(e) => CotHoSoXem { tab, ..hong(tabs, e.message(email.as_deref())) },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ho_so::logic::parse_table_ghep;

    fn luoi(r: &[&[&str]]) -> Vec<Vec<Cell>> {
        r.iter().map(|r| r.iter().map(|t| Cell::tu(t.to_string())).collect()).collect()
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

    #[test]
    fn huong_dan_tu_tim_hang_tieu_de_va_doan_cot() {
        let l = luoi(&[&["Tài liệu vận hành"], &["Hướng dẫn", "Tệp", "Phiên bản"], &["Bơm", "", "v1"]]);
        let (hang, x) = de_nghi(can(true), &l, 0, &Ghep::new());
        assert_eq!((hang, x.ghep["Tên hướng dẫn"].as_str(), x.ghep["File"].as_str()), (2, "Hướng dẫn", "Tệp"));
        assert!(x.thieu(&x.ghep).is_empty());
        assert_eq!(de_nghi(can(true), &[], 0, &Ghep::new()).1.loi, "Tab đang trống.");
    }
}
