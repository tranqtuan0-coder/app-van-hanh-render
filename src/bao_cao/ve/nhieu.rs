//! Slide nhiều biểu đồ, và slide tỷ lệ dạng đồng hồ kèm bảng của kiểu 21.

use super::hinh::*;
use super::kieu_slide::{hop, Kieu};
use super::{bang, o_so, tieu_de, ve_bieu_do, But};
use crate::bao_cao::kieu::*;
use crate::bao_cao::so::{viet, viet_gon};

const HO: f64 = 0.22;

/// Số biểu đồ của từng hàng.
fn hang(n: usize, hep: bool, cao: f64) -> Vec<usize> {
    match (n, hep) {
        (0, _) => vec![],
        (1 | 2, _) => vec![n],
        (3, false) if cao < 4.8 => vec![3],
        (3, _) => vec![1, 2],
        (4, _) => vec![2, 2],
        (5, false) => vec![2, 3],
        (5, true) => vec![1, 2, 2],
        (_, false) => vec![3, 3],
        (_, true) => vec![2, 2, 2],
    }
}

pub fn ve(b: &mut But, s: &Slide, kq: &KetQua) {
    let o = b.ki.o;
    // Kiểu 13 ghi các ô số ở cột trái
    let dung = if b.ki.so == 13 { 0.0 } else { o_so::hang(b, &kq.o[..kq.o.len().min(O_HANG)], o) };
    let (y0, cao) = (o.y + dung, o.h - dung);
    // Hai biểu đồ cùng nguồn theo ngày: xếp trên dưới để ngày thẳng hàng
    let cung_ngay = matches!(&s.con[..], [a, b] if a.bo == b.bo && a.gop == b.gop && !matches!(a.gop, Gop::Cot(_)) && a.so != b.so);
    let h = if cung_ngay && kq.con.len() == 2 { vec![1, 1] } else { hang(s.con.len().min(kq.con.len()), o.w < 10.0, cao) };
    let mot = (cao - HO * h.len().saturating_sub(1) as f64) / h.len().max(1) as f64;
    // Trong khung, nền là nền khung nên màu chữ, màu nhạt tính lại theo nền đó
    let nen = b.ki.the_nen.clone();
    let trong = Kieu { bg: nen.clone(), ink: chu_ro(&b.ki.ink, &nen), mo: doc_ro(&b.ki.mo, &nen), ..b.ki.clone() };
    let mut cac = s.con.iter().zip(&kq.con);
    for (i, n) in h.into_iter().enumerate() {
        let w = (o.w - HO * (n - 1) as f64) / n as f64;
        for j in 0..n {
            let Some((c, q)) = cac.next() else { return };
            let r = k(o.x + j as f64 * (w + HO), y0 + i as f64 * (mot + HO), w, mot);
            b.hop(r);
            let mut con = But { ki: &trong, hinh: Vec::new() };
            mot_bieu_do(&mut con, c, q, r);
            b.hinh.append(&mut con.hinh);
        }
    }
}

pub fn mot_bieu_do(b: &mut But, s: &Slide, kq: &KetQua, r: Khung) {
    let (ink, mo) = (b.ki.ink.clone(), b.ki.mo.clone());
    let w = r.w - 0.3;
    let ten = if kq.don_vi.is_empty() || s.hien == Hien::Bang { tieu_de(s).to_string() } else { format!("{} ({})", tieu_de(s), kq.don_vi) };
    let dat_ten = |b: &mut But, w: f64| b.chu(k(r.x + 0.15, r.y + 0.08, w, 0.32), cat_vua(&ten, 13.0, true, w - 0.12, 1), 13.0, true, &ink, Can::Trai);
    let o = k(r.x + 0.15, r.y + 0.44, w, r.h - 0.54);
    if !kq.trong.is_empty() {
        dat_ten(b, w);
        b.chu(o, cat_vua(&kq.trong, 12.0, false, w, 2), 12.0, false, &mo, Can::Giua);
        return;
    }
    if matches!(s.hien, Hien::Bang | Hien::Tron) {
        dat_ten(b, w);
    }
    let kieu = match s.hien {
        Hien::Bang => {
            // Khung hẹp chỉ hiện vài cột đầu, đủ rộng để đọc
            let n = if w > 5.0 { 4 } else { 3 };
            let mut q = kq.clone();
            q.dau.truncate(n);
            q.dong.iter_mut().for_each(|d| d.truncate(n));
            return bang(b, &q, &[], k(o.x, o.y - 0.02, o.w, o.h + 0.24), 11.0);
        }
        Hien::Tron => return tron_nho(b, kq, o),
        Hien::Duong => KieuBieuDo::Duong,
        Hien::Vung => KieuBieuDo::Vung,
        Hien::ThanhNgang => KieuBieuDo::Ngang,
        _ => KieuBieuDo::Cot,
    };
    let mut bd = ve_bieu_do(b, o, kieu, s.ba_muc, kq);
    (bd.co, bd.chu_giai) = (10.0, false);
    if bd.kieu == KieuBieuDo::CotChong {
        for (c, t) in bd.chuoi.iter_mut().zip(["<TB", "≥TB", "≥1,5×TB"]) {
            c.0 = t.into();
        }
    }
    if let Some(d) = &mut bd.duong {
        d.0 = "TB".into();
    }
    // Chú giải nằm cùng hàng với tên cho biểu đồ cao hơn; tên được ưu tiên
    let muc: Vec<(String, String)> = if bd.chuoi.len() > 1 { bd.chuoi.iter().map(|c| (c.0.clone(), c.1.clone())).chain(bd.duong.iter().map(|d| (d.0.clone(), d.1.clone()))).collect() } else { bd.duong.iter().map(|d| (d.0.clone(), d.1.clone())).collect() };
    let rong = |t: &str| rong_chu(t, 9.0, false) + 0.3;
    let mut muc = muc;
    let ten_can = (rong_chu(&ten, 13.0, true) + 0.25).min(w * 0.6);
    while muc.iter().map(|m| rong(&m.0)).sum::<f64>() > w - ten_can && bd.duong.is_some() {
        // Không đủ chỗ ghi thì bỏ cả đường trung bình, không để đường không tên
        bd.duong = None;
        muc.pop();
    }
    let tong: f64 = muc.iter().map(|m| rong(&m.0)).sum();
    dat_ten(b, (w - tong - 0.1).max(1.0));
    let mut x = r.x + r.w - 0.15 - tong;
    for (t, m) in &muc {
        b.hinh.push(hop(k(x, r.y + 0.19, 0.1, 0.1), m));
        b.chu(k(x + 0.14, r.y + 0.1, rong(t) - 0.14, 0.28), t.clone(), 9.0, false, &mo, Can::Trai);
        x += rong(t);
    }
    bd.so &= bd.chuoi.len() == 1 && kieu != KieuBieuDo::Duong;
    if kieu == KieuBieuDo::Ngang {
        // Khung thấp thì chỉ đủ chỗ cho vài thanh đầu
        let n = ((o.h / 0.24) as usize).max(2);
        bd.nhan.truncate(n);
        bd.chuoi.iter_mut().for_each(|c| c.2.truncate(n));
        bd.so = bd.chuoi.len() == 1;
    }
    b.hinh.push(Hinh::BieuDo(bd));
}

/// Vòng tỷ lệ bên trái, tên và số bên phải.
fn tron_nho(b: &mut But, kq: &KetQua, o: Khung) {
    let Some(c) = kq.chuoi.last() else { return };
    let (m, ink) = (b.ki.m.clone(), b.ki.ink.clone());
    let d = o.h.min(o.w * 0.42);
    let mut bd = ve_bieu_do(b, k(o.x, o.y, d, o.h), KieuBieuDo::Tron, false, kq);
    (bd.mau_phan, bd.chu_giai) = (m.to_vec(), false);
    b.hinh.push(Hinh::BieuDo(bd));
    let tong: f64 = c.so.iter().flatten().sum();
    let (x, w) = (o.x + d + 0.2, o.w - d - 0.2);
    let n = kq.nhan.len().max(1) as f64;
    let h = (o.h / n).min(0.36);
    let y0 = o.y + (o.h - h * n) / 2.0;
    for (i, (t, v)) in kq.nhan.iter().zip(&c.so).enumerate() {
        let (y, v) = (y0 + i as f64 * h, v.unwrap_or(0.0));
        let co = if h < 0.24 { 10.0 } else { 11.0 };
        b.hinh.push(hop(k(x, y + h / 2.0 - 0.06, 0.12, 0.12), &m[i % 5]));
        let so = if tong > 0.0 { format!("{} · {}%", viet_gon(v), viet(v / tong * 100.0, 0)) } else { viet_gon(v) };
        let ws = rong_chu(&so, co, true) + 0.1;
        let wt = (w - 0.2 - ws).max(0.3);
        b.chu(k(x + 0.2, y, wt, h), cat_vua(t, co, false, wt, 1), co, false, &ink, Can::Trai);
        b.chu(k(x + w - ws, y, ws, h), so, co, true, &ink, Can::Phai);
    }
}

/// Kiểu 21: ba nhóm lớn nhất là ba đồng hồ, dưới là bảng có thanh tỷ trọng.
pub fn dong_ho(b: &mut But, kq: &KetQua) {
    let ki = b.ki;
    let (o, m) = (ki.o, &ki.m);
    let Some(c) = kq.chuoi.last() else { return };
    let gt: Vec<f64> = c.so.iter().map(|v| v.unwrap_or(0.0).max(0.0)).collect();
    let tong: f64 = gt.iter().sum();
    let ty = |v: f64| if tong > 0.0 { v / tong } else { 0.0 };
    let nhat = tron(&ki.ink, &ki.bg, 0.86);
    let (n, g) = (gt.len().min(3), 0.4);
    let w = (o.w - g * 2.0) / 3.0;
    let x0 = o.x + (o.w - w * n as f64 - g * n.saturating_sub(1) as f64) / 2.0;
    for i in 0..n {
        let x = x0 + i as f64 * (w + g);
        b.hop(k(x, o.y + 0.18, w, 1.92));
        b.hinh.push(Hinh::O { o: k(x + 0.3, o.y, w - 0.6, 0.4), nen: Some(Nen::Mau(m[0].clone())), vien: None, bo: 0.06, bong: false });
        b.chu(k(x + 0.4, o.y, w - 0.8, 0.4), cat_vua(&kq.nhan[i], 13.0, true, w - 0.8, 1), 13.0, true, &chu_tren(&m[0]), Can::Giua);
        let p = ty(gt[i]);
        let mut bd = ve_bieu_do(b, k(x + w / 2.0 - 1.25, o.y + 0.5, 2.5, 2.5), KieuBieuDo::Tron, false, kq);
        bd.nhan = vec![kq.nhan[i].clone(), "Các nhóm còn lại".into(), "Nửa ẩn".into()];
        bd.chuoi = vec![(kq.don_vi.clone(), m[1].clone(), vec![Some(gt[i]), Some(tong - gt[i]), Some(tong)])];
        bd.mau_phan = vec![m[1 + i % 4].clone(), nhat.clone(), String::new()];
        (bd.nua, bd.chu_giai) = (true, false);
        bd.mo_ta = format!("{}: {}%", kq.nhan[i], viet(p * 100.0, 0));
        b.hinh.push(Hinh::BieuDo(bd));
        let mau = chu_ro(&ki.ink, &ki.the_nen);
        b.chu(k(x + w / 2.0 - 0.6, o.y + 1.35, 1.2, 0.42), format!("{}%", viet(p * 100.0, 0)), 22.0, true, &mau, Can::Giua);
    }
    let y = o.y + 2.35;
    let dong = gt.len();
    let cao = ((o.y + o.h - y) / (dong + 1) as f64).min(0.48);
    let cot = [o.w * 0.4, o.w * 0.15, o.w * 0.12, o.w * 0.33];
    let chu_dau = chu_tren(&ki.hb);
    let dau = ["Nhóm", if kq.don_vi.is_empty() { "Số" } else { &kq.don_vi }, "Tỷ lệ", "Tỷ trọng"];
    let canh = [Can::Trai, Can::Phai, Can::Phai, Can::Trai];
    let o_bang = |chu: String, dam: bool, mau: &str, nen: Option<String>, j: usize| OBang { chu, dam, mau: mau.into(), nen, can: canh[j] };
    let mut hang = vec![(0..4).map(|j| o_bang(cat_vua(dau[j], 13.0, true, cot[j] - 0.24, 1), true, &chu_dau, Some(ki.hb.clone()), j)).collect::<Vec<_>>()];
    for (i, v) in gt.iter().enumerate() {
        let gia = [cat_vua(&kq.nhan[i], 13.0, false, cot[0] - 0.24, 1), viet_gon(*v), format!("{}%", viet(ty(*v) * 100.0, 0)), String::new()];
        hang.push(gia.into_iter().enumerate().map(|(j, t)| o_bang(t, j == 1, &ki.ink, None, j)).collect());
    }
    b.hinh.push(Hinh::Bang(BangVe { o: k(o.x, y, o.w, cao * hang.len() as f64), cot: cot.to_vec(), cao, co: 13.0, dong: hang, mau_vien: tron(&ki.ink, &ki.bg, 0.8), vien_du: false }));
    // Thanh mười nấc, mỗi nấc 10%
    let (xb, rong) = (o.x + cot[0] + cot[1] + cot[2] + 0.15, cot[3] - 0.3);
    for (i, v) in gt.iter().enumerate() {
        for n in 0..10 {
            let day = (ty(*v) * 10.0).round() as usize > n;
            b.hinh.push(hop(k(xb + n as f64 * rong / 10.0, y + cao * (i + 1) as f64 + cao * 0.25, rong / 10.0 - 0.04, cao * 0.5), if day { &m[1 + i % 4] } else { &nhat }));
        }
    }
}
