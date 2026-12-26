//! "Đã có sẵn file": từ các cột và vài dòng mẫu của Google Sheet, Excel đoán ra các ô của thẻ. Đoán theo quy tắc, người
//! tạo thẻ xem lại và sửa ở bước Các ô.

use std::collections::HashSet;

use super::tinh::{doc_gio, doc_so};
use super::{mau, LoaiO, TheTuTao, CHON_TOI_DA, O, O_TOI_DA, TEN_DAI};
use crate::components::ui::day::{parse_dmy, parse_iso};

fn la_ngay(v: &str) -> bool {
    let dau = v.split_whitespace().next().unwrap_or("");
    parse_iso(dau).or_else(|| parse_dmy(dau)).is_some()
}

/// Kiểu của một cột theo tên và các giá trị mẫu.
pub fn doan_kieu(ten: &str, v: &[&str]) -> (LoaiO, Vec<String>) {
    let thap = ten.to_lowercase();
    let co: Vec<&str> = v.iter().map(|v| v.trim()).filter(|v| !v.is_empty()).collect();
    let moi = |f: fn(&str) -> bool| !co.is_empty() && co.iter().all(|v| f(v));
    if moi(la_ngay) {
        return (LoaiO::Ngay, vec![]);
    }
    if moi(|v| doc_gio(&v.split(':').take(2).collect::<Vec<_>>().join(":")).is_some()) {
        return (LoaiO::Gio, vec![]);
    }
    if co.iter().all(|v| matches!(v.to_uppercase().as_str(), "TRUE" | "FALSE")) && !co.is_empty() {
        return (LoaiO::Tick, vec![]);
    }
    // Mã số, số điện thoại ghi bằng chữ số nhưng không phải số để cộng
    let la_ma = ["mã", "id", "sđt", "điện thoại", "số hđ", "stt"].iter().any(|t| thap == *t || thap.starts_with(&format!("{t} ")));
    if !la_ma && moi(|v| doc_so(v.trim_end_matches(['đ', '%']).trim()).is_some()) {
        return (LoaiO::So, vec![]);
    }
    if thap.starts_with("người") || thap.contains("nhân viên") {
        return (LoaiO::Nguoi, vec![]);
    }
    let mut da = HashSet::new();
    let khac: Vec<String> = co.iter().filter(|v| da.insert(v.to_lowercase())).map(|v| v.to_string()).collect();
    // Ít giá trị, lặp lại nhiều, chữ ngắn: hợp với danh sách chọn
    if co.len() >= 8 && khac.len() >= 2 && khac.len() <= 12.min(CHON_TOI_DA) && khac.len() * 3 <= co.len() && khac.iter().all(|c| c.chars().count() <= 40) {
        return (LoaiO::Chon, khac);
    }
    (LoaiO::Chu, vec![])
}

/// Thẻ dựng từ một bảng: mỗi cột một ô, kèm vài số ở Tổng quan. `tieu_de` theo đúng thứ tự cột trên file, ô trống bỏ qua.
pub fn tu_bang(ten: &str, tieu_de: &[String], dong: &[Vec<String>]) -> TheTuTao {
    let mut t = TheTuTao { ten: ten.chars().take(TEN_DAI).collect(), goi: "dữ liệu".into(), ..Default::default() };
    let mut da = HashSet::new();
    for (i, c) in tieu_de.iter().enumerate() {
        let goc = c.split_whitespace().collect::<Vec<_>>().join(" ");
        if goc.is_empty() || t.o.len() >= O_TOI_DA {
            continue;
        }
        let ten: String = goc.chars().take(TEN_DAI).collect();
        if !da.insert(ten.to_lowercase()) {
            continue;
        }
        let v: Vec<&str> = dong.iter().filter_map(|d| d.get(i)).map(|s| s.as_str()).collect();
        let (loai, chon) = doan_kieu(&ten, &v);
        t.them_o(O { ten, loai, chon, ..Default::default() });
        let ma = t.o.last().map(|o| o.ma.clone()).unwrap_or_default();
        t.noi.ghep.insert(ma, goc);
    }
    for g in mau::goi_y_tinh(&t).into_iter().take(4) {
        g.them(&mut t);
    }
    for s in t.so.iter_mut().take(super::TRANG_CHU_TOI_DA) {
        s.trang_chu = true;
    }
    t
}

/// Vị trí cột của từng ô theo tiêu đề đang có trên file: (các ô tìm thấy, tên cột không thấy).
pub fn tim_cot(ghep: &std::collections::BTreeMap<String, String>, tieu_de: &[String]) -> (Vec<(String, usize)>, Vec<String>) {
    let gon = |s: &str| s.split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase();
    let (mut ra, mut thieu) = (Vec::new(), Vec::new());
    for (o, c) in ghep {
        match tieu_de.iter().position(|t| gon(t) == gon(c)) {
            Some(i) => ra.push((o.clone(), i)),
            None => thieu.push(c.clone()),
        }
    }
    (ra, thieu)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    fn h(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn doan_o_tu_bang() {
        let dau = h(&["NGÀY", "", "Người  làm", "Mã", "Số tiền", "Tình trạng", "Giờ", "Ghi chú", "Ghi chú"]);
        let dong: Vec<Vec<String>> = (0..9).map(|i| h(&["24/12/2026", "x", "A", "001", "1.200.000đ", if i % 3 == 0 { "Xong" } else { "Chưa" }, "08:15:00", "gõ tự do", ""])).collect();
        let t = tu_bang("File chi", &dau, &dong);
        assert_eq!(t.o.iter().map(|o| (o.ten.as_str(), o.loai)).collect::<Vec<_>>(), [
            ("NGÀY", LoaiO::Ngay),
            ("Người làm", LoaiO::Nguoi),
            ("Mã", LoaiO::Chu),
            ("Số tiền", LoaiO::So),
            ("Tình trạng", LoaiO::Chon),
            ("Giờ", LoaiO::Gio),
            ("Ghi chú", LoaiO::Chu),
        ]);
        let mut luu = t.clone();
        luu.noi = Default::default();
        luu.sach().unwrap();
        let (cot, thieu) = tim_cot(&t.noi.ghep, &dau);
        assert_eq!((cot.len(), thieu.len()), (7, 0));
        let mut sai = BTreeMap::new();
        let d = t.tu_hang(&cot, &dong[0], &mut sai).unwrap();
        assert_eq!((d["o1"].as_str(), d["o4"].as_str(), d["o6"].as_str()), ("2026-12-24", "1200000", "08:15"));
        assert!(sai.is_empty());
        let mut hong = dong[0].clone();
        hong[0] = "hôm qua".into();
        assert!(!t.tu_hang(&cot, &hong, &mut sai).unwrap().contains_key("o1"));
        assert_eq!(sai["NGÀY"], 1);
        assert!(t.tu_hang(&cot, &h(&["", "", ""]), &mut sai).is_none());
        assert_eq!(tim_cot(&t.noi.ghep, &h(&["ngày"])).1.len(), 6, "cột đổi tên thì báo thiếu");
    }
}
