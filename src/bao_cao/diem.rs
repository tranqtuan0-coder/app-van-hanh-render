//! Điểm đáng nêu của báo cáo, ghép từ nhận xét đã tính của từng slide.

use super::kieu::*;

/// Các điểm đáng nêu của cả báo cáo: câu đầu của từng slide, thêm câu có ngày tăng mạnh.
pub fn diem(n: &NoiDung, kq: &[KetQua]) -> Vec<String> {
    let mut chinh = Vec::new();
    let mut them = Vec::new();
    // Biểu đồ con trùng số với một slide khác thì đã có câu ở slide đó
    let con = n.slide.iter().zip(kq).filter(|(s, _)| !s.an).flat_map(|(s, k)| s.con.iter().zip(&k.con)).filter(|(c, _)| !n.slide.iter().any(|s| s.cung_bieu_do(c)));
    for (s, k) in n.slide.iter().zip(kq).filter(|(s, _)| !s.an && !s.hien.khong_so() && !matches!(s.hien, Hien::OSo | Hien::Nhieu)).chain(con).filter(|(_, k)| k.trong.is_empty()) {
        let ten = s.tieu_de.trim();
        let ghep = |c: &str| format!("{ten}: {}", c.chars().next().map(|a| a.to_lowercase().chain(c.chars().skip(1)).collect::<String>()).unwrap_or_default());
        let mut c = k.nhan_xet.iter();
        chinh.extend(c.next().map(|c| ghep(c)));
        them.extend(c.filter(|c| c.starts_with("Cao nhất") || c.starts_with("Nhiều nhất") || c.contains("cao nhất") || (c.contains("1,5 lần") && !c.starts_with("Không"))).map(|c| ghep(c)));
    }
    chinh.extend(them);
    chinh
}

/// Số câu tự đưa lên slide Ô số.
pub const DIEM_TU_CHON: usize = 4;

/// Ghi nhận xét tự tính của các slide Ô số.
pub fn dat_diem(n: &NoiDung, kq: &mut [KetQua]) {
    let d: Vec<String> = diem(n, kq).into_iter().take(DIEM_TU_CHON).collect();
    for (_, k) in n.slide.iter().zip(kq.iter_mut()).filter(|(s, _)| s.hien == Hien::OSo) {
        k.nhan_xet = d.clone();
    }
}
