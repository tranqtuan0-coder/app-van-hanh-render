//! Phép tính của thẻ tự tạo. Hàm thuần: máy chủ tính số thật, trình duyệt dùng cho "Xem trước".

use super::{Cach, Dong, Ky, LoaiO, Phep, TheTuTao, TinhDong, TinhSo};
use crate::components::ui::day::parse_iso;

/// Số viết kiểu Việt Nam (`1.234,5`) hoặc kiểu máy (`1234.5`).
pub fn doc_so(s: &str) -> Option<f64> {
    let s: String = s.chars().filter(|c| !c.is_whitespace()).collect();
    let nguyen = s.trim_start_matches('-').split(',').next().unwrap_or("");
    let nhom: Vec<&str> = nguyen.split('.').collect();
    // Dấu chấm là ngăn nghìn khi có dấu phẩy, hoặc mọi nhóm sau đều đúng 3 số ("1.234" = 1234)
    let ngan_nghin = nhom.len() > 1 && !nhom[0].is_empty() && nhom[0].len() <= 3 && nhom[1..].iter().all(|n| n.len() == 3);
    if s.contains(',') && nhom.len() > 1 && !ngan_nghin {
        return None;
    }
    let may = if s.contains(',') || ngan_nghin { s.replace('.', "").replace(',', ".") } else { s };
    if !may.bytes().all(|b| b.is_ascii_digit() || matches!(b, b'.' | b'-')) {
        return None;
    }
    may.parse::<f64>().ok().filter(|v| v.is_finite() && v.abs() < 1e15)
}

/// Tối đa 2 số lẻ, dấu chấm ngăn nghìn, dấu phẩy thập phân.
pub fn viet_so(v: f64) -> String {
    let v = (v * 100.0).round() / 100.0;
    let s = format!("{:.2}", v.abs());
    let (nguyen, le) = s.split_once('.').unwrap_or((&s, ""));
    let mut ra = String::new();
    for (i, c) in nguyen.chars().enumerate() {
        if i > 0 && (nguyen.len() - i) % 3 == 0 {
            ra.push('.');
        }
        ra.push(c);
    }
    let le = le.trim_end_matches('0');
    if !le.is_empty() {
        ra.push(',');
        ra.push_str(le);
    }
    if v < 0.0 { format!("-{ra}") } else { ra }
}

/// Số phút trong ngày.
pub fn doc_gio(s: &str) -> Option<u32> {
    let (h, m) = s.trim().split_once([':', 'h', 'H'])?;
    let (h, m) = (h.trim().parse::<u32>().ok()?, if m.trim().is_empty() { 0 } else { m.trim().parse::<u32>().ok()? });
    (h < 24 && m < 60).then_some(h * 60 + m)
}

fn so_ngay(s: &str) -> Option<i64> {
    let ngay = parse_iso(s)?;
    let (y, m, d) = (ngay.year as i64, ngay.month as i64, ngay.day as i64);
    let y = if m <= 2 { y - 1 } else { y };
    let (era, yoe) = (y.div_euclid(400), y.rem_euclid(400));
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
    Some(era * 146_097 + yoe * 365 + yoe / 4 - yoe / 100 + doy)
}

/// Một ô tự tính trên một dòng. Thiếu một trong hai ô, hoặc chia cho 0 = không có số.
pub fn tinh_dong(the: &TheTuTao, t: &TinhDong, d: &Dong) -> Option<f64> {
    let (a, b) = (d.get(&t.a)?, d.get(&t.b)?);
    match the.o(&t.a)?.loai {
        LoaiO::Gio => {
            let (a, b) = (doc_gio(a)? as i64, doc_gio(b)? as i64);
            // Làm qua đêm: 22:00 đến 02:00 là 4 giờ
            Some((a - b).rem_euclid(24 * 60) as f64 / 60.0)
        }
        LoaiO::Ngay => Some((so_ngay(a)? - so_ngay(b)?) as f64),
        _ => {
            let (a, b) = (a.parse::<f64>().ok()?, b.parse::<f64>().ok()?);
            match t.phep {
                Phep::Cong => Some(a + b),
                Phep::Tru => Some(a - b),
                Phep::Nhan => Some(a * b),
                Phep::Chia => (b != 0.0).then(|| a / b),
            }
        }
    }
}

/// Giá trị số của một ô (nhập hoặc tự tính).
pub fn gia_tri(the: &TheTuTao, ma: &str, d: &Dong) -> Option<f64> {
    match the.tinh_dong.iter().find(|t| t.ma == ma) {
        Some(t) => tinh_dong(the, t, d),
        None => d.get(ma)?.parse().ok(),
    }
}

/// Một dòng kèm ngày của nó (`YYYY-MM-DD`).
pub struct DongNgay<'a> {
    pub ngay: &'a str,
    pub d: &'a Dong,
}

fn trong(ngay: &str, ky: (&str, &str)) -> bool {
    ngay >= ky.0 && ngay <= ky.1
}

/// Một số ở Tổng quan. `ky` = [ngày đầu, ngày cuối], `nay` = hôm nay, đều `YYYY-MM-DD`. `None` = chưa có dòng nào để tính (hiện "–").
pub fn tinh_so<'a>(the: &TheTuTao, s: &TinhSo, dong: impl Iterator<Item = &'a DongNgay<'a>>, ky: (&str, &str), nay: &str) -> Option<f64> {
    let trong_ky: Vec<&Dong> = dong
        .filter(|x| match s.ky {
            Ky::Thang => trong(x.ngay, ky),
            Ky::HomNay => x.ngay == nay,
            Ky::TatCa => true,
        })
        .map(|x| x.d)
        .collect();
    let dung: Vec<&&Dong> = trong_ky.iter().filter(|d| s.khi.as_ref().is_none_or(|k| k.dung(d))).collect();
    match s.cach {
        Cach::Dem => Some(dung.len() as f64),
        Cach::TyLe => (!trong_ky.is_empty()).then(|| dung.len() as f64 * 100.0 / trong_ky.len() as f64),
        _ => {
            let v: Vec<f64> = dung.iter().filter_map(|d| gia_tri(the, &s.o, d)).collect();
            match s.cach {
                Cach::Cong => Some(v.iter().sum()),
                _ if v.is_empty() => None,
                Cach::TrungBinh => Some(v.iter().sum::<f64>() / v.len() as f64),
                Cach::LonNhat => v.into_iter().reduce(f64::max),
                _ => v.into_iter().reduce(f64::min),
            }
        }
    }
}

/// Chữ hiện của một số ở Tổng quan.
pub fn viet_ket_qua(s: &TinhSo, v: Option<f64>) -> String {
    match v {
        None => "–".into(),
        Some(v) if s.cach == Cach::TyLe && s.trang_khac.is_none() => format!("{}%", viet_so(v.round())),
        Some(v) => viet_so(v),
    }
}

/// Bảng "mỗi … một dòng": (tên nhóm, các số theo thứ tự `the.so`, bỏ số của thẻ khác). Nhóm nhiều dòng đứng trước.
pub fn bang_gom(the: &TheTuTao, dong: &[DongNgay], ky: (&str, &str), nay: &str) -> Vec<(String, Vec<Option<f64>>)> {
    let mut nhom: Vec<(String, Vec<&DongNgay>)> = Vec::new();
    for x in dong.iter().filter(|x| trong(x.ngay, ky)) {
        let ten = x.d.get(&the.gom).cloned().unwrap_or_default();
        match nhom.iter_mut().find(|n| n.0 == ten) {
            Some(n) => n.1.push(x),
            None => nhom.push((ten, vec![x])),
        }
    }
    nhom.sort_by(|a, b| b.1.len().cmp(&a.1.len()).then(a.0.cmp(&b.0)));
    nhom.into_iter().map(|(ten, v)| (ten, the.so.iter().filter(|s| s.trang_khac.is_none()).map(|s| tinh_so(the, s, v.iter().copied(), ky, nay)).collect())).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::the_tu_tao::{mau, Khi};

    #[test]
    fn doc_va_viet_so() {
        for (s, v) in [("12,5", 12.5), ("1.234,5", 1234.5), ("1.234", 1234.0), ("1234.5", 1234.5), ("0.5", 0.5), ("-3", -3.0), ("1 000", 1000.0), ("1.000.000", 1e6)] {
            assert_eq!(doc_so(s), Some(v), "{s}");
        }
        for s in ["", "abc", "1,2,3", "1.2,3", "1e5", "--1", "NaN", "inf"] {
            assert_eq!(doc_so(s), None, "{s}");
        }
        assert_eq!([1234567.0, 0.5, -1234.25, 94.0, 0.0, 3.004].map(viet_so), ["1.234.567", "0,5", "-1.234,25", "94", "0", "3"]);
    }

    fn dong(v: &[(&str, &str)]) -> Dong {
        v.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect()
    }

    #[test]
    fn gio_lam_va_so_o_tong_quan() {
        let t = (mau::MAU[0].tao)();
        let ma = |ten: &str| t.o.iter().find(|o| o.ten == ten).unwrap().ma.clone();
        let (bd, kt, tt, ng) = (ma("Bắt đầu"), ma("Kết thúc"), ma("Tình trạng"), ma("Người làm"));
        let d = |a: &str, b: &str, c: &str, n: &str| dong(&[(&bd, a), (&kt, b), (&tt, c), (&ng, n)]);
        let ds = [d("08:00", "11:30", "Xong", "B"), d("22:00", "02:00", "Chưa xong", "B"), d("13:00", "14:00", "Xong", "C"), d("08:00", "09:00", "Chưa xong", "C")];
        let ngay = ["2026-12-25", "2026-12-24", "2026-12-25", "2026-11-30"];
        let v: Vec<DongNgay> = ds.iter().zip(ngay).map(|(d, ngay)| DongNgay { ngay, d }).collect();
        assert_eq!(tinh_dong(&t, &t.tinh_dong[0], &ds[0]), Some(3.5));
        assert_eq!(tinh_dong(&t, &t.tinh_dong[0], &ds[1]), Some(4.0), "qua đêm");
        assert_eq!(tinh_dong(&t, &t.tinh_dong[0], &dong(&[(&bd, "08:00")])), None);
        let so = |s: TinhSo| tinh_so(&t, &s, v.iter(), ("2026-12-01", "2026-12-31"), "2026-12-25");
        let gio = t.tinh_dong[0].ma.clone();
        assert_eq!(so(TinhSo::default()), Some(3.0));
        assert_eq!(so(TinhSo { ky: Ky::HomNay, ..Default::default() }), Some(2.0));
        assert_eq!(so(TinhSo { ky: Ky::TatCa, khi: Some(Khi { o: tt.clone(), la: "Chưa xong".into() }), ..Default::default() }), Some(2.0));
        assert_eq!(so(TinhSo { cach: Cach::Cong, o: gio.clone(), ..Default::default() }), Some(8.5));
        assert_eq!(so(TinhSo { cach: Cach::LonNhat, o: gio, ..Default::default() }), Some(4.0));
        let ty = TinhSo { cach: Cach::TyLe, khi: Some(Khi { o: tt, la: "Xong".into() }), ..Default::default() };
        assert_eq!(viet_ket_qua(&ty, so(ty.clone())), "67%");
        assert_eq!(tinh_so(&t, &ty, [].iter(), ("2026-12-01", "2026-12-31"), "2026-12-25"), None, "chưa có dòng thì không chia cho 0");
        let gom = bang_gom(&t, &v, ("2026-12-01", "2026-12-31"), "2026-12-25");
        assert_eq!(gom.iter().map(|g| g.0.as_str()).collect::<Vec<_>>(), ["B", "C"]);
    }

    #[test]
    fn ngay_tru_ngay() {
        assert_eq!(so_ngay("2027-01-01").unwrap() - so_ngay("2026-12-25").unwrap(), 7);
        assert_eq!(so_ngay("2028-03-01").unwrap() - so_ngay("2028-02-28").unwrap(), 2, "năm nhuận");
        assert_eq!(so_ngay("1970-01-01"), Some(719_468));
    }
}
