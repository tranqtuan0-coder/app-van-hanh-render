//! Xếp hình một slide từ số đã tính, kiểu và bảng màu.

pub mod hinh;
pub mod kieu_slide;
mod nhieu;
mod o_so;
mod phan;
pub mod svg;

use super::kieu::*;
use hinh::*;
pub use phan::dat;
use kieu_slide::{kieu, Kieu};

/// Tên slide khi người dùng chưa đặt.
pub fn tieu_de(s: &Slide) -> &str {
    if s.tieu_de.trim().is_empty() { "Chưa đặt tên slide" } else { s.tieu_de.trim() }
}

struct But<'a> {
    ki: &'a Kieu,
    hinh: Vec<Hinh>,
}

impl But<'_> {
    fn chu(&mut self, o: Khung, chu: impl Into<String>, co: f64, dam: bool, mau: &str, can: Can) {
        self.hinh.push(Hinh::Chu(Chu { o, doan: vec![Doan { chu: chu.into(), co, dam, mau: mau.into(), cham: false }], can, doc: Doc::Giua, vai: VaiTro::Thuong }));
    }
    fn hop(&mut self, o: Khung) {
        self.hinh.push(Hinh::O { o, nen: Some(Nen::Mau(self.ki.the_nen.clone())), vien: self.ki.the_vien.clone().map(|v| (v, if self.ki.net { 1.5 } else { 1.0 })), bo: self.ki.bo, bong: self.ki.bong });
    }
    fn hop_mau(&mut self, o: Khung, mau: &str) {
        let vien = self.ki.the_vien.clone().filter(|_| self.ki.net).map(|v| (v, 1.5));
        self.hinh.push(Hinh::O { o, nen: Some(Nen::Mau(mau.into())), vien, bo: self.ki.bo, bong: false });
    }
}

/// Kiểu, bảng màu và màu chỉnh riêng của một slide.
pub fn kieu_cua(n: &NoiDung, s: &Slide) -> Kieu {
    let mut ki = kieu(n.kieu_cua(s), n.mau_cua(s));
    if s.mau_rieng != MauRieng::default() {
        kieu_slide::chinh_mau(&mut ki, &s.mau_rieng);
    }
    ki
}

/// Vùng nội dung của slide: chỗ của các phần tự thêm tính theo vùng này.
pub fn vung(n: &NoiDung, s: &Slide) -> Khung {
    if s.hien == Hien::Bia { k(0.6, 0.5, 12.13, 6.5) } else { kieu(n.kieu_cua(s), None).o }
}

pub fn ve(n: &NoiDung, s: &Slide, kq: &KetQua, so_trang: usize) -> Trang {
    let ki = kieu_cua(n, s);
    let mut t = if s.hien == Hien::Bia { ve_bia(&ki, s) } else { ve_noi_dung(n, s, kq, so_trang, ki.clone()) };
    phan::ve(&mut t, &ki, s, kq, vung(n, s));
    (t.an, t.ghi_chu) = (s.an, s.ghi_chu.trim().to_string());
    t
}

/// Chân slide: tên báo cáo và kỳ. Tên đã có kỳ thì không ghi lại.
fn chan_trang(ten: &str, ky: &str) -> String {
    let ten = ten.trim();
    if ten.to_lowercase().contains(&ky.to_lowercase()) { ten.to_string() } else if ten.is_empty() { ky.to_string() } else { format!("{ten}  ·  {ky}") }
}

fn ve_noi_dung(n: &NoiDung, s: &Slide, kq: &KetQua, so_trang: usize, mut ki: Kieu) -> Trang {
    // Slide có số mà chèn ảnh: ảnh ở bên phải, phần còn lại xếp trong chỗ hẹp hơn
    let o_goc = ki.o;
    if let Some(c) = &s.khung {
        ki.o = phan::dat(o_goc, c);
    }
    let o_nd = ki.o;
    let anh = s.anh.first().filter(|_| !matches!(s.hien, Hien::TruocSau | Hien::Nhieu)).map(|a| {
        let w = if ki.o.w > 10.0 { 3.8 } else { 2.9_f64.min(ki.o.w * 0.4) };
        ki.o.w -= w + 0.25;
        let o = vua_khung(k(o_nd.x + o_nd.w - w, o_nd.y, w, o_nd.h), a.rong, a.cao);
        Hinh::Anh(AnhVe { o, id: a.id.clone(), rong: a.rong, cao: a.cao, mo_ta: a.chu.clone() })
    });
    // Khung kéo nhỏ, hoặc nhiều ô số quá: xếp ở cỡ đủ chỗ rồi thu nhỏ cả cụm
    let o_that = ki.o;
    let co_nx = s.nhan_xet.as_ref().unwrap_or(&kq.nhan_xet).iter().any(|x| !x.trim().is_empty()) && ki.so != 13;
    let f = match s.hien {
        Hien::OSo => o_so::ty_le(o_that, kq.o.len(), co_nx),
        _ if s.khung.is_none() => 1.0,
        Hien::Nhieu => (o_that.w / if s.con.len() > 4 { 10.0 } else { 8.0 }).min(o_that.h / 5.3).min(1.0),
        // Kiểu 21: ba đồng hồ cạnh nhau cần bề ngang
        Hien::Tron if ki.so == 21 => (o_that.w / 10.0).min(o_that.h / 5.0).min(1.0),
        _ => (o_that.w / 5.5).min(o_that.h / 4.4).min(1.0),
    };
    (ki.o.w, ki.o.h) = (o_that.w / f, o_that.h / f);
    let ki = ki;
    let mut b = But { ki: &ki, hinh: Vec::new() };
    let (td, can, co) = ki.td;
    let chu_td = tieu_de(s);
    let co = if ki.so == 2 { if ngat_dong(chu_td, co, true, td.w).len() > 5 { 22.0 } else { co } } else { co_vua(chu_td, co, true, td.w - 0.1) };
    b.hinh.push(Hinh::Chu(Chu { o: td, doan: vec![Doan { chu: chu_td.into(), co, dam: true, mau: ki.td_mau.clone(), cham: false }], can, doc: Doc::Giua, vai: VaiTro::TieuDe }));
    let nx = s.nhan_xet.as_ref().unwrap_or(&kq.nhan_xet);
    let nx: Vec<String> = nx.iter().map(|x| x.trim().to_string()).filter(|x| !x.is_empty()).collect();
    if ki.so == 13 {
        bang_trai(&mut b, s, kq, &nx);
    }
    // Kiểu 13 đã ghi nhận xét của slide ô số ở cột trái
    let nx = if ki.so == 13 && matches!(s.hien, Hien::OSo | Hien::TruocSau) { Vec::new() } else { nx };
    let dau = b.hinh.len();
    if !kq.trong.is_empty() {
        b.hop(ki.o);
        b.chu(ki.o, kq.trong.clone(), 18.0, false, &chu_ro(&ki.ink, &ki.the_nen), Can::Giua);
    } else {
        match s.hien {
            Hien::OSo => o_so::ve(&mut b, kq, &nx),
            Hien::Nhieu => nhieu::ve(&mut b, s, kq),
            Hien::TruocSau => truoc_sau(&mut b, s, &nx),
            Hien::KeHoach => ke_hoach(&mut b, s),
            Hien::Trong => {}
            Hien::Bang => bang(&mut b, kq, &nx, ki.o, if ki.o.w < 10.0 { 12.0 } else { 14.0 }),
            Hien::BangBieuDo => bang_bieu_do(&mut b, kq, &nx),
            Hien::Tron if ki.so == 21 => nhieu::dong_ho(&mut b, kq),
            Hien::Tron => tron_ty_le(&mut b, s, kq),
            _ => cot_va_nhan_xet(&mut b, s, kq, &nx),
        }
    }
    if f < 1.0 {
        thu_nho(&mut b.hinh[dau..], o_that.x, o_that.y, f);
    }
    b.hinh.extend(anh);
    let y = if ki.so == 6 { 6.72 } else { 6.98 };
    let mut bo_cuc = kieu_slide::nen_trong(&ki);
    let chan = |o: Khung, chu: String, can: Can, vai: VaiTro| Hinh::Chu(Chu { o, doan: vec![Doan { chu, co: 10.0, dam: false, mau: ki.mo.clone(), cham: false }], can, doc: Doc::Giua, vai });
    bo_cuc.push(chan(k(o_goc.x, y, 7.5, 0.28), cat_vua(&chan_trang(&n.ten, &n.ky.ten()), 10.0, false, 7.4, 1), Can::Trai, VaiTro::Thuong));
    b.hinh.push(chan(k(o_goc.x + o_goc.w - 0.6, y, 0.6, 0.28), so_trang.to_string(), Can::Phai, VaiTro::SoTrang));
    Trang { nen: ki.bg.clone(), bo_cuc, hinh: b.hinh, ..Default::default() }
}

fn ve_bia(ki: &Kieu, s: &Slide) -> Trang {
    let mut b = kieu_slide::bia(ki);
    let anh = s.anh.first().map(|a| {
        let o = kieu_slide::bia_co_anh(ki, &mut b);
        Hinh::Anh(AnhVe { o, id: a.id.clone(), rong: a.rong, cao: a.cao, mo_ta: "Ảnh bìa".into() })
    });
    let t = tieu_de(s);
    let co = [46.0, 40.0, 34.0, 28.0, 24.0].into_iter().find(|c| ngat_dong(t, *c, true, b.td.w).len() as f64 * c * 1.2 / 72.0 <= b.td.h).unwrap_or(20.0);
    let o = |o: Khung, chu: String, co: f64, dam: bool, mau: &str, doc: Doc, vai: VaiTro| Hinh::Chu(Chu { o, doan: vec![Doan { chu, co, dam, mau: mau.into(), cham: false }], can: b.can, doc, vai });
    let phu = cat_vua(s.phu.trim(), 20.0, false, b.phu.w, 2);
    let mut hinh = vec![o(b.td, t.into(), co, true, &b.mau_td, Doc::Duoi, VaiTro::TieuDe), o(b.phu, phu, 20.0, false, &b.mau_phu, Doc::Tren, VaiTro::Phu)];
    let mut bo_cuc = b.hinh;
    if let Some(a) = anh {
        // Kiểu 10: ảnh kín trang, khung trắng nằm trên ảnh nên khung cũng ở slide
        let tren = if ki.so == 10 { std::mem::take(&mut bo_cuc) } else { vec![] };
        hinh.splice(0..0, std::iter::once(a).chain(tren));
    }
    Trang { nen: b.nen.clone(), bo_cuc, hinh, bia: true, ..Default::default() }
}

/// Kiểu 13: ba con số chính ở cột trái.
fn bang_trai(b: &mut But, s: &Slide, kq: &KetQua, nx: &[String]) {
    let nen = b.ki.m[0].clone();
    let (chu, so) = (chu_tren(&nen), doc_ro(&b.ki.m[1], &nen));
    if matches!(s.hien, Hien::OSo | Hien::TruocSau) {
        let (mut y, co) = (1.75, 13.0);
        for x in nx {
            let h = ngat_dong(x, co, false, 2.8).len() as f64 * co * 1.2 / 72.0;
            if y + h > 6.7 {
                break;
            }
            b.chu(k(0.9, y, 2.85, h), x.clone(), co, false, &chu, Can::Trai);
            y += h + 0.18;
        }
        return;
    }
    if s.hien == Hien::Nhieu {
        for (i, q) in kq.o.iter().take(O_HANG).enumerate() {
            let y = 1.6 + i as f64 * 0.86;
            b.chu(k(0.9, y, 2.8, 0.3), cat_vua(&q.ten, 13.0, true, 2.8, 1), 13.0, true, &chu, Can::Trai);
            b.chu(k(0.9, y + 0.3, 2.8, 0.46), q.so.clone(), co_vua(&q.so, 24.0, true, 2.75), true, &so, Can::Trai);
        }
        return;
    }
    let dv = |t: &str| if kq.don_vi.is_empty() { t.to_string() } else { format!("{t} ({})", kq.don_vi) };
    let viet = |v: f64| super::so::viet_gon(v);
    let mut o: Vec<(String, String)> = Vec::new();
    if let Some(c) = kq.chuoi.last() {
        let g: Vec<f64> = c.so.iter().flatten().copied().collect();
        if !g.is_empty() {
            if s.tinh.cong_duoc() {
                o.push((dv("Cả kỳ"), viet(g.iter().sum())));
            }
            if let Some(t) = kq.trung_binh {
                o.push(("Trung bình".into(), viet(t)));
            }
            o.push(("Cao nhất".into(), viet(g.iter().copied().fold(f64::MIN, f64::max))));
        }
    } else if kq.tong_dong > 0 {
        o.push(("Số dòng".into(), viet(kq.tong_dong as f64)));
    }
    for (i, (t, v)) in o.into_iter().take(3).enumerate() {
        let y = 1.8 + i as f64 * 1.65;
        b.chu(k(0.9, y, 2.8, 0.35), cat_vua(&t, 14.0, true, 2.8, 1), 14.0, true, &chu, Can::Trai);
        b.chu(k(0.9, y + 0.35, 2.8, 0.65), v.clone(), co_vua(&v, 32.0, true, 2.75), true, &so, Can::Trai);
    }
}

fn nhan_xet(b: &mut But, o: Khung, nx: &[String]) {
    if nx.is_empty() {
        return;
    }
    b.hop(o);
    let (ink, w) = (chu_ro(&b.ki.ink, &b.ki.the_nen), o.w - 0.6);
    b.chu(k(o.x + 0.3, o.y + 0.15, w, 0.4), "Nhận xét", 16.0, true, &ink, Can::Trai);
    let h = o.h - 0.75;
    // Khung ngang rộng thì xếp hai cột
    let cot = if o.w > 8.0 && nx.len() > 2 { 2 } else { 1 };
    let wc = (w - 0.3 * (cot - 1) as f64) / cot as f64;
    for (i, nx) in nx.chunks(nx.len().div_ceil(cot)).enumerate() {
        doan_van(b, k(o.x + 0.3 + i as f64 * (wc + 0.3), o.y + 0.62, wc, h), nx, &ink);
    }
}

/// Các câu có chấm đầu dòng, giảm cỡ chữ cho vừa khung; vẫn không vừa thì bớt câu cuối.
fn doan_van(b: &mut But, o: Khung, nx: &[String], ink: &str) {
    let (w, h) = (o.w, o.h);
    let cao = |co: f64, n: usize| nx.iter().take(n).map(|x| ngat_dong(x, co, false, w - 0.3).len() as f64 * co * 1.2 / 72.0 + 0.08).sum::<f64>();
    let (co, n) = [15.0, 14.0, 13.0, 12.0].into_iter().find(|c| cao(*c, nx.len()) <= h).map(|c| (c, nx.len())).unwrap_or_else(|| (12.0, (1..=nx.len()).rev().find(|n| cao(12.0, *n) <= h).unwrap_or(1)));
    let doan = nx.iter().take(n).map(|x| Doan { chu: x.clone(), co, dam: false, mau: ink.into(), cham: true }).collect();
    b.hinh.push(Hinh::Chu(Chu { o, doan, can: Can::Trai, doc: Doc::Tren, vai: VaiTro::Thuong }));
}

fn ve_bieu_do(b: &But, o: Khung, kieu_bd: KieuBieuDo, s_ba_muc: bool, kq: &KetQua) -> BieuDo {
    let ki = b.ki;
    let doi_mau = |i: usize, n: usize| if n == 1 || i == n - 1 { ki.m[0].clone() } else if ki.so == 14 { ki.m[3].clone() } else if ki.toi { ki.m[2].clone() } else { ki.m[1].clone() };
    let n = kq.chuoi.len();
    let mut chuoi: Vec<(String, String, Vec<Option<f64>>)> = kq.chuoi.iter().enumerate().map(|(i, c)| (c.ten.clone(), doi_mau(i, n), c.so.clone())).collect();
    let mut kieu_ve = kieu_bd;
    if s_ba_muc && kieu_bd == KieuBieuDo::Cot {
        if let (Some(tb), Some(c)) = (kq.trung_binh, kq.chuoi.last()) {
            let md = if ki.toi { ["4CBF7A", "F2BE42", "FF5C4D"] } else { ["1D7A46", "E0A526", "C62828"] };
            let muc = |v: f64| if v < tb { 0 } else if v < tb * 1.5 { 1 } else { 2 };
            chuoi = ["Dưới trung bình", "Từ trung bình", "Từ 1,5 lần trung bình"].iter().enumerate().map(|(i, t)| (t.to_string(), md[i].to_string(), c.so.iter().map(|v| v.filter(|v| muc(*v) == i)).collect())).collect();
            kieu_ve = KieuBieuDo::CotChong;
        }
    }
    let ten = kq.chuoi.iter().map(|c| c.ten.as_str()).collect::<Vec<_>>().join(", ");
    BieuDo {
        o,
        kieu: kieu_ve,
        nhan: kq.nhan.clone(),
        chu_giai: chuoi.len() > 1 || kq.trung_binh.is_some(),
        so: matches!(kieu_bd, KieuBieuDo::Cot | KieuBieuDo::Ngang) && kq.nhan.len() * n <= if o.w > 7.0 { 16 } else if o.w > 5.0 { 10 } else { 6 },
        duong: kq.trung_binh.filter(|_| !matches!(kieu_bd, KieuBieuDo::Ngang | KieuBieuDo::Tron)).map(|t| ("Trung bình".into(), ki.ink.clone(), t)),
        co: 11.0,
        nua: false,
        chuoi,
        mau_phan: Vec::new(),
        mau_chu: ki.ink.clone(),
        mau_mo: ki.mo.clone(),
        mau_luoi: tron(&ki.ink, &ki.bg, 0.86),
        mau_nen: ki.bg.clone(),
        vien: ki.net.then(|| ki.ink.clone()),
        mo_ta: format!("Biểu đồ: {ten}{}", if kq.don_vi.is_empty() { String::new() } else { format!(" ({})", kq.don_vi) }),
    }
}

fn cot_va_nhan_xet(b: &mut But, s: &Slide, kq: &KetQua, nx: &[String]) {
    let o = b.ki.o;
    let kieu_bd = match s.hien {
        Hien::Duong => KieuBieuDo::Duong,
        Hien::Vung => KieuBieuDo::Vung,
        Hien::ThanhNgang => KieuBieuDo::Ngang,
        _ => KieuBieuDo::Cot,
    };
    let co_nx = s.hien == Hien::CotNhanXet && !nx.is_empty();
    let hep = o.w < 10.0;
    let r = if !co_nx { o } else if hep { k(o.x, o.y, o.w, o.h - 2.35) } else { k(o.x, o.y, o.w * 0.67, o.h) };
    let don_vi = !kq.don_vi.is_empty();
    if don_vi {
        let mo = b.ki.mo.clone();
        b.chu(k(r.x, r.y, 2.4, 0.28), kq.don_vi.clone(), 12.0, false, &mo, Can::Trai);
    }
    let dy = if don_vi { 0.3 } else { 0.0 };
    let bd = ve_bieu_do(b, k(r.x, r.y + dy, r.w, r.h - dy), kieu_bd, s.ba_muc, kq);
    b.hinh.push(Hinh::BieuDo(bd));
    if co_nx {
        if hep {
            nhan_xet(b, k(o.x, o.y + r.h + 0.15, o.w, 2.2), nx);
        } else {
            nhan_xet(b, k(o.x + r.w + 0.25, o.y, o.w - r.w - 0.25, o.h), nx);
        }
    }
}

/// Bảng việc của kỳ tiếp; cột nào không việc nào có chữ thì bỏ. Giảm cỡ chữ tới khi đủ chỗ cho mọi việc.
fn ke_hoach(b: &mut But, s: &Slide) {
    let o = b.ki.o;
    let cac: Vec<&ViecKH> = s.viec.iter().filter(|v| !v.viec.trim().is_empty()).collect();
    if cac.is_empty() {
        b.hop(o);
        let ink = chu_ro(&b.ki.ink, &b.ki.the_nen);
        return b.chu(o, "Chưa có việc nào", 18.0, false, &ink, Can::Giua);
    }
    let cot: [(&str, fn(&ViecKH) -> &String); 4] = [("Việc", |v| &v.viec), ("Thời gian", |v| &v.luc), ("Phụ trách", |v| &v.ai), ("Ghi chú", |v| &v.ghi)];
    let cot: Vec<_> = cot.into_iter().enumerate().filter(|(i, c)| *i == 0 || cac.iter().any(|v| !c.1(v).trim().is_empty())).map(|c| c.1).collect();
    let kq = KetQua {
        dau: std::iter::once(("STT".to_string(), false)).chain(cot.iter().map(|c| (c.0.to_string(), false))).collect(),
        dong: cac.iter().enumerate().map(|(i, v)| std::iter::once((i + 1).to_string()).chain(cot.iter().map(|c| c.1(v).trim().to_string())).collect()).collect(),
        tong_dong: cac.len(),
        ..Default::default()
    };
    let dau = b.hinh.len();
    for co in [15.0, 14.0, 13.0, 12.0, 11.0] {
        b.hinh.truncate(dau);
        bang(b, &kq, &[], o, co);
        if matches!(b.hinh.last(), Some(Hinh::Bang(t)) if t.dong.len() > cac.len()) {
            break;
        }
    }
}

/// Các ảnh cạnh nhau, bốn ảnh thì hai hàng; ghi chú ở dưới.
fn truoc_sau(b: &mut But, s: &Slide, nx: &[String]) {
    let o = b.ki.o;
    let ink = chu_ro(&b.ki.ink, &b.ki.the_nen);
    let h_nx = if nx.is_empty() { 0.0 } else { (0.35 + nx.iter().map(|x| ngat_dong(x, 14.0, false, o.w - 0.9).len() as f64 * 14.0 * 1.2 / 72.0 + 0.09).sum::<f64>()).min(1.9) };
    let h = o.h - if nx.is_empty() { 0.0 } else { h_nx + 0.2 };
    if s.anh.is_empty() {
        b.hop(k(o.x, o.y, o.w, h));
        b.chu(k(o.x, o.y, o.w, h), "Chưa chọn ảnh", 18.0, false, &ink, Can::Giua);
    }
    let cot = if s.anh.len() == 4 { 2 } else { s.anh.len().max(1) };
    let hang = s.anh.len().div_ceil(cot).max(1);
    let w = (o.w - 0.3 * (cot - 1) as f64) / cot as f64;
    let h_anh = (h - 0.2 * (hang - 1) as f64) / hang as f64;
    for (i, a) in s.anh.iter().enumerate() {
        let r = k(o.x + (i % cot) as f64 * (w + 0.3), o.y + (i / cot) as f64 * (h_anh + 0.2), w, h_anh);
        b.hop(r);
        let dau = if a.chu.trim().is_empty() { 0.15 } else { 0.52 };
        b.chu(k(r.x + 0.2, r.y + 0.1, w - 0.4, 0.36), cat_vua(&a.chu, 15.0, true, w - 0.5, 1), 15.0, true, &ink, Can::Trai);
        let o = vua_khung(k(r.x + 0.15, r.y + dau, w - 0.3, h_anh - dau - 0.15), a.rong, a.cao);
        b.hinh.push(Hinh::Anh(AnhVe { o, id: a.id.clone(), rong: a.rong, cao: a.cao, mo_ta: a.chu.clone() }));
    }
    if !nx.is_empty() {
        let r = k(o.x, o.y + h + 0.2, o.w, h_nx);
        b.hop(r);
        doan_van(b, k(r.x + 0.3, r.y + 0.15, r.w - 0.6, h_nx - 0.25), nx, &ink);
    }
}

fn tron_ty_le(b: &mut But, s: &Slide, kq: &KetQua) {
    let ki = b.ki;
    let o = ki.o;
    let Some(c) = kq.chuoi.last() else { return };
    let gt: Vec<f64> = c.so.iter().map(|v| v.unwrap_or(0.0).max(0.0)).collect();
    let tong: f64 = gt.iter().sum();
    let mut mau: Vec<String> = ki.m.to_vec();
    if ki.so == 14 {
        mau[4] = "BFBFBF".into();
    }
    let wd = o.w * 0.44;
    let mut bd = ve_bieu_do(b, k(o.x, o.y, wd, o.h), KieuBieuDo::Tron, false, kq);
    (bd.mau_phan, bd.chu_giai) = (mau.clone(), false);
    b.hinh.push(Hinh::BieuDo(bd));
    let giua = if !s.tinh.cong_duoc() && !s.so.is_empty() { None } else { Some(super::so::viet_gon(tong)) };
    if let Some(t) = giua {
        let (ink, mo) = (ki.ink.clone(), ki.mo.clone());
        let co = co_vua(&t, 34.0, true, 1.75);
        b.chu(k(o.x + wd / 2.0 - 0.95, o.y + o.h / 2.0 - 0.5, 1.9, 0.6), t, co, true, &ink, Can::Giua);
        b.chu(k(o.x + wd / 2.0 - 0.95, o.y + o.h / 2.0 + 0.1, 1.9, 0.35), kq.don_vi.clone(), 14.0, false, &mo, Can::Giua);
    }
    let (x, w) = (o.x + wd + 0.3, o.w - wd - 0.3);
    let n = gt.len().max(1) as f64;
    let h = ((o.h - 0.4) / n).min(1.15);
    let y0 = o.y + (o.h - h * n) / 2.0;
    let cot_so = 2.0;
    let wm = w - cot_so - 0.15;
    for (i, v) in gt.iter().enumerate() {
        let (y, r) = (y0 + i as f64 * h, if tong > 0.0 { v / tong } else { 0.0 });
        let ink = ki.ink.clone();
        b.chu(k(x, y, w, 0.34), cat_vua(&kq.nhan[i], 15.0, true, w, 1), 15.0, true, &ink, Can::Trai);
        let vien = ki.net.then(|| (ki.ink.clone(), 1.0));
        let bo = if ki.bo > 0.0 { 0.1 } else { 0.0 };
        b.hinh.push(Hinh::O { o: k(x, y + 0.38, wm, 0.26), nen: Some(Nen::Mau(tron(&ki.ink, &ki.bg, 0.88))), vien: vien.clone(), bo, bong: false });
        if r > 0.0 {
            b.hinh.push(Hinh::O { o: k(x, y + 0.38, (wm * r).max(0.05), 0.26), nen: Some(Nen::Mau(mau[i % 5].clone())), vien, bo: bo.min(wm * r / 2.0), bong: false });
        }
        let t = format!("{}  ·  {}%", super::so::viet_gon(*v), super::so::viet(r * 100.0, 0));
        let co = co_vua(&t, 15.0, true, cot_so);
        b.chu(k(x + wm + 0.15, y + 0.3, cot_so, 0.42), t, co, true, &ink, Can::Phai);
    }
}

/// Thừa chỗ thì giãn đều theo tỷ lệ; thiếu chỗ thì chỉ bớt các cột dài, cột ngắn (ngày, mã, số) giữ nguyên.
fn chia_cot(mut muc: Vec<f64>, w: f64) -> Vec<f64> {
    let tong: f64 = muc.iter().sum();
    if tong <= w {
        // Cột ngắn (STT, mã) giữ gần đúng bề ngang, chỗ dư chia cho các cột còn lại
        let dai: f64 = muc.iter().filter(|m| **m >= 0.9).sum();
        if dai <= 0.0 {
            return muc.iter().map(|m| m / tong * w).collect();
        }
        let du = w - tong;
        return muc.iter().map(|m| if *m >= 0.9 { m + m / dai * du } else { *m }).collect();
    }
    // Tìm mức trần: cột dài hơn trần thì bằng trần
    let (mut thap, mut cao) = (0.0, 6.0);
    for _ in 0..40 {
        let t = (thap + cao) / 2.0;
        if muc.iter().map(|m| m.min(t)).sum::<f64>() > w { cao = t } else { thap = t }
    }
    muc.iter_mut().for_each(|m| *m = m.min(thap));
    muc
}

/// Bảng trong khung `o`: cột rộng theo nội dung, hàng cao theo ô dài nhất, dư dòng thì ghi còn bao nhiêu.
fn bang(b: &mut But, kq: &KetQua, nx: &[String], o: Khung, co: f64) {
    let ki = b.ki;
    let n = kq.dau.len();
    if n == 0 {
        return;
    }
    let muc: Vec<f64> = (0..n)
        .map(|j| {
            let dau = rong_chu(&kq.dau[j].0, co, true).min(1.8);
            let mut d: Vec<f64> = kq.dong.iter().map(|r| rong_chu(r.get(j).map_or("", |x| x), co, false)).collect();
            d.sort_by(f64::total_cmp);
            // Lấy mức 85% để một ô quá dài không chiếm hết bề ngang
            let dai = d.get((d.len().saturating_sub(1) * 85) / 100).copied().unwrap_or(0.0);
            dau.max(dai).clamp(0.5, 5.0) + 0.28
        })
        .collect();
    let cot = chia_cot(muc, o.w);
    let chu_duoi = if nx.is_empty() { 0.0 } else { 0.55 };
    let dong_cao = co * 1.2 / 72.0;
    let so_dong = |r: &Vec<String>| (0..n).map(|j| ngat_dong(r.get(j).map_or("", |x| x), co, false, cot[j] - 0.26).len()).max().unwrap_or(1).clamp(1, 2);
    // Bảng nhỏ trong khung biểu đồ: mỗi dòng một hàng chữ
    let hai = co > 11.0 && kq.dong.iter().take(12).filter(|r| so_dong(r) > 1).count() * 3 > kq.dong.len().min(12);
    let cao = if hai { dong_cao * 2.0 + 0.16 } else { (dong_cao + 0.2).max(0.42) };
    let vua = ((o.h - chu_duoi - 0.3) / cao).floor().max(2.0) as usize - 1;
    let it = kq.dong.len() <= vua;
    // Bảng + biểu đồ có dòng tổng ở cuối: luôn giữ dòng đó
    let giu_cuoi = !it && kq.chuoi.last().is_some();
    let mut hien: Vec<&Vec<String>> = kq.dong.iter().take(if giu_cuoi { vua - 1 } else { vua }).collect();
    if giu_cuoi {
        hien.extend(kq.dong.last());
    }
    let so_hien = hien.len();
    let chu_dau = chu_tren(&ki.hb);
    let soc = tron(&ki.ink, &ki.bg, 0.95);
    let canh = |j: usize| if kq.dau[j].1 { Can::Phai } else { Can::Trai };
    let mut dong = vec![(0..n).map(|j| OBang { chu: cat_vua(&kq.dau[j].0, co, true, cot[j] - 0.24, 2), dam: true, mau: chu_dau.clone(), nen: Some(ki.hb.clone()), can: canh(j) }).collect::<Vec<_>>()];
    let co_tong = kq.chuoi.last().is_some();
    for (i, r) in hien.into_iter().enumerate() {
        let cuoi = co_tong && i + 1 == so_hien;
        dong.push(
            (0..n)
                .map(|j| OBang {
                    chu: cat_vua(r.get(j).map_or("", |x| x), co, cuoi, cot[j] - 0.24, if hai { 2 } else { 1 }),
                    dam: cuoi,
                    mau: ki.ink.clone(),
                    nen: (!ki.net && i % 2 == 1).then(|| soc.clone()),
                    can: canh(j),
                })
                .collect(),
        );
    }
    let h = cao * dong.len() as f64;
    b.hinh.push(Hinh::Bang(BangVe { o: k(o.x, o.y + 0.05, o.w, h), cot, cao, co, dong, mau_vien: if ki.net { ki.ink.clone() } else { tron(&ki.ink, &ki.bg, 0.8) }, vien_du: ki.net }));
    if !nx.is_empty() {
        let con = kq.tong_dong.saturating_sub(so_hien);
        let mut t = nx.join("  ·  ");
        if con > 0 && !co_tong {
            t = format!("{t}  ·  slide hiện {so_hien} dòng đầu");
        }
        let ink = ki.ink.clone();
        b.chu(k(o.x, (o.y + 0.15 + h).min(o.y + o.h - 0.5), o.w, 0.5), cat_vua(&t, 14.0, true, o.w, 2), 14.0, true, &ink, Can::Trai);
    }
}

fn bang_bieu_do(b: &mut But, kq: &KetQua, nx: &[String]) {
    let o = b.ki.o;
    let hep = o.w < 10.0;
    let nhieu = kq.nhan.len() > 12;
    let (obang, obd) = if hep { {
        // Bảng lấy đủ chỗ cho các dòng của nó, tối đa 62% chiều cao
        let h = ((kq.dong.len() + 1) as f64 * 0.42 + 0.9).min(o.h * 0.62);
        (k(o.x, o.y, o.w, h), k(o.x, o.y + h + 0.05, o.w, o.h - h - 0.05))
    } } else { (k(o.x, o.y, o.w * 0.5, o.h), k(o.x + o.w * 0.54, o.y, o.w * 0.46, o.h)) };
    bang(b, kq, &nx.iter().take(1).cloned().collect::<Vec<_>>(), obang, if hep { 12.0 } else { 14.0 });
    let mut bd = ve_bieu_do(b, obd, if nhieu { KieuBieuDo::Cot } else { KieuBieuDo::Ngang }, false, kq);
    bd.duong = None;
    bd.chu_giai = kq.chuoi.len() > 1;
    b.hinh.push(Hinh::BieuDo(bd));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chan_trang_khong_ghi_ky_hai_lan() {
        let n = |ten: &str| chan_trang(ten, "Tháng 12/2026");
        assert_eq!(n("Báo cáo vận hành Tháng 12/2026"), "Báo cáo vận hành Tháng 12/2026");
        assert_eq!(n("Báo cáo tháng 12/2026 "), "Báo cáo tháng 12/2026");
        assert_eq!(n("Báo cáo vận hành"), "Báo cáo vận hành  ·  Tháng 12/2026");
    }
}
