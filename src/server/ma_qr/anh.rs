//! Ảnh tải về của một mã: QR, dưới là mã và tên, để dán đúng chỗ khi có nhiều mã.
//! Đơn vị khi xếp là một ô của QR; PNG và SVG cùng một cách xếp.

use std::collections::BTreeSet;
use std::fmt::Write;

use super::chu;
use super::trang::{cac_net, Tem};

/// Điểm ảnh mỗi ô của PNG.
const DIEM: usize = 12;
/// Mỗi điểm ảnh chia mấy hàng khi tô chữ, cho mép chữ mịn.
const CHIA: usize = 4;
const DONG: f64 = 1.25;

struct Dong {
    chu: String,
    x: f64,
    /// Chân chữ
    y: f64,
    co: f64,
}

/// Các dòng chữ và chiều cao cả ảnh. Bề rộng bằng QR tính cả viền.
fn xep(t: &Tem) -> (Vec<Dong>, usize) {
    let c = t.qr.canh_vien() as f64;
    let w = c - 4.0;
    let mut co_ma = c * 0.11;
    while chu::rong(&t.ma, co_ma) > w && co_ma > c * 0.065 {
        co_ma -= c * 0.005;
    }
    let co_ten = c * 0.075;
    let ten = if t.ten == t.ma { "" } else { t.ten.as_str() };
    let ds = chu::chia_dong(&t.ma, co_ma, w).into_iter().map(|d| (d, co_ma)).chain(chu::chia_dong(ten, co_ten, w).into_iter().map(|d| (d, co_ten)));
    // Viền trắng 4 ô của QR giữ nguyên, chữ bắt đầu ngay dưới viền
    let mut y = c;
    let mut ra = Vec::new();
    for (chu, co) in ds {
        ra.push(Dong { x: (c - chu::rong(&chu, co)) / 2.0, chu, y: y + co, co });
        y += co * DONG;
    }
    (ra, (y + 2.0).ceil() as usize)
}

pub fn svg(t: &Tem) -> String {
    let (dong, cao) = xep(t);
    let c = t.qr.canh_vien();
    let (mut net, mut s) = (BTreeSet::new(), String::new());
    for d in &dong {
        for (g, gx, k) in chu::xep(&d.chu, d.co) {
            net.insert(g);
            let _ = write!(s, "<use href=\"#n{g}\" transform=\"translate({:.3} {:.3}) scale({k:.5} -{k:.5})\"/>", d.x + gx, d.y);
        }
    }
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {c} {cao}\" width=\"{}\" height=\"{}\"><defs>{}</defs><path fill=\"#fff\" d=\"M0 0h{c}v{cao}h-{c}z\"/><path fill=\"#000\" shape-rendering=\"crispEdges\" d=\"{}\"/>{s}</svg>",
        c * 10,
        cao * 10,
        cac_net(&net),
        t.qr.net()
    )
}

/// Ảnh xám cả QR và chữ: (rộng, cao, điểm).
fn diem(t: &Tem) -> (usize, usize, Vec<u8>) {
    let (dong, cao) = xep(t);
    let (w, h) = (t.qr.canh_vien() * DIEM, cao * DIEM);
    let mut a = t.qr.diem(w);
    a.resize(w * h, 255);
    let k = DIEM as f64;
    for d in &dong {
        for (g, gx, tl) in chu::xep(&d.chu, d.co) {
            to(&mut a, w, h, &chu::canh(g, ((d.x + gx) * k, d.y * k), tl * k));
        }
    }
    (w, h, a)
}

/// Tô đen một chữ. Vùng trong chữ tính theo chiều nét, nên hai nét chồng nhau vẫn đen.
fn to(a: &mut [u8], w: usize, h: usize, canh: &[[f64; 4]]) {
    let tren = canh.iter().map(|c| c[1].min(c[3])).fold(f64::MAX, f64::min).floor().max(0.0) as usize;
    let duoi = (canh.iter().map(|c| c[1].max(c[3])).fold(0.0, f64::max).ceil() as usize).min(h);
    let mut phu = vec![0.0; w];
    for y in tren..duoi {
        phu.fill(0.0);
        for i in 0..CHIA {
            let yy = y as f64 + (i as f64 + 0.5) / CHIA as f64;
            let mut cat: Vec<(f64, i32)> = canh
                .iter()
                .filter(|c| (c[1] <= yy) != (c[3] <= yy))
                .map(|c| (c[0] + (yy - c[1]) * (c[2] - c[0]) / (c[3] - c[1]), if c[1] < c[3] { 1 } else { -1 }))
                .collect();
            cat.sort_by(|a, b| a.0.total_cmp(&b.0));
            let mut vong = 0;
            for doi in cat.windows(2) {
                vong += doi[0].1;
                if vong != 0 {
                    let (x0, x1) = (doi[0].0.max(0.0), doi[1].0.min(w as f64));
                    for (x, p) in phu.iter_mut().enumerate().take(x1.ceil().max(0.0) as usize).skip(x0 as usize) {
                        *p += (x1.min(x as f64 + 1.0) - x0.max(x as f64)).max(0.0) / CHIA as f64;
                    }
                }
            }
        }
        for (o, p) in a[y * w..].iter_mut().zip(&phu).filter(|(_, p)| **p > 0.0) {
            *o = (*o as f64 * (1.0 - p.min(1.0))).round() as u8;
        }
    }
}

pub fn png(t: &Tem) -> Result<Vec<u8>, String> {
    let (w, h, a) = diem(t);
    let loi = |e: png::EncodingError| {
        tracing::error!("tạo PNG: {e}");
        "Không tạo được ảnh.".to_string()
    };
    let mut ra = Vec::new();
    let mut b = png::Encoder::new(&mut ra, w as u32, h as u32);
    b.set_color(png::ColorType::Grayscale);
    b.set_depth(png::BitDepth::Eight);
    let mut f = b.write_header().map_err(loi)?;
    f.write_image_data(&a).map_err(loi)?;
    f.finish().map_err(loi)?;
    Ok(ra)
}

/// Đọc lại đúng ảnh PNG sẽ tải về, cả phần chữ.
pub fn doc_lai(t: &Tem) -> Result<(), String> {
    let (w, h, a) = diem(t);
    t.qr.khop(w, h, |x, y| a[y * w + x])
}

#[cfg(test)]
mod tests {
    use super::super::ve::{noi_dung, Ma};
    use super::*;

    fn tem(ma: &str, ten: &str) -> Tem {
        Tem { ma: ma.into(), ten: ten.into(), qr: Ma::tao(noi_dung("https://ky-thuat.example.com", "K7M2QX", ma)).unwrap() }
    }

    #[test]
    fn anh_co_du_ma_va_ten_va_van_doc_duoc() {
        for (ma, ten) in [
            ("A1", "Quạt"),
            ("DUP-A3-0001", "Tủ điện phân phối khu bếp tầng 2, sảnh tiệc và hành lang phía sau nhà kho"),
            ("Máy bơm/ tầng 2 & sân", ""),
            (&"X".repeat(100), "Bơm <nước> & \"quạt\""),
        ] {
            let t = tem(ma, ten);
            let (dong, cao) = xep(&t);
            let c = t.qr.canh_vien() as f64;
            assert!(dong.iter().all(|d| d.x >= 0.0 && d.x + chu::rong(&d.chu, d.co) <= c && d.y - d.co >= c - 0.01 && d.y < cao as f64), "{ma}");
            let gon = |s: &str| s.replace(' ', "");
            assert_eq!(gon(&dong.iter().map(|d| d.chu.as_str()).collect::<String>()), gon(&format!("{ma}{ten}")), "không được cắt bớt mã hay tên");
            doc_lai(&t).unwrap_or_else(|e| panic!("{ma}: {e}"));
            // Phần chữ có mực, và có trong cả PNG lẫn SVG
            let (w, _, a) = diem(&t);
            assert!(a[w * w..].iter().filter(|p| **p < 100).count() > 200, "{ma}: không thấy chữ");
            assert!(png(&t).unwrap().starts_with(b"\x89PNG"));
            let s = svg(&t);
            assert!(s.starts_with("<svg") && s.contains("<use ") && !s.contains("<nước>"));
            if let Ok(d) = std::env::var("QR_THU") {
                std::fs::write(format!("{d}/anh-{}.png", ma.len()), png(&t).unwrap()).unwrap();
                std::fs::write(format!("{d}/anh-{}.svg", ma.len()), s).unwrap();
            }
        }
    }

    #[test]
    fn ten_giong_ma_thi_khong_in_hai_lan() {
        assert_eq!(xep(&tem("A1", "A1")).0.len(), 1);
    }
}
