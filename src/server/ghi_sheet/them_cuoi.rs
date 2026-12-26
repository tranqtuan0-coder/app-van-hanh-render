//! Thêm dòng vào cuối một tab Google Sheet đang có: tìm hàng tiêu đề, tìm dòng trống cuối, chép công thức xuống, và nhận ra
//! dòng đã nằm trên Sheet từ lần gửi trước chưa rõ kết quả. Không thêm cột, không sửa dòng cũ.
//! Dùng cho form mã QR và thẻ tự tạo.

use std::collections::BTreeMap;

use serde_json::Value;

use super::google::NoiDung;
use super::logic::{cach_dien, lenh_chep_cong_thuc, lenh_o, lenh_them_dong, so_ngay, CachDien, O};
use crate::server::doc_bang::{dong_tieu_de, so};
use crate::server::sheet_sync::parse::parse_date;

const DAU: usize = 20;

/// Nội dung một dòng: tên cột → giá trị.
pub type Cot = BTreeMap<String, O>;

pub fn chu(o: &O) -> String {
    match o {
        O::Chu(s) => s.clone(),
        O::So(n) => n.to_string().replace('.', ","),
        O::Ngay(d) => d.format("%d/%m/%Y").to_string(),
        O::Luc(t) => t.format("%d/%m/%Y %H:%M:%S").to_string(),
    }
}

pub fn gon(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Hàng tiêu đề: dòng đầu tiên có đủ các cột đã ghép; không có thì dòng nhiều chữ nhất trong các dòng đầu.
pub fn hang_tieu_de(chu: &[Vec<String>], can: &[&str]) -> usize {
    let du = |r: &&Vec<String>| !can.is_empty() && can.iter().all(|c| r.iter().any(|x| gon(x) == *c));
    chu.iter().take(DAU).position(|r| du(&r)).unwrap_or_else(|| dong_tieu_de(&chu[..chu.len().min(DAU)].to_vec()))
}

pub struct ViTri {
    /// Dòng trống đầu tiên sau nội dung
    pub cuoi: usize,
    /// Cột đã ghép → vị trí
    pub cot: BTreeMap<String, usize>,
    /// Cột người dùng để công thức từng dòng: chép công thức xuống
    pub chep: Vec<usize>,
    pub tieu_de: usize,
}

pub fn vi_tri(nd: &NoiDung, can: &[&str]) -> Result<ViTri, String> {
    let td = hang_tieu_de(&nd.chu, can);
    let dau: Vec<String> = nd.chu.get(td).map(|r| r.iter().map(|c| gon(c)).collect()).unwrap_or_default();
    let mut cot = BTreeMap::new();
    for c in can {
        let i: Vec<usize> = (0..dau.len()).filter(|i| dau[*i] == *c).collect();
        match i[..] {
            [i] => cot.insert(c.to_string(), i),
            [] => return Err(format!("Trang tính không còn cột “{c}”. Sửa lại tên cột trên Sheet, hoặc sửa phần Nơi lưu.")),
            _ => return Err(format!("Trang tính có {} cột cùng tên “{c}”.", i.len())),
        };
    }
    let rong = nd.chu.iter().map(Vec::len).max().unwrap_or(0);
    let ct = |tu: usize, den: usize, c: usize| (tu..den).map(|d| nd.cong_thuc.get(d).and_then(|r| r.get(c)).map_or("", |s| s.trim())).collect::<Vec<_>>();
    // Cột công thức tự tràn và ô tick trống (FALSE) kéo sẵn xuống dưới không tính là dòng đã có nội dung
    let tran: Vec<bool> = (0..rong).map(|c| cach_dien(&ct(td, nd.chu.len(), c)) == CachDien::BoTrong).collect();
    let co = |r: &Vec<String>| r.iter().enumerate().any(|(c, v)| !tran[c] && !v.trim().is_empty() && v.trim() != "FALSE");
    let cuoi = nd.chu.iter().rposition(co).map_or(td + 1, |i| (i + 1).max(td + 1));
    let mut chep = Vec::new();
    for c in 0..rong {
        let ten = cot.iter().find(|x| *x.1 == c).map(|x| x.0);
        match (if tran[c] { CachDien::BoTrong } else { cach_dien(&ct(td, cuoi, c)) }, ten) {
            (CachDien::GiaTri, _) | (CachDien::BoTrong, None) => {}
            (CachDien::ChepCongThuc, None) if cuoi > td + 1 => chep.push(c),
            (_, None) => {}
            (_, Some(t)) => return Err(format!("Cột “{t}” đang có công thức, app không ghi đè. Ghép ô vào cột khác.")),
        }
    }
    Ok(ViTri { cuoi, cot, chep, tieu_de: td })
}

/// Nội dung đang hiện trên Sheet có phải là thứ app đã ghi không (Sheet hiện số, ngày theo định dạng của ô).
fn giong(nay: &str, goc: Option<f64>, o: &O) -> bool {
    let nay = nay.trim();
    match o {
        O::Chu(s) => nay == s.trim(),
        O::So(n) => goc.is_some_and(|g| (g - n).abs() < 1e-9) || so(nay).is_some() && so(nay) == so(&chu(o)),
        O::Ngay(d) => parse_date(nay) == Some(*d),
        O::Luc(t) => goc.is_some_and(|g| (g - so_ngay(t)).abs() < 5e-6) || nay == chu(o),
    }
}

/// Vị trí (trong `dong`) các dòng đã nằm trên Sheet từ lần gửi trước. Dòng có ghi thời gian gửi thì tìm cả trang, không thì
/// chỉ tìm từ `tu` trở xuống. Mỗi dòng trên Sheet chỉ nhận một lần gửi.
pub fn da_co<'a>(nd: &NoiDung, v: &ViTri, dong: impl Iterator<Item = &'a Cot>, tu: usize) -> Vec<usize> {
    let mut dung = vec![false; nd.chu.len()];
    let mut ra = Vec::new();
    for (k, d) in dong.enumerate() {
        let co_luc = d.values().any(|o| matches!(o, O::Luc(_)));
        let dau = if co_luc { v.tieu_de + 1 } else { tu.max(v.tieu_de + 1) };
        let khop = |i: &usize| {
            !dung[*i]
                && d.iter().all(|(c, o)| {
                    let j = v.cot[c];
                    giong(nd.chu[*i].get(j).map_or("", String::as_str), nd.so.get(*i).and_then(|r| r.get(j)).copied().flatten(), o)
                })
        };
        if let Some(i) = (dau..nd.chu.len()).find(khop) {
            dung[i] = true;
            ra.push(k);
        }
    }
    ra
}

/// Lệnh thêm các dòng vào cuối, gửi trong một lô: Google làm hết hoặc không làm gì.
pub fn lenh<'a>(gid: i64, so_dong: usize, v: &ViTri, dong: impl Iterator<Item = &'a Cot>) -> Vec<Value> {
    let mut ra = Vec::new();
    for (k, d) in dong.enumerate() {
        let i = v.cuoi + k;
        ra.push(lenh_them_dong(gid, i, so_dong + k, i > v.tieu_de + 1));
        ra.extend(v.chep.iter().map(|c| lenh_chep_cong_thuc(gid, v.cuoi - 1, i, *c)));
        ra.extend(d.iter().map(|(c, o)| lenh_o(gid, i, v.cot[c], o)));
    }
    ra
}
