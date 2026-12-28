//! Đọc mã QR trong ảnh chụp từ camera, ngay trên máy người dùng (không gửi ảnh đi). Tìm ra mẫu và mã để mở form.

use crate::api::export::urlencode;
use crate::api::quet_qr::Quet;

/// Chữ trong mã QR đầu tiên đọc được. `xam`: ảnh xám, mỗi điểm một byte.
pub fn doc(rong: usize, cao: usize, xam: &[u8]) -> Option<String> {
    if rong < 21 || cao < 21 || xam.len() < rong * cao {
        return None;
    }
    let mut anh = rqrr::PreparedImage::prepare_from_greyscale(rong, cao, |x, y| xam[y * rong + x]);
    anh.detect_grids().into_iter().find_map(|g| g.decode().ok().map(|(_, chu)| chu))
}

/// Ảnh RGBA thành ảnh xám.
pub fn xam(rgba: &[u8]) -> Vec<u8> {
    rgba.as_chunks::<4>().0.iter().map(|p| ((p[0] as u32 * 77 + p[1] as u32 * 150 + p[2] as u32 * 29) >> 8) as u8).collect()
}

/// (mẫu, mã) trong địa chỉ `…/q/<mẫu>?m=<mã>`. Không xét tên miền: tem in ở địa chỉ cũ của app vẫn dùng được, vì luôn mở trong app này.
pub fn tach(chu: &str) -> Option<(String, String)> {
    let con = chu.trim().split_once("://")?.1.split_once("/q/")?.1;
    let (mau, hoi) = con.split_once('?')?;
    if mau.is_empty() || !mau.bytes().all(|b| b.is_ascii_alphanumeric()) {
        return None;
    }
    let ma = hoi.split(['&', '#']).find_map(|p| p.strip_prefix("m="))?;
    let ma = leptos_router::location::Url::unescape(ma);
    (!ma.is_empty()).then(|| (mau.to_string(), ma))
}

/// Trang mở sau khi quét: một form thì vào thẳng form, nhiều form thì sang danh sách để chọn. `Err` = vì sao chưa mở được.
pub fn noi_den(k: &Quet, mau: &str) -> Result<String, String> {
    if !k.loi.is_empty() {
        return Err(if k.ma.is_empty() { k.loi.clone() } else { format!("{}: {}", k.ma, k.loi) });
    }
    let q = format!("/q/{}?m={}", urlencode(mau), urlencode(&k.ma));
    Ok(match (&k.form[..], &k.tu_tao[..]) {
        ([mot], []) => mot.1.clone(),
        ([], [mot]) => format!("{q}&f={}", mot.0),
        _ => q,
    })
}

#[cfg(all(test, feature = "ssr"))]
mod tests {
    use super::*;
    use crate::server::ma_qr::ve::{noi_dung, Ma};

    #[test]
    fn quet_tem_ra_dung_mau_va_ma() {
        let chu = noi_dung("https://ky-thuat.example.com", "K7M2QX", "Máy bơm/ 2&3");
        let m = Ma::tao(chu.clone()).unwrap();
        // Mã nằm lệch trong khung camera, nền xám
        let (c, rong, cao) = (300, 640, 480);
        let d = m.diem(c);
        let mut rgba = vec![200u8; rong * cao * 4];
        for y in 0..c {
            for x in 0..c {
                let i = ((y + 90) * rong + x + 210) * 4;
                rgba[i..i + 3].fill(d[y * c + x]);
            }
        }
        assert_eq!(doc(rong, cao, &xam(&rgba)).as_deref(), Some(chu.as_str()));
        assert_eq!(tach(&chu), Some(("K7M2QX".into(), "Máy bơm/ 2&3".into())));
        assert_eq!(doc(rong, cao, &vec![200; rong * cao]), None);
        assert_eq!(doc(0, 0, &[]), None);
    }

    #[test]
    fn chi_nhan_ma_cua_app() {
        assert_eq!(tach("http://dia-chi-cu.example.com/q/K7M2QX?m=A1"), Some(("K7M2QX".into(), "A1".into())));
        for x in ["", "A1", "https://xau.example.com/abc", "https://a.example.com/q/K7?x=1", "https://a.example.com/q/../x?m=1", "https://a.example.com/q/K7?m="] {
            assert_eq!(tach(x), None, "{x}");
        }
    }

    #[test]
    fn mot_form_thi_vao_thang() {
        let co_san = |n: usize| (0..n).map(|i| (format!("F{i}"), format!("/f{i}"))).collect::<Vec<_>>();
        let tt = |n: usize| (0..n).map(|i| (format!("id{i}"), format!("T{i}"), false)).collect::<Vec<_>>();
        let di = |a, b| noi_den(&Quet { ma: "A 1".into(), form: co_san(a), tu_tao: tt(b), ..Default::default() }, "K7").unwrap();
        assert_eq!(di(1, 0), "/f0");
        assert_eq!(di(0, 1), "/q/K7?m=A%201&f=id0");
        assert_eq!(di(1, 1), "/q/K7?m=A%201");
        assert_eq!(noi_den(&Quet { ma: "A1".into(), loi: "Mã này đang tắt.".into(), ..Default::default() }, "K7"), Err("A1: Mã này đang tắt.".into()));
    }
}
