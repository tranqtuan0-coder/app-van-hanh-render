//! Phần tính thuần của Năng Lượng: kỳ so sánh, tổng, phần trăm, biểu đồ, cách viết số. Không database, không mạng.

use std::collections::{BTreeMap, BTreeSet};

use super::api::{BieuDo, Dong, MucKy, OSo, SoSanh};
use super::cot::So;
use crate::components::format::fmt_int;
use crate::components::ui::day::{days_in_month, Day};
use crate::components::ui::period::{Ky, Period};

/// Số của từng ngày (đã chọn một cột).
pub type TheoNgay = BTreeMap<Day, f64>;

/// Loại ngày và mức trung bình của từng ngày.
pub type MucNgay = BTreeMap<Day, (&'static str, f64)>;

/// Số trung bình để hiện: từ 100 trở lên bỏ phần lẻ, từ 10 trở lên giữ 1 số lẻ.
pub fn tron(v: f64) -> f64 {
    match v.abs() {
        a if a >= 100.0 => v.round(),
        a if a >= 10.0 => (v * 10.0).round() / 10.0,
        _ => v,
    }
}

/// Số kiểu Việt Nam, tối đa 2 số lẻ: 3379 -> "3.379", 12,5 -> "12,5". Tiền làm tròn đồng.
pub fn viet_so(v: f64, so: So) -> String {
    let tram = match so {
        So::Tien => v.round() as i64 * 100,
        So::Luong => (v * 100.0).round() as i64,
    };
    let (nguyen, le) = (tram.unsigned_abs() / 100, tram.unsigned_abs() % 100);
    let mut out = fmt_int(nguyen as i64);
    if le > 0 {
        out.push(',');
        out.push_str(format!("{le:02}").trim_end_matches('0'));
    }
    if tram < 0 {
        out.insert(0, '-');
    }
    out
}

/// Kỳ liền trước cùng loại: tháng trước, quý trước.
pub fn ky_truoc(p: Period) -> Period {
    match p.ky {
        Ky::Month(1) => Period { ky: Ky::Month(12), year: p.year - 1 },
        Ky::Month(m) => Period { ky: Ky::Month(m - 1), year: p.year },
        Ky::Quarter(1) => Period { ky: Ky::Quarter(4), year: p.year - 1 },
        Ky::Quarter(q) => Period { ky: Ky::Quarter(q - 1), year: p.year },
    }
}

pub fn nam_truoc(p: Period) -> Period {
    Period { year: p.year - 1, ..p }
}

/// "tháng 11/2026", "quý 3/2026": luôn ghi năm (người dùng 23/12/2026).
fn ten_ky(p: Period) -> String {
    p.label().to_lowercase()
}

/// Tổng trong khoảng; `None` = không có ngày nào có số.
pub fn tong(so: &TheoNgay, tu: Day, den: Day) -> Option<f64> {
    let mut it = so.range(tu..=den).map(|(_, v)| *v).peekable();
    it.peek()?;
    Some(it.sum())
}

/// Số ngày trong khoảng (cùng một năm) chưa có số.
fn so_ngay_thieu(so: &TheoNgay, tu: Day, den: Day) -> u32 {
    let ca: u32 = (tu.month..=den.month).map(|m| if m == den.month { den.day } else { days_in_month(tu.year, m) }).sum::<u32>() + 1 - tu.day;
    ca.saturating_sub(so.range(tu..=den).count() as u32)
}

pub fn phan_tram(nay: Option<f64>, kia: Option<f64>) -> Option<f64> {
    match (nay, kia) {
        (Some(a), Some(b)) if b > 0.0 => Some(((a - b) * 1000.0 / b).round() / 10.0),
        _ => None,
    }
}

/// Một ô số và hai dòng so sánh. Luôn so tổng của kỳ này với tổng CẢ kỳ kia (người dùng 23/12/2026).
pub fn o_so(ten: &str, don_vi: &str, so: &TheoNgay, p: Period, today: Day) -> OSo {
    let (dau, cuoi) = p.range();
    let gia_tri = tong(so, dau, cuoi);
    let toi = match so.range(dau..=cuoi).next_back() {
        Some((toi, _)) if p.contains(today) => *toi,
        _ => cuoi,
    };
    let so_voi = |kia: Period| {
        let (d, c) = kia.range();
        let tong_kia = tong(so, d, c);
        SoSanh { phan_tram: phan_tram(gia_tri, tong_kia), chenh: gia_tri.zip(tong_kia).map(|(a, b)| a - b), voi: ten_ky(kia), thieu: so_ngay_thieu(so, d, c) }
    };
    OSo { ten: ten.to_string(), don_vi: don_vi.to_string(), gia_tri, thieu: so_ngay_thieu(so, dau, toi), ky_truoc: so_voi(ky_truoc(p)), nam_truoc: so_voi(nam_truoc(p)) }
}

fn ngay_thang(d: Day) -> String {
    format!("{:02}/{:02}", d.day, d.month)
}

/// So một số với mức trung bình: "▲ 38% (+1.200)"; `None` = không có mức để so.
pub fn chenh_muc(so: f64, muc: Option<f64>) -> Option<(std::cmp::Ordering, String)> {
    let muc = muc.filter(|m| *m > 0.0)?;
    let hon = so - muc;
    let phan_tram = (hon * 100.0 / muc).round();
    if phan_tram == 0.0 {
        return Some((std::cmp::Ordering::Equal, "bằng trung bình".into()));
    }
    let (thu_tu, mui, dau) = if hon > 0.0 { (std::cmp::Ordering::Greater, "▲", "+") } else { (std::cmp::Ordering::Less, "▼", "") };
    Some((thu_tu, format!("{mui} {}% ({dau}{})", fmt_int(phan_tram.abs() as i64), viet_so(tron(hon), So::Luong))))
}

/// Tháng: mỗi ngày một dòng, các ngày liền nhau chưa có số gộp một dòng. Quý: 3 tháng.
pub fn bieu_do(ten: &str, don_vi: &str, so: &TheoNgay, p: Period, today: Day, bat_thuong: &BTreeSet<Day>, muc: &MucNgay, trung_binh: Vec<MucKy>) -> BieuDo {
    let mut dong = Vec::new();
    match p.ky {
        Ky::Month(m) => {
            let mut trong: Option<(Day, Day)> = None;
            let dong_trong = |t: Option<(Day, Day)>, dong: &mut Vec<Dong>| {
                if let Some((a, b)) = t {
                    let nhan = if a == b { ngay_thang(a) } else { format!("{} – {}", ngay_thang(a), ngay_thang(b)) };
                    dong.push(Dong::Trong { nhan });
                }
            };
            for d in 1..=days_in_month(p.year, m) {
                let ngay = Day { year: p.year, month: m, day: d };
                match so.get(&ngay) {
                    Some(v) => {
                        dong_trong(trong.take(), &mut dong);
                        let m = muc.get(&ngay);
                        dong.push(Dong::So { nhan: ngay_thang(ngay), loai: m.map(|m| m.0.to_string()).unwrap_or_default(), gia_tri: *v, muc: m.map(|m| m.1), hom_nay: ngay == today, bat_thuong: bat_thuong.contains(&ngay) });
                    }
                    None => trong = Some((trong.map_or(ngay, |t| t.0), ngay)),
                }
            }
            dong_trong(trong, &mut dong);
        }
        Ky::Quarter(_) => {
            for m in p.months() {
                let thang = Period { ky: Ky::Month(m), year: p.year };
                let (a, b) = thang.range();
                let nhan = format!("Tháng {m}");
                dong.push(match tong(so, a, b) {
                    // Mức của tháng = cộng mức các ngày có số; thiếu mức của một ngày thì không so
                    Some(v) => Dong::So { nhan, loai: String::new(), gia_tri: v, muc: so.range(a..=b).map(|(d, _)| muc.get(d).map(|m| m.1)).sum(), hom_nay: thang.contains(today), bat_thuong: false },
                    None => Dong::Trong { nhan },
                });
            }
        }
    }
    let theo = if matches!(p.ky, Ky::Month(_)) { "theo ngày" } else { "theo tháng" };
    BieuDo { ten: format!("{ten} {theo}"), pham_vi: format!("{} · {don_vi}", p.label()), don_vi: don_vi.to_string(), dong, trung_binh }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(y: i32, m: u32, day: u32) -> Day {
        Day { year: y, month: m, day }
    }
    fn thang(m: u32, y: i32) -> Period {
        Period { ky: Ky::Month(m), year: y }
    }

    #[test]
    fn viet_so_kieu_viet_nam() {
        for (v, so, chu) in [
            (3379.0, So::Luong, "3.379"),
            (12.5, So::Luong, "12,5"),
            (12.05, So::Luong, "12,05"),
            (12.499999999, So::Luong, "12,5"),
            (0.0, So::Luong, "0"),
            (-1234.5, So::Luong, "-1.234,5"),
            (-0.5, So::Luong, "-0,5"),
            (102478500.4, So::Tien, "102.478.500"),
        ] {
            assert_eq!(viet_so(v, so), chu);
        }
    }

    #[test]
    fn chenh_so_voi_muc() {
        let c = |so, muc| chenh_muc(so, muc).map(|x| x.1);
        assert_eq!(c(4350.0, Some(3150.4)).as_deref(), Some("▲ 38% (+1.200)"));
        assert_eq!(c(90.0, Some(100.0)).as_deref(), Some("▼ 10% (-10)"));
        assert_eq!(c(100.2, Some(100.0)).as_deref(), Some("bằng trung bình"));
        assert_eq!((c(5.0, None), c(5.0, Some(0.0))), (None, None));
    }

    #[test]
    fn ky_truoc_qua_nam() {
        assert_eq!(ky_truoc(thang(1, 2026)), thang(12, 2025));
        assert_eq!(ky_truoc(Period { ky: Ky::Quarter(1), year: 2026 }), Period { ky: Ky::Quarter(4), year: 2025 });
        assert_eq!(ten_ky(thang(11, 2026)), "tháng 11/2026");
        assert_eq!(ten_ky(Period { ky: Ky::Quarter(3), year: 2026 }), "quý 3/2026");
    }

    #[test]
    fn thang_dang_chay_so_tong_voi_tong() {
        let mut so = TheoNgay::new();
        for day in 1..=30 {
            so.insert(d(2026, 11, day), 100.0);
        }
        for day in 1..=14 {
            so.insert(d(2026, 12, day), 110.0);
        }
        let o = o_so("x", "Kw", &so, thang(12, 2026), d(2026, 12, 15));
        assert_eq!(o.gia_tri, Some(1540.0));
        assert_eq!(o.ky_truoc, SoSanh { phan_tram: Some(-48.7), chenh: Some(-1460.0), voi: "tháng 11/2026".into(), thieu: 0 });
        assert_eq!(o.nam_truoc, SoSanh { phan_tram: None, chenh: None, voi: "tháng 12/2025".into(), thieu: 31 });
        // tháng đã qua: phần trăm không đổi, chỉ số ngày thiếu tính cả tháng
        let o = o_so("x", "Kw", &so, thang(12, 2026), d(2027, 1, 5));
        assert_eq!((o.ky_truoc.phan_tram, o.ky_truoc.thieu, o.thieu), (Some(-48.7), 0, 17));
        // quý đang chạy: quý này thiếu cả tháng 10
        let o = o_so("x", "Kw", &so, Period { ky: Ky::Quarter(4), year: 2026 }, d(2026, 12, 15));
        assert_eq!((o.thieu, o.ky_truoc.thieu), (31, 31 + 31 + 30));
        assert_eq!(o_so("x", "Kw", &so, thang(10, 2026), d(2026, 12, 15)).gia_tri, None);
    }

    #[test]
    fn bieu_do_gop_ngay_trong() {
        let so: TheoNgay = [(d(2026, 12, 1), 5.0), (d(2026, 12, 3), 7.0)].into();
        let b = bieu_do("Điện · Tổng Kw", "Kw", &so, thang(12, 2026), d(2026, 12, 3), &[d(2026, 12, 3)].into(), &[(d(2026, 12, 3), ("Event", 4.0))].into(), vec![]);
        assert_eq!((b.ten.as_str(), b.pham_vi.as_str()), ("Điện · Tổng Kw theo ngày", "Tháng 12/2026 · Kw"));
        assert_eq!(
            b.dong,
            [
                Dong::So { nhan: "01/12".into(), loai: String::new(), gia_tri: 5.0, muc: None, hom_nay: false, bat_thuong: false },
                Dong::Trong { nhan: "02/12".into() },
                Dong::So { nhan: "03/12".into(), loai: "Event".into(), gia_tri: 7.0, muc: Some(4.0), hom_nay: true, bat_thuong: true },
                Dong::Trong { nhan: "04/12 – 31/12".into() },
            ]
        );
        let q = bieu_do("Điện · Tổng Kw", "Kw", &so, Period { ky: Ky::Quarter(4), year: 2026 }, d(2026, 12, 3), &BTreeSet::new(), &[(d(2026, 12, 1), ("Event", 4.0)), (d(2026, 12, 3), ("Setup", 4.0))].into(), vec![]);
        assert_eq!(q.ten, "Điện · Tổng Kw theo tháng");
        assert_eq!(q.dong.last(), Some(&Dong::So { nhan: "Tháng 12".into(), loai: String::new(), gia_tri: 12.0, muc: Some(8.0), hom_nay: true, bat_thuong: false }));
        assert_eq!(q.dong.len(), 3);
    }
}
