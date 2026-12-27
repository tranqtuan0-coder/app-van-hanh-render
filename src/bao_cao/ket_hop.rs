//! Nguồn bên ngoài, ghép nguồn, so sánh chéo của một báo cáo. Mỗi thứ là một bộ số nên slide dùng như bộ số của thẻ.

use serde::{Deserialize, Serialize};

use super::kieu::{Gop, Hien, KyBaoCao, LocDong, Slide, Tinh};

/// Số nguồn ngoài, số phần ghép, số phần so sánh của một báo cáo.
pub const TOI_DA: usize = 10;
/// Số nguồn trong một phần ghép.
pub const PHAN_TOI_DA: usize = 5;
/// Đầu mã của file Excel, CSV giữ cùng báo cáo; không có đầu này là ID Google Sheet.
pub const DAU_TEP: &str = "tep:";

pub const COT_LECH: &str = "Chênh lệch";
/// Chênh lệch không dấu, để xếp dòng lệch nhiều lên đầu
pub const COT_MUC_LECH: &str = "Mức lệch";
pub const COT_DOI_CHIEU: &str = "Đối chiếu";
pub const COT_NGUON: &str = "Nguồn số liệu";

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct NguonNgoai {
    pub id: u32,
    pub ten: String,
    /// ID Google Sheet, hoặc `tep:<mã>`
    pub link: String,
    /// Tên file, tên tab lúc chọn
    pub tep: String,
    pub tab: String,
    /// Cột ngày để lọc theo kỳ. `None` = cột ngày đầu tiên; rỗng = lấy mọi dòng, kỳ nào cũng như nhau
    pub cot_ngay: Option<String>,
}

impl NguonNgoai {
    pub fn khoa(&self) -> String {
        format!("ngoai.{}", self.id)
    }
    pub fn la_tep(&self) -> bool {
        self.link.starts_with(DAU_TEP)
    }
}

/// Một nguồn trong phần ghép.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Phan {
    pub bo: String,
    /// Cột dùng để ghép
    pub cot: String,
    /// Các cột lấy sang; rỗng = lấy hết
    pub lay: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Ghep {
    pub id: u32,
    pub ten: String,
    /// Nối tiếp các dòng; `false` = ghép theo cột chung
    pub noi: bool,
    pub phan: Vec<Phan>,
    /// Bỏ ra dòng không khớp
    pub bo_le: bool,
    /// Trùng mã: giữ từng dòng của nguồn đầu; `false` = cộng lại
    pub giu_trung: bool,
}

impl Ghep {
    pub fn khoa(&self) -> String {
        format!("ghep.{}", self.id)
    }
}

/// Một bên của so sánh chéo.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Ben {
    pub bo: String,
    /// Tên cột trong bảng so sánh
    pub ten: String,
    /// Cột số; rỗng = đếm dòng
    pub so: String,
    pub tinh: Tinh,
    pub loc: Option<LocDong>,
    pub don_vi: String,
    /// Cột mã, khi đối chiếu theo cột
    pub cot: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum KieuCheo {
    HaiBieuDo,
    TrungBinhNhom,
    ChenhLech,
    TyLe,
    DoiChieu,
}

pub const KIEU_CHEO: [(KieuCheo, &str); 5] = [
    (KieuCheo::HaiBieuDo, "Hai biểu đồ cùng trục"),
    (KieuCheo::ChenhLech, "Chênh lệch từng ngày"),
    (KieuCheo::TyLe, "Tỷ lệ A chia B"),
    (KieuCheo::TrungBinhNhom, "Trung bình theo nhóm"),
    (KieuCheo::DoiChieu, "Bảng đối chiếu lệch"),
];

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Cheo {
    pub id: u32,
    pub ten: String,
    pub a: Ben,
    pub b: Ben,
    /// Đối chiếu theo cột mã của hai bên; `false` = theo ngày
    pub theo_cot: bool,
    /// (thuộc bên A, tên cột): cột chia nhóm
    pub nhom: Option<(bool, String)>,
    pub hien: Vec<KieuCheo>,
}

impl Cheo {
    pub fn khoa(&self) -> String {
        format!("cheo.{}", self.id)
    }

    pub fn cot_khoa(&self) -> &str {
        if self.theo_cot { &self.a.cot } else { "Ngày" }
    }

    pub fn dung_duoc(&self, k: KieuCheo) -> bool {
        match k {
            KieuCheo::TrungBinhNhom => self.nhom.is_some(),
            KieuCheo::HaiBieuDo | KieuCheo::DoiChieu => true,
            KieuCheo::ChenhLech | KieuCheo::TyLe => !self.theo_cot,
        }
    }

    /// Tên cột trong bảng so sánh: cột khóa, A, B, nhóm. Trùng nhau thì thêm số.
    pub fn ten_cot(&self) -> [String; 4] {
        let nhom = self.nhom.as_ref().map(|n| n.1.clone()).unwrap_or_default();
        let mut v: Vec<String> = [self.cot_khoa().to_string(), self.a.ten.clone(), self.b.ten.clone(), nhom].into();
        let rieng = [COT_LECH, COT_MUC_LECH, COT_DOI_CHIEU];
        for i in 0..v.len() {
            let goc = v[i].clone();
            let mut n = 2;
            while v[..i].contains(&v[i]) || rieng.contains(&v[i].as_str()) {
                v[i] = format!("{goc} ({n})");
                n += 1;
            }
        }
        [v.remove(0), v.remove(0), v.remove(0), v.remove(0)]
    }

    /// Slide của các cách so sánh đã chọn.
    pub fn slide(&self, ky: KyBaoCao) -> Vec<Slide> {
        let [khoa, a, b, nhom] = self.ten_cot();
        let gop = if self.theo_cot { Gop::Cot(khoa.clone()) } else if ky.la_thang() { Gop::Ngay } else { Gop::Thang };
        let nen = |hien: Hien, ten: String| Slide { hien, tieu_de: ten.chars().take(120).collect(), bo: self.khoa(), gop: gop.clone(), tinh: Tinh::Tong, ..Default::default() };
        // Số trung bình của từng ngày, cộng lại cả tháng không có nghĩa
        let tinh = |x: &Ben| if x.tinh == Tinh::TrungBinh { Tinh::TrungBinh } else { Tinh::Tong };
        let dv = if self.a.don_vi == self.b.don_vi { self.a.don_vi.clone() } else { String::new() };
        KIEU_CHEO
            .iter()
            .filter(|k| self.hien.contains(&k.0) && self.dung_duoc(k.0))
            .map(|k| match k.0 {
                KieuCheo::HaiBieuDo => {
                    let hien = if self.theo_cot { Hien::ThanhNgang } else { Hien::Cot };
                    let con = |cot: &String, x: &Ben| Slide { so: cot.clone(), tinh: tinh(x), don_vi: x.don_vi.clone(), ..nen(hien, cot.clone()) };
                    Slide { con: vec![con(&a, &self.a), con(&b, &self.b)], bo: String::new(), ..nen(Hien::Nhieu, self.ten.clone()) }
                }
                KieuCheo::ChenhLech => Slide { so: COT_LECH.into(), don_vi: dv.clone(), ..nen(Hien::CotNhanXet, format!("Chênh lệch: {a} trừ {b}")) },
                KieuCheo::TyLe => Slide { so: a.clone(), chia: b.clone(), tinh: Tinh::TyLe, ..nen(Hien::CotNhanXet, format!("{a} chia {b}")) },
                KieuCheo::TrungBinhNhom => {
                    Slide { gop: Gop::Cot(nhom.clone()), so: a.clone(), tinh: Tinh::TrungBinh, don_vi: self.a.don_vi.clone(), ..nen(Hien::CotNhanXet, format!("{a} trung bình theo {}", nhom.to_lowercase())) }
                }
                KieuCheo::DoiChieu => Slide { cot: vec![khoa.clone(), a.clone(), b.clone(), COT_LECH.into(), COT_DOI_CHIEU.into()], xep: COT_MUC_LECH.into(), giam: true, ..nen(Hien::Bang, format!("Đối chiếu: {}", self.ten)) },
            })
            .collect()
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct KetHop {
    pub ngoai: Vec<NguonNgoai>,
    pub ghep: Vec<Ghep>,
    pub cheo: Vec<Cheo>,
}

/// Khóa của nguồn ngoài, phần ghép, phần so sánh (không phải bộ số của thẻ).
pub fn la_ket_hop(khoa: &str) -> bool {
    ["ngoai.", "ghep.", "cheo."].iter().any(|d| khoa.starts_with(d))
}

impl KetHop {
    pub fn trong(&self) -> bool {
        self.ngoai.is_empty() && self.ghep.is_empty() && self.cheo.is_empty()
    }

    pub fn id_moi(&self) -> u32 {
        self.ngoai.iter().map(|x| x.id).chain(self.ghep.iter().map(|x| x.id)).chain(self.cheo.iter().map(|x| x.id)).max().unwrap_or(0) + 1
    }

    pub fn ten(&self, khoa: &str) -> Option<&str> {
        let n = self.ngoai.iter().find(|x| x.khoa() == khoa).map(|x| x.ten.as_str());
        n.or_else(|| self.ghep.iter().find(|x| x.khoa() == khoa).map(|x| x.ten.as_str())).or_else(|| self.cheo.iter().find(|x| x.khoa() == khoa).map(|x| x.ten.as_str()))
    }

    /// Các bộ số một phần ghép, phần so sánh lấy trực tiếp.
    fn lay_tu(&self, khoa: &str) -> Vec<&str> {
        if let Some(g) = self.ghep.iter().find(|x| x.khoa() == khoa) {
            return g.phan.iter().map(|p| p.bo.as_str()).collect();
        }
        self.cheo.iter().find(|x| x.khoa() == khoa).map(|c| vec![c.a.bo.as_str(), c.b.bo.as_str()]).unwrap_or_default()
    }

    /// `khoa` và mọi bộ số nó cần.
    pub fn can(&self, khoa: &str) -> Vec<String> {
        let mut ra = vec![khoa.to_string()];
        let mut i = 0;
        while i < ra.len() {
            for b in self.lay_tu(&ra[i]).into_iter().map(String::from).collect::<Vec<_>>() {
                if !ra.contains(&b) {
                    ra.push(b);
                }
            }
            i += 1;
        }
        ra
    }

    /// Chỉ phần mà `cac` cần, để biết slide có phải tính lại không. Tên hiển thị không ảnh hưởng số.
    pub fn phan_cua<'a>(&self, cac: impl IntoIterator<Item = &'a str>) -> KetHop {
        let can: Vec<String> = cac.into_iter().filter(|k| la_ket_hop(k)).flat_map(|k| self.can(k)).collect();
        let mut k = KetHop {
            ngoai: self.ngoai.iter().filter(|x| can.contains(&x.khoa())).cloned().collect(),
            ghep: self.ghep.iter().filter(|x| can.contains(&x.khoa())).cloned().collect(),
            cheo: self.cheo.iter().filter(|x| can.contains(&x.khoa())).cloned().collect(),
        };
        k.ngoai.iter_mut().for_each(|x| x.tep.clear());
        k.cheo.iter_mut().for_each(|x| {
            x.ten.clear();
            x.hien.clear();
        });
        k
    }

    /// Thêm vào các bộ số được xem: nguồn ngoài ai xem được báo cáo cũng thấy; phần ghép, so sánh cần được xem mọi bộ số bên trong.
    /// Nguồn đã bỏ khỏi báo cáo thì không còn gì để che.
    pub fn them_duoc<'a>(&self, duoc: &mut Vec<String>, dang_dung: impl IntoIterator<Item = &'a str>) {
        let dung = dang_dung.into_iter().filter(|k| la_ket_hop(k));
        let moi: Vec<String> = dung.filter(|k| self.can(k).iter().all(|b| la_ket_hop(b) || duoc.contains(b))).map(String::from).collect();
        duoc.extend(moi);
    }

    pub fn kiem(&self) -> Result<(), String> {
        let dai = |s: &str, n: usize| s.chars().count() > n;
        let ten_sai = |t: &str| t.trim().is_empty() || dai(t, 80);
        if self.ngoai.len() > TOI_DA || self.ghep.len() > TOI_DA || self.cheo.len() > TOI_DA {
            return Err(format!("Mỗi báo cáo tối đa {TOI_DA} nguồn ngoài, {TOI_DA} phần ghép, {TOI_DA} phần so sánh."));
        }
        let mut ids: Vec<u32> = self.ngoai.iter().map(|x| x.id).chain(self.ghep.iter().map(|x| x.id)).chain(self.cheo.iter().map(|x| x.id)).collect();
        let n = ids.len();
        ids.sort_unstable();
        ids.dedup();
        if ids.len() != n {
            return Err("Danh sách nguồn bị trùng, tải lại trang rồi thử lại.".into());
        }
        if self.ngoai.iter().any(|x| ten_sai(&x.ten)) || self.ghep.iter().any(|x| ten_sai(&x.ten)) || self.cheo.iter().any(|x| ten_sai(&x.ten)) {
            return Err("Tên nguồn từ 1 đến 80 ký tự.".into());
        }
        if self.ngoai.iter().any(|x| x.link.len() > 120 || dai(&x.tab, 120) || dai(&x.tep, 200) || x.cot_ngay.as_ref().is_some_and(|c| dai(c, 200))) {
            return Err("Nguồn bên ngoài không hợp lệ.".into());
        }
        for g in &self.ghep {
            if !(2..=PHAN_TOI_DA).contains(&g.phan.len()) {
                return Err(format!("“{}” cần từ 2 đến {PHAN_TOI_DA} nguồn.", g.ten));
            }
            if g.phan.iter().any(|p| p.bo.is_empty() || p.bo.starts_with("ghep.") || p.bo.starts_with("cheo.") || p.lay.len() > 100 || dai(&p.cot, 200) || !g.noi && p.cot.is_empty()) {
                return Err(format!("“{}”: chọn nguồn và cột ghép cho từng nguồn.", g.ten));
            }
        }
        for c in &self.cheo {
            if [&c.a, &c.b].iter().any(|b| b.bo.is_empty() || b.bo.starts_with("cheo.") || ten_sai(&b.ten) || c.theo_cot && b.cot.is_empty()) {
                return Err(format!("“{}”: chọn đủ nguồn, tên số liệu và cột đối chiếu của hai bên.", c.ten));
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mau() -> KetHop {
        let ben = |bo: &str| Ben { bo: bo.into(), ten: "Số".into(), so: "Tổng".into(), tinh: Tinh::Tong, ..Default::default() };
        KetHop {
            ngoai: vec![NguonNgoai { id: 1, ten: "Khách".into(), link: "abc".into(), ..Default::default() }],
            ghep: vec![Ghep { id: 2, ten: "Điện và khách".into(), phan: vec![Phan { bo: "nangluong.dien".into(), cot: "Ngày".into(), lay: vec![] }, Phan { bo: "ngoai.1".into(), cot: "Ngày".into(), lay: vec![] }], ..Default::default() }],
            cheo: vec![Cheo { id: 3, ten: "So".into(), a: ben("ghep.2"), b: ben("ngoai.1"), hien: KIEU_CHEO.map(|k| k.0).to_vec(), ..Default::default() }],
        }
    }

    #[test]
    fn quyen_va_phan_can_di_theo_nguon_ben_trong() {
        let k = mau();
        assert!(k.kiem().is_ok());
        assert_eq!(k.can("cheo.3"), ["cheo.3", "ghep.2", "ngoai.1", "nangluong.dien"]);
        let duoc = |co: &[&str]| {
            let mut v: Vec<String> = co.iter().map(|c| c.to_string()).collect();
            k.them_duoc(&mut v, ["cheo.3", "ngoai.1", "nuoc", "ghep.9"]);
            v
        };
        assert_eq!(duoc(&[]), ["ngoai.1", "ghep.9"], "không được xem Điện thì không thấy phần so sánh có Điện");
        assert!(duoc(&["nangluong.dien"]).contains(&"cheo.3".to_string()));
        assert_eq!((k.phan_cua(["ngoai.1"]).ngoai.len(), k.phan_cua(["ngoai.1"]).ghep.len(), k.phan_cua(["nangluong.dien"])), (1, 0, KetHop::default()));
    }

    #[test]
    fn slide_so_sanh() {
        let mut c = mau().cheo.remove(0);
        assert_eq!(c.ten_cot(), ["Ngày", "Số", "Số (2)", ""]);
        let ky = KyBaoCao::tu_ma("t12", 2026).unwrap();
        let s = c.slide(ky);
        assert_eq!(s.iter().map(|s| s.hien).collect::<Vec<_>>(), [Hien::Nhieu, Hien::CotNhanXet, Hien::CotNhanXet, Hien::Bang], "chưa chọn nhóm thì chưa có trung bình theo nhóm");
        assert_eq!((s[0].con[1].so.as_str(), s[2].chia.as_str()), ("Số (2)", "Số (2)"));
        c.theo_cot = true;
        (c.a.cot, c.b.cot) = ("Mã".into(), "ID".into());
        assert_eq!(c.slide(ky).len(), 2);
    }
}
