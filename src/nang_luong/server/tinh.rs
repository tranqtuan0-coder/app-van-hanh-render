//! Các cột file không có, người dùng chọn "Tính trên app" (28/12/2026). Thuần. Chỉ tính trong app, không ghi lên file.

use super::doc_sheet::{van_de, NgaySo};
use crate::api::ghep_cot::{la_tinh, so_viet, Ghep};
use crate::api::import::IssueDto;
use crate::nang_luong::cot::{CachSo, FileNangLuong};
use crate::server::import::report::IssueCode;

/// Bỏ phần lẻ vụn của phép trừ, nhân số thực.
fn gon(x: f64) -> f64 {
    (x * 1e6).round() / 1e6
}

/// Điền vào `ngay` (dòng trong file, số liệu; cũ trước). `cot_ngay` để chỉ ô ở Chi tiết lỗi.
/// SỰ KIỆN, SỐ LINE SẢNH lấy từ Lịch tiệc lúc xem (`kiem::Lich`) nên không lưu ở đây.
pub fn tinh(f: &FileNangLuong, ghep: &Ghep, ngay: &mut [(usize, NgaySo)], cot_ngay: usize) -> Vec<IssueDto> {
    let mut loi = Vec::new();
    // Có trong file hoặc tính được; cột người dùng bỏ qua thì không cộng
    let co = |k: &usize| ghep.get(f.so[*k].sheet).is_some_and(|v| !v.is_empty());
    for (k, cot) in f.so.iter().enumerate() {
        let (Some(tham_so), Some(cach)) = (ghep.get(cot.sheet).and_then(|v| la_tinh(v)), f.cach_so(k)) else { continue };
        let he_so = so_viet(tham_so);
        let mut truoc: Option<(chrono::NaiveDate, f64)> = None;
        for (dong, n) in ngay.iter_mut() {
            let so = |a: usize| n.so.get(a).copied().flatten();
            let v = match cach {
                CachSo::Chenh(a) => match so(a) {
                    None => None,
                    Some(nay) => {
                        let cu = truoc.replace((n.ngay, nay));
                        let mut bao = |cau: String| loi.push(van_de(*dong, cot_ngay, "WARNING", n.ngay.format("%d/%m/%Y").to_string(), cau, IssueCode::Other));
                        match cu {
                            Some((d, x)) if nay < x => {
                                bao(format!("{} nhỏ hơn ngày {}: không tính {} ngày này", f.so[a].sheet, d.format("%d/%m/%Y"), cot.sheet));
                                None
                            }
                            Some((d, x)) => {
                                if (n.ngay - d).num_days() > 1 {
                                    bao(format!("{} tính từ ngày {} đến nay vì các ngày ở giữa chưa có chỉ số", cot.sheet, d.format("%d/%m/%Y")));
                                }
                                he_so.map(|h| (nay - x) * h)
                            }
                            None => None,
                        }
                    }
                },
                CachSo::Cong(ds) => ds.iter().any(co).then(|| ds.iter().copied().filter(|a| co(a)).map(so).sum::<Option<f64>>()).flatten(),
                CachSo::NhanGia(a) => so(a).zip(he_so).map(|(x, g)| x * g),
                CachSo::MotGia => he_so,
                CachSo::Nhan(a, b) => so(a).zip(so(b)).map(|(x, y)| x * y),
                CachSo::LichTiec => None,
            };
            n.so[k] = v.map(gon);
        }
    }
    loi
}
