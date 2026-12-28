//! App tự đặt ảnh vào ô của một Google Sheet (ảnh phiếu sửa chữa, người dùng yêu cầu 28/12/2026: không tạo file, tab mới).
//! Dùng lại đúng đường của tool: lấy bản Excel, `xlsx::chen`, `viec::soat`, ghi đè chính Sheet đó, giữ file gốc để trả lại.

use std::collections::HashSet;

use super::viec;
use super::xlsx::{self, Tep, TuyChon, Viec, O};
use crate::server::doc_bang;

/// Một ô cần đặt ảnh.
pub struct OCan {
    pub o: O,
    pub jpeg: Vec<u8>,
    /// Ảnh trong ô là do app đặt: thay được
    pub thay: bool,
    /// Chữ app thấy trong ô khi đọc Sheet (link do app ghi, hoặc trống)
    pub chu: String,
    /// (cột, chữ) của ô khác cùng dòng: phải khớp mới đúng dòng
    pub doi_chieu: Vec<(u32, String)>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Ket {
    Xong,
    /// Ô đã có ảnh người khác đặt
    CoAnh,
    /// Ô có công thức, hoặc chữ khác link của app
    CoChu,
    /// Dòng, cột đang ẩn
    An,
    /// Dòng trong file không còn khớp lúc đọc
    LechDong,
}

/// Chiều cao tối thiểu của dòng có ảnh (pt).
const CAO: f64 = 90.0;

/// File mới (`None`: không ô nào đặt được) và kết quả từng ô.
pub fn lam(goc: &[u8], trang: &str, can: &[OCan]) -> Result<(Option<Vec<u8>>, Vec<Ket>), String> {
    let (chu, cong_thuc) = doc_bang::chu_tung_o(goc, trang)?;
    let (co_anh, k) = {
        let mut t = Tep::mo(goc)?;
        let tr = t.trang(trang)?;
        let co: HashSet<O> = t.anh_co(&tr)?.into_iter().map(|a| a.o).collect();
        (co, t.khung(&tr, can.iter().map(|c| c.o.1 + 1).max().unwrap_or(1))?)
    };
    let gop = |o: O| k.gop.iter().any(|g| (g.0..=g.2).contains(&o.0) && (g.1..=g.3).contains(&o.1));
    let giong = |a: &str, b: &str| a.split_whitespace().eq(b.split_whitespace());
    let ket: Vec<Ket> = can
        .iter()
        .map(|c| {
            // Mọi ô chữ đọc được phải khớp, và có ít nhất một ô khớp
            let doi: Vec<bool> = c.doi_chieu.iter().filter(|d| !d.1.trim().is_empty()).filter_map(|(cot, s)| match chu.get(&(c.o.0, *cot)) {
                Some(None) => None,
                x => Some(x.and_then(|x| x.as_deref()).is_some_and(|x| giong(x, s))),
            }).collect();
            if doi.is_empty() || doi.contains(&false) {
                Ket::LechDong
            } else if k.dong_an.contains(&c.o.0) || k.cot_an.contains(&c.o.1) {
                Ket::An
            } else if gop(c.o) || cong_thuc.contains(&c.o) || chu.get(&c.o).is_some_and(|x| !x.as_deref().is_some_and(|x| giong(x, &c.chu))) {
                Ket::CoChu
            } else if co_anh.contains(&c.o) && !c.thay {
                Ket::CoAnh
            } else {
                Ket::Xong
            }
        })
        .collect();
    let lam: Vec<&OCan> = can.iter().zip(&ket).filter(|x| *x.1 == Ket::Xong).map(|x| x.0).collect();
    if lam.is_empty() {
        return Ok((None, ket));
    }
    let xoa: Vec<O> = lam.iter().map(|c| c.o).filter(|o| chu.contains_key(o)).collect();
    let trong = xlsx::bo_chu(goc, trang, &xoa.iter().copied().collect())?;
    let viec: Vec<Viec> = lam.iter().map(|c| Viec { o: c.o, jpeg: &c.jpeg }).collect();
    let moi = xlsx::chen(&trong, trang, &viec, TuyChon { thay: true, cao: Some(CAO) })?;
    viec::soat(goc, &moi, trang, &viec, true, &xoa)?;
    Ok((Some(moi), ket))
}

/// Cạnh dài nhất của ảnh trong ô (px).
const CANH: u32 = 640;
/// Khe giữa hai ảnh ghép (px).
const KHE: u32 = 8;

/// Ghép 1–4 ảnh của một ô thành một ảnh JPEG nhỏ. Google chỉ cho lấy bản Excel tối đa 10 MB nên ảnh trong ô phải nhẹ; ảnh gốc vẫn ở Drive.
pub fn ghep(anh: &[Vec<u8>]) -> Result<Vec<u8>, String> {
    use image::{imageops, ImageDecoder};
    const LOI: &str = "Có ảnh không đọc được.";
    if anh.is_empty() {
        return Err(LOI.into());
    }
    let mot = anh.len() == 1;
    let o = if mot { CANH } else { (CANH - KHE) / 2 };
    let mut nho = Vec::new();
    for b in anh {
        // Giới hạn bộ nhớ khi giải nén một ảnh
        let mut gh = image::Limits::default();
        gh.max_alloc = Some(96 * 1024 * 1024);
        let mut r = image::ImageReader::new(std::io::Cursor::new(b)).with_guessed_format().map_err(|_| LOI)?;
        r.limits(gh);
        let mut d = r.into_decoder().map_err(|_| LOI)?;
        let xoay = d.orientation().map_err(|_| LOI)?;
        let mut x = image::DynamicImage::from_decoder(d).map_err(|_| LOI)?;
        if x.width() > o || x.height() > o {
            x = x.thumbnail(o, o);
        }
        x.apply_orientation(xoay);
        // Nền trong suốt thành trắng
        let x = x.to_rgba8();
        let mut nen = image::RgbaImage::from_pixel(x.width(), x.height(), image::Rgba([255; 4]));
        imageops::overlay(&mut nen, &x, 0, 0);
        nho.push(image::DynamicImage::ImageRgba8(nen).to_rgb8());
    }
    let ra = if mot {
        nho.remove(0)
    } else {
        // Mỗi hàng hai ảnh, ảnh nằm giữa phần của nó
        let (w, h) = (nho.iter().map(|x| x.width()).max().unwrap_or(1), nho.iter().map(|x| x.height()).max().unwrap_or(1));
        let hang = nho.len().div_ceil(2) as u32;
        let mut ra = image::RgbImage::from_pixel(2 * w + KHE, hang * h + (hang - 1) * KHE, image::Rgb([255; 3]));
        for (i, x) in nho.iter().enumerate() {
            let (c, d) = (i as u32 % 2, i as u32 / 2);
            imageops::overlay(&mut ra, x, (c * (w + KHE) + (w - x.width()) / 2) as i64, (d * (h + KHE) + (h - x.height()) / 2) as i64);
        }
        ra
    };
    let mut b = Vec::new();
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut b, 75).encode_image(&ra).map_err(|_| LOI)?;
    Ok(b)
}

#[cfg(test)]
mod tests {
    use super::super::xlsx::ten_o;
    use super::super::xlsx_tests::*;
    use super::*;

    const LINK: &str = "https://drive.google.com/file/d/ABC/view";

    fn sheet(ruot_dong: &str, them: &str) -> Vec<u8> {
        tep(&trang(&format!("<cols><col min=\"1\" max=\"3\" width=\"20\"/></cols><sheetData>{ruot_dong}</sheetData>{them}")), &[])
    }
    fn chu(o: &str, s: &str) -> String {
        format!("<c r=\"{o}\" t=\"inlineStr\"><is><t>{s}</t></is></c>")
    }
    fn can(o: O, chu: &str, mo_ta: &str) -> OCan {
        OCan { o, jpeg: jpeg(40, 30), thay: false, chu: chu.into(), doi_chieu: vec![(0, mo_ta.into())] }
    }
    fn anh(b: &[u8]) -> Vec<String> {
        let mut t = Tep::mo(b).unwrap();
        let tr = t.trang(TEN).unwrap();
        t.anh_co(&tr).unwrap().into_iter().map(|a| ten_o(a.o)).collect()
    }
    fn o(b: &[u8], d: usize, c: usize) -> String {
        crate::server::doc_bang::mot_trang(b.to_vec(), TEN, 100, 20).unwrap().dong.get(d).and_then(|r| r.get(c)).cloned().unwrap_or_default()
    }

    #[test]
    fn thay_link_bang_anh() {
        let g = sheet(
            &format!("<row r=\"2\">{}{}{}</row>", chu("A2", "Gãy chân"), chu("B2", LINK), chu("C2", "giữ")),
            "<hyperlinks><hyperlink ref=\"B2\" location=\"x\"/></hyperlinks>",
        );
        let (m, k) = lam(&g, TEN, &[can((1, 1), LINK, "Gãy  chân")]).unwrap();
        let m = m.unwrap();
        assert_eq!((k, anh(&m)), (vec![Ket::Xong], vec!["B2".to_string()]));
        assert_eq!((o(&m, 1, 0).as_str(), o(&m, 1, 1).as_str(), o(&m, 1, 2).as_str()), ("Gãy chân", "", "giữ"));
        let mut t = Tep::mo(&m).unwrap();
        let x = String::from_utf8(t.doc("xl/worksheets/sheet1.xml").unwrap()).unwrap();
        assert!(!x.contains("hyperlink"), "ô ảnh không còn bấm ra link: {x}");
        assert!(x.contains("ht=\"90\""), "dòng đủ cao để thấy ảnh: {x}");
        // Thêm ảnh cho ô app đã đặt: thay được; ô ảnh của người khác thì không
        let mut c = can((1, 1), "", "Gãy chân");
        assert_eq!(lam(&m, TEN, &[can((1, 1), "", "Gãy chân")]).unwrap(), (None, vec![Ket::CoAnh]));
        c.thay = true;
        c.jpeg = jpeg(50, 50);
        let (m2, k) = lam(&m, TEN, &[c]).unwrap();
        assert_eq!((k, anh(&m2.unwrap())), (vec![Ket::Xong], vec!["B2".to_string()]));
    }

    #[test]
    fn o_khong_duoc_dung_vao() {
        let g = sheet(
            &format!(
                "<row r=\"2\">{}{}</row><row r=\"3\">{}<c r=\"B3\"><f>IMAGE(\"x\")</f></c></row><row r=\"4\" hidden=\"1\">{}</row><row r=\"5\">{}</row><row r=\"6\">{}</row>",
                chu("A2", "a"), chu("B2", "ghi tay"), chu("A3", "b"), chu("A4", "c"), chu("A5", "d"), chu("A6", "e")
            ),
            "",
        );
        let (m, k) = lam(&g, TEN, &[can((1, 1), LINK, "a"), can((2, 1), "", "b"), can((3, 1), "", "c"), can((4, 1), "", "dòng khác"), can((5, 1), "", "e")]).unwrap();
        let m = m.unwrap();
        assert_eq!(k, [Ket::CoChu, Ket::CoChu, Ket::An, Ket::LechDong, Ket::Xong]);
        assert_eq!((anh(&m), o(&m, 1, 1).as_str()), (vec!["B6".to_string()], "ghi tay"));
        // Không có gì để đối chiếu dòng thì không chèn
        let mut c = can((5, 1), "", "");
        c.doi_chieu = vec![];
        assert_eq!(lam(&g, TEN, &[c]).unwrap(), (None, vec![Ket::LechDong]));
    }

    #[test]
    fn ghep_anh() {
        let mot = |w, h, m: [u8; 3]| {
            let mut b = Vec::new();
            image::RgbImage::from_pixel(w, h, image::Rgb(m)).write_to(&mut std::io::Cursor::new(&mut b), image::ImageFormat::Png).unwrap();
            b
        };
        let co = |b: &[u8]| xlsx::co_jpeg(b).unwrap();
        assert_eq!(co(&ghep(&[mot(1600, 800, [200, 0, 0])]).unwrap()), (640, 320));
        assert_eq!(co(&ghep(&[mot(100, 50, [0, 0, 0])]).unwrap()), (100, 50), "ảnh nhỏ giữ cỡ");
        let hai = ghep(&[mot(800, 800, [250, 0, 0]), mot(800, 800, [0, 0, 250])]).unwrap();
        let x = image::load_from_memory(&hai).unwrap().to_rgb8();
        assert!(x.width() > x.height(), "hai ảnh nằm cạnh nhau");
        let (t, p) = (x.get_pixel(x.width() / 4, x.height() / 2), x.get_pixel(x.width() * 3 / 4, x.height() / 2));
        assert!(t[0] > 200 && p[2] > 200, "đúng thứ tự: {t:?} {p:?}");
        let bon = ghep(&vec![mot(1600, 1200, [9, 9, 9]); 4]).unwrap();
        assert!(co(&bon).0 <= 640 && bon.len() < 100_000);
        assert!(ghep(&[b"rac".to_vec()]).is_err());
        assert!(ghep(&[]).is_err());
    }
}
