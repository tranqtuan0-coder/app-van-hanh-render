//! Lời của báo cáo năng lượng bot Zalo tự gửi. Phần tính thuần: không database, không mạng.

use super::api::{BatThuong, OSo};
use super::cot::So;
use super::logic::{phan_tram, tong, viet_so, TheoNgay};
use crate::components::ui::day::{parse_dmy, Day};
use crate::components::ui::period::{Ky, Period};

/// Báo cáo gửi hằng ngày nói về ngày có số gần nhất, hằng tuần: 7 ngày tới hôm qua, hằng tháng: tháng trước.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KyTin {
    Ngay,
    Tuan,
    Thang,
}

/// Một đồng hồ: tên, đơn vị, số từng ngày.
pub struct SoDo {
    pub ten: &'static str,
    pub don_vi: &'static str,
    pub so: TheoNgay,
}

/// Kể tên tối đa bấy nhiêu ngày thiếu, bấy nhiêu dòng bất thường.
const KE_NGAY: usize = 5;
const KE_LA: usize = 5;

pub fn lui(d: Day, ngay: i64) -> Day {
    d.to_naive().map_or(d, |n| Day::from(n - chrono::Duration::days(ngay)))
}

/// Tháng trước tháng chứa `d`.
pub fn thang_truoc(d: Day) -> Period {
    super::logic::ky_truoc(Period { ky: Ky::Month(d.month), year: d.year })
}

fn ngan(d: Day) -> String {
    format!("{:02}/{:02}", d.day, d.month)
}

fn so_voi(nay: f64, truoc: Option<f64>, voi: &str) -> String {
    match phan_tram(Some(nay), truoc) {
        None => String::new(),
        Some(0.0) => format!(", bằng {voi}"),
        Some(p) => format!(", {} {}% so với {voi}", if p > 0.0 { "tăng" } else { "giảm" }, viet_so(p.abs(), So::Luong)),
    }
}

/// `so_do` có số từ 14 ngày trước (gửi hằng ngày, hằng tuần) hoặc từ hai tháng trước (hằng tháng). `luy_ke` rỗng = không nêu.
pub fn tin(ky: KyTin, so_do: &[SoDo], luy_ke: &[OSo], bat_thuong: &[BatThuong], hom_nay: Day) -> Vec<String> {
    let qua = lui(hom_nay, 1);
    let (tu, den) = if ky == KyTin::Thang { thang_truoc(hom_nay).range() } else { (lui(hom_nay, 7), qua) };
    // Báo cáo ngày: ngày có số gần nhất, kể cả hôm nay nếu đã nhập
    let toi = if ky == KyTin::Ngay { hom_nay } else { den };
    let Some(gan) = so_do.iter().filter_map(|m| m.so.range(tu..=toi).next_back().map(|x| *x.0)).max() else {
        let luc = if ky == KyTin::Thang { thang_truoc(hom_nay).label().to_lowercase() } else { "7 ngày qua".into() };
        return vec![format!("Năng lượng: {luc} chưa nhập số.")];
    };
    let (dau, nay, kia, voi) = match ky {
        KyTin::Ngay => (format!("ngày {}", gan.dmy()), (gan, gan), (lui(gan, 1), lui(gan, 1)), "hôm trước"),
        KyTin::Tuan => (format!("{} đến {}", ngan(tu), den.dmy()), (tu, den), (lui(tu, 7), lui(tu, 1)), "7 ngày trước đó"),
        KyTin::Thang => (thang_truoc(hom_nay).label().to_lowercase(), (tu, den), thang_truoc(tu).range(), "tháng trước đó"),
    };
    let mut ra = vec![format!("Năng lượng {dau}")];
    let mut thieu = Vec::new();
    // Đồng hồ không có số nào: file không có, không nhắc
    for m in so_do.iter().filter(|m| !m.so.is_empty()) {
        ra.push(match tong(&m.so, nay.0, nay.1) {
            None => format!("• {}: chưa nhập số", m.ten),
            Some(g) => format!("• {}: {} {}{}", m.ten, viet_so(g, So::Luong), m.don_vi, so_voi(g, tong(&m.so, kia.0, kia.1), voi)),
        });
        let ds: Vec<String> = std::iter::successors(Some(tu), |d| Some(lui(*d, -1))).take_while(|d| *d <= den).filter(|d| !m.so.contains_key(d)).map(ngan).collect();
        if !ds.is_empty() {
            thieu.push(if ds.len() > KE_NGAY { format!("{} {} ngày", m.ten, ds.len()) } else { format!("{} {}", m.ten, ds.join(", ")) });
        }
    }
    if let Some(o) = luy_ke.iter().find(|o| o.gia_tri.is_some()) {
        let thang = Period { ky: Ky::Month(qua.month), year: qua.year }.label().to_lowercase();
        ra.push(format!("Lũy kế {thang}, so với cả {}:", o.ky_truoc.voi));
        ra.extend(luy_ke.iter().filter_map(|o| {
            let hon = o.ky_truoc.phan_tram.map(|p| format!(", {} {}%", if p < 0.0 { "giảm" } else { "tăng" }, viet_so(p.abs(), So::Luong))).unwrap_or_default();
            Some(format!("• {}: {} {}{hon}", o.ten, viet_so(o.gia_tri?, So::Luong), o.don_vi))
        }));
    }
    let la: Vec<&BatThuong> = bat_thuong.iter().filter(|b| parse_dmy(&b.ngay).is_some_and(|d| nay.0 <= d && d <= nay.1)).collect();
    if !la.is_empty() {
        ra.push(format!("Bất thường: {}", la.len()));
        ra.extend(la.iter().take(KE_LA).map(|b| format!("• {} {}: {}", b.ngay, b.ten, b.loi)));
        if la.len() > KE_LA {
            ra.push(format!("… còn {}, xem trong app.", la.len() - KE_LA));
        }
    }
    if !thieu.is_empty() {
        ra.push(format!("Chưa nhập số{}: {}", if ky == KyTin::Thang { "" } else { " 7 ngày qua" }, thieu.join("; ")));
    }
    ra
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(n: u32) -> Day {
        Day::new(2026, 12, n).unwrap()
    }

    fn do_(ten: &'static str, so: &[(u32, f64)]) -> SoDo {
        SoDo { ten, don_vi: "Kw", so: so.iter().map(|(n, v)| (d(*n), *v)).collect() }
    }

    fn la(ngay: &str) -> BatThuong {
        BatThuong { ngay: ngay.into(), slug: "dien".into(), ky: "t12".into(), nam: 2026, ten: "Điện".into(), dien: true, kieu: crate::nang_luong::api::KieuBatThuong::Cao, loi: "2.000 Kw".into(), nguoi_nhap: String::new() }
    }

    #[test]
    fn hang_ngay_lay_ngay_co_so_gan_nhat() {
        // Hôm nay 29: chưa ai nhập 28 và 29, báo ngày 27, so với 26, nêu ngày còn thiếu tới hôm qua
        let t = tin(KyTin::Ngay, &[do_("Điện", &[(26, 1000.0), (27, 1060.0)]), do_("Nước", &[(26, 50.0)])], &[], &[la("27/12/2026"), la("26/12/2026")], d(29));
        assert_eq!(t[0], "Năng lượng ngày 27/12/2026");
        assert_eq!(t[1], "• Điện: 1.060 Kw, tăng 6% so với hôm trước");
        assert_eq!(t[2], "• Nước: chưa nhập số");
        assert_eq!(t[3], "Bất thường: 1");
        assert_eq!(t[4], "• 27/12/2026 Điện: 2.000 Kw");
        assert_eq!(t[5], "Chưa nhập số 7 ngày qua: Điện 22/12, 23/12, 24/12, 25/12, 28/12; Nước 6 ngày");
        assert_eq!(t.len(), 6);
    }

    #[test]
    fn dong_ho_khong_co_so_nao_thi_khong_nhac() {
        let t = tin(KyTin::Ngay, &[do_("Điện", &[(27, 10.0), (28, 10.0)]), do_("W Cafe", &[])], &[], &[], d(29));
        assert!(!t.join("\n").contains("W Cafe"), "{t:?}");
        assert_eq!(t[1], "• Điện: 10 Kw, bằng hôm trước");
    }

    #[test]
    fn khong_co_so_gan_day() {
        assert_eq!(tin(KyTin::Ngay, &[do_("Điện", &[(1, 10.0)])], &[], &[], d(29)), ["Năng lượng: 7 ngày qua chưa nhập số."]);
        assert_eq!(tin(KyTin::Tuan, &[], &[], &[], d(29)), ["Năng lượng: 7 ngày qua chưa nhập số."]);
        assert_eq!(tin(KyTin::Thang, &[], &[], &[], d(29)), ["Năng lượng: tháng 11/2026 chưa nhập số."]);
    }

    #[test]
    fn luy_ke_so_voi_ca_thang_truoc() {
        let v = |p| crate::nang_luong::api::SoSanh { phan_tram: p, chenh: None, voi: "tháng 11/2026".into(), thieu: 0 };
        let o = |ten: &str, g, p| OSo { ten: ten.into(), don_vi: "Kw".into(), gia_tri: g, thieu: 0, ky_truoc: v(p), nam_truoc: v(None) };
        let t = tin(KyTin::Ngay, &[do_("Điện", &[(28, 10.0)])], &[o("Điện", Some(49441.0), Some(-14.5)), o("Nước", None, None)], &[], d(29));
        assert_eq!(&t[2..4], ["Lũy kế tháng 12/2026, so với cả tháng 11/2026:", "• Điện: 49.441 Kw, giảm 14,5%"]);
        assert_eq!(t.len(), 5);
    }

    #[test]
    fn hang_tuan_cong_7_ngay() {
        let so: Vec<(u32, f64)> = (15..=28).map(|n| (n, if n <= 21 { 100.0 } else { 90.0 })).collect();
        let t = tin(KyTin::Tuan, &[do_("Điện", &so)], &[], &[], d(29));
        assert_eq!(t, ["Năng lượng 22/12 đến 28/12/2026", "• Điện: 630 Kw, giảm 10% so với 7 ngày trước đó"]);
    }

    #[test]
    fn hang_thang_la_ca_thang_truoc() {
        let so = |m: u32, v: f64| (1..=30).map(move |n| (Day::new(2026, m, n).unwrap(), v));
        let dien = SoDo { ten: "Điện", don_vi: "Kw", so: so(10, 10.0).chain(so(11, 20.0)).chain([(d(1), 999.0)]).collect() };
        let t = tin(KyTin::Thang, &[dien], &[], &[], d(1));
        assert_eq!(t, ["Năng lượng tháng 11/2026", "• Điện: 600 Kw, tăng 100% so với tháng trước đó"]);
    }
}
