//! Nguồn Google Sheet của Sửa chữa: tab, hàng tiêu đề và cột do Admin chọn ở Cài đặt dữ liệu.

use crate::api::ghep_cot::CotCan;
use crate::server::ghep_cot::{self, Nguon};
use crate::server::sheets;
use crate::sua_chua::sheet_map::{self, Columns, BAT_BUOC, SCHEMA};

pub const LOAI: &str = "suachua";

pub fn can() -> Vec<CotCan> {
    let khac = |m: &[&str]| m.iter().map(|k| k.to_string()).collect();
    SCHEMA.iter().map(|(f, ten, mau)| CotCan { khoa: ten.to_string(), ten: ten.to_string(), bat_buoc: BAT_BUOC.contains(f), khac: khac(mau), tinh: None }).collect()
}

/// Vị trí các cột trong tab vừa đọc. Chưa ghép cột thì nhận theo tên quen.
pub fn nhan_cot(rows: &[Vec<String>], n: &Nguon) -> Result<Columns, String> {
    let hang = n.hang.max(1) as usize;
    let mut dau = rows.get(hang - 1).cloned().unwrap_or_default();
    if n.ghep.is_empty() {
        let (cols, add) = sheet_map::plan_headers(&dau);
        return sheet_map::missing_message(&add).map_or(Ok(Columns { hang, ..cols }), Err);
    }
    if dau.is_empty() {
        return Err(format!("Tab không có dòng tiêu đề {hang}. Vào Cài đặt dữ liệu chọn lại hàng tiêu đề."));
    }
    // Cột không có tiêu đề được gọi theo chữ cột nên phải biết cả những cột chỉ có dữ liệu
    let rong = rows.iter().skip(hang - 1).map(Vec::len).max().unwrap_or(0);
    dau.resize(rong, String::new());
    let dau = ghep_cot::ap(vec![dau], LOAI, 1, &n.ghep).map_err(|e| {
        let m = sheets::user_message(&e, &n.sheet_id, &n.tab, None);
        match ghep_cot::cot_mat(&m) {
            Some(c) => format!("Không thấy cột đã chọn cho: {}. Có thể tên cột trong file đã đổi. Vào Cài đặt dữ liệu chọn lại cột.", c.join(", ")),
            None => m,
        }
    })?;
    let chon = |ten: &str| n.ghep.get(ten).is_some_and(|t| crate::api::ghep_cot::la_cot(t));
    let index = SCHEMA.iter().filter(|s| chon(s.1)).filter_map(|s| Some((s.0, dau[0].iter().position(|o| o == s.1)?))).collect();
    Ok(Columns { index, width: rong, hang })
}
