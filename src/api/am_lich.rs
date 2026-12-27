//! Âm lịch Việt Nam (giờ +7): đổi ngày âm sang ngày dương để giao diện theo mùa tự biết Tết, Giỗ Tổ, Vu Lan, Trung thu.
//! Thuật toán Hồ Ngọc Đức (điểm sóc và kinh độ mặt trời). Ngày dùng số ngày Julius.

use std::f64::consts::PI;

/// Ngày Julius của điểm sóc thứ `k` tính từ 1/1/1900.
fn new_moon(k: i64) -> i64 {
    let t = k as f64 / 1236.85;
    let (t2, t3) = (t * t, t * t * t);
    let d = PI / 180.0;
    let mean = 2415020.75933 + 29.53058868 * k as f64 + 0.0001178 * t2 - 0.000000155 * t3 + 0.00033 * ((166.56 + 132.87 * t - 0.009173 * t2) * d).sin();
    let sun = (359.2242 + 29.10535608 * k as f64 - 0.0000333 * t2 - 0.00000347 * t3) * d;
    let moon = (306.0253 + 385.81691806 * k as f64 + 0.0107306 * t2 + 0.00001236 * t3) * d;
    let f = (21.2964 + 390.67050646 * k as f64 - 0.0016528 * t2 - 0.00000239 * t3) * d;
    let c = (0.1734 - 0.000393 * t) * sun.sin() + 0.0021 * (2.0 * sun).sin() - 0.4068 * moon.sin() + 0.0161 * (2.0 * moon).sin()
        - 0.0004 * (3.0 * moon).sin() + 0.0104 * (2.0 * f).sin() - 0.0051 * (sun + moon).sin() - 0.0074 * (sun - moon).sin()
        + 0.0004 * (2.0 * f + sun).sin() - 0.0004 * (2.0 * f - sun).sin() - 0.0006 * (2.0 * f + moon).sin()
        + 0.0010 * (2.0 * f - moon).sin() + 0.0005 * (2.0 * moon + sun).sin();
    let delta = -0.000278 + 0.000265 * t + 0.000262 * t2;
    (mean + c - delta + 0.5 + 7.0 / 24.0).floor() as i64
}

/// Cung hoàng đạo của mặt trời lúc 0 giờ (0–11, mỗi cung 30 độ).
fn sun_arc(jd: i64) -> i64 {
    let t = (jd as f64 - 0.5 - 7.0 / 24.0 - 2451545.0) / 36525.0;
    let d = PI / 180.0;
    let m = (357.52910 + 35999.05030 * t - 0.0001559 * t * t) * d;
    let l = 280.46645 + 36000.76983 * t + 0.0003032 * t * t
        + (1.914600 - 0.004817 * t) * m.sin() + (0.019993 - 0.000101 * t) * (2.0 * m).sin() + 0.000290 * (3.0 * m).sin();
    (l.rem_euclid(360.0) / 30.0).floor() as i64
}

/// Mùng 1 tháng 11 âm của năm `year`.
fn month_11(year: i64) -> i64 {
    let k = ((jd(year, 12, 31) - 2415021) as f64 / 29.530588853).floor() as i64;
    let day = new_moon(k);
    if sun_arc(day) >= 9 { new_moon(k - 1) } else { day }
}

fn leap_offset(a11: i64) -> i64 {
    let k = (0.5 + (a11 as f64 - 2415021.076998695) / 29.530588853).floor() as i64;
    let mut arc = sun_arc(new_moon(k + 1));
    for i in 2..14 {
        let last = std::mem::replace(&mut arc, sun_arc(new_moon(k + i)));
        if arc == last {
            return i - 1;
        }
    }
    13
}

/// Số ngày Julius của một ngày dương.
pub fn jd(y: i64, m: i64, d: i64) -> i64 {
    let a = (14 - m) / 12;
    let (y, m) = (y + 4800 - a, m + 12 * a - 3);
    d + (153 * m + 2) / 5 + 365 * y + y / 4 - y / 100 + y / 400 - 32045
}

/// Số ngày Julius → "YYYY-MM-DD".
pub fn ymd(jd: i64) -> String {
    let a = jd + 32044;
    let b = (4 * a + 3) / 146097;
    let c = a - 146097 * b / 4;
    let d = (4 * c + 3) / 1461;
    let e = c - 1461 * d / 4;
    let m = (5 * e + 2) / 153;
    format!("{:04}-{:02}-{:02}", 100 * b + d - 4800 + m / 10, m + 3 - 12 * (m / 10), e - (153 * m + 2) / 5 + 1)
}

/// "YYYY-MM-DD" → số ngày Julius.
pub fn parse(day: &str) -> Option<i64> {
    let mut p = day.splitn(3, '-').map(|x| x.parse::<i64>().ok());
    Some(jd(p.next()??, p.next()??, p.next()??))
}

/// Ngày `day` tháng `month` (tháng thường) năm âm `year` → số ngày Julius.
pub fn lunar(day: i64, month: i64, year: i64) -> i64 {
    let (a, b) = if month < 11 { (month_11(year - 1), month_11(year)) } else { (month_11(year), month_11(year + 1)) };
    let k = (0.5 + (a as f64 - 2415021.076998695) / 29.530588853).floor() as i64;
    let mut off = if month < 11 { month + 1 } else { month - 11 };
    if b - a > 365 && off >= leap_offset(a) {
        off += 1;
    }
    new_moon(k + off) + day - 1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dung_voi_ngay_le_da_biet() {
        let day = |d, m, y| ymd(lunar(d, m, y));
        // Mùng 1 Tết
        for (y, want) in [(2020, "2020-01-25"), (2021, "2021-02-12"), (2022, "2022-02-01"), (2023, "2023-01-22"), (2024, "2024-02-10"), (2025, "2025-01-29"), (2026, "2026-02-17"), (2027, "2027-02-06"), (2028, "2028-01-26")] {
            assert_eq!(day(1, 1, y), want);
        }
        // Giỗ Tổ, Trung thu, ông Táo
        assert_eq!((day(10, 3, 2024), day(10, 3, 2025), day(10, 3, 2026)), ("2024-04-18".into(), "2025-04-07".into(), "2026-04-26".into()));
        assert_eq!((day(15, 8, 2024), day(15, 8, 2025), day(15, 8, 2026)), ("2024-09-17".into(), "2025-10-06".into(), "2026-09-25".into()));
        assert_eq!((day(23, 12, 2024), day(23, 12, 2025)), ("2025-01-22".into(), "2026-02-10".into()));
        assert_eq!((parse("2000-01-01"), parse("x"), ymd(2451545)), (Some(2451545), None, "2000-01-01".to_string()));
    }
}
