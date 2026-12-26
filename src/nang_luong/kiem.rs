//! Điều kiện kiểm tra (phần tính thuần): loại ngày, trung bình theo loại ngày, số bất thường. Người dùng chốt 24/12/2026:
//! 3 loại ngày Event, Setup (có giờ setup mà hôm đó không có tiệc), No event; so với trung bình các ngày cùng loại
//! trong kỳ đang lọc, ngày có tiệc thì tính theo số line (26/12/2026).

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum LoaiNgay {
    Event,
    Setup,
    NoEvent,
}

pub const LOAI_NGAY: [LoaiNgay; 3] = [LoaiNgay::Event, LoaiNgay::Setup, LoaiNgay::NoEvent];

impl LoaiNgay {
    pub fn ten(self) -> &'static str {
        match self {
            LoaiNgay::Event => "Event",
            LoaiNgay::Setup => "Setup",
            LoaiNgay::NoEvent => "No event",
        }
    }

    /// Loại của một ngày cũ theo chữ người dùng gõ ở cột SỰ KIỆN: trống = No event, có "setup" = Setup, còn lại = Event.
    pub fn tu_chu(chu: &str) -> Self {
        let gon: String = chu.to_lowercase().chars().filter(|c| c.is_alphanumeric()).collect();
        match gon.as_str() {
            "" | "noevent" | "novent" | "khôngsựkiện" | "khôngcósựkiện" | "không" => LoaiNgay::NoEvent,
            g if g.contains("setup") => LoaiNgay::Setup,
            _ => LoaiNgay::Event,
        }
    }
}

/// Ngưỡng của một file, % so với trung bình cùng loại ngày.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Nguong {
    pub bat: bool,
    pub cao: i32,
    pub thap: i32,
}

impl Default for Nguong {
    fn default() -> Self {
        Nguong { bat: true, cao: 150, thap: 50 }
    }
}

impl Nguong {
    pub fn kiem_nhap(&self) -> Result<(), &'static str> {
        if !(101..=1000).contains(&self.cao) {
            return Err("mức cao từ 101 đến 1000 %.");
        }
        if !(0..=99).contains(&self.thap) {
            return Err("mức thấp từ 0 đến 99 %.");
        }
        Ok(())
    }
}

/// Cộng dồn một loại ngày trong kỳ.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Nhom {
    ngay: usize,
    tong: f64,
    /// Phần của các ngày có số line
    ngay_line: usize,
    tong_line: f64,
    line: f64,
}

/// Trung bình của một loại ngày trong kỳ, để hiện và để tính mức của từng ngày.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MucLoai {
    pub ngay: usize,
    pub mot_ngay: f64,
    /// Mức cho 1 line = tổng của các ngày có line : tổng số line; `None` = kỳ này không có ngày nào có line
    pub mot_line: Option<f64>,
    pub ngay_line: usize,
}

/// Trung bình theo loại ngày của MỘT kỳ (kỳ đang lọc), theo thứ tự `LOAI_NGAY`. Công thức người dùng chốt 26/12/2026:
/// tổng của loại ngày : tổng số line (nếu có) × số line của ngày đó (nếu có); không có line thì lấy trung bình một ngày.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TrungBinh([Nhom; 3]);

fn co_line(line: Option<f64>) -> Option<f64> {
    line.filter(|l| *l > 0.0)
}

impl TrungBinh {
    /// `so` = (loại ngày, số line, số tiêu thụ).
    pub fn tinh(so: impl Iterator<Item = (LoaiNgay, Option<f64>, f64)>) -> Self {
        let mut t = [Nhom::default(); 3];
        for (l, line, v) in so {
            let o = &mut t[l as usize];
            o.ngay += 1;
            o.tong += v;
            if let Some(n) = co_line(line) {
                o.ngay_line += 1;
                o.tong_line += v;
                o.line += n;
            }
        }
        TrungBinh(t)
    }

    pub fn cua(&self, l: LoaiNgay) -> MucLoai {
        let o = &self.0[l as usize];
        let mot_ngay = if o.ngay > 0 { o.tong / o.ngay as f64 } else { 0.0 };
        MucLoai { ngay: o.ngay, mot_ngay, mot_line: (o.line > 0.0).then(|| o.tong_line / o.line), ngay_line: o.ngay_line }
    }

    /// Mức trung bình của riêng một ngày. `None` = kỳ này không có ngày nào cùng loại.
    pub fn muc(&self, l: LoaiNgay, line: Option<f64>) -> Option<f64> {
        let m = self.cua(l);
        match (m.mot_line, co_line(line)) {
            (Some(k), Some(n)) => Some(k * n),
            _ => (m.ngay > 0).then_some(m.mot_ngay),
        }
    }

    /// `Some(true)` = cao bất thường, `Some(false)` = thấp bất thường.
    pub fn bat_thuong(&self, l: LoaiNgay, line: Option<f64>, v: f64, n: Nguong) -> Option<bool> {
        let tb = self.muc(l, line).filter(|t| *t > 0.0)?;
        if !n.bat {
            return None;
        }
        let phan_tram = v * 100.0 / tb;
        if phan_tram > n.cao as f64 {
            Some(true)
        } else if phan_tram < n.thap as f64 {
            Some(false)
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loai_ngay_theo_chu_go_tay() {
        for (chu, l) in [
            ("", LoaiNgay::NoEvent),
            ("  ", LoaiNgay::NoEvent),
            ("No event", LoaiNgay::NoEvent),
            ("Set up tiệc 20/12", LoaiNgay::Setup),
            ("SETUP", LoaiNgay::Setup),
            ("Tiệc cưới", LoaiNgay::Event),
            ("2 tiệc", LoaiNgay::Event),
        ] {
            assert_eq!(LoaiNgay::tu_chu(chu), l, "{chu}");
        }
    }

    #[test]
    fn so_voi_trung_binh_cung_loai_ngay() {
        use LoaiNgay::*;
        let mau = [(NoEvent, None, 100.0); 5].into_iter().chain([(Setup, Some(0.0), 100.0); 4]);
        let t = TrungBinh::tinh(mau);
        let n = Nguong::default();
        assert_eq!((t.muc(NoEvent, None), t.muc(Setup, Some(0.0)), t.muc(Event, Some(9.0))), (Some(100.0), Some(100.0), None));
        assert_eq!(t.bat_thuong(NoEvent, None, 190.0, n), Some(true));
        // đúng ngưỡng thì chưa báo
        assert_eq!((t.bat_thuong(NoEvent, None, 150.0, n), t.bat_thuong(NoEvent, None, 50.0, n)), (None, None));
        assert_eq!(t.bat_thuong(NoEvent, None, 49.9, n), Some(false));
        // kỳ có 1 ngày: trung bình chính là số của ngày đó, có line hay không cũng vậy
        for line in [None, Some(7.0)] {
            let mot = TrungBinh::tinh([(Event, line, 320.0)].into_iter());
            assert!((mot.muc(Event, line).unwrap() - 320.0).abs() < 1e-9);
            assert_eq!(mot.bat_thuong(Event, line, 320.0, n), None);
        }
        // ít ngày vẫn báo; tắt kiểm, trung bình 0 thì không
        assert_eq!(t.bat_thuong(Setup, None, 900.0, n), Some(true));
        assert_eq!(t.bat_thuong(NoEvent, None, 900.0, Nguong { bat: false, ..n }), None);
        assert_eq!(TrungBinh::tinh([(Event, None, 0.0); 6].into_iter()).bat_thuong(Event, None, 5.0, n), None);
    }

    #[test]
    fn ngay_co_tiec_tinh_theo_line() {
        use LoaiNgay::*;
        // 3 ngày 10 line dùng 100, 2 ngày 40 line dùng 400, 1 ngày có tiệc chưa biết line dùng 900
        let mau = [(Event, Some(10.0), 100.0); 3].into_iter().chain([(Event, Some(40.0), 400.0); 2]).chain([(Event, None, 900.0)]);
        let t = TrungBinh::tinh(mau);
        let m = t.cua(Event);
        assert_eq!((m.ngay, m.ngay_line, m.mot_line), (6, 5, Some(1100.0 / 110.0)));
        assert_eq!((t.muc(Event, Some(40.0)), t.muc(Event, Some(4.0))), (Some(400.0), Some(40.0)));
        // chưa biết line thì so với trung bình một ngày
        assert_eq!(t.muc(Event, None), Some(2000.0 / 6.0));
        // 400 là bình thường với 40 line, cao bất thường với 10 line
        let n = Nguong::default();
        assert_eq!((t.bat_thuong(Event, Some(40.0), 400.0, n), t.bat_thuong(Event, Some(10.0), 400.0, n)), (None, Some(true)));
    }

    #[test]
    fn nguong_hop_le() {
        assert!(Nguong::default().kiem_nhap().is_ok());
        assert!(Nguong { cao: 100, ..Default::default() }.kiem_nhap().is_err());
        assert!(Nguong { thap: 100, ..Default::default() }.kiem_nhap().is_err());
    }
}
