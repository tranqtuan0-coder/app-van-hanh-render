//! Vẽ các phần tự thêm lên trên nội dung chính.

use super::hinh::*;
use super::kieu_slide::Kieu;
use super::{nhieu, But};
use crate::bao_cao::kieu::*;

/// Chỗ thật trên slide; phần nào lọt ra ngoài mép thì kéo vào.
pub fn dat(v: Khung, c: &Cho) -> Khung {
    let (w, h) = ((c.w * v.w).clamp(0.3, RONG), (c.h * v.h).clamp(0.3, CAO));
    k((v.x + c.x * v.w).clamp(0.0, RONG - w), (v.y + c.y * v.h).clamp(0.0, CAO - h), w, h)
}

pub fn ve(t: &mut Trang, ki: &Kieu, s: &Slide, kq: &KetQua, v: Khung) {
    if s.phan.is_empty() {
        return;
    }
    let khung_nen = ki.the_nen.clone();
    let trong = Kieu { bg: khung_nen.clone(), ink: chu_ro(&ki.ink, &khung_nen), mo: doc_ro(&ki.mo, &khung_nen), ..ki.clone() };
    let mut so = kq.phan.iter();
    // Mỗi phần nằm trên nền của slide hoặc của nội dung chính; chữ không có nền riêng thì theo màu chữ của kiểu
    let nen_slide = t.nen.clone();
    for p in &s.phan {
        let o = dat(v, &p.cho);
        if let Some(c) = &p.so {
            let doi = KetQua { trong: "Đang tính…".into(), ..Default::default() };
            let mut b = But { ki: &trong, hinh: Vec::new() };
            b.hop(o);
            nhieu::mot_bieu_do(&mut b, c, so.next().unwrap_or(&doi), o);
            t.hinh.append(&mut b.hinh);
        } else if let Some(a) = &p.anh {
            t.hinh.push(Hinh::Anh(AnhVe { o: vua_khung(o, a.rong, a.cao), id: a.id.clone(), rong: a.rong, cao: a.cao, mo_ta: a.chu.clone() }));
        } else {
            chu(t, ki, p, o, &nen_slide);
        }
    }
}

fn chu(t: &mut Trang, ki: &Kieu, p: &PhanThem, o: Khung, nen_slide: &str) {
    if let Some(n) = &p.nen {
        t.hinh.push(Hinh::O { o, nen: Some(Nen::Mau(n.clone())), vien: None, bo: ki.bo, bong: false });
    }
    let mau = p.mau.clone().unwrap_or_else(|| chu_ro(&ki.ink, p.nen.as_deref().unwrap_or(nen_slide)));
    let le = if p.nen.is_some() { 0.18_f64.min(o.w / 6.0) } else { 0.0 };
    let trong = k(o.x + le, o.y + le.min(o.h / 6.0), o.w - 2.0 * le, o.h - 2.0 * le.min(o.h / 6.0));
    // Dài quá khung thì giảm cỡ chữ cho vừa, nhỏ nhất 8
    let cao = |co: f64| p.chu.lines().map(|l| ngat_dong(l, co, p.dam, trong.w).len()).sum::<usize>() as f64 * co * 1.2 / 72.0;
    let mut co = p.co;
    while co > 8.0 && cao(co) > trong.h {
        co -= 1.0;
    }
    let doan = p
        .chu
        .lines()
        .map(|l| {
            let (cham, l) = l.trim().strip_prefix("- ").map_or((false, l), |x| (true, x));
            Doan { chu: l.trim().into(), co, dam: p.dam, mau: mau.clone(), cham }
        })
        .collect::<Vec<_>>();
    if !doan.is_empty() {
        t.hinh.push(Hinh::Chu(Chu { o: trong, doan, can: [Can::Trai, Can::Giua, Can::Phai][p.can.min(2) as usize], doc: if p.nen.is_some() { Doc::Giua } else { Doc::Tren }, vai: VaiTro::Thuong }));
    }
}
