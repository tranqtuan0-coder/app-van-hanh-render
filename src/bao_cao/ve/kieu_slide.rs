//! 26 kiểu slide (người dùng chốt 27/12/2026: 14 kiểu đầu, rồi thêm 12 kiểu). Tên theo bố cục vì màu đổi được. Chỉ theo phong cách các mẫu trên mạng, không chép file hay hình.

use super::hinh::*;
use crate::bao_cao::kieu::{BangMau, MauRieng, SO_KIEU};

/// Cách vẽ ô số.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KieuO {
    Trang,
    So,
    Mau,
    Ke,
    Vien,
    Vong,
    Dau,
    Vien2,
    /// Ô đầu nền chuyển màu, các ô sau nền thẻ
    DauNoi,
    /// Số có màu ở giữa ô
    SoMau,
    /// Số có màu, không có khung
    Tran,
    /// Các số chung một khung dài
    Dai,
    /// Chấm màu cạnh tên
    Cham,
}

#[derive(Clone, Copy)]
struct Goc {
    bg: &'static str,
    ink: &'static str,
    mo: &'static str,
    m: [&'static str; 5],
    /// Ô nội dung: nền, viền, bo góc, bóng
    the: (&'static str, Option<&'static str>, f64, bool),
    hb: &'static str,
    td: (Khung, Can, f64),
    o: Khung,
    kp: KieuO,
    net: bool,
}

/// Kiểu đã áp bảng màu.
#[derive(Clone, Debug, PartialEq)]
pub struct Kieu {
    pub so: u8,
    pub bg: String,
    pub ink: String,
    pub mo: String,
    pub m: [String; 5],
    pub the_nen: String,
    pub the_vien: Option<String>,
    pub bo: f64,
    pub bong: bool,
    pub hb: String,
    pub td: (Khung, Can, f64),
    pub td_mau: String,
    pub o: Khung,
    pub kp: KieuO,
    pub net: bool,
    pub toi: bool,
    /// Kiểu 25: hai màu của nền chuyển
    pub nen: Option<[String; 2]>,
}

/// (số, tên, gợi ý dùng)
pub const KIEU: [(u8, &str, &str); SO_KIEU as usize] = [
    (1, "Khung thẻ", ""),
    (2, "Cột trái", "Hợp báo cáo cấp trên"),
    (3, "Ô màu đặc", ""),
    (4, "Nét kỹ thuật", ""),
    (5, "Ảnh lớn", ""),
    (6, "Nền tối", ""),
    (7, "Khung nhỏ", ""),
    (8, "Đầu ô màu", ""),
    (9, "Kẻ viền so kỳ", "Hợp so sánh kỳ"),
    (10, "Dải màu", ""),
    (11, "Số viên tròn", ""),
    (12, "Tối giản", ""),
    (13, "Bảng số bên trái", "Hợp Năng Lượng"),
    (14, "Viền đậm", ""),
    (15, "Ô màu dịu", "Hợp nhiều biểu đồ"),
    (16, "Số chung khung", "Hợp Năng Lượng"),
    (17, "Ô đầu nổi bật", "Hợp nhiều biểu đồ"),
    (18, "Đen, ô tươi", "Hợp nhiều biểu đồ"),
    (19, "Đầu trang bo tròn", "Hợp nhiều biểu đồ"),
    (20, "Tối, nét sáng", "Hợp nhiều biểu đồ"),
    (21, "Đồng hồ và bảng", "Hợp bảo trì"),
    (22, "Đầu trang đậm", "Hợp báo cáo quý"),
    (23, "Xanh đêm, ô nhạt", "Hợp báo cáo năm"),
    (24, "Khối bo góc", "Hợp báo cáo năm"),
    (25, "Nền chuyển màu", ""),
    (26, "Nền ấm, vòng nét", "Hợp họp tháng"),
];

pub const BANG_MAU: [(&str, [&str; 5]); 5] = [
    ("Xanh ngọc", ["0F5F63", "E0A526", "8CC0BE", "D3E7E6", "083A3D"]),
    ("Xanh dương", ["1F4E8C", "F2A03D", "8FB4DE", "D6E4F4", "12305A"]),
    ("Xanh lá", ["2F6B2F", "E08A2E", "9CC48A", "DCEBD5", "1A421A"]),
    ("Tím", ["54398A", "EE8FB0", "B3A2DA", "E3DCF2", "33205C"]),
    ("Xám đen", ["333A42", "C9A24B", "9AA3AD", "DFE3E7", "16191D"]),
];

const GIUA: (Khung, Can, f64) = (k(0.6, 0.35, 12.1, 0.8), Can::Giua, 30.0);
const VUNG: Khung = k(0.6, 1.4, 12.1, 5.45);

fn goc(so: u8) -> Goc {
    let g = |bg, ink, mo, m, the, hb, td, o, kp| Goc { bg, ink, mo, m, the, hb, td, o, kp, net: false };
    match so {
        2 => g("FFFFFF", "1A2E40", "56687A", ["1A2E40", "F0917A", "8FA9BE", "CBD8E3", "4F6E89"], ("F3F6F9", None, 0.0, false), "1A2E40", (k(0.45, 2.3, 2.75, 2.9), Can::Trai, 28.0), k(4.1, 0.6, 8.7, 6.2), KieuO::So),
        3 => g("FFFFFF", "20202A", "5E5E6B", ["F2994A", "E8563A", "E75A96", "A750B8", "7C62D0"], ("FAF7F9", None, 0.12, false), "E8563A", GIUA, VUNG, KieuO::Mau),
        4 => g("FFFFFF", "12393B", "4F6B6C", ["1F7A7C", "F2A03D", "9CCBCB", "0F4A4C", "C9E2E2"], ("F2F8F8", None, 0.0, false), "BFDDDD", (k(0.7, 0.45, 9.3, 0.8), Can::Trai, 32.0), k(0.7, 1.75, 11.9, 5.05), KieuO::So),
        5 => g("FBF5A3", "141414", "4A4720", ["141414", "8C8432", "CFC34F", "5F5920", "B4570F"], ("FBF5A3", Some("141414"), 0.0, false), "141414", (k(0.6, 0.75, 12.1, 0.85), Can::Trai, 36.0), k(0.6, 1.85, 12.1, 4.95), KieuO::Ke),
        6 => g("242424", "FFFFFF", "C4C4C4", ["F04E30", "E6E6E6", "8E8E8E", "F7A08F", "5B5B5B"], ("303030", Some("6B6B6B"), 0.0, false), "F04E30", (k(0.95, 0.6, 9.5, 0.8), Can::Trai, 32.0), k(0.95, 1.65, 11.4, 4.95), KieuO::Vien),
        7 => g("FFFFFF", "1D2340", "596080", ["3FC4D4", "5B9BE6", "7D5CF0", "B9BECC", "2A7F9E"], ("F5F6FA", None, 0.08, true), "BFE6EE", GIUA, k(0.6, 1.35, 12.1, 5.5), KieuO::Vong),
        8 => g("FFFFFF", "1B2440", "566080", ["3D6CC4", "F7A21B", "9DB5E6", "FFD98A", "1F3C86"], ("EEF3FC", None, 0.0, false), "3D6CC4", (k(0.6, 0.35, 12.1, 0.8), Can::Trai, 32.0), VUNG, KieuO::Dau),
        9 => Goc { net: true, ..g("FFFFFF", "1C1230", "5A5368", ["6FA8DC", "F1C232", "2A1740", "A6A6A6", "D9E7F5"], ("FFFFFF", Some("1C1230"), 0.0, false), "6FA8DC", GIUA, VUNG, KieuO::Vien) },
        10 => g("FFFFFF", "121212", "565656", ["24685E", "B287B8", "9CC3BA", "143B36", "D8C3DC"], ("F6F4F7", None, 0.0, false), "143B36", (k(0.6, 0.45, 10.6, 0.8), Can::Trai, 34.0), k(0.6, 1.55, 11.1, 5.3), KieuO::So),
        11 => g("FFFFFF", "16294D", "53627D", ["1F3E73", "86BF9C", "BFDB96", "4668A3", "DCE9DF"], ("F4F8F2", None, 0.15, false), "1F3E73", GIUA, VUNG, KieuO::Vien2),
        12 => g("F8F8F8", "141414", "5A5A5A", ["1C1C1C", "8B8B8B", "C6C6C6", "4C4C4C", "E2E2E2"], ("FFFFFF", None, 0.0, false), "1C1C1C", (k(0.75, 0.5, 8.6, 0.8), Can::Trai, 32.0), k(0.75, 1.65, 11.8, 5.1), KieuO::Ke),
        13 => g("FFFFFF", "16331B", "4E6652", ["1B6B2A", "F9BF1E", "6CC04A", "A9DB8E", "0F4419"], ("F0F1F0", None, 0.15, false), "6CC04A", (k(0.95, 0.5, 11.4, 0.9), Can::Giua, 30.0), k(4.35, 1.75, 8.35, 5.1), KieuO::Mau),
        14 => Goc { net: true, ..g("FFFFFF", "111111", "505050", ["FFD21F", "FF9720", "F23C7E", "18B8F0", "111111"], ("FFFFFF", Some("111111"), 0.1, false), "FFD21F", GIUA, VUNG, KieuO::Vien) },
        15 => g("FFFFFF", "1C1C22", "5C5C66", ["F7A035", "FF9B9B", "F27E7E", "62CBF7", "0697A7"], ("FFFFFF", None, 0.12, true), "F7A035", GIUA, VUNG, KieuO::Mau),
        16 => g("FAFBFA", "1E2B24", "56645C", ["2FA36B", "8CC63F", "45B7D1", "BFE3A0", "1C6B45"], ("FFFFFF", Some("E1E8E3"), 0.06, true), "2FA36B", GIUA, VUNG, KieuO::Dai),
        17 => g("FFFFFF", "161B20", "5A646C", ["007F93", "F7A440", "7FDCE8", "D3EFF4", "0B4A5C"], ("F6F7F8", None, 0.08, true), "007F93", (k(0.6, 0.35, 12.1, 0.8), Can::Trai, 32.0), VUNG, KieuO::DauNoi),
        18 => g("0C0C0C", "FFFFFF", "BDBDBD", ["FF9F43", "22A7F0", "8CD04F", "FF5567", "B98BFF"], ("262626", None, 0.05, false), "FF9F43", GIUA, VUNG, KieuO::Mau),
        19 => g("F4FAF8", "22242E", "5D6170", ["4B3FE4", "EB5550", "27AE60", "F2B33D", "2A2490"], ("FFFFFF", None, 0.0, true), "4B3FE4", (k(3.5, 0.1, 6.33, 0.78), Can::Giua, 28.0), VUNG, KieuO::SoMau),
        20 => g("05061A", "FFFFFF", "B4B9D6", ["19E3F5", "8F7CFF", "3DDC84", "4D8BFF", "F59EFF"], ("0A0D26", Some("1B4B9A"), 0.1, false), "19E3F5", (k(0.6, 0.4, 12.1, 0.8), Can::Trai, 32.0), VUNG, KieuO::Cham),
        21 => g("FFFFFF", "14181F", "545B66", ["0A2463", "46A616", "FFC400", "E53935", "2F7DE1"], ("FFFFFF", Some("DADFE6"), 0.06, false), "0A2463", GIUA, VUNG, KieuO::Dau),
        22 => g("FFFFFF", "1A2342", "566083", ["232F55", "5B74B8", "A9B7DC", "D7DEF0", "11193A"], ("F6F7FB", Some("D5DAE8"), 0.06, true), "232F55", (k(0.6, 0.12, 11.4, 0.8), Can::Trai, 30.0), k(0.6, 1.35, 12.1, 5.5), KieuO::Dau),
        23 => g("26304A", "FFFFFF", "C3CBE0", ["A8E6E1", "F9D0BC", "CFC6EE", "C9EBC3", "F98BA5"], ("202A48", Some("2F5FA8"), 0.08, false), "F98BA5", (k(0.6, 0.35, 12.1, 0.8), Can::Trai, 34.0), VUNG, KieuO::Mau),
        24 => g("FBFDFF", "0B0B4F", "4F5684", ["0B0B4F", "7FD3EA", "8FA8F2", "C9DDFB", "2F6FB3"], ("F1F6FD", None, 0.15, false), "0B0B4F", (k(0.7, 0.45, 9.8, 0.8), Can::Trai, 32.0), k(0.7, 1.5, 11.9, 5.35), KieuO::Tran),
        25 => g("471A78", "FFFFFF", "DCCBEF", ["8E1F8F", "FFB52E", "C99BFF", "E9D5FF", "1A1464"], ("3A1566", None, 0.15, false), "FFB52E", (k(0.6, 0.6, 12.1, 0.75), Can::Trai, 32.0), k(0.6, 1.6, 12.1, 5.2), KieuO::So),
        26 => g("F3EBE7", "221C1A", "5F5350", ["9B2C3F", "4F8A97", "D98A4E", "E6CDBF", "2F8F63"], ("FBF6F3", None, 0.12, false), "9B2C3F", GIUA, VUNG, KieuO::Tran),
        _ => g("FFFFFF", "17302E", "55706C", ["3E7F78", "8FC1B5", "24524E", "C9DED8", "B7791F"], ("FFFFFF", Some("DCE8E5"), 0.0, true), "D3E6E0", GIUA, VUNG, KieuO::Trang),
    }
}

/// Năm màu gốc của kiểu, để hiện ở ô "Theo kiểu".
pub fn mau_goc(so: u8) -> [&'static str; 5] {
    goc(so).m
}

fn nang_sang(m: &mut [String; 5], nen: &str) {
    for x in m {
        let sang = (0..=9).map(|i| tron(x, "FFFFFF", i as f64 / 10.0)).find(|c| tuong_phan(c, nen) >= 3.0);
        *x = sang.unwrap_or_else(|| "FFFFFF".into());
    }
}

pub fn kieu(so: u8, mau: Option<&BangMau>) -> Kieu {
    let g = goc(so);
    let toi = matches!(so, 6 | 18 | 20 | 23 | 25);
    let mut nen = None;
    let (mut bg, mut m, mut the_nen, mut hb) = (g.bg.to_string(), g.m.map(String::from), g.the.0.to_string(), g.hb.to_string());
    if let Some(b) = mau {
        m = b.mau().map(|x| x.to_uppercase());
        hb = if do_sang(g.hb) > 0.3 { m[3].clone() } else { m[0].clone() };
        if so == 5 {
            bg = tron(&m[1], "FFFFFF", 0.78);
            the_nen = bg.clone();
        } else if !toi && the_nen != "FFFFFF" {
            the_nen = tron(&m[0], "FFFFFF", 0.94);
        }
        if so == 25 {
            // Nền đậm vừa đủ cho chữ trắng đọc rõ ở cả hai đầu
            let dam = |x: &str| (0..=9).map(|i| tron(x, "000000", i as f64 / 10.0)).find(|c| tuong_phan(c, "FFFFFF") >= 7.0).unwrap_or_else(|| "1A1A1A".into());
            (m[0], m[4]) = (dam(&m[0]), dam(&m[4]));
            bg = tron(&m[4], &m[0], 0.5);
            the_nen = tron(&bg, "000000", 0.2);
        }
        // Nền tối: màu trầm chìm vào nền thì nâng sáng để cột, thanh thấy rõ
        if toi && so != 25 {
            nang_sang(&mut m, &bg);
            hb = m[0].clone();
        }
    }
    if so == 25 {
        nen = Some([m[4].clone(), m[0].clone()]);
        // Màu nhấn thành màu cột chính, màu nền nâng sáng để dùng cho phần còn lại
        m.swap(0, 1);
        nang_sang(&mut m, &bg);
        hb = m[0].clone();
    }
    let ink = doc_ro(g.ink, &bg);
    let td_mau = if matches!(so, 2 | 19 | 22) { chu_tren(&m[0]) } else { ink.clone() };
    Kieu {
        so,
        mo: doc_ro(g.mo, &bg),
        ink,
        bg,
        m,
        the_nen,
        the_vien: g.the.1.map(String::from),
        bo: g.the.2,
        bong: g.the.3,
        hb,
        td: g.td,
        td_mau,
        o: g.o,
        kp: g.kp,
        net: g.net,
        toi,
        nen,
    }
}

/// Áp màu chỉnh riêng. Chữ không chỉnh thì tự đổi sáng, tối theo nền mới.
pub fn chinh_mau(ki: &mut Kieu, r: &MauRieng) {
    let td_cu = chu_tren(&ki.m[0]);
    for (m, r) in ki.m.iter_mut().zip(&r.chuoi) {
        if let Some(r) = r {
            m.clone_from(r);
        }
    }
    if let Some(n) = &r.nen {
        (ki.bg, ki.nen, ki.toi) = (n.clone(), None, do_sang(n) < 0.2);
    }
    if let Some(c) = &r.chu {
        ki.ink.clone_from(c);
    } else if r.nen.is_some() {
        ki.ink = chu_ro(&ki.ink, &ki.bg);
    }
    if r.nen.is_some() {
        ki.mo = doc_ro(&ki.mo, &ki.bg);
    }
    // Kiểu 2, 19, 22: tiêu đề nằm trên mảng màu chính
    ki.td_mau = match &r.tieu_de {
        Some(t) => t.clone(),
        None if matches!(ki.so, 2 | 19 | 22) => if r.chuoi[0].is_some() { chu_tren(&ki.m[0]) } else { td_cu },
        None if ki.so == 13 => ki.td_mau.clone(),
        None => ki.ink.clone(),
    };
    if let Some(k) = &r.khoi {
        ki.the_nen.clone_from(k);
    }
    if let Some(d) = &r.dau_bang {
        ki.hb.clone_from(d);
    }
}

pub fn hop(o: Khung, mau: &str) -> Hinh {
    Hinh::O { o, nen: Some(Nen::Mau(mau.into())), vien: None, bo: 0.0, bong: false }
}
fn hop_vien(o: Khung, nen: Option<&str>, vien: &str, day: f64) -> Hinh {
    Hinh::O { o, nen: nen.map(|n| Nen::Mau(n.into())), vien: Some((vien.into(), day)), bo: 0.0, bong: false }
}
pub fn net(o: Khung, mau: &str, day: f64) -> Hinh {
    Hinh::Net { o, mau: mau.into(), day, mui: false }
}

fn chuyen(o: Khung, mau: Vec<String>, goc: u32) -> Hinh {
    Hinh::O { o, nen: Some(Nen::Chuyen(mau, goc)), vien: None, bo: 0.0, bong: false }
}

fn khung_toi(a: &mut Vec<Hinh>, m: &[String; 5]) {
    for o in [k(0.5, 0.35, 12.33, 0.0), k(0.5, 7.1, 12.33, 0.0), k(0.5, 0.35, 0.0, 6.75), k(12.83, 0.35, 0.0, 6.75)] {
        a.push(net(o, "8E8E8E", 1.25));
    }
    for i in 0..4 {
        a.push(hop(k(11.3 + i as f64 * 0.3, 0.72, 0.16, 0.34), if i == 3 { "FFFFFF" } else { &m[0] }));
    }
}

/// Hình nền của trang trong.
pub fn nen_trong(ki: &Kieu) -> Vec<Hinh> {
    let m = &ki.m;
    let mut a = Vec::new();
    match ki.so {
        2 => a.push(hop(k(0.0, 0.0, 3.5, CAO), &m[0])),
        4 => a.extend([hop_vien(k(11.3, 0.35, 0.75, 0.75), None, &m[0], 1.5), hop_vien(k(11.42, 0.47, 0.51, 0.51), None, &m[2], 5.0), net(k(12.05, 0.72, 1.28, 0.0), &m[0], 1.0)]),
        5 => a.push(net(k(0.6, 0.62, 12.1, 0.0), &ki.ink, 1.0)),
        6 => khung_toi(&mut a, m),
        10 => a.push(chuyen(k(12.33, 0.0, RONG - 12.33, CAO), [&m[0], &m[3], &m[1], &m[3], &m[0]].map(|c| c.clone()).to_vec(), 90)),
        12 => a.push(Hinh::Net { o: k(9.6, 0.9, 2.95, 0.0), mau: ki.ink.clone(), day: 1.0, mui: true }),
        13 => a.extend([hop(k(0.6, 0.9, 3.35, 5.95), &m[0]), hop_vien(k(0.95, 0.5, 11.4, 0.9), Some("FFFFFF"), "CFDACF", 1.0)]),
        19 => dau_bo(&mut a, &m[0]),
        22 => a.extend([hop(k(0.0, 0.0, RONG, 1.05), &m[0]), hop(k(12.33, 0.0, 0.5, 0.5), "FFFFFF"), hop(k(12.83, 0.5, 0.5, 0.55), &m[2])]),
        24 => a.extend([
            tron_goc(k(11.2, 0.0, 2.133, 0.55), Some(&m[0]), None),
            tron_goc(k(12.3, 0.3, 1.033, 0.85), Some(&m[1]), None),
            tron_goc(k(10.9, 0.75, 1.2, 0.3), None, Some(&m[2])),
            tron_goc(k(9.6, 7.28, 3.2, 0.16), Some(&m[2]), None),
        ]),
        25 => {
            a.push(nen_chuyen(ki));
            a.extend([net(k(0.6, 0.5, 12.13, 0.0), &ki.mo, 0.75), net(k(0.6, 6.95, 12.13, 0.0), &ki.mo, 0.75)]);
        }
        26 => vong_net(&mut a, m, &[(12.7, 0.2, 1.1), (0.3, 7.2, 0.9)]),
        _ => {}
    }
    a
}

/// Mảng màu ở giữa mép trên, hai góc dưới bo tròn.
fn dau_bo(a: &mut Vec<Hinh>, mau: &str) {
    a.extend([hop(k(3.2, 0.0, 6.933, 0.5), mau), Hinh::O { o: k(3.2, 0.0, 6.933, 0.98), nen: Some(Nen::Mau(mau.into())), vien: None, bo: 0.4, bong: false }]);
}
fn tron_goc(o: Khung, nen: Option<&str>, vien: Option<&str>) -> Hinh {
    Hinh::O { o, nen: nen.map(|n| Nen::Mau(n.into())), vien: vien.map(|v| (v.into(), 1.25)), bo: o.w.min(o.h) * 0.4, bong: false }
}
fn nen_chuyen(ki: &Kieu) -> Hinh {
    let [a, b] = ki.nen.clone().unwrap_or_else(|| [ki.bg.clone(), ki.bg.clone()]);
    chuyen(k(0.0, 0.0, RONG, CAO), vec![a, b], 0)
}
/// Ba vòng nét đồng tâm: (tâm x, tâm y, bán kính vòng ngoài).
fn vong_net(a: &mut Vec<Hinh>, m: &[String; 5], cho: &[(f64, f64, f64)]) {
    for (x, y, r) in cho {
        for (i, t) in [1.0, 0.8, 0.6].into_iter().enumerate() {
            let r = r * t;
            a.push(Hinh::Elip { o: k(x - r, y - r, r * 2.0, r * 2.0), nen: None, vien: Some((m[[2, 0, 1][i]].clone(), 1.5)) });
        }
    }
}

/// Bìa: (nền, hình, khung tiêu đề, khung dòng phụ, canh, màu tiêu đề, màu dòng phụ)
pub struct Bia {
    pub nen: String,
    pub hinh: Vec<Hinh>,
    pub td: Khung,
    pub phu: Khung,
    pub can: Can,
    pub mau_td: String,
    pub mau_phu: String,
}

/// Bìa có ảnh: trả về chỗ đặt ảnh, bỏ hình trang trí nằm ở chỗ đó, thu chữ về phần còn lại.
pub fn bia_co_anh(ki: &Kieu, b: &mut Bia) -> Khung {
    let (o, bo): (Khung, fn(&Khung) -> bool) = match ki.so {
        3 => (k(0.0, 0.0, 5.9, CAO), |h| h.x < 5.9),
        5 => (k(0.0, 3.4, RONG, 4.1), |h| h.y >= 3.0),
        10 => (k(0.0, 0.0, RONG, CAO), |h| h.w >= RONG),
        11 | 19 => (k(8.0, 0.0, RONG - 8.0, CAO), |h| h.x >= 2.5),
        _ => (k(8.0, 0.0, RONG - 8.0, CAO), |h| h.x >= 5.5),
    };
    b.hinh.retain(|h| match h {
        Hinh::O { o, .. } | Hinh::Elip { o, .. } | Hinh::Net { o, .. } => !bo(o),
        _ => true,
    });
    if !matches!(ki.so, 3 | 5 | 10) {
        for t in [&mut b.td, &mut b.phu] {
            t.x = t.x.min(1.0);
            t.w = t.w.min(7.6 - t.x);
        }
        // Khung trắng giữa trang của kiểu 19 thu lại theo chữ
        for h in &mut b.hinh {
            if let Hinh::O { o, bo, .. } = h {
                if *bo > 0.0 && ki.so == 19 {
                    (o.x, o.w) = (0.6, 7.0);
                }
            }
        }
    }
    o
}

pub fn bia(ki: &Kieu) -> Bia {
    let m = &ki.m;
    let mut a = Vec::new();
    let mut b = Bia { nen: ki.bg.clone(), hinh: vec![], td: k(0.9, 2.4, 8.0, 1.7), phu: k(0.9, 4.2, 8.0, 0.9), can: Can::Trai, mau_td: ki.ink.clone(), mau_phu: ki.mo.clone() };
    match ki.so {
        1 => {
            a.extend([hop_vien(k(8.3, 1.1, 4.2, 5.3), Some("FFFFFF"), &m[3], 1.0), hop(k(8.3, 1.1, 4.2, 0.22), &m[2])]);
            let nhe = tron(&m[3], "FFFFFF", 0.55);
            for r in 0..5usize {
                for c in 0..6usize {
                    let mau = if (r * 5 + c * 2) % 7 == 0 { &m[1] } else if (r + c) % 3 == 0 { &m[3] } else { &nhe };
                    a.push(hop(k(8.6 + c as f64 * 0.62, 1.7 + r as f64 * 0.85, 0.5, 0.68), mau));
                }
            }
            b.td.w = 7.0;
        }
        2 => {
            a.extend([hop(k(0.0, 4.1, RONG, 3.4), &m[0]), hop(k(5.9, 4.0, 1.5, 0.2), &m[1])]);
            (b.td, b.phu, b.can, b.mau_phu) = (k(1.0, 1.6, 11.3, 1.6), k(1.0, 4.9, 11.3, 0.9), Can::Giua, chu_tren(&m[0]));
        }
        3 => {
            for (i, x) in m.iter().enumerate() {
                a.push(hop(k(0.9 + (i % 2) as f64 * 2.45, 0.9 + (i / 2) as f64 * 1.95, if i == 4 { 4.7 } else { 2.25 }, 1.75), x));
            }
            (b.td, b.phu) = (k(6.6, 2.3, 6.0, 1.8), k(6.6, 4.2, 6.0, 0.9));
        }
        4 => {
            a.extend([
                hop_vien(k(8.7, 1.1, 2.1, 2.1), None, &m[0], 1.5),
                hop_vien(k(8.95, 1.35, 1.6, 1.6), None, &m[2], 14.0),
                net(k(10.8, 2.1, 2.53, 0.0), &m[0], 1.0),
                hop_vien(k(10.6, 4.1, 1.7, 1.7), None, &m[1], 1.5),
                hop_vien(k(10.85, 4.35, 1.2, 1.2), None, &m[1], 10.0),
                net(k(9.75, 3.2, 0.0, 1.8), &m[0], 1.0),
                net(k(9.75, 5.0, 0.85, 0.0), &m[0], 1.0),
            ]);
            b.td.w = 7.3;
        }
        5 => {
            a.extend([net(k(0.6, 0.62, 12.1, 0.0), &ki.ink, 1.0), chuyen(k(0.0, 3.4, RONG, 4.1), vec![m[2].clone(), m[1].clone(), m[0].clone()], 0)]);
            (b.td, b.phu) = (k(0.6, 0.9, 12.0, 1.3), k(0.6, 2.3, 12.0, 0.8));
        }
        6 => {
            khung_toi(&mut a, m);
            for (i, h) in [1.4, 2.2, 1.8, 3.0, 3.9].into_iter().enumerate() {
                a.push(hop(k(8.4 + i as f64 * 0.78, 6.3 - h, 0.58, h), if i % 2 == 0 { &m[0] } else { &m[2] }));
            }
            (b.td, b.phu, b.mau_td) = (k(1.1, 2.2, 7.0, 1.8), k(1.1, 4.2, 7.0, 0.9), "FFFFFF".into());
        }
        7 => {
            for (o, i) in [(k(8.6, 1.2, 2.0, 2.0), 0), (k(10.75, 1.2, 1.9, 0.9), 1), (k(10.75, 2.25, 1.9, 0.95), 3), (k(8.6, 3.35, 4.05, 1.3), 2), (k(8.6, 4.8, 1.3, 1.5), 1), (k(10.05, 4.8, 2.6, 1.5), 0)] {
                a.push(hop(o, &m[i]));
            }
            b.td.w = 7.2;
        }
        8 => {
            for (i, h) in [1.6, 2.4, 2.1, 3.3, 4.2].into_iter().enumerate() {
                a.push(hop(k(8.4 + i as f64 * 0.88, 6.2 - h, 0.7, h), &m[i % 2]));
            }
            b.td.w = 7.0;
        }
        9 => {
            for (i, (h, c)) in [(1.3, 3), (2.3, 2), (3.3, 0), (4.4, 1)].into_iter().enumerate() {
                a.push(hop_vien(k(8.6 + i as f64 * 1.02, 6.1 - h, 0.8, h), Some(&m[c]), &ki.ink, 1.25));
            }
            b.td.w = 7.0;
        }
        10 => {
            a.extend([chuyen(k(0.0, 0.0, RONG, CAO), [&m[0], &m[2], &m[1], &m[3]].map(|c| c.clone()).to_vec(), 45), hop(k(0.7, 1.7, 8.4, 3.9), "FFFFFF")]);
            (b.td, b.phu) = (k(1.2, 2.1, 7.5, 1.8), k(1.2, 4.3, 7.5, 0.9));
        }
        11 => {
            for (i, (h, c)) in [(1.3, 2), (0.7, 1), (1.7, 1), (1.0, 3), (2.2, 0)].into_iter().enumerate() {
                a.push(hop(k(2.9 + i as f64 * 1.6, CAO - h, 1.1, h), &m[c]));
            }
            (b.td, b.phu, b.can) = (k(1.0, 1.5, 11.3, 1.6), k(1.0, 3.3, 11.3, 0.9), Can::Giua);
        }
        12 => {
            let dam = if do_sang(&m[4]) < 0.05 { m[4].clone() } else { "161616".into() };
            for (i, c) in [2, 1, 3].into_iter().enumerate() {
                a.push(hop(k(8.0 + i as f64 * 1.35, 0.0, 1.35, CAO), &m[c]));
            }
            a.push(Hinh::Net { o: k(0.9, 6.4, 5.6, 0.0), mau: "FFFFFF".into(), day: 1.0, mui: true });
            (b.td.w, b.phu.w, b.mau_td, b.mau_phu, b.nen) = (6.6, 6.6, "FFFFFF".into(), "D9D9D9".into(), dam);
        }
        13 => {
            for (i, c) in [2, 1, 3].into_iter().enumerate() {
                a.push(hop(k(9.2, 1.4 + i as f64 * 1.6, 3.1, 1.4), &m[c]));
            }
            (b.td.w, b.mau_td, b.mau_phu, b.nen) = (7.8, chu_tren(&m[0]), doc_ro(&m[3], &m[0]), m[0].clone());
        }
        14 => {
            for (x, y, c) in [(9.0, 1.2, 0), (11.0, 1.2, 1), (9.0, 3.2, 2), (11.0, 3.2, 3), (10.0, 5.2, 0)] {
                a.push(hop_vien(k(x, y, 1.6, 1.6), Some(&m[c]), &ki.ink, 1.75));
            }
            b.td.w = 7.6;
        }
        15 | 17 | 18 | 20 | 23 => {
            // Bìa là một bảng điều khiển nhỏ: hàng ô màu, một khung cột, một khung thanh ngang
            let the = |o: Khung| Hinh::O { o, nen: Some(Nen::Mau(ki.the_nen.clone())), vien: ki.the_vien.clone().map(|v| (v, 1.0)), bo: ki.bo, bong: ki.bong };
            for i in 0..4 {
                let o = k(7.9 + i as f64 * 1.22, 1.3, 1.08, 0.8);
                a.push(if ki.so == 17 && i > 0 || ki.so == 20 { the(o) } else { Hinh::O { o, nen: Some(Nen::Mau(m[i].clone())), vien: None, bo: ki.bo, bong: false } });
                if ki.so == 20 {
                    a.push(Hinh::Elip { o: k(o.x + 0.18, 1.52, 0.36, 0.36), nen: Some(m[i].clone()), vien: None });
                }
            }
            a.extend([the(k(7.9, 2.3, 4.74, 2.3)), the(k(7.9, 4.8, 4.74, 1.5))]);
            for (i, h) in [0.7, 1.1, 0.9, 1.5, 1.2, 1.8].into_iter().enumerate() {
                a.push(hop(k(8.25 + i as f64 * 0.7, 4.4 - h, 0.42, h), &m[if i == 5 { 1 } else { 0 }]));
            }
            for (i, w) in [3.9, 2.9, 1.8].into_iter().enumerate() {
                a.push(hop(k(8.25, 5.05 + i as f64 * 0.38, w, 0.2), &m[i]));
            }
            b.td.w = 6.6;
            b.phu.w = 6.6;
        }
        16 => {
            for (i, h) in [1.1, 1.9, 1.5, 2.6, 3.4, 4.3].into_iter().enumerate() {
                a.push(chuyen(k(7.9 + i as f64 * 0.82, 6.3 - h, 0.6, h), vec![m[1].clone(), m[0].clone()], 90));
            }
            a.push(net(k(7.7, 6.3, 5.0, 0.0), &m[4], 1.5));
            b.td.w = 6.5;
        }
        19 => {
            a.extend([hop(k(0.0, 0.0, RONG, 2.6), &m[0]), Hinh::O { o: k(1.6, 1.3, 10.133, 4.6), nen: Some(Nen::Mau("FFFFFF".into())), vien: None, bo: 0.3, bong: true }]);
            for i in 0..4 {
                a.push(hop(k(4.27 + i as f64 * 1.25, 6.35, 1.05, 0.22), &m[i]));
            }
            (b.td, b.phu, b.can, b.mau_td, b.mau_phu) = (k(2.1, 2.0, 9.133, 1.8), k(2.1, 4.1, 9.133, 0.9), Can::Giua, chu_ro(&ki.ink, "FFFFFF"), doc_ro(&ki.mo, "FFFFFF"));
        }
        21 => {
            a.push(hop(k(8.6, 0.0, RONG - 8.6, CAO), &m[0]));
            let nen = tron(&m[0], "FFFFFF", 0.12);
            for (i, x) in [1, 2, 3].into_iter().enumerate() {
                let y = 1.1 + i as f64 * 1.85;
                a.push(hop(k(9.2, y, 3.5, 1.5), &nen));
                for n in 0..10 {
                    let day = [9, 6, 4][i] > n;
                    a.push(hop(k(9.45 + n as f64 * 0.305, y + 0.85, 0.25, 0.35), if day { &m[x] } else { "FFFFFF" }));
                }
                a.push(hop(k(9.45, y + 0.35, 1.6, 0.16), "FFFFFF"));
            }
            b.td.w = 7.2;
            b.phu.w = 7.2;
        }
        22 => {
            a.extend([hop(k(0.0, 0.0, 1.2, 1.2), "FFFFFF"), hop(k(1.2, 1.2, 0.6, 0.6), &m[2]), hop(k(RONG - 1.2, CAO - 1.2, 1.2, 1.2), "FFFFFF"), hop(k(RONG - 1.8, CAO - 1.8, 0.6, 0.6), &m[2])]);
            (b.td, b.phu, b.can, b.nen) = (k(1.6, 2.1, 10.133, 1.7), k(1.6, 4.0, 10.133, 0.9), Can::Giua, m[0].clone());
            (b.mau_td, b.mau_phu) = (chu_tren(&m[0]), doc_ro(&m[3], &m[0]));
        }
        24 => {
            a.extend([
                tron_goc(k(9.9, 5.3, 3.433, 2.2), Some(&m[0]), None),
                tron_goc(k(9.0, 6.3, 3.0, 1.2), Some(&m[1]), None),
                tron_goc(k(11.3, 0.7, 2.033, 0.35), Some(&m[2]), None),
                tron_goc(k(0.0, 0.0, 3.6, 1.0), None, Some(&m[1])),
                tron_goc(k(0.0, 5.0, 1.0, 2.5), Some(&m[1]), None),
                tron_goc(k(0.0, 6.7, 2.6, 0.5), Some(&m[2]), None),
                tron_goc(k(11.9, 2.2, 0.9, 2.4), None, Some(&m[1])),
            ]);
            (b.td, b.phu, b.can) = (k(1.9, 1.7, 9.6, 1.7), k(1.9, 3.6, 9.6, 0.9), Can::Giua);
        }
        25 => {
            a.push(nen_chuyen(ki));
            a.extend([net(k(0.6, 0.6, 12.13, 0.0), &ki.mo, 0.75), net(k(0.6, 6.9, 12.13, 0.0), &ki.mo, 0.75)]);
            for (i, h) in [1.2, 2.0, 1.6, 2.8, 3.6].into_iter().enumerate() {
                a.push(Hinh::O { o: k(8.5 + i as f64 * 0.8, 6.2 - h, 0.55, h), nen: Some(Nen::Mau(m[[2, 0, 2, 3, 0][i]].clone())), vien: None, bo: 0.12, bong: false });
            }
            b.td.w = 7.2;
            b.phu.w = 7.2;
        }
        26 => {
            vong_net(&mut a, m, &[(12.6, 0.5, 1.7), (0.6, 7.2, 1.5)]);
            for (i, (h, c)) in [(1.6, 1), (2.5, 2), (2.0, 4), (3.4, 0)].into_iter().enumerate() {
                a.push(Hinh::O { o: k(8.6 + i as f64 * 0.95, 6.1 - h, 0.7, h), nen: Some(Nen::Mau(m[c].clone())), vien: None, bo: 0.35, bong: false });
            }
            b.td.w = 7.2;
            b.phu.w = 7.2;
        }
        _ => {}
    }
    b.hinh = a;
    b
}
