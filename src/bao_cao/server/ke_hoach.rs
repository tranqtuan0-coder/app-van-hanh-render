//! Việc của kỳ tiếp, đọc từ các thẻ: bảo trì theo kế hoạch, tiệc, phiếu sửa chữa chưa đóng, hồ sơ sắp hết hạn, vật tư hết. Chỉ đọc.

use std::collections::BTreeMap;

use futures_util::future::join_all;
use leptos::prelude::ServerFnError;

use super::nguon::doc_khoa;
use crate::bao_cao::api::NhomViec;
use crate::bao_cao::kieu::*;
use crate::bao_cao::tinh::{doc_ngay, Bang};
use crate::components::ui::day::Day;
use crate::server::auth::users::AuthUser;

/// (bộ số, tên nhóm việc, đọc ở kỳ tiếp thay vì kỳ báo cáo, cách ra việc)
type Nhom = (&'static str, &'static str, bool, fn(&Bang, Day) -> Vec<ViecKH>);
const NHOM: [Nhom; 6] = [
    ("baotri.viec", "Bảo trì theo kế hoạch", true, bao_tri),
    ("baotri.viec", "Bảo trì trễ hạn, làm bù", false, bao_tri_tre),
    ("suachua.phieu", "Phiếu sửa chữa chưa đóng", false, sua_chua),
    ("events.tiec", "Tiệc", true, tiec),
    ("hoso.danh_sach", "Hồ sơ cần gia hạn", false, ho_so),
    ("vattu.ton", "Vật tư cần bổ sung", false, vat_tu),
];

/// Đọc theo tên cột; không có cột thì chữ rỗng.
fn o<'a>(b: &Bang, d: &'a [String], ten: &str) -> &'a str {
    b.vi_tri(ten).and_then(|i| d.get(i)).map_or("", |v| v.trim())
}

fn gon(s: String) -> String {
    s.chars().take(160).collect()
}

fn ngay_ngan(d: Day) -> String {
    format!("{:02}/{:02}", d.day, d.month)
}

/// Gộp việc bảo trì theo nhóm thiết bị: số lượt, từ ngày đến ngày. Nhóm một lượt thì ghi tên thiết bị.
fn gop_bao_tri(b: &Bang, tre: bool) -> Vec<ViecKH> {
    let mut nhom: BTreeMap<&str, Vec<(Option<Day>, &Vec<String>)>> = BTreeMap::new();
    for d in b.dong.iter().filter(|d| !tre || o(b, d, "Tình trạng") == "Trễ hạn") {
        nhom.entry(o(b, d, "Nhóm")).or_default().push((doc_ngay(o(b, d, "Ngày")), d));
    }
    let mut v: Vec<(Option<Day>, ViecKH)> = nhom
        .into_iter()
        .map(|(ten, ds)| {
            let (dau, cuoi) = (ds.iter().filter_map(|x| x.0).min(), ds.iter().filter_map(|x| x.0).max());
            let luc = match (dau, cuoi) {
                _ if tre => String::new(),
                (Some(a), Some(z)) if a != z => format!("{} – {}", ngay_ngan(a), ngay_ngan(z)),
                (Some(a), _) => ngay_ngan(a),
                _ => String::new(),
            };
            let lam = if tre { "Làm bù bảo trì" } else { "Bảo trì" };
            let viec = match ds.as_slice() {
                [(_, d)] => format!("{lam} {} ({})", o(b, d, "Tên thiết bị"), o(b, d, "ID thiết bị")),
                _ => format!("{lam} {}: {} lượt", if ten.is_empty() { "thiết bị chưa có nhóm" } else { ten }, ds.len()),
            };
            let ghi = if tre { dau.map_or(String::new(), |d| format!("Trễ từ {}", ngay_ngan(d))) } else { String::new() };
            (dau, ViecKH { viec: gon(viec), luc, ghi, ..Default::default() })
        })
        .collect();
    v.sort_by_key(|x| x.0);
    v.into_iter().map(|x| x.1).collect()
}

fn bao_tri(b: &Bang, _: Day) -> Vec<ViecKH> {
    gop_bao_tri(b, false)
}

fn bao_tri_tre(b: &Bang, _: Day) -> Vec<ViecKH> {
    gop_bao_tri(b, true)
}

fn sua_chua(b: &Bang, _: Day) -> Vec<ViecKH> {
    b.dong
        .iter()
        .filter(|d| o(b, d, "NGÀY ĐÓNG").is_empty())
        .map(|d| ViecKH { viec: gon(format!("Xử lý {} ({})", o(b, d, "ĐỐI TƯỢNG"), o(b, d, "MÃ PHIẾU"))), ai: gon(o(b, d, "NGƯỜI SỬA").into()), ghi: gon(o(b, d, "TRẠNG THÁI").into()), ..Default::default() })
        .collect()
}

fn tiec(b: &Bang, _: Day) -> Vec<ViecKH> {
    let mut v: Vec<(Option<Day>, ViecKH)> = b
        .dong
        .iter()
        .map(|d| {
            let ngay = doc_ngay(o(b, d, "NGÀY"));
            let khach = o(b, d, "SỐ KHÁCH");
            let ten = [o(b, d, "TIỆC"), o(b, d, "TÊN DỰ KIẾN")].into_iter().find(|t| !t.is_empty()).unwrap_or("chưa có tên");
            let ghi = [o(b, d, "SẢNH").to_string(), if matches!(khach, "" | "0") { String::new() } else { format!("{khach} khách") }].into_iter().filter(|x| !x.is_empty()).collect::<Vec<_>>().join(" · ");
            (ngay, ViecKH { viec: gon(format!("Phục vụ tiệc {ten}")), luc: ngay.map(ngay_ngan).unwrap_or_default(), ghi: gon(ghi), ..Default::default() })
        })
        .collect();
    v.sort_by_key(|x| x.0);
    v.into_iter().map(|x| x.1).collect()
}

/// Hồ sơ hết hạn trước hoặc trong kỳ tiếp.
fn ho_so(b: &Bang, het_ky: Day) -> Vec<ViecKH> {
    let mut v: Vec<(Day, ViecKH)> = b
        .dong
        .iter()
        .filter_map(|d| {
            let han = doc_ngay(o(b, d, "HIỆU LỰC ĐẾN")).filter(|h| *h <= het_ky)?;
            Some((han, ViecKH { viec: gon(format!("Gia hạn {}", o(b, d, "DANH MỤC"))), luc: format!("Hạn {}", han.dmy()), ghi: gon(o(b, d, "LOẠI").into()), ..Default::default() }))
        })
        .collect();
    v.sort_by_key(|x| x.0);
    v.into_iter().map(|x| x.1).collect()
}

fn vat_tu(b: &Bang, _: Day) -> Vec<ViecKH> {
    b.dong
        .iter()
        .filter(|d| matches!(o(b, d, "Tình trạng"), "Hết" | "Sắp hết"))
        .map(|d| {
            let con = o(b, d, "Còn");
            ViecKH { viec: gon(format!("Bổ sung {}", o(b, d, "Tên vật tư"))), ghi: gon(format!("{}, còn {} {}", o(b, d, "Tình trạng"), if con.is_empty() { "0" } else { con }, o(b, d, "Đơn vị tính"))), ..Default::default() }
        })
        .collect()
}

/// Việc của kỳ tiếp theo từng thẻ. `chi`: chỉ lấy của các bộ số này. Thẻ không được xem thì không có trong danh sách.
pub async fn cac_nhom(u: &AuthUser, ky: KyBaoCao, chi: Option<&[String]>) -> Vec<NhomViec> {
    let sau = ky.sau();
    let thang = *sau.thang().end();
    let het_ky = Day { year: sau.nam, month: thang, day: crate::components::ui::day::days_in_month(sau.nam, thang) };
    let can: Vec<&Nhom> = NHOM.iter().filter(|n| chi.is_none_or(|c| c.iter().any(|k| k == n.0))).collect();
    let mut ra = Vec::new();
    // Ba bộ một lượt, không chiếm hết kết nối database
    for lo in can.chunks(3) {
        let doc = join_all(lo.iter().map(|n| doc_khoa(u, n.0, if n.2 { sau } else { ky }))).await;
        for (n, r) in lo.iter().zip(doc) {
            let (viec, loi) = match r {
                Ok(None) => continue,
                Ok(Some(b)) => match n.3(&b, het_ky) {
                    v if v.is_empty() => continue,
                    v => (v, String::new()),
                },
                Err(e) => (vec![], crate::components::ui::err_text(&e)),
            };
            ra.push(NhomViec { ten: n.1.into(), viec: viec.into_iter().map(|v| ViecKH { bo: n.0.into(), ..v }).collect(), loi });
        }
    }
    ra
}

/// Đổi kỳ: việc tự gõ giữ lại, việc của các thẻ đang dùng lấy lại theo kỳ mới.
pub async fn theo_ky(u: &AuthUser, n: &mut NoiDung) -> Result<(), ServerFnError> {
    let mut bo: Vec<String> = n.slide.iter().flat_map(|s| &s.viec).map(|v| v.bo.clone()).filter(|b| !b.is_empty()).collect();
    bo.sort_unstable();
    bo.dedup();
    if bo.is_empty() {
        return Ok(());
    }
    let nhom = cac_nhom(u, n.ky, Some(&bo)).await;
    if let Some(l) = nhom.iter().find(|x| !x.loi.is_empty()) {
        return Err(ServerFnError::new(format!("{}: {}", l.ten, l.loi)));
    }
    let mut moi: Vec<ViecKH> = nhom.into_iter().flat_map(|x| x.viec).collect();
    let mut da_dat: Vec<String> = Vec::new();
    let mut ra: Vec<Slide> = Vec::new();
    for s in std::mem::take(&mut n.slide) {
        if s.hien != Hien::KeHoach || s.viec.is_empty() {
            ra.push(s);
            continue;
        }
        let cua: Vec<String> = s.viec.iter().map(|v| v.bo.clone()).filter(|b| !b.is_empty() && !da_dat.contains(b)).collect();
        let mut v: Vec<ViecKH> = s.viec.iter().filter(|v| v.bo.is_empty()).cloned().collect();
        let dau = v.len();
        moi.retain(|m| {
            let lay = cua.contains(&m.bo);
            if lay {
                v.push(m.clone());
            }
            !lay
        });
        // Việc của thẻ đứng trước, việc tự gõ ở cuối
        v.rotate_left(dau);
        da_dat.extend(cua.iter().cloned());
        // Slide nối tiếp của cùng nhóm đã gộp vào slide trước
        if v.is_empty() && cua.is_empty() {
            continue;
        }
        let mut ds = slide_ke_hoach(&s, v);
        ds[0].id = s.id;
        ra.extend(ds);
    }
    ra.truncate(SLIDE_TOI_DA);
    n.slide = ra;
    for i in 0..n.slide.len() {
        if n.slide[i].id == 0 {
            n.slide[i].id = n.id_moi();
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bao_cao::tinh::nhan_cot;

    fn bang(cot: &[&str], dong: &[&[&str]]) -> Bang {
        nhan_cot(cot.iter().map(|c| c.to_string()).collect(), dong.iter().map(|d| d.iter().map(|x| x.to_string()).collect()).collect(), &[])
    }

    #[test]
    fn viec_cua_tung_the() {
        let het = Day { year: 2027, month: 1, day: 31 };
        let bt = bang(
            &["ID thiết bị", "Tên thiết bị", "Nhóm", "Ngày", "Tình trạng", "Trễ (ngày)"],
            &[&["B-02", "Bơm 2", "Bơm", "20/01/2027", "Sắp đến hạn", ""], &["B-01", "Bơm 1", "Bơm", "05/01/2027", "Trễ hạn", "2"], &["Q-01", "Quạt 1", "Quạt", "03/01/2027", "Sắp đến hạn", ""]],
        );
        let v = bao_tri(&bt, het);
        assert_eq!((v[0].viec.as_str(), v[0].luc.as_str()), ("Bảo trì Quạt 1 (Q-01)", "03/01"));
        assert_eq!((v[1].viec.as_str(), v[1].luc.as_str()), ("Bảo trì Bơm: 2 lượt", "05/01 – 20/01"));
        let v = bao_tri_tre(&bt, het);
        assert_eq!((v.len(), v[0].viec.as_str(), v[0].ghi.as_str()), (1, "Làm bù bảo trì Bơm 1 (B-01)", "Trễ từ 05/01"));
        let hs = bang(&["DANH MỤC", "LOẠI", "HIỆU LỰC ĐẾN"], &[&["Thang máy", "Kiểm định", "15/01/2027"], &["PCCC", "Kiểm định", "15/06/2027"], &["Nồi hơi", "", "01/12/2026"]]);
        assert_eq!(ho_so(&hs, het).iter().map(|v| v.viec.as_str()).collect::<Vec<_>>(), ["Gia hạn Nồi hơi", "Gia hạn Thang máy"]);
        let sc = bang(&["MÃ PHIẾU", "TRẠNG THÁI", "ĐỐI TƯỢNG", "NGƯỜI SỬA", "NGÀY ĐÓNG"], &[&["SC-1", "Đang sửa", "Cửa", "KTV 1", ""], &["SC-2", "Đã đóng", "Bàn", "KTV 2", "02/12 10:00"]]);
        let v = sua_chua(&sc, het);
        assert_eq!((v.len(), v[0].viec.as_str(), v[0].ai.as_str()), (1, "Xử lý Cửa (SC-1)", "KTV 1"));
    }
}
