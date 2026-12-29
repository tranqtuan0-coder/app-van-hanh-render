//! Hiểu câu hỏi gửi bot Zalo (mẫu câu, không dùng AI).

use chrono::{Datelike, Duration, NaiveDate};

use crate::components::ui::text_fold::fold;

#[derive(Clone, Debug, PartialEq)]
pub enum Cau {
    TroGiup,
    /// Việc cần xử lý hôm nay
    Viec,
    /// Tiệc từ ngày đến ngày
    Tiec(NaiveDate, NaiveDate),
    Phieu,
    BaoTri,
    /// Số còn của vật tư theo mã, tên
    Ton(String),
    SapHet,
    HoSo,
    ThietBi(String),
    NangLuong,
    KhongHieu,
}

/// Từ của câu hỏi: (nguyên văn, bỏ dấu chữ thường).
fn cac_tu(cau: &str) -> Vec<(&str, String)> {
    cau.split_whitespace().map(|t| t.trim_matches(|c: char| "?!.,;:/\"'".contains(c))).filter(|t| !t.is_empty()).map(|t| (t, fold(t))).collect()
}

/// "31/12", "5/11/2026". Thiếu năm thì lấy năm gần hôm nay nhất.
fn ngay_ghi(t: &str, nay: NaiveDate) -> Option<NaiveDate> {
    let so: Vec<u32> = t.split(['/', '-', '.']).map(|x| x.parse().ok()).collect::<Option<_>>()?;
    match so[..] {
        [d, m] => (-1..=1).filter_map(|k| NaiveDate::from_ymd_opt(nay.year() + k, m, d)).min_by_key(|n| (*n - nay).num_days().abs()),
        [d, m, y] => NaiveDate::from_ymd_opt(if y < 100 { 2000 + y as i32 } else { y as i32 }, m, d),
        _ => None,
    }
}

pub fn hieu(cau: &str, hom_nay: NaiveDate) -> Cau {
    let tu = cac_tu(cau);
    let gon = format!(" {} ", tu.iter().map(|t| t.1.as_str()).collect::<Vec<_>>().join(" "));
    let co = |ds: &[&str]| ds.iter().any(|c| gon.contains(&format!(" {c} ")));
    // Phần đứng sau câu mở đầu, giữ nguyên dấu người hỏi gõ
    let sau = |dau: &[&str]| {
        dau.iter().find(|d| gon.starts_with(&format!(" {d} "))).map(|d| tu[d.split(' ').count()..].iter().map(|t| t.0).collect::<Vec<_>>().join(" "))
    };

    if let Some(ten) = sau(&["ton kho", "ton", "con bao nhieu", "kho", "vat tu"]) {
        let t = fold(&ten);
        return if t.is_empty() || t.starts_with("sap het") || t.starts_with("het") || t.starts_with("con thieu") { Cau::SapHet } else { Cau::Ton(ten) };
    }
    if co(&["ho so", "het han", "kiem dinh"]) {
        return Cau::HoSo;
    }
    if co(&["tiec", "su kien", "event"]) {
        let ngay = |n: i64| hom_nay + Duration::days(n);
        let thu_hai = ngay(-i64::from(hom_nay.weekday().num_days_from_monday()));
        if let Some(n) = tu.iter().find_map(|t| ngay_ghi(t.0, hom_nay)) {
            return Cau::Tiec(n, n);
        }
        let (tu_ngay, den) = if co(&["tuan sau", "tuan toi"]) {
            (thu_hai + Duration::days(7), thu_hai + Duration::days(13))
        } else if co(&["tuan"]) {
            (thu_hai, thu_hai + Duration::days(6))
        } else if co(&["mai"]) {
            (ngay(1), ngay(1))
        } else if co(&["ngay mot", "ngay kia"]) {
            (ngay(2), ngay(2))
        } else {
            (hom_nay, hom_nay)
        };
        return Cau::Tiec(tu_ngay, den);
    }
    if co(&["sap het", "het hang"]) {
        return Cau::SapHet;
    }
    if co(&["bao tri", "bao duong", "tre han"]) {
        return Cau::BaoTri;
    }
    if co(&["phieu", "sua chua", "chua sua", "dang sua"]) {
        return Cau::Phieu;
    }
    if let Some(ten) = sau(&["thiet bi"]) {
        return if ten.is_empty() { Cau::KhongHieu } else { Cau::ThietBi(ten) };
    }
    if co(&["dien", "nuoc", "nang luong"]) {
        return Cau::NangLuong;
    }
    if co(&["viec", "can xu ly", "hom nay"]) {
        return Cau::Viec;
    }
    if tu.is_empty() || co(&["tro giup", "giup", "help", "menu", "huong dan", "chao", "hi", "hello", "start"]) {
        return Cau::TroGiup;
    }
    // Chỉ gõ một ID
    if let [(ma, _)] = tu[..] {
        if ma.len() >= 4 && ma.chars().any(|c| c.is_ascii_digit()) && ma.chars().any(char::is_alphabetic) {
            return Cau::ThietBi(ma.into());
        }
    }
    Cau::KhongHieu
}

pub const TOI_DA: usize = 2000;

/// Zalo nhận tối đa 2000 ký tự một tin: bớt dòng cuối, ghi còn bao nhiêu dòng.
pub fn gon_tin(dong: &[String]) -> String {
    let ca = dong.join("\n");
    if ca.chars().count() <= TOI_DA {
        return ca;
    }
    let (mut ra, mut dai, mut giu) = (String::new(), 0, 0);
    for d in dong {
        let d: String = d.chars().take(TOI_DA / 2).collect();
        let n = d.chars().count() + 1;
        if dai + n > TOI_DA - 50 {
            break;
        }
        ra += &d;
        ra.push('\n');
        dai += n;
        giu += 1;
    }
    if giu < dong.len() {
        ra += &format!("… còn {} dòng, xem trong app.", dong.len() - giu);
    }
    ra.trim_end().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(m: u32, n: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, m, n).unwrap()
    }

    #[test]
    fn hieu_cau_hoi() {
        // 29/12/2026 là thứ Ba
        let nay = d(12, 29);
        let nam_sau = |n| NaiveDate::from_ymd_opt(2027, 1, n).unwrap();
        for (cau, y) in [
            ("Tiệc hôm nay", Cau::Tiec(nay, nay)),
            ("  TIEC   ngay mai ?", Cau::Tiec(d(12, 30), d(12, 30))),
            ("mai có tiệc gì", Cau::Tiec(d(12, 30), d(12, 30))),
            ("tiệc tuần này", Cau::Tiec(d(12, 28), nam_sau(3))),
            ("tiệc tuần sau", Cau::Tiec(nam_sau(4), nam_sau(10))),
            ("tiệc 31/12", Cau::Tiec(d(12, 31), d(12, 31))),
            ("tiệc ngày 2/1", Cau::Tiec(nam_sau(2), nam_sau(2))),
            ("tiệc 5/11/2026", Cau::Tiec(d(11, 5), d(11, 5))),
            ("sự kiện", Cau::Tiec(nay, nay)),
            ("phiếu chưa sửa", Cau::Phieu),
            ("sửa chữa", Cau::Phieu),
            ("bảo trì trễ", Cau::BaoTri),
            ("tồn dây điện", Cau::Ton("dây điện".into())),
            ("Tồn kho bóng đèn", Cau::Ton("bóng đèn".into())),
            ("còn bao nhiêu bóng đèn?", Cau::Ton("bóng đèn".into())),
            ("vật tư VT0012", Cau::Ton("VT0012".into())),
            ("vật tư sắp hết", Cau::SapHet),
            ("sắp hết", Cau::SapHet),
            ("tồn kho", Cau::SapHet),
            ("hồ sơ sắp hết hạn", Cau::HoSo),
            ("hồ sơ", Cau::HoSo),
            ("thiết bị máy lạnh sảnh A", Cau::ThietBi("máy lạnh sảnh A".into())),
            ("KT-ML-0001", Cau::ThietBi("KT-ML-0001".into())),
            ("điện nước", Cau::NangLuong),
            ("năng lượng", Cau::NangLuong),
            ("việc hôm nay", Cau::Viec),
            ("cần xử lý", Cau::Viec),
            ("trợ giúp", Cau::TroGiup),
            ("chào bot", Cau::TroGiup),
            ("", Cau::TroGiup),
            ("hát một bài đi", Cau::KhongHieu),
            ("thiết bị", Cau::KhongHieu),
        ] {
            assert_eq!(hieu(cau, nay), y, "{cau}");
        }
    }

    #[test]
    fn tin_dai_bot_dong_cuoi() {
        let ngan: Vec<String> = vec!["a".into(), "b".into()];
        assert_eq!(gon_tin(&ngan), "a\nb");
        let dai: Vec<String> = (0..100).map(|i| format!("{i:03} {}", "ế".repeat(46))).collect();
        let t = gon_tin(&dai);
        assert!(t.chars().count() <= 2000 && t.starts_with("000 "), "{}", t.chars().count());
        let giu = t.lines().filter(|l| l.contains('ế')).count();
        assert!(t.ends_with(&format!("… còn {} dòng, xem trong app.", 100 - giu)), "{t}");
        // Một dòng quá dài vẫn gửi được
        assert!(gon_tin(&["x".repeat(3000)]).chars().count() <= 2000);
    }
}
