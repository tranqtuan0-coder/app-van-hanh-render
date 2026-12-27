//! Phần tự thêm trên slide (chữ, ảnh, bảng, biểu đồ), màu chỉnh riêng từng phần, và cỡ khung nội dung chính.

use serde::{Deserialize, Serialize};

use super::kieu::*;

pub const PHAN_THEM_TOI_DA: usize = 12;
pub const CHU_TOI_DA: usize = 2000;

/// Chỗ đặt trên slide, tính theo phần của vùng nội dung (0 đến 1 là trong vùng). Đổi kiểu thì phần tự thêm theo vùng nội dung của kiểu mới.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Cho {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

impl Default for Cho {
    fn default() -> Self {
        Self::CA
    }
}

impl Cho {
    pub const CA: Cho = cho(0.0, 0.0, 1.0, 1.0);

    pub(super) fn hop_le(&self) -> bool {
        [self.x, self.y].iter().all(|v| v.is_finite() && v.abs() <= 5.0) && [self.w, self.h].iter().all(|v| v.is_finite() && *v > 0.0 && *v <= 5.0)
    }
}

pub const fn cho(x: f64, y: f64, w: f64, h: f64) -> Cho {
    Cho { x, y, w, h }
}

/// Một phần tự thêm: có `so` là bảng, biểu đồ; có `anh` là ảnh; còn lại là chữ.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PhanThem {
    /// Số riêng, cùng dãy với số của slide; phần có số liệu thì `so.id` cũng là số này
    pub id: u32,
    pub cho: Cho,
    pub chu: String,
    pub co: f64,
    pub dam: bool,
    /// 0 trái, 1 giữa, 2 phải
    pub can: u8,
    /// `None` = theo kiểu
    pub mau: Option<String>,
    pub nen: Option<String>,
    pub anh: Option<AnhChen>,
    pub so: Option<Box<Slide>>,
}

impl Default for PhanThem {
    fn default() -> Self {
        Self { id: 0, cho: Cho::CA, chu: String::new(), co: 18.0, dam: false, can: 0, mau: None, nen: None, anh: None, so: None }
    }
}

impl PhanThem {
    pub fn la_chu(&self) -> bool {
        self.so.is_none() && self.anh.is_none()
    }
    pub fn ten(&self) -> &'static str {
        match (&self.so, &self.anh) {
            (Some(s), _) if s.hien == Hien::Bang => "Bảng",
            (Some(_), _) => "Biểu đồ",
            (_, Some(_)) => "Ảnh",
            _ => "Chữ",
        }
    }
    pub(super) fn hop_le(&self) -> bool {
        self.cho.hop_le()
            && self.chu.chars().count() <= CHU_TOI_DA
            && (10.0..=80.0).contains(&self.co)
            && self.can <= 2
            && [&self.mau, &self.nen].into_iter().flatten().all(|m| la_hex(m))
            && self.anh.as_ref().map_or(true, AnhChen::hop_le)
            && self.so.as_ref().map_or(true, |s| s.id == self.id && self.anh.is_none() && s.con.is_empty() && s.phan.is_empty() && HIEN_CON.contains(&s.hien))
    }
}

/// Màu chỉnh riêng của một slide; phần nào `None` thì theo kiểu và bảng màu.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct MauRieng {
    pub nen: Option<String>,
    pub tieu_de: Option<String>,
    pub khoi: Option<String>,
    pub dau_bang: Option<String>,
    pub chu: Option<String>,
    /// Màu từng chuỗi số, cùng thứ tự với năm màu của bảng màu
    pub chuoi: [Option<String>; 5],
}

impl MauRieng {
    pub(super) fn hop_le(&self) -> bool {
        [&self.nen, &self.tieu_de, &self.khoi, &self.dau_bang, &self.chu].into_iter().chain(&self.chuoi).flatten().all(|m| la_hex(m))
    }
}

impl Slide {
    /// Các bảng, biểu đồ tự thêm.
    pub fn phan_so_lieu(&self) -> impl Iterator<Item = &Slide> {
        self.phan.iter().filter_map(|p| p.so.as_deref())
    }

    /// Slide này không có số nào để tính.
    pub fn khong_so(&self) -> bool {
        self.hien.khong_so() && self.phan_so_lieu().next().is_none()
    }

    /// Mọi ảnh trên slide.
    pub fn moi_anh(&self) -> impl Iterator<Item = &AnhChen> {
        self.anh.iter().chain(self.phan.iter().filter_map(|p| p.anh.as_ref()))
    }

    /// Bản sao có số mới (số 0, `danh_so` cấp sau).
    pub fn nhan_doi(&self) -> Slide {
        let mut s = self.clone();
        s.id = 0;
        s.con.iter_mut().for_each(|c| c.id = 0);
        s.phan.iter_mut().for_each(|p| p.id = 0);
        s
    }

    /// Thêm một phần. Slide đang kín nội dung thì thu nội dung chính lại, phần mới nằm bên phải; các phần sau xếp dần xuống.
    pub fn them_phan(&mut self, mut p: PhanThem) {
        let chinh = self.co_noi_dung_chinh();
        if !chinh {
            p.cho = cho(0.0, 0.0, 0.485, if p.la_chu() { 0.3 } else { 0.485 });
        } else {
            if self.khung.is_none() {
                self.khung = Some(cho(0.0, 0.0, 0.64, 1.0));
            }
            p.cho = cho(0.67, 0.0, 0.33, if p.la_chu() { 0.3 } else { 0.48 });
        }
        if let Some(a) = &p.anh {
            // Khung ảnh ôm theo tỷ lệ ảnh; vùng nội dung thường rộng gấp khoảng 2,2 lần cao
            let h = p.cho.w * 2.2 * a.cao as f64 / a.rong as f64;
            if h > 0.6 {
                (p.cho.w, p.cho.h) = (p.cho.w * 0.6 / h, 0.6);
            } else {
                p.cho.h = h;
            }
        }
        // Dưới các phần đã có, hết chỗ thì sang cột bên; còn ít chỗ thì thu thấp lại, hết hẳn thì xếp lệch
        let day = |x: f64, w: f64| self.phan.iter().filter(|q| q.cho.x < x + w && x < q.cho.x + q.cho.w).map(|q| q.cho.y + q.cho.h + 0.03).fold(0.0, f64::max);
        let cot = if chinh { vec![p.cho.x] } else { vec![0.0, 0.515] };
        let cot: Vec<(f64, f64)> = cot.into_iter().map(|x| (x, day(x, p.cho.w))).collect();
        let cho_du = |can: f64| cot.iter().copied().find(|(_, y)| y + can <= 1.001);
        if let Some((x, y)) = cho_du(p.cho.h).or_else(|| cho_du(0.2)) {
            (p.cho.x, p.cho.y, p.cho.h) = (x, y, p.cho.h.min(1.0 - y));
        } else {
            p.cho.y = (0.05 * self.phan.len() as f64).min(1.0 - p.cho.h);
        }
        self.phan.push(p);
    }

    /// Vùng nội dung có số, bảng, ảnh (không phải bìa hay slide trống).
    pub fn co_noi_dung_chinh(&self) -> bool {
        !matches!(self.hien, Hien::Bia | Hien::Trong)
    }

    pub(super) fn doi_ky_phan(&mut self, cu: &str, moi: &str) {
        self.ghi_chu = self.ghi_chu.replace(cu, moi);
        for p in &mut self.phan {
            p.chu = p.chu.replace(cu, moi);
        }
        self.xem_lai |= !self.ghi_chu.trim().is_empty() || self.phan.iter().any(|p| p.la_chu() && !p.chu.trim().is_empty());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn co_phan() -> NoiDung {
        let so = Slide { hien: Hien::Bang, bo: "a".into(), ..Default::default() };
        let mut s = Slide { id: 1, bo: "b".into(), tieu_de: "Điện".into(), ghi_chu: "Nói về Tháng 11/2026".into(), ..Default::default() };
        s.them_phan(PhanThem { chu: "Tăng trong Tháng 11/2026".into(), ..Default::default() });
        s.them_phan(PhanThem { so: Some(Box::new(so)), ..Default::default() });
        let mut n = NoiDung { ten: "Báo cáo".into(), ky: KyBaoCao::tu_ma("t11", 2026).unwrap(), so_voi: SoVoi::KyTruoc, nguon: vec![], ket_hop: Default::default(), kieu: 1, mau: None, kieu_loai: Default::default(), slide: vec![s] };
        n.danh_so();
        n
    }

    #[test]
    fn danh_so_xep_cho_va_tim() {
        let mut n = co_phan();
        n.kiem().unwrap();
        let (p, q) = (&n.slide[0].phan[0], &n.slide[0].phan[1]);
        assert!(q.cho.y >= p.cho.y + p.cho.h, "không đè lên nhau");
        assert_eq!((p.id, q.id, q.so.as_ref().unwrap().id), (2, 3, 3));
        assert_eq!(n.tim(3).unwrap().hien, Hien::Bang);
        n.tim_mut(3).unwrap().bo = "c".into();
        assert_eq!(n.slide[0].cac_bo(), ["b", "c"]);
        let moi = n.slide[0].nhan_doi();
        n.slide.push(moi);
        assert!(n.kiem().is_err(), "chưa có số riêng");
        n.danh_so();
        n.kiem().unwrap();
        assert_eq!(n.slide[1].phan[1].id, n.slide[1].phan[1].so.as_ref().unwrap().id);
    }

    #[test]
    fn dat_lai_cho_khong_phai_tinh_lai_so() {
        let n = co_phan();
        let mut s = n.slide[0].clone();
        (s.phan[1].cho, s.phan[0].chu, s.an, s.ghi_chu) = (cho(0.1, 0.1, 0.2, 0.2), "Khác".into(), true, String::new());
        assert!(s.cung_so(&n.slide[0]));
        s.phan[1].so.as_mut().unwrap().giam = true;
        assert!(!s.cung_so(&n.slide[0]));
    }

    #[test]
    fn doi_ky_giu_chu_va_nhac_xem_lai() {
        let mut n = co_phan();
        n.doi_ky(KyBaoCao::tu_ma("t12", 2026).unwrap(), SoVoi::KyTruoc);
        let s = &n.slide[0];
        assert_eq!((s.phan[0].chu.as_str(), s.ghi_chu.as_str(), s.xem_lai), ("Tăng trong Tháng 12/2026", "Nói về Tháng 12/2026", true));
    }

    #[test]
    fn chan_du_lieu_sai() {
        for f in [|p: &mut PhanThem| p.cho.w = f64::NAN, |p: &mut PhanThem| p.co = 500.0, |p: &mut PhanThem| p.mau = Some("red".into()), |p: &mut PhanThem| p.chu = "a".repeat(CHU_TOI_DA + 1)] {
            let mut n = co_phan();
            f(&mut n.slide[0].phan[0]);
            assert!(n.kiem().is_err());
        }
    }
}
