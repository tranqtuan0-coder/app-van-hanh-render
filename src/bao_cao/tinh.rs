//! Tính số của từng slide từ bảng số liệu của các thẻ. Hàm thuần, không đọc database.
//! Nhận xét chỉ là phép tính trên số liệu, không nêu nguyên nhân.

use std::collections::HashMap;

use super::diem::dat_diem;
use super::kieu::*;
use super::so::{viet, viet_gon};
use crate::components::ui::day::{days_in_month, parse_dmy, Day};

/// Bảng số liệu của một bộ số trong kỳ.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Bang {
    pub cot: Vec<(String, LoaiCot)>,
    pub dong: Vec<Vec<String>>,
}

/// "1234,5" · "1.234.567" · "1.234,5" · "12.5" · "-3"
pub fn doc_so(s: &str) -> Option<f64> {
    let s = s.trim();
    if s.is_empty() || !s.bytes().all(|b| b.is_ascii_digit() || matches!(b, b'.' | b',' | b'-')) || !s.bytes().any(|b| b.is_ascii_digit()) {
        return None;
    }
    let nghin = |dau: char| {
        let p: Vec<&str> = s.trim_start_matches('-').split(dau).collect();
        p.len() > 1 && !p[0].is_empty() && p[0].len() <= 3 && p[1..].iter().all(|x| x.len() == 3)
    };
    let chuan = match (s.contains('.'), s.contains(',')) {
        (true, true) if s.rfind('.') < s.rfind(',') => s.replace('.', "").replace(',', "."),
        (true, true) => s.replace(',', ""),
        (false, true) => s.replace(',', "."),
        (true, false) if nghin('.') => s.replace('.', ""),
        _ => s.to_string(),
    };
    chuan.parse().ok()
}

/// "14/12/2026", "14/12/2026 09:10"
pub fn doc_ngay(s: &str) -> Option<Day> {
    parse_dmy(s.split_whitespace().next()?)
}

/// Loại của từng cột: `so` là các cột bảng nguồn đã khai là số; còn lại xem giá trị.
pub fn nhan_cot(ten: Vec<String>, dong: Vec<Vec<String>>, so: &[usize]) -> Bang {
    let loai = |i: usize| {
        if so.contains(&i) {
            return LoaiCot::So;
        }
        let gt: Vec<&str> = dong.iter().filter_map(|d| d.get(i)).map(|s| s.trim()).filter(|s| !s.is_empty()).take(500).collect();
        let du = |f: fn(&str) -> bool| !gt.is_empty() && gt.iter().filter(|g| f(g)).count() * 10 >= gt.len() * 9;
        if du(|g| doc_ngay(g).is_some()) {
            LoaiCot::Ngay
        } else if du(|g| doc_so(g).is_some() && !(g.len() > 1 && g.starts_with('0') && g.bytes().all(|b| b.is_ascii_digit()))) {
            LoaiCot::So
        } else {
            LoaiCot::Chu
        }
    };
    let cot = ten.into_iter().enumerate().map(|(i, t)| (t, loai(i))).collect();
    Bang { cot, dong }
}

impl Bang {
    pub fn vi_tri(&self, ten: &str) -> Option<usize> {
        self.cot.iter().position(|c| c.0 == ten)
    }
    pub fn cot_ngay(&self) -> Option<usize> {
        self.cot.iter().position(|c| c.1 == LoaiCot::Ngay)
    }
    pub(super) fn loc<'a>(&'a self, l: &Option<LocDong>) -> Vec<&'a Vec<String>> {
        let Some((i, l)) = l.as_ref().and_then(|l| Some((self.vi_tri(&l.cot)?, l))) else { return self.dong.iter().collect() };
        self.dong.iter().filter(|d| d.get(i).is_some_and(|v| l.gia_tri.iter().any(|g| g == v.trim()))).collect()
    }
}

fn phan_tram(moi: f64, cu: f64) -> Option<String> {
    (cu.abs() > f64::EPSILON).then(|| {
        let p = (moi / cu - 1.0) * 100.0;
        format!("{}{}%", if p > 0.0 { "+" } else { "" }, viet(p, 1))
    })
}

#[derive(Default, Clone, Copy)]
struct Don {
    tong: f64,
    chia: f64,
    so_dong: usize,
    co_so: usize,
}

impl Don {
    /// `v` = (số, số chia); chia cho cột khác thì chỉ tính dòng có cả hai.
    fn them(&mut self, v: Option<(f64, f64)>) {
        self.so_dong += 1;
        if let Some((v, c)) = v {
            self.chia += c;
            self.tong += v;
            self.co_so += 1;
        }
    }
    fn ra(&self, t: Tinh) -> Option<f64> {
        match t {
            Tinh::Dem => (self.so_dong > 0).then_some(self.so_dong as f64),
            Tinh::Tong => (self.co_so > 0).then_some(self.tong),
            Tinh::TrungBinh => (self.co_so > 0).then(|| self.tong / self.co_so as f64),
            Tinh::TyLe => (self.chia.abs() > f64::EPSILON).then(|| self.tong / self.chia),
        }
    }
}

/// Đọc (số, số chia) của một dòng.
fn doc_dong<'a>(b: &'a Bang, so: &str, chia: &str, tinh: Tinh) -> impl Fn(&[String]) -> Option<(f64, f64)> + 'a {
    let (i, j) = (b.vi_tri(so), b.vi_tri(chia));
    move |r| {
        let v = doc_so(r.get(i?)?)?;
        if tinh == Tinh::TyLe { Some((v, doc_so(r.get(j?)?)?)) } else { Some((v, 0.0)) }
    }
}

/// Một con số của cả kỳ. Đếm mà không có dòng nào là 0; cộng, trung bình mà không có số là `None`.
fn ca_ky(b: &Bang, so: &str, chia: &str, tinh: Tinh, loc: &Option<LocDong>) -> Option<f64> {
    let gt = doc_dong(b, so, chia, tinh);
    let mut d = Don::default();
    for r in b.loc(loc) {
        d.them(gt(r));
    }
    if tinh == Tinh::Dem { Some(d.so_dong as f64) } else { d.ra(tinh) }
}

/// Giá trị theo từng nhãn của một kỳ.
fn gop_ky(b: &Bang, s: &Slide, ky: KyBaoCao) -> Vec<(String, Option<f64>)> {
    let tinh = if s.so.is_empty() { Tinh::Dem } else { s.tinh };
    let gt = doc_dong(b, &s.so, &s.chia, tinh);
    let dong = b.loc(&s.loc);
    match &s.gop {
        Gop::Cot(c) => {
            let Some(i) = b.vi_tri(c) else { return Vec::new() };
            let mut thu_tu: Vec<String> = Vec::new();
            let mut m: HashMap<String, Don> = HashMap::new();
            for r in dong {
                let k = r.get(i).map(|v| v.trim()).filter(|v| !v.is_empty()).unwrap_or("Chưa ghi").to_string();
                if !m.contains_key(&k) {
                    thu_tu.push(k.clone());
                }
                m.entry(k).or_default().them(gt(r));
            }
            thu_tu.into_iter().map(|k| { let v = m[&k].ra(tinh); (k, v) }).collect()
        }
        gop => {
            let Some(i) = b.cot_ngay() else { return Vec::new() };
            let theo_ngay = *gop == Gop::Ngay;
            let nhan: Vec<(u32, u32, String)> = if theo_ngay {
                ky.thang().flat_map(|m| (1..=days_in_month(ky.nam, m)).map(move |d| (m, d, if ky.la_thang() { d.to_string() } else { format!("{d}/{m}") }))).collect()
            } else {
                ky.thang().map(|m| (m, 0, format!("Tháng {m}"))).collect()
            };
            let mut m: HashMap<(u32, u32), Don> = HashMap::new();
            for r in dong {
                if let Some(d) = r.get(i).and_then(|v| doc_ngay(v)).filter(|d| d.year == ky.nam && ky.thang().contains(&d.month)) {
                    m.entry((d.month, if theo_ngay { d.day } else { 0 })).or_default().them(gt(r));
                }
            }
            nhan.into_iter().map(|(a, b, t)| (t, m.get(&(a, b)).and_then(|d| d.ra(tinh)))).collect()
        }
    }
}

/// Số mục tối đa của biểu đồ tròn, thanh ngang; còn lại gộp vào "Khác".
fn muc_toi_da(h: Hien) -> usize {
    match h {
        Hien::Tron => 5,
        Hien::ThanhNgang | Hien::BangBieuDo => 8,
        _ => 12,
    }
}

fn kem_don_vi(v: f64, dv: &str) -> String {
    if dv.is_empty() { viet_gon(v) } else { format!("{} {dv}", viet_gon(v)) }
}

/// Tính cả báo cáo. Nhận xét của slide Ô số lấy từ các slide còn lại.
pub fn tinh_het<'a>(n: &NoiDung, bang: &dyn Fn(&str) -> Option<&'a Bang>, bang_cu: &dyn Fn(&str) -> Option<&'a Bang>) -> Vec<KetQua> {
    let ky_cu = n.ky.so_voi(n.so_voi);
    let mut kq: Vec<KetQua> = n.slide.iter().map(|s| tinh_slide(s, bang, bang_cu, n.ky, ky_cu)).collect();
    dat_diem(n, &mut kq);
    kq
}

/// Tính một slide. `cu` = cùng bộ số ở kỳ so sánh.
pub fn tinh_slide<'a>(s: &Slide, bang: &dyn Fn(&str) -> Option<&'a Bang>, bang_cu: &dyn Fn(&str) -> Option<&'a Bang>, ky: KyBaoCao, ky_cu: Option<KyBaoCao>) -> KetQua {
    let phan = s.phan_so_lieu().map(|c| tinh_slide(c, bang, bang_cu, ky, ky_cu)).collect();
    KetQua { phan, ..tinh_chinh(s, bang, bang_cu, ky, ky_cu) }
}

fn tinh_chinh<'a>(s: &Slide, bang: &dyn Fn(&str) -> Option<&'a Bang>, bang_cu: &dyn Fn(&str) -> Option<&'a Bang>, ky: KyBaoCao, ky_cu: Option<KyBaoCao>) -> KetQua {
    let trong = |t: &str| KetQua { trong: t.into(), ..Default::default() };
    match s.hien {
        Hien::Bia | Hien::Trong | Hien::TruocSau | Hien::KeHoach => KetQua::default(),
        Hien::OSo => {
            if s.o.is_empty() {
                return trong("Chưa chọn ô số nào");
            }
            KetQua { o: s.o.iter().map(|o| mot_o(o, bang, bang_cu, ky_cu)).collect(), ..Default::default() }
        }
        Hien::Nhieu => {
            if s.con.is_empty() {
                return trong("Chưa chọn biểu đồ nào");
            }
            KetQua { o: s.o.iter().map(|o| mot_o(o, bang, bang_cu, ky_cu)).collect(), con: s.con.iter().map(|c| tinh_slide(c, bang, bang_cu, ky, ky_cu)).collect(), ..Default::default() }
        }
        Hien::Bang => match bang(&s.bo) {
            Some(b) => bang_liet_ke(s, b),
            None => trong("Chưa đọc được số liệu"),
        },
        _ => match bang(&s.bo) {
            Some(b) => bieu_do(s, b, bang_cu(&s.bo), ky, ky_cu),
            None => trong("Chưa đọc được số liệu"),
        },
    }
}

fn mot_o<'a>(o: &OChon, bang: &dyn Fn(&str) -> Option<&'a Bang>, bang_cu: &dyn Fn(&str) -> Option<&'a Bang>, ky_cu: Option<KyBaoCao>) -> OKetQua {
    let tinh = if o.so.is_empty() { Tinh::Dem } else { o.tinh };
    let moi = bang(&o.bo).and_then(|b| ca_ky(b, &o.so, &o.chia, tinh, &o.loc));
    // Kỳ so sánh không có dòng nào thì coi như chưa có số liệu, không ghi tăng giảm
    let cu = bang_cu(&o.bo).filter(|b| !b.dong.is_empty()).and_then(|b| ca_ky(b, &o.so, &o.chia, tinh, &o.loc));
    let phu = match (moi, cu, ky_cu) {
        (Some(m), Some(c), Some(k)) => phan_tram(m, c).map(|p| format!("{p} so với {}", k.ten())).unwrap_or_default(),
        _ => String::new(),
    };
    OKetQua { ten: o.ten.clone(), so: moi.map_or("–".into(), |v| kem_don_vi(v, &o.don_vi)), phu }
}

fn bang_liet_ke(s: &Slide, b: &Bang) -> KetQua {
    let mut dong = b.loc(&s.loc);
    if dong.is_empty() {
        return KetQua { trong: "Kỳ này không có dòng nào".into(), ..Default::default() };
    }
    let chon: Vec<usize> = s.cot.iter().filter_map(|c| b.vi_tri(c)).collect();
    let chon = if chon.is_empty() { (0..b.cot.len().min(5)).collect() } else { chon };
    if let Some(i) = b.vi_tri(&s.xep) {
        let o = |r: &Vec<String>| r.get(i).cloned().unwrap_or_default();
        let ngay = |v: &str| doc_ngay(v).map(|d| (d.year, d.month, d.day));
        dong.sort_by(|x, y| {
            let (x, y) = (o(x), o(y));
            let t = match b.cot[i].1 {
                LoaiCot::So => doc_so(&x).unwrap_or(f64::MIN).total_cmp(&doc_so(&y).unwrap_or(f64::MIN)),
                LoaiCot::Ngay => ngay(&x).cmp(&ngay(&y)),
                LoaiCot::Chu => x.to_lowercase().cmp(&y.to_lowercase()),
            };
            if s.giam { t.reverse() } else { t }
        });
    }
    let tong_dong = dong.len();
    let mut nhan_xet = vec![format!("{} dòng", viet(tong_dong as f64, 0))];
    if let Some((i, r)) = b.vi_tri(&s.xep).filter(|i| b.cot[*i].1 == LoaiCot::So && s.giam).zip(dong.first()) {
        if let (Some(v), Some(ten)) = (r.get(i).and_then(|v| doc_so(v)), chon.iter().find(|c| b.cot[**c].1 == LoaiCot::Chu && b.cot[**c].0.to_lowercase().contains("tên")).or(chon.first()).and_then(|c| r.get(*c))) {
            nhan_xet.push(format!("{} cao nhất {}: {ten}", b.cot[i].0, kem_don_vi(v, &s.don_vi)));
        }
    }
    let so = |i: usize, v: &str| if b.cot[i].1 == LoaiCot::So { doc_so(v).map(|x| viet(x, 2)).unwrap_or_default() } else { v.trim().to_string() };
    KetQua {
        dau: chon.iter().map(|i| (b.cot[*i].0.clone(), b.cot[*i].1 == LoaiCot::So)).collect(),
        dong: dong.iter().take(40).map(|r| chon.iter().map(|i| so(*i, r.get(*i).map_or("", |v| v))).collect()).collect(),
        tong_dong,
        nhan_xet,
        don_vi: s.don_vi.clone(),
        ..Default::default()
    }
}

fn bieu_do(s: &Slide, b: &Bang, cu: Option<&Bang>, ky: KyBaoCao, ky_cu: Option<KyBaoCao>) -> KetQua {
    let theo_cot = matches!(s.gop, Gop::Cot(_));
    if !theo_cot && b.cot_ngay().is_none() && !b.dong.is_empty() {
        return KetQua { trong: "Bộ số này không có cột ngày, chọn gộp theo một cột".into(), ..Default::default() };
    }
    let mut moi = gop_ky(b, s, ky);
    let can_so = s.so_sanh && !matches!(s.hien, Hien::Tron);
    let mut truoc = match (can_so, cu, ky_cu) {
        (true, Some(c), Some(k)) if !c.dong.is_empty() => Some(gop_ky(c, s, k)),
        _ => None,
    };
    let tinh = if s.so.is_empty() { Tinh::Dem } else { s.tinh };
    if tinh == Tinh::TyLe && b.vi_tri(&s.chia).is_none() {
        return KetQua { trong: "Chọn cột để chia".into(), ..Default::default() };
    }
    if moi.iter().all(|m| m.1.is_none()) {
        return KetQua { trong: "Kỳ này chưa có số liệu".into(), ..Default::default() };
    }
    // Mục gộp "Khác" đứng cuối, không tính là mục nhiều nhất
    let mut so_rieng = moi.len();
    if theo_cot {
        moi.sort_by(|a, b| b.1.unwrap_or(f64::MIN).total_cmp(&a.1.unwrap_or(f64::MIN)));
        let n = muc_toi_da(s.hien);
        let khac: Vec<String> = if moi.len() > n { moi.split_off(n - 1).into_iter().map(|m| m.0).collect() } else { Vec::new() };
        // Gộp "Khác" tính lại từ các dòng gốc: trung bình của các trung bình là số sai
        let gom = |b: &Bang| {
            let Gop::Cot(c) = &s.gop else { return None };
            let (i, gt) = (b.vi_tri(c)?, doc_dong(b, &s.so, &s.chia, tinh));
            let mut d = Don::default();
            for r in b.loc(&s.loc) {
                let k = r.get(i).map(|v| v.trim()).filter(|v| !v.is_empty()).unwrap_or("Chưa ghi");
                if khac.iter().any(|x| x == k) {
                    d.them(gt(r));
                }
            }
            d.ra(tinh)
        };
        if let Some(t) = truoc.take() {
            let mut m: HashMap<String, Option<f64>> = t.into_iter().collect();
            let mut ra: Vec<(String, Option<f64>)> = moi.iter().map(|x| (x.0.clone(), m.remove(&x.0).flatten())).collect();
            if !khac.is_empty() {
                ra.push(("Khác".into(), cu.and_then(gom)));
            }
            truoc = Some(ra);
        }
        if !khac.is_empty() {
            so_rieng = moi.len();
            moi.push((format!("Khác ({} mục)", khac.len()), gom(b)));
        }
    }
    let gt: Vec<f64> = moi.iter().filter_map(|m| m.1).collect();
    let (tong, tb) = (gt.iter().sum::<f64>(), gt.iter().sum::<f64>() / gt.len() as f64);
    let (ca, ca_cu) = (ca_ky(b, &s.so, &s.chia, tinh, &s.loc), truoc.is_some().then(|| cu.and_then(|c| ca_ky(c, &s.so, &s.chia, tinh, &s.loc))).flatten());
    // Thứ tự nhãn của kỳ trước ứng với kỳ này: ngày thứ mấy, tháng thứ mấy; kỳ trước dài hơn thì phần dư bỏ khỏi biểu đồ
    let truoc_so: Option<Vec<Option<f64>>> = truoc.map(|t| {
        let mut v: Vec<Option<f64>> = t.into_iter().map(|x| x.1).collect();
        v.resize(moi.len(), None);
        v
    });

    let dv = s.don_vi.as_str();
    let mut nx = Vec::new();
    let ten_ky = |v: Option<f64>| v.map(|v| kem_don_vi(v, dv)).unwrap_or_default();
    let dau_cau = match tinh {
        Tinh::Dem => format!("Tổng {} {}", viet(tong, 0), if dv.is_empty() { "dòng" } else { dv }),
        Tinh::Tong => format!("Tổng {}", ten_ky(ca)),
        Tinh::TrungBinh => format!("Trung bình cả kỳ {}", ten_ky(ca)),
        Tinh::TyLe => format!("Cả kỳ {}", ten_ky(ca)),
    };
    let so_sanh = ca.zip(ca_cu).zip(ky_cu).and_then(|((m, c), k)| phan_tram(m, c).map(|p| format!(", {p} so với {}", k.ten()))).unwrap_or_default();
    nx.push(format!("{dau_cau}{so_sanh}"));
    let max = moi.iter().take(so_rieng).filter_map(|m| m.1.map(|v| (m.0.clone(), v))).fold(None::<(String, f64)>, |a, x| if a.as_ref().map_or(true, |a| x.1 > a.1) { Some(x) } else { a });
    // Số âm (chênh lệch): tỷ phần, "gấp mấy lần" không có nghĩa, thêm mức thấp nhất
    let am = gt.iter().any(|v| *v < 0.0);
    let min = moi.iter().take(so_rieng).filter_map(|m| m.1.map(|v| (m.0.clone(), v))).fold(None::<(String, f64)>, |a, x| if a.as_ref().map_or(true, |a| x.1 < a.1) { Some(x) } else { a }).filter(|_| am);
    let mut trung_binh = None;
    if theo_cot {
        if let Some((ten, v)) = max {
            let phan = if tinh.cong_duoc() && tong > 0.0 && !am { format!(", chiếm {}%", viet(v / tong * 100.0, 0)) } else { String::new() };
            nx.push(format!("Nhiều nhất: {ten} ({}{phan})", kem_don_vi(v, dv)));
        }
    } else {
        let (moi_ten, dem_ten) = if s.gop == Gop::Ngay { ("ngày", "ngày") } else { ("tháng", "tháng") };
        let ten_moc = |ten: String| if s.gop == Gop::Ngay { format!("ngày {ten}") } else { ten.to_lowercase() };
        if gt.len() > 1 {
            trung_binh = Some(tb);
            nx.push(format!("Trung bình {} mỗi {moi_ten} (tính trên {} {dem_ten} có số liệu)", kem_don_vi(tb, dv), gt.len()));
            if let Some((ten, v)) = max {
                let ten = ten_moc(ten);
                let gap = if tb > 0.0 && !am { format!(", gấp {} lần trung bình", viet(v / tb, 1)) } else { String::new() };
                nx.push(format!("Cao nhất {ten}: {}{gap}", kem_don_vi(v, dv)));
            }
            if let Some((ten, v)) = min {
                nx.push(format!("Thấp nhất {}: {}", ten_moc(ten), kem_don_vi(v, dv)));
            }
            if s.ba_muc {
                let cao = gt.iter().filter(|v| **v >= tb * 1.5).count();
                nx.push(if cao > 0 { format!("{cao} {dem_ten} từ 1,5 lần trung bình trở lên") } else { format!("Không có {dem_ten} nào từ 1,5 lần trung bình trở lên") });
            }
        }
    }

    let nhan: Vec<String> = moi.iter().map(|m| m.0.clone()).collect();
    let moi_so: Vec<Option<f64>> = moi.iter().map(|m| m.1).collect();
    let mut kq = KetQua { nhan, don_vi: s.don_vi.clone(), trung_binh, nhan_xet: nx, ..Default::default() };
    if s.hien == Hien::BangBieuDo {
        let ten_cot = match &s.gop { Gop::Cot(c) => c.clone(), Gop::Ngay => "Ngày".into(), Gop::Thang => "Tháng".into() };
        kq.dau = vec![(ten_cot, false), (ky.ten(), true)];
        if let (Some(_), Some(k)) = (&truoc_so, ky_cu) {
            kq.dau.extend([(k.ten(), true), ("Chênh lệch".into(), true)]);
        }
        let hang = |ten: String, m: Option<f64>, c: Option<f64>| {
            let mut r = vec![ten, m.map(viet_gon).unwrap_or_default()];
            if truoc_so.is_some() {
                r.extend([c.map(viet_gon).unwrap_or_default(), m.zip(c).and_then(|(m, c)| phan_tram(m, c)).unwrap_or_default()]);
            }
            r
        };
        kq.dong = kq.nhan.iter().enumerate().map(|(i, t)| hang(t.clone(), moi_so[i], truoc_so.as_ref().and_then(|t| t[i]))).collect();
        kq.dong.push(hang(if tinh.cong_duoc() { "Tổng" } else { "Cả kỳ" }.into(), ca, ca_cu));
        kq.tong_dong = kq.dong.len();
    }
    if let (Some(so), Some(k)) = (truoc_so, ky_cu) {
        kq.chuoi.push(Chuoi { ten: k.ten(), so });
    }
    // Kỳ này đứng cuối để nằm cạnh kỳ trước theo thứ tự thời gian
    kq.chuoi.push(Chuoi { ten: ky.ten(), so: moi_so });
    kq
}

#[cfg(test)]
mod tests {
    use super::*;

    fn b(cot: &[&str], dong: &[&[&str]]) -> Bang {
        nhan_cot(cot.iter().map(|c| c.to_string()).collect(), dong.iter().map(|d| d.iter().map(|c| c.to_string()).collect()).collect(), &[])
    }
    fn ky(ma: &str) -> KyBaoCao {
        KyBaoCao::tu_ma(ma, 2026).unwrap()
    }

    #[test]
    fn doc_so_va_viet_so() {
        for (s, v) in [("1234,5", 1234.5), ("1.234.567", 1234567.0), ("1.234,5", 1234.5), ("12.5", 12.5), ("-3", -3.0), ("1,234.5", 1234.5), ("0", 0.0)] {
            assert_eq!(doc_so(s), Some(v), "{s}");
        }
        for s in ["", "-", "12 kg", "TB-01", "abc"] {
            assert_eq!(doc_so(s), None, "{s}");
        }
        assert_eq!((viet(1234.56, 1), viet(-0.5, 1), viet(1000.0, 2)), ("1.234,6".into(), "-0,5".into(), "1.000".into()));
    }

    #[test]
    fn nhan_loai_cot() {
        let t = b(&["Ngày", "Mã", "SL", "Tên"], &[&["14/12/2026 09:10", "001", "3", "A"], &["15/12/2026", "002", "1.200", "B"]]);
        assert_eq!(t.cot.iter().map(|c| c.1).collect::<Vec<_>>(), [LoaiCot::Ngay, LoaiCot::Chu, LoaiCot::So, LoaiCot::Chu]);
    }

    #[test]
    fn theo_ngay_co_ky_truoc() {
        let m = b(&["Ngày", "Tổng"], &[&["01/12/2026", "100"], &["02/12/2026", "300"], &["03/12/2026", ""], &["04/11/2026", "999"]]);
        let c = b(&["Ngày", "Tổng"], &[&["01/11/2026", "200"], &["02/11/2026", "120"]]);
        let s = Slide { hien: Hien::CotNhanXet, bo: "x".into(), so: "Tổng".into(), tinh: Tinh::Tong, don_vi: "Kw".into(), so_sanh: true, ba_muc: true, ..Default::default() };
        let k = tinh_slide(&s, &|_| Some(&m), &|_| Some(&c), ky("t12"), Some(ky("t11")));
        assert_eq!((k.nhan.len(), k.chuoi.len(), k.trung_binh), (31, 2, Some(200.0)));
        assert_eq!((k.chuoi[1].so[0], k.chuoi[1].so[1], k.chuoi[1].so[2], k.chuoi[0].so.len()), (Some(100.0), Some(300.0), None, 31));
        assert_eq!(k.nhan_xet[1], "Trung bình 200 Kw mỗi ngày (tính trên 2 ngày có số liệu)");
        assert_eq!(k.nhan_xet[2], "Cao nhất ngày 2: 300 Kw, gấp 1,5 lần trung bình");
        assert_eq!(k.nhan_xet[3], "1 ngày từ 1,5 lần trung bình trở lên");
    }

    #[test]
    fn theo_nhom_gop_khac_dung_tong() {
        let d: Vec<Vec<String>> = (0..9).flat_map(|i| (0..=i).map(move |_| vec![format!("Nhóm {i}")])).collect();
        let t = nhan_cot(vec!["Nhóm".into()], d, &[]);
        let s = Slide { hien: Hien::Tron, bo: "x".into(), gop: Gop::Cot("Nhóm".into()), don_vi: "phiếu".into(), ..Default::default() };
        let k = tinh_slide(&s, &|_| Some(&t), &|_| None, ky("t12"), None);
        assert_eq!((k.nhan[0].as_str(), k.nhan[4].as_str(), k.chuoi[0].so[4]), ("Nhóm 8", "Khác (5 mục)", Some(15.0)));
        assert_eq!(k.nhan_xet, ["Tổng 45 phiếu", "Nhiều nhất: Nhóm 8 (9 phiếu, chiếm 20%)"]);
    }

    #[test]
    fn bang_va_bieu_do_co_dong_tong() {
        let m = b(&["Ngày", "Tổng"], &[&["01/10/2026", "110"], &["02/11/2026", "200"]]);
        let c = b(&["Ngày", "Tổng"], &[&["01/07/2026", "100"], &["02/08/2026", "200"]]);
        let s = Slide { hien: Hien::BangBieuDo, bo: "x".into(), gop: Gop::Thang, so: "Tổng".into(), tinh: Tinh::Tong, so_sanh: true, ..Default::default() };
        let k = tinh_slide(&s, &|_| Some(&m), &|_| Some(&c), ky("q4"), Some(ky("q3")));
        assert_eq!(k.dong[0], ["Tháng 10", "110", "100", "+10%"]);
        assert_eq!(k.dong[2], ["Tháng 12", "", "", ""]);
        assert_eq!(k.dong[3], ["Tổng", "310", "300", "+3,3%"]);
    }

    #[test]
    fn bang_xep_so_va_loc() {
        let t = b(&["Tên thiết bị", "Tình trạng", "Trễ (ngày)"], &[&["A", "Trễ hạn", "3"], &["B", "Hoàn thành", ""], &["C", "Trễ hạn", "12"]]);
        let s = Slide { hien: Hien::Bang, bo: "x".into(), xep: "Trễ (ngày)".into(), giam: true, don_vi: "ngày".into(), loc: Some(LocDong { cot: "Tình trạng".into(), gia_tri: vec!["Trễ hạn".into()] }), ..Default::default() };
        let k = tinh_slide(&s, &|_| Some(&t), &|_| None, ky("t12"), None);
        assert_eq!((k.tong_dong, k.dong[0][0].as_str()), (2, "C"));
        assert_eq!(k.nhan_xet[1], "Trễ (ngày) cao nhất 12 ngày: C");
    }

    #[test]
    fn o_so_va_khong_co_so_lieu() {
        let m = b(&["Ngày", "Tổng"], &[&["01/12/2026", "150"]]);
        let c = b(&["Ngày", "Tổng"], &[&["01/11/2026", "100"]]);
        let s = Slide { hien: Hien::OSo, o: vec![OChon { ten: "Điện".into(), bo: "a".into(), so: "Tổng".into(), tinh: Tinh::Tong, don_vi: "Kw".into(), ..Default::default() }, OChon { ten: "Nước".into(), bo: "b".into(), so: "Tổng".into(), tinh: Tinh::Tong, ..Default::default() }], ..Default::default() };
        let k = tinh_slide(&s, &|k| (k == "a").then_some(&m), &|k| (k == "a").then_some(&c), ky("t12"), Some(ky("t11")));
        assert_eq!((k.o[0].so.as_str(), k.o[0].phu.as_str(), k.o[1].so.as_str()), ("150 Kw", "+50% so với Tháng 11/2026", "–"));
        let s = Slide { hien: Hien::Cot, bo: "a".into(), ..Default::default() };
        let trong = Bang::default();
        assert!(!tinh_slide(&s, &|_| Some(&trong), &|_| None, ky("t12"), None).trong.is_empty());
    }
}
