//! Các ô số: cả slide Ô số, và hàng ô số trên đầu slide Nhiều biểu đồ.

use super::hinh::*;
use super::kieu_slide::{hop, net, KieuO};
use super::{nhan_xet, But};
use crate::bao_cao::kieu::{KetQua, OKetQua};

const HO: f64 = 0.25;

/// Số cột, số hàng, chiều cao một ô.
fn xep(rong: f64, n: usize, co_nx: bool) -> (usize, usize, f64) {
    let cot = if rong < 10.0 { 2 } else if n <= 4 { n.max(1) } else { n.div_ceil(2).min(4) };
    let hang = n.div_ceil(cot);
    // Có nhận xét thì hai hàng ô thấp lại, chừa đủ chỗ cho bốn câu
    (cot, hang, if hang > 2 { 1.3 } else if hang == 2 && co_nx { 1.42 } else { 1.85 })
}

/// Cần thu nhỏ mấy lần thì mọi ô nằm trong khung (1 = vừa sẵn).
pub fn ty_le(o: Khung, n: usize, co_nx: bool) -> f64 {
    let vua = |f: &f64| {
        let (_, hang, ho) = xep(o.w / f, n, co_nx);
        hang as f64 * (ho + HO) - HO <= o.h / f + 0.01
    };
    (4..=20).rev().map(|i| i as f64 / 20.0).find(vua).unwrap_or(0.2)
}

pub fn ve(b: &mut But, kq: &KetQua, nx: &[String]) {
    let o = b.ki.o;
    let (cot, hang, ho) = xep(o.w, kq.o.len(), !nx.is_empty());
    let wo = ((o.w - HO * (cot - 1) as f64) / cot as f64).min(4.2);
    cac_o(b, &kq.o, o, cot, wo, ho);
    let y = o.y + hang as f64 * (ho + HO) + 0.1;
    let con = o.y + o.h - y;
    if !nx.is_empty() && con > 0.9 {
        nhan_xet(b, k(o.x, y, o.w, con.min(0.75 + nx.len() as f64 * 0.55)), nx);
    }
}

/// Một hàng ô thấp ở đầu khung `o`; trả về chiều cao đã dùng.
pub fn hang(b: &mut But, ds: &[OKetQua], o: Khung) -> f64 {
    if ds.is_empty() {
        return 0.0;
    }
    let wo = (o.w - HO * (ds.len() - 1) as f64) / ds.len() as f64;
    cac_o(b, ds, o, ds.len(), wo, 1.05);
    1.05 + 0.2
}

fn cac_o(b: &mut But, ds: &[OKetQua], o: Khung, cot: usize, wo: f64, ho: f64) {
    let ki = b.ki;
    let (m, the_nen) = (&ki.m, ki.the_nen.clone());
    let (ink, mo) = (chu_ro(&ki.ink, &the_nen), doc_ro(&ki.mo, &the_nen));
    let be = ho < 1.2;
    let (co_so, cao_so, co_ten, cao_ten) = if be { (24.0, 0.46, 12.0, 0.28) } else if ho < 1.6 { (28.0, 0.52, 14.0, 0.3) } else { (36.0, 0.7, 14.0, 0.32) };
    let le = if ho < 1.6 { 0.15 } else { 0.2 };
    let so_hang = ds.len().div_ceil(cot);
    if ki.kp == KieuO::Dai {
        for i in 0..so_hang {
            let n = if i + 1 == so_hang { ds.len() - i * cot } else { cot };
            b.hop(k(o.x, o.y + i as f64 * (ho + HO), n as f64 * (wo + HO) - HO, ho));
        }
    }
    for (i, q) in ds.iter().enumerate() {
        let (x, y, c) = (o.x + (i % cot) as f64 * (wo + HO), o.y + (i / cot) as f64 * (ho + HO), m[i % 4].clone());
        let r = k(x, y, wo, ho);
        // Kiểu ghi số vào vòng tròn chỉ hợp số ngắn; số dài thì ghi như ô thường
        let kp = if ki.kp == KieuO::Vong && (be || ds.iter().any(|q| rong_chu(&q.so, 20.0, true) > 0.85)) { KieuO::So } else { ki.kp };
        let vao = if be { 0.15 } else { 0.25 };
        let (w, dem) = (wo - vao * 2.0, x + vao);
        let co_phu = !q.phu.is_empty() && ho > 1.4;
        let dong = |b: &mut But, y0: f64, mau: &str, ten: &str, mo: &str, can: Can| {
            b.chu(k(dem, y0, w, cao_so), q.so.clone(), co_vua(&q.so, co_so, true, w), true, mau, can);
            b.chu(k(dem, y0 + cao_so + 0.02, w, cao_ten), cat_vua(&q.ten, co_ten, true, w, 1), co_ten, true, ten, can);
            if co_phu {
                b.chu(k(dem, if ho < 1.6 { y + ho - 0.4 } else { y0 + 1.06 }, w, 0.3), q.phu.clone(), co_vua(&q.phu, 12.0, false, w), false, mo, can);
            }
        };
        match kp {
            KieuO::Mau => {
                b.hop_mau(r, &c);
                let t = chu_tren(&c);
                dong(b, y + le, &t, &t, &t, if ki.so == 15 || ki.so == 18 { Can::Giua } else { Can::Trai });
            }
            KieuO::Vien => {
                let nen = if ki.so == 14 { c.clone() } else { the_nen.clone() };
                b.hinh.push(Hinh::O { o: r, nen: Some(Nen::Mau(nen.clone())), vien: Some((ki.the_vien.clone().unwrap_or_else(|| ki.ink.clone()), if ki.net { 1.5 } else { 1.0 })), bo: ki.bo, bong: false });
                let t = chu_tren(&nen);
                dong(b, y + le, &t, &t, &doc_ro(&ki.mo, &nen), Can::Trai);
            }
            KieuO::Ke => {
                b.hinh.push(net(k(x, y, wo, 0.0), &ki.ink, 1.25));
                dong(b, y + le, &ki.ink, &ki.ink, &ki.mo, Can::Trai);
            }
            KieuO::Vong => {
                b.hop(r);
                let d = 1.05;
                b.hinh.push(Hinh::Elip { o: k(x + 0.2, y + (ho - d) / 2.0, d, d), nen: Some("FFFFFF".into()), vien: Some((c, 6.0)) });
                b.chu(k(x + 0.25, y + (ho - d) / 2.0, d - 0.1, d), q.so.clone(), 20.0, true, &chu_ro(&ki.ink, "FFFFFF"), Can::Giua);
                let (tx, tw) = (x + 1.4, wo - 1.5);
                b.chu(k(tx, y + 0.3, tw, 0.6), cat_vua(&q.ten, 14.0, true, tw, 2), 14.0, true, &ink, Can::Trai);
                if !q.phu.is_empty() {
                    b.chu(k(tx, y + 0.95, tw, 0.45), cat_vua(&q.phu, 11.0, false, tw, 2), 11.0, false, &mo, Can::Trai);
                }
            }
            KieuO::Dau => {
                b.hop(r);
                // Kiểu 21, 22: mọi đầu ô cùng màu chính
                let c = if ki.so == 8 { c } else { m[0].clone() };
                let dau = if be { 0.36 } else { 0.5 };
                b.hinh.push(hop(k(x, y, wo, dau), &c));
                b.chu(k(x + 0.1, y, wo - 0.2, dau), cat_vua(&q.ten, co_ten, true, wo - 0.2, 1), co_ten, true, &chu_tren(&c), Can::Giua);
                let thap = ho < 1.6;
                let (cao, co) = if be { (ho - dau, 24.0) } else if thap { (0.55, 26.0) } else { (0.78, 36.0) };
                b.chu(k(dem, y + dau, w, cao), q.so.clone(), co_vua(&q.so, co, true, w), true, &ink, Can::Giua);
                if co_phu {
                    b.chu(k(dem, y + if thap { ho - 0.36 } else { 1.32 }, w, 0.33), q.phu.clone(), co_vua(&q.phu, 12.0, false, w), false, &mo, Can::Giua);
                }
            }
            KieuO::Vien2 => {
                let vien = if be { 0.46 } else { 0.62 };
                let duoi = vien + if be { 0.06 } else { 0.12 };
                b.hinh.push(Hinh::O { o: k(x + 0.2, y, wo - 0.4, vien), nen: Some(Nen::Mau(m[0].clone())), vien: None, bo: vien / 2.0, bong: false });
                b.chu(k(x + 0.4, y, wo - 0.8, vien), q.so.clone(), co_vua(&q.so, if be { 20.0 } else { 26.0 }, true, wo - 0.8), true, &chu_tren(&m[0]), Can::Giua);
                let f = if i % 2 == 0 { &m[1] } else { &m[2] };
                b.hop_mau(k(x, y + duoi, wo, ho - duoi), f);
                let t = chu_tren(f);
                b.chu(k(x + 0.1, y + duoi, wo - 0.2, if co_phu { ho - duoi - 0.36 } else { ho - duoi }), cat_vua(&q.ten, co_ten, true, wo - 0.2, 1), co_ten, true, &t, Can::Giua);
                if co_phu {
                    b.chu(k(x + 0.1, y + ho - 0.36, wo - 0.2, 0.33), q.phu.clone(), co_vua(&q.phu, 12.0, false, wo - 0.2), false, &t, Can::Giua);
                }
            }
            KieuO::DauNoi if i == 0 => {
                // Hai đầu chuyển màu đều đủ đậm so với chữ
                let dau = m[0].clone();
                let t = chu_tren(&dau);
                b.hinh.push(Hinh::O { o: r, nen: Some(Nen::Mau(dau.clone())), vien: None, bo: ki.bo, bong: ki.bong });
                b.hinh.push(Hinh::O { o: k(x + wo * 0.72, y, wo * 0.28, ho), nen: Some(Nen::Chuyen(vec![dau.clone(), tron(&dau, if t == "FFFFFF" { "000000" } else { "FFFFFF" }, 0.25)], 0)), vien: None, bo: ki.bo, bong: false });
                dong(b, y + le, &t, &t, &t, Can::Trai);
            }
            KieuO::SoMau | KieuO::Tran | KieuO::Dai => {
                let nen = if kp == KieuO::Tran { ki.bg.clone() } else { the_nen.clone() };
                if kp == KieuO::SoMau {
                    b.hop(r);
                }
                if kp == KieuO::Dai && i % cot > 0 {
                    let vach = tron(&ink, &the_nen, 0.8);
                    b.hinh.push(net(k(x - HO / 2.0, y + 0.2, 0.0, ho - 0.4), &vach, 0.75));
                }
                dong(b, y + le, &doc_ro(&c, &nen), &chu_ro(&ki.ink, &nen), &doc_ro(&ki.mo, &nen), Can::Giua);
            }
            KieuO::Cham => {
                b.hop(r);
                let d = if be { 0.16 } else { 0.2 };
                let yt = y + if be { 0.14 } else { 0.22 };
                b.hinh.push(Hinh::Elip { o: k(dem, yt + (cao_ten - d) / 2.0, d, d), nen: Some(c), vien: None });
                b.chu(k(dem + d + 0.1, yt, w - d - 0.1, cao_ten), cat_vua(&q.ten, co_ten, true, w - d - 0.1, 1), co_ten, true, &mo, Can::Trai);
                b.chu(k(dem, yt + cao_ten + 0.04, w, cao_so), q.so.clone(), co_vua(&q.so, co_so, true, w), true, &ink, Can::Trai);
                if co_phu {
                    b.chu(k(dem, y + ho - 0.38, w, 0.3), q.phu.clone(), co_vua(&q.phu, 12.0, false, w), false, &mo, Can::Trai);
                }
            }
            KieuO::Trang | KieuO::So | KieuO::DauNoi => {
                b.hop(r);
                if ki.so == 1 {
                    b.hinh.push(hop(k(x, y, wo, 0.12), &c));
                }
                dong(b, y + le + if be { 0.02 } else { 0.05 }, &ink, &ink, &mo, Can::Trai);
            }
        }
    }
}
