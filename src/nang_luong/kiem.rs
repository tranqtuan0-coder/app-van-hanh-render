//! Điều kiện kiểm tra (phần tính thuần): loại ngày, trung bình theo loại ngày, số bất thường. Người dùng chốt 24/12/2026:
//! 3 loại ngày Event, Setup (có giờ setup mà hôm đó không có tiệc), No event; so với trung bình các ngày cùng loại.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum LoaiNgay {
    Event,
    Setup,
    NoEvent,
}

pub const LOAI_NGAY: [LoaiNgay; 3] = [LoaiNgay::Event, LoaiNgay::Setup, LoaiNgay::NoEvent];

/// Loại ngày có ít ngày mẫu hơn số này thì không kiểm.
pub const MAU_IT_NHAT: usize = 5;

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

/// Số ngày mẫu và trung bình của từng loại ngày, theo thứ tự `LOAI_NGAY`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TrungBinh([(usize, f64); 3]);

impl TrungBinh {
    pub fn tinh(so: impl Iterator<Item = (LoaiNgay, f64)>) -> Self {
        let mut t = [(0usize, 0.0f64); 3];
        for (l, v) in so {
            let o = &mut t[l as usize];
            *o = (o.0 + 1, o.1 + v);
        }
        TrungBinh(t.map(|(n, tong)| (n, if n > 0 { tong / n as f64 } else { 0.0 })))
    }

    pub fn cua(&self, l: LoaiNgay) -> (usize, f64) {
        self.0[l as usize]
    }

    /// `Some(true)` = cao bất thường, `Some(false)` = thấp bất thường.
    pub fn bat_thuong(&self, l: LoaiNgay, v: f64, n: Nguong) -> Option<bool> {
        let (mau, tb) = self.cua(l);
        if !n.bat || mau < MAU_IT_NHAT || tb <= 0.0 {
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
        let mau = [(Event, 200.0); 5].into_iter().chain([(NoEvent, 100.0); 5]).chain([(Setup, 100.0); 4]);
        let t = TrungBinh::tinh(mau);
        let n = Nguong::default();
        assert_eq!((t.cua(Event), t.cua(Setup)), ((5, 200.0), (4, 100.0)));
        // 190 là bình thường ở ngày có tiệc, cao bất thường ở ngày không có tiệc
        assert_eq!((t.bat_thuong(Event, 190.0, n), t.bat_thuong(NoEvent, 190.0, n)), (None, Some(true)));
        // đúng ngưỡng thì chưa báo
        assert_eq!((t.bat_thuong(NoEvent, 150.0, n), t.bat_thuong(NoEvent, 50.0, n)), (None, None));
        assert_eq!(t.bat_thuong(NoEvent, 49.9, n), Some(false));
        // ít mẫu, tắt kiểm, trung bình 0
        assert_eq!(t.bat_thuong(Setup, 900.0, n), None);
        assert_eq!(t.bat_thuong(NoEvent, 900.0, Nguong { bat: false, ..n }), None);
        assert_eq!(TrungBinh::tinh([(Event, 0.0); 6].into_iter()).bat_thuong(Event, 5.0, n), None);
    }

    #[test]
    fn nguong_hop_le() {
        assert!(Nguong::default().kiem_nhap().is_ok());
        assert!(Nguong { cao: 100, ..Default::default() }.kiem_nhap().is_err());
        assert!(Nguong { thap: 100, ..Default::default() }.kiem_nhap().is_err());
    }
}
