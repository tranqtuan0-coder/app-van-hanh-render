//! Ảnh xem trước của một slide (SVG), vẽ từ cùng hình với file PowerPoint. 100 đơn vị = 1 inch.

use std::fmt::Write as _;

use super::hinh::*;
use crate::bao_cao::so::viet;

const I: f64 = 100.0;
/// 1 pt = 1/72 inch
const PT: f64 = I / 72.0;

fn thoat(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

pub fn svg(t: &Trang) -> String {
    let mut s = format!(r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {:.1} {:.1}" font-family="Arial, 'Liberation Sans', Helvetica, sans-serif" style="display:block;width:100%;height:auto"><rect width="100%" height="100%" fill="#{}"/>"##, RONG * I, CAO * I, t.nen);
    for h in t.bo_cuc.iter().chain(&t.hinh) {
        mot(&mut s, h);
    }
    s + "</svg>"
}

fn vien(v: &Option<(String, f64)>) -> String {
    v.as_ref().map_or(String::new(), |(m, d)| format!(r##" stroke="#{m}" stroke-width="{:.1}""##, d * PT))
}

fn mot(s: &mut String, h: &Hinh) {
    let _ = match h {
        Hinh::O { o, nen, vien: v, bo, bong } => {
            let (x, y, w, h, r) = (o.x * I, o.y * I, o.w * I, o.h * I, bo.min(o.w.min(o.h) / 2.0) * I);
            if *bong {
                let _ = write!(s, r##"<rect x="{x:.1}" y="{:.1}" width="{w:.1}" height="{h:.1}" rx="{r:.1}" fill="#000" opacity=".12"/>"##, y + 4.0);
            }
            let nen = match nen {
                None => "none".to_string(),
                Some(Nen::Mau(m)) => format!("#{m}"),
                Some(Nen::Chuyen(ds, goc)) => {
                    // Cùng màu cùng góc thì cùng mã, trùng mã vẫn đúng
                    let ma = format!("c{goc}{}", ds.concat());
                    let n = ds.len().saturating_sub(1).max(1);
                    let moc: String = ds.iter().enumerate().map(|(i, m)| format!(r##"<stop offset="{}%" stop-color="#{m}"/>"##, i * 100 / n)).collect();
                    let (c, d) = ((*goc as f64).to_radians().cos(), (*goc as f64).to_radians().sin());
                    let _ = write!(s, r#"<linearGradient id="{ma}" x1="{:.2}" y1="{:.2}" x2="{:.2}" y2="{:.2}">{moc}</linearGradient>"#, 0.5 - c / 2.0, 0.5 - d / 2.0, 0.5 + c / 2.0, 0.5 + d / 2.0);
                    format!("url(#{ma})")
                }
            };
            write!(s, r#"<rect x="{x:.1}" y="{y:.1}" width="{w:.1}" height="{h:.1}" rx="{r:.1}" fill="{nen}"{}/>"#, vien(v))
        }
        Hinh::Elip { o, nen, vien: v } => write!(
            s,
            r#"<ellipse cx="{:.1}" cy="{:.1}" rx="{:.1}" ry="{:.1}" fill="{}"{}/>"#,
            (o.x + o.w / 2.0) * I,
            (o.y + o.h / 2.0) * I,
            o.w / 2.0 * I,
            o.h / 2.0 * I,
            nen.as_ref().map_or("none".into(), |m| format!("#{m}")),
            vien(v)
        ),
        Hinh::Net { o, mau, day, mui } => {
            let (x, y, x2, y2) = (o.x * I, o.y * I, (o.x + o.w) * I, (o.y + o.h) * I);
            if *mui {
                let (g, r) = ((y2 - y).atan2(x2 - x), day * PT * 3.0);
                let d = |a: f64| format!("{:.1},{:.1}", x2 - r * 1.6 * (g + a).cos(), y2 - r * 1.6 * (g + a).sin());
                let _ = write!(s, r##"<polygon points="{x2:.1},{y2:.1} {} {}" fill="#{mau}"/>"##, d(0.45), d(-0.45));
            }
            write!(s, r##"<line x1="{x:.1}" y1="{y:.1}" x2="{x2:.1}" y2="{y2:.1}" stroke="#{mau}" stroke-width="{:.1}"/>"##, day * PT)
        }
        Hinh::Anh(a) => write!(
            s,
            r#"<image href="/bao-cao/anh/{}" x="{:.1}" y="{:.1}" width="{:.1}" height="{:.1}" preserveAspectRatio="xMidYMid slice"><title>{}</title></image>"#,
            thoat(&a.id),
            a.o.x * I,
            a.o.y * I,
            a.o.w * I,
            a.o.h * I,
            thoat(&a.mo_ta)
        ),
        Hinh::Chu(c) => {
            chu(s, c);
            Ok(())
        }
        Hinh::Bang(b) => {
            bang(s, b);
            Ok(())
        }
        Hinh::BieuDo(b) => {
            bieu_do(s, b);
            Ok(())
        }
    };
}

/// Một dòng chữ; `y` là giữa dòng.
fn dong(s: &mut String, x: f64, y: f64, co: f64, dam: bool, mau: &str, neo: &str, t: &str) {
    let dam = if dam { r#" font-weight="700""# } else { "" };
    let _ = write!(s, r##"<text x="{x:.1}" y="{:.1}" font-size="{:.1}"{dam} fill="#{mau}" text-anchor="{neo}">{}</text>"##, y + co * PT * 0.35, co * PT, thoat(t));
}

fn neo(c: Can) -> &'static str {
    match c {
        Can::Trai => "start",
        Can::Giua => "middle",
        Can::Phai => "end",
    }
}

fn chu(s: &mut String, c: &Chu) {
    let thut = |d: &Doan| if d.cham { 0.25 } else { 0.0 };
    let doan: Vec<(&Doan, Vec<String>)> = c.doan.iter().map(|d| (d, ngat_dong(&d.chu, d.co, d.dam, c.o.w - thut(d)))).collect();
    let cao = |d: &Doan, n: usize| n as f64 * d.co * 1.2 * PT + if d.cham { 6.0 * PT } else { 0.0 };
    let tong: f64 = doan.iter().map(|(d, l)| cao(d, l.len())).sum();
    let mut y = c.o.y * I
        + match c.doc {
            Doc::Tren => 0.0,
            Doc::Giua => (c.o.h * I - tong) / 2.0,
            Doc::Duoi => c.o.h * I - tong,
        };
    for (d, l) in &doan {
        let x0 = c.o.x + thut(d);
        let x = match c.can {
            Can::Trai => x0,
            Can::Giua => c.o.x + c.o.w / 2.0,
            Can::Phai => c.o.x + c.o.w,
        } * I;
        for (i, t) in l.iter().enumerate() {
            let giua = y + (i as f64 + 0.5) * d.co * 1.2 * PT;
            if d.cham && i == 0 {
                dong(s, c.o.x * I, giua, d.co, false, &d.mau, "start", "•");
            }
            dong(s, x, giua, d.co, d.dam, &d.mau, neo(c.can), t);
        }
        y += cao(d, l.len());
    }
}

fn bang(s: &mut String, b: &BangVe) {
    for (i, r) in b.dong.iter().enumerate() {
        let (mut x, y) = (b.o.x, b.o.y + i as f64 * b.cao);
        for (o, w) in r.iter().zip(&b.cot) {
            let nen = o.nen.as_ref().map_or("none".into(), |m| format!("#{m}"));
            let ke = if b.vien_du { format!(r##" stroke="#{}""##, b.mau_vien) } else { String::new() };
            let _ = write!(s, r#"<rect x="{:.1}" y="{:.1}" width="{:.1}" height="{:.1}" fill="{nen}"{ke}/>"#, x * I, y * I, w * I, b.cao * I);
            let tx = match o.can {
                Can::Trai => x + 0.12,
                Can::Giua => x + w / 2.0,
                Can::Phai => x + w - 0.12,
            };
            let l = ngat_dong(&o.chu, b.co, o.dam, w - 0.22);
            for (j, t) in l.iter().enumerate() {
                let giua = (y + b.cao / 2.0) * I + (j as f64 - (l.len() - 1) as f64 / 2.0) * b.co * 1.2 * PT;
                dong(s, tx * I, giua, b.co, o.dam, &o.mau, neo(o.can), t);
            }
            x += w;
        }
        if !b.vien_du {
            let y = (y + b.cao) * I;
            let _ = write!(s, r##"<line x1="{:.1}" y1="{y:.1}" x2="{:.1}" y2="{y:.1}" stroke="#{}"/>"##, b.o.x * I, x * I, b.mau_vien);
        }
    }
}

/// Bước chia trục tròn số: 1, 2, 5 nhân lũy thừa của 10.
fn buoc(max: f64) -> f64 {
    let tho = (max / 5.0).max(1e-9);
    let m = 10f64.powf(tho.log10().floor());
    [1.0, 2.0, 5.0, 10.0].into_iter().map(|k| k * m).find(|b| *b >= tho * 0.999).unwrap_or(10.0 * m)
}

fn bieu_do(s: &mut String, b: &BieuDo) {
    let mut o = b.o;
    if b.chu_giai {
        let mut muc: Vec<(&str, &str, bool)> = if b.kieu == KieuBieuDo::Tron {
            b.nhan.iter().zip(b.mau_phan.iter().cycle()).map(|(n, m)| (n.as_str(), m.as_str(), false)).collect()
        } else {
            b.chuoi.iter().map(|c| (c.0.as_str(), c.1.as_str(), b.kieu == KieuBieuDo::Duong)).collect()
        };
        muc.extend(b.duong.as_ref().map(|d| (d.0.as_str(), d.1.as_str(), true)));
        let rong = |t: &str| rong_chu(t, b.co + 1.0, false) + 0.45;
        let mut x = o.x + (o.w - muc.iter().map(|m| rong(m.0)).sum::<f64>()).max(0.0) / 2.0;
        for (t, m, net) in muc {
            let (h, y) = if net { (4.0, (o.y + 0.15) * I - 2.0) } else { (12.0, (o.y + 0.15) * I - 6.0) };
            let _ = write!(s, r##"<rect x="{:.1}" y="{y:.1}" width="{}" height="{h}" fill="#{m}"/>"##, x * I, if net { 22 } else { 12 });
            dong(s, (x + if net { 0.28 } else { 0.18 }) * I, (o.y + 0.15) * I, b.co + 1.0, false, &b.mau_chu, "start", t);
            x += rong(t);
        }
        o = k(o.x, o.y + 0.35, o.w, o.h - 0.35);
    }
    match b.kieu {
        KieuBieuDo::Tron => tron(s, b, o),
        KieuBieuDo::Ngang => ngang(s, b, o),
        _ => doc(s, b, o),
    }
}

fn viet_so(b: &BieuDo) -> impl Fn(f64) -> String {
    let v = || b.chuoi.iter().flat_map(|c| &c.2).flatten();
    let le = (v().map(|v| v.abs()).fold(0.0, f64::max) < 100.0 && v().any(|v| v.fract().abs() > 1e-9)) as usize;
    move |x| viet(x, le)
}

fn vien_cot(b: &BieuDo) -> String {
    b.vien.as_ref().map_or(String::new(), |v| format!(r##" stroke="#{v}" stroke-width="1.4""##))
}

fn tron(s: &mut String, b: &BieuDo, o: Khung) {
    let Some((_, _, so)) = b.chuoi.last() else { return };
    let tong: f64 = so.iter().flatten().filter(|v| **v > 0.0).sum();
    if tong <= 0.0 {
        return;
    }
    let (cx, cy, r) = ((o.x + o.w / 2.0) * I, (o.y + o.h / 2.0) * I, o.w.min(o.h) * 0.48 * I);
    let xoay = if b.nua { 180 } else { -90 };
    let (ban, day) = (r * 0.8, r * 0.4);
    let chu_vi = std::f64::consts::TAU * ban;
    let viet = viet_so(b);
    let mut dau = 0.0;
    for (i, v) in so.iter().enumerate() {
        let v = v.unwrap_or(0.0).max(0.0);
        let dai = v / tong * chu_vi;
        let ho = if so.iter().flatten().filter(|v| **v > 0.0).count() > 1 { 3.0f64.min(dai / 2.0) } else { 0.0 };
        let mau = &b.mau_phan[i % b.mau_phan.len().max(1)];
        if mau.is_empty() {
            continue;
        }
        let _ = write!(
            s,
            r##"<circle cx="{cx:.1}" cy="{cy:.1}" r="{ban:.1}" fill="none" stroke="#{mau}" stroke-width="{day:.1}" stroke-dasharray="{:.2} {:.2}" stroke-dashoffset="{:.2}" transform="rotate({xoay} {cx:.1} {cy:.1})"><title>{}: {}</title></circle>"##,
            dai - ho,
            chu_vi - dai + ho,
            -dau,
            thoat(b.nhan.get(i).map_or("", |n| n)),
            viet(v)
        );
        dau += dai;
    }
}

fn ngang(s: &mut String, b: &BieuDo, o: Khung) {
    let co = b.co;
    let viet = viet_so(b);
    let max = b.chuoi.iter().flat_map(|c| &c.2).flatten().copied().fold(0.0, f64::max).max(1e-9);
    let min = b.chuoi.iter().flat_map(|c| &c.2).flatten().copied().fold(0.0, f64::min);
    let nhan = b.nhan.iter().map(|n| rong_chu(n, co, false)).fold(0.0, f64::max).min(o.w * 0.4) + 0.1;
    let x0 = o.x + nhan;
    let so_rong = if b.so { 0.8 } else { 0.1 };
    let rong = o.w - nhan - so_rong - if min < 0.0 { so_rong } else { 0.0 };
    // Có số âm: mốc 0 lùi vào trong
    let goc = x0 + if min < 0.0 { so_rong + -min / (max - min) * rong } else { 0.0 };
    let (cao, n) = (o.h / b.nhan.len().max(1) as f64, b.chuoi.len().max(1) as f64);
    let day = cao / (n + 0.55);
    for (i, t) in b.nhan.iter().enumerate() {
        let y = o.y + i as f64 * cao;
        dong(s, (x0 - 0.1) * I, (y + cao / 2.0) * I, co, false, &b.mau_mo, "end", &cat_vua(t, co, false, nhan - 0.1, 1));
        for (j, (ten, m, so)) in b.chuoi.iter().enumerate() {
            let Some(v) = so.get(i).copied().flatten() else { continue };
            let (yy, w) = (y + day * (0.275 + j as f64), v.abs() / (max - min) * rong);
            let trai = if v < 0.0 { goc - w } else { goc };
            let _ = write!(s, r##"<rect x="{:.1}" y="{:.1}" width="{:.1}" height="{:.1}" fill="#{m}"{}><title>{} · {}: {}</title></rect>"##, trai * I, yy * I, w * I, day * I, vien_cot(b), thoat(t), thoat(ten), viet(v));
            if b.so {
                let (x, neo) = if v < 0.0 { (trai - 0.06, "end") } else { (goc + w + 0.06, "start") };
                dong(s, x * I, (yy + day / 2.0) * I, co, false, &b.mau_chu, neo, &viet(v));
            }
        }
    }
    let _ = write!(s, r##"<line x1="{0:.1}" y1="{1:.1}" x2="{0:.1}" y2="{2:.1}" stroke="#{3}"/>"##, goc * I, o.y * I, (o.y + o.h) * I, b.mau_luoi);
}

fn doc(s: &mut String, b: &BieuDo, o: Khung) {
    let co = b.co;
    let viet = viet_so(b);
    let n = b.nhan.len().max(1);
    let chong = b.kieu == KieuBieuDo::CotChong;
    let tai = |i: usize| b.chuoi.iter().filter_map(move |c| c.2.get(i).copied().flatten());
    let lon = (0..n).map(|i| if chong { tai(i).sum() } else { tai(i).fold(0.0, f64::max) }).chain(b.duong.as_ref().map(|d| d.2)).fold(0.0, f64::max);
    let nho = (0..n).flat_map(tai).chain(b.duong.as_ref().map(|d| d.2)).fold(0.0, f64::min);
    let bc = if b.nguyen_nho() { 1.0 } else { buoc(lon - nho) };
    let min = (nho / bc).floor() * bc;
    let max = if lon <= 0.0 && min < 0.0 { 0.0 } else { (lon / bc).ceil().max(1.0) * bc };
    let vach: Vec<f64> = (0..=(((max - min) / bc).round() as usize)).map(|i| min + i as f64 * bc).collect();
    let trai = if b.so { 0.05 } else { vach.iter().map(|v| rong_chu(&viet(*v), co, false)).fold(0.0, f64::max) + 0.12 };
    let (x0, rong) = (o.x + trai, o.w - trai - 0.05);
    let o_rong = rong / n as f64;
    // Nhãn dài thì xuống hai dòng; nhiều nhãn thì ghi cách quãng như PowerPoint
    let cach = n.div_ceil(12);
    let nhan: Vec<Vec<String>> = b.nhan.iter().map(|t| if cach > 1 { vec![t.clone()] } else { ngat_dong(&cat_vua(t, co, false, o_rong - 0.05, 2), co, false, o_rong - 0.05) }).collect();
    let duoi = 0.12 + nhan.iter().map(Vec::len).max().unwrap_or(1).min(2) as f64 * co * 1.2 / 72.0;
    let (y0, cao) = (o.y + o.h - duoi, o.h - duoi - if b.so { 0.28 } else { 0.1 });
    // Cột âm ghi số bên dưới cột
    let am = if min < 0.0 && b.so { 0.22 } else { 0.0 };
    let y = |v: f64| (y0 - am - (v - min) / (max - min) * (cao - am)) * I;
    if !b.so {
        for v in vach {
            let _ = write!(s, r##"<line x1="{:.1}" y1="{2:.1}" x2="{:.1}" y2="{2:.1}" stroke="#{3}"/>"##, x0 * I, (x0 + rong) * I, y(v), b.mau_luoi);
            dong(s, (x0 - 0.08) * I, y(v), co, false, &b.mau_mo, "end", &viet(v));
        }
    }
    let giua = |i: usize| match b.kieu {
        KieuBieuDo::Vung if n > 1 => (x0 + rong * i as f64 / (n - 1) as f64) * I,
        _ => (x0 + (i as f64 + 0.5) * o_rong) * I,
    };
    for (i, l) in nhan.iter().enumerate().step_by(cach) {
        for (j, t) in l.iter().take(2).enumerate() {
            dong(s, giua(i), (y0 + 0.14 + j as f64 * co * 1.2 / 72.0) * I, co, false, &b.mau_mo, "middle", t);
        }
    }
    match b.kieu {
        KieuBieuDo::Duong | KieuBieuDo::Vung => {
            let vung = b.kieu == KieuBieuDo::Vung;
            for (ten, m, so) in &b.chuoi {
                // Ngày không có số thì đường đứt quãng, không nối qua
                for doan in cac_doan(so) {
                    let p: Vec<String> = doan.iter().map(|(i, v)| format!("{:.1},{:.1}", giua(*i), y(*v))).collect();
                    let _ = if vung {
                        let (a, c) = (giua(doan[0].0), giua(doan[doan.len() - 1].0));
                        write!(s, r##"<polygon points="{a:.1},{1:.1} {0} {c:.1},{1:.1}" fill="#{m}"/>"##, p.join(" "), y(0.0))
                    } else {
                        write!(s, r##"<polyline points="{}" fill="none" stroke="#{m}" stroke-width="3.5" stroke-linejoin="round" stroke-linecap="round"/>"##, p.join(" "))
                    };
                }
                for (i, v) in so.iter().enumerate() {
                    if let Some(v) = v {
                        let _ = write!(s, r##"<circle cx="{:.1}" cy="{:.1}" r="9" fill="transparent"><title>{} · {}: {}</title></circle>"##, giua(i), y(*v), thoat(&b.nhan[i]), thoat(ten), viet(*v));
                    }
                }
            }
        }
        _ => {
            let c = if chong { 1.0 } else { b.chuoi.len().max(1) as f64 };
            let w = o_rong / (c + if n > 15 { 0.25 } else { 0.55 });
            let dau = (o_rong - w * c) / 2.0;
            for i in 0..n {
                let mut nen = 0.0;
                for (j, (ten, m, so)) in b.chuoi.iter().enumerate() {
                    let Some(v) = so.get(i).copied().flatten() else { continue };
                    let x = x0 + i as f64 * o_rong + dau + if chong { 0.0 } else { j as f64 * w };
                    let (tren, day) = (y(nen + v).min(y(nen)), y(nen + v).max(y(nen)));
                    let _ = write!(s, r##"<rect x="{:.1}" y="{tren:.1}" width="{:.1}" height="{:.1}" fill="#{m}"{}><title>{} · {}: {}</title></rect>"##, x * I, w * I, day - tren, vien_cot(b), thoat(&b.nhan[i]), thoat(ten), viet(v));
                    if b.so {
                        dong(s, (x + w / 2.0) * I, if v < 0.0 { day + 11.0 } else { tren - 11.0 }, co, false, &b.mau_chu, "middle", &viet(v));
                    }
                    if chong {
                        nen += v;
                    }
                }
            }
        }
    }
    if let Some((ten, m, v)) = &b.duong {
        let _ = write!(s, r##"<line x1="{:.1}" y1="{2:.1}" x2="{:.1}" y2="{2:.1}" stroke="#{m}" stroke-width="2.1"><title>{3}: {4}</title></line>"##, x0 * I, (x0 + rong) * I, y(*v), thoat(ten), viet(*v));
    }
    let _ = write!(s, r##"<line x1="{:.1}" y1="{2:.1}" x2="{:.1}" y2="{2:.1}" stroke="#{3}"/>"##, x0 * I, (x0 + rong) * I, y(0.0), b.mau_luoi);
}

fn cac_doan(so: &[Option<f64>]) -> Vec<Vec<(usize, f64)>> {
    let mut ra: Vec<Vec<(usize, f64)>> = vec![vec![]];
    for (i, v) in so.iter().enumerate() {
        match v {
            Some(v) => ra.last_mut().expect("luôn có một đoạn").push((i, *v)),
            None => ra.push(vec![]),
        }
    }
    ra.retain(|d| !d.is_empty());
    ra
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn buoc_tron_so_va_dut_quang() {
        assert_eq!([buoc(3310.0), buoc(12.0), buoc(0.9), buoc(5.0)], [1000.0, 5.0, 0.2, 1.0]);
        assert_eq!(cac_doan(&[Some(1.0), None, Some(2.0), Some(3.0)]).len(), 2);
    }

    #[test]
    fn so_am_nam_duoi_moc_khong() {
        let bd = |kieu| BieuDo { o: k(0.0, 0.0, 10.0, 5.0), kieu, nhan: vec!["1".into(), "2".into()], chu_giai: false, so: false, duong: None, co: 10.0, nua: false, chuoi: vec![("A".into(), "111111".into(), vec![Some(50.0), Some(-50.0)])], mau_phan: vec![], mau_chu: "000000".into(), mau_mo: "000000".into(), mau_luoi: "CCCCCC".into(), mau_nen: "FFFFFF".into(), vien: None, mo_ta: String::new() };
        let cot = |kieu, ten: &str| {
            let s = svg(&Trang { nen: "FFFFFF".into(), bo_cuc: vec![], hinh: vec![Hinh::BieuDo(bd(kieu))], ..Default::default() });
            s.split("<rect").filter(|r| r.contains("111111")).map(|r| r.split(&format!(" {ten}=\"")).nth(1).and_then(|x| x.split('"').next()).unwrap().parse::<f64>().unwrap()).collect::<Vec<_>>()
        };
        let (y, h) = (cot(KieuBieuDo::Cot, "y"), cot(KieuBieuDo::Cot, "height"));
        assert!((y[0] + h[0] - y[1]).abs() < 0.2 && (h[0] - h[1]).abs() < 0.2, "{y:?} {h:?}");
        let (x, w) = (cot(KieuBieuDo::Ngang, " x".trim()), cot(KieuBieuDo::Ngang, "width"));
        assert!(w[0] > 0.0 && (w[0] - w[1]).abs() < 0.2 && x[1] < x[0], "{x:?} {w:?}");
    }

    #[test]
    fn chu_nguoi_dung_nhap_khong_thanh_ma() {
        let c = Chu { o: k(1.0, 1.0, 9.0, 1.0), doan: vec![Doan { chu: "<img src=x onerror=1> \"A&B\"".into(), co: 14.0, dam: false, mau: "000000".into(), cham: false }], can: Can::Trai, doc: Doc::Giua, vai: VaiTro::Thuong };
        let s = svg(&Trang { nen: "FFFFFF".into(), bo_cuc: vec![], hinh: vec![Hinh::Chu(c)], ..Default::default() });
        assert!(!s.contains("<img") && s.contains("&lt;img") && s.contains("A&amp;B"));
    }
}
