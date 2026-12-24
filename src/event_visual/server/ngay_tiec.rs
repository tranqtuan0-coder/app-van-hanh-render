//! Tiệc theo từng ngày cho ứng dụng khác (Năng Lượng): số tiệc, tổng line sảnh, ngày chỉ có setup. Lấy đúng các phiếu BEO của
//! Lịch tuần; số line tính như CHECKS-CC-DC (ô Vị trí, không có thì bảng Sảnh).

use std::collections::BTreeMap;

use chrono::{Datelike, Duration, NaiveDate};
use sqlx::PgPool;

use super::ccdc::{du_lieu, tinh};
use crate::server::databases::routing;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct NgayTiec {
    pub so_tiec: u32,
    /// Tổng line sảnh của các tiệc trong ngày
    pub line: i32,
    /// Số tiệc chưa biết số line (không cộng vào `line`)
    pub chua_line: u32,
    /// Có phiếu ghi giờ setup vào ngày này
    pub setup: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct TiecTheoNgay {
    pub ngay: BTreeMap<NaiveDate, NgayTiec>,
    /// Ngày đầu và ngày cuối Lịch tiệc có phiếu
    pub pham_vi: Option<(NaiveDate, NaiveDate)>,
}

/// Setup ghi sớm hơn ngày tiệc tối đa chừng này ngày.
const SETUP_SOM: i64 = 60;

/// Các ngày ghi trong ô giờ setup: "21h00 tối Ngày 18/12/2026" → 18/12/2026. Thiếu năm thì lấy năm gần ngày tiệc nhất.
pub fn ngay_setup(chu: &str, ngay_tiec: NaiveDate) -> Vec<NaiveDate> {
    chu.split(|c: char| !c.is_ascii_digit() && c != '/' && c != '.')
        .filter_map(|t| {
            let t = t.trim_matches(['/', '.']);
            let so: Vec<u32> = t.split(['/', '.']).map(|x| x.parse().ok()).collect::<Option<_>>()?;
            match so[..] {
                [d, m, y] => NaiveDate::from_ymd_opt(if y < 100 { 2000 + y as i32 } else { y as i32 }, m, d),
                [d, m] if t.contains('/') => {
                    (-1..=1).filter_map(|k| NaiveDate::from_ymd_opt(ngay_tiec.year() + k, m, d)).min_by_key(|n| (*n - ngay_tiec).num_days().abs())
                }
                _ => None,
            }
        })
        .collect()
}

/// `phieu` = (ngày tiệc, vị trí, ô giờ setup).
fn gop(phieu: &[(NaiveDate, String, String)], sanh: &[(String, i32)], tu: NaiveDate, den: NaiveDate) -> BTreeMap<NaiveDate, NgayTiec> {
    let mut ra: BTreeMap<NaiveDate, NgayTiec> = BTreeMap::new();
    for (ngay, vi_tri, setup) in phieu {
        if (tu..=den).contains(ngay) {
            let o = ra.entry(*ngay).or_default();
            o.so_tiec += 1;
            match tinh::so_line(vi_tri, sanh) {
                Some(n) => o.line += n,
                None => o.chua_line += 1,
            }
        }
        for s in ngay_setup(setup, *ngay) {
            if (tu..=den).contains(&s) {
                ra.entry(s).or_default().setup = true;
            }
        }
    }
    ra
}

pub async fn doc(tiec: &PgPool, kho: &PgPool, tu: NaiveDate, den: NaiveDate) -> Result<TiecTheoNgay, sqlx::Error> {
    let phieu = sqlx::query_as("SELECT event_date, location, setup_time FROM events WHERE event_date BETWEEN $1 AND $2")
        .bind(tu)
        .bind(den + Duration::days(SETUP_SOM))
        .fetch_all(tiec);
    let pham_vi = sqlx::query_as::<_, (Option<NaiveDate>, Option<NaiveDate>)>("SELECT min(event_date), max(event_date) FROM events").fetch_one(tiec);
    let (phieu, pham_vi, sanh) = tokio::try_join!(phieu, pham_vi, du_lieu::sanh(kho))?;
    let phieu: Vec<(NaiveDate, String, String)> = phieu;
    let sanh: Vec<(String, i32)> = sanh.into_iter().map(|(_, ten, n)| (ten, n)).collect();
    Ok(TiecTheoNgay { ngay: gop(&phieu, &sanh, tu, den), pham_vi: pham_vi.0.zip(pham_vi.1) })
}

/// Đọc ở database đang giữ nhóm Tiệc và nhóm Kho CC-DC (bảng Sảnh); `chinh` = database chính.
pub async fn tiec_theo_ngay(chinh: &PgPool, tu: NaiveDate, den: NaiveDate) -> Result<TiecTheoNgay, sqlx::Error> {
    doc(&routing::pool_or("tiec", chinh), &routing::pool_or(du_lieu::NHOM, chinh), tu, den).await
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(m: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, m, day).unwrap()
    }

    #[test]
    fn doc_ngay_trong_o_setup() {
        assert_eq!(ngay_setup("21h00 tối Ngày 18/12/2026", d(12, 19)), [d(12, 18)]);
        assert_eq!(ngay_setup("08:00 - 17:00 ngày 17/12 và 18/12", d(12, 19)), [d(12, 17), d(12, 18)]);
        assert_eq!(ngay_setup("13:00", d(12, 19)), []);
        assert_eq!(ngay_setup("N/A", d(12, 19)), []);
        assert_eq!(ngay_setup("13.30 ngày 18.12.26.", d(12, 19)), [d(12, 18)]);
        // tiệc 01/01, setup 31/12 năm trước, không ghi năm
        assert_eq!(ngay_setup("22h 31/12", NaiveDate::from_ymd_opt(2027, 1, 1).unwrap()), [d(12, 31)]);
    }

    #[test]
    fn cong_line_va_ngay_chi_setup() {
        let p = |n, v: &str, s: &str| (n, v.to_string(), s.to_string());
        let phieu = [
            p(d(12, 19), "FELIX 1 - 4 LINES", "21h00 tối Ngày 18/12/2026"),
            p(d(12, 19), "GRAND FELIX", "N/A"),
            p(d(12, 19), "NORA 1", "10:00"),
            p(d(12, 20), "FELIX 2 - 2 LINES", "ngày 19/12"),
        ];
        let r = gop(&phieu, &[], d(12, 1), d(12, 19));
        assert_eq!(r[&d(12, 19)], NgayTiec { so_tiec: 3, line: 13, chua_line: 1, setup: true });
        assert_eq!(r[&d(12, 18)], NgayTiec { setup: true, ..Default::default() });
        assert_eq!(r.len(), 2, "ngày 20 nằm ngoài khoảng hỏi");
        let r = gop(&phieu, &[("Nora 1".into(), 3)], d(12, 19), d(12, 19));
        assert_eq!((r[&d(12, 19)].line, r[&d(12, 19)].chua_line), (16, 0));
    }
}
