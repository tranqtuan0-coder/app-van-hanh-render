//! Thêm nhiều nguồn đồng bộ một lượt: nhận từng tab của các Google Sheet vừa dán có đúng loại nguồn đang thêm không.

use std::collections::BTreeMap;

use sqlx::types::Uuid;
use sqlx::PgPool;

use super::import::text::clean;
use super::nhieu_bang::{ke_cot, nhan_chung, xem};
use super::sheet_sources::{self, SheetSourceRow};
use super::sheet_sync::parse::{bao_cao_cot, classify_refusal, parse_date, Kind};
use super::sheets::{column_letter, range_tab, GoogleApp};
use crate::api::du_lieu_chung::{Cot, KIND};
use crate::api::nhieu_bang::{TabXem, TepXem, DAU_TAM};

/// Vùng đọc của tab: ít nhất tới cột Z, bảng rộng hơn thì tới cột tiêu đề cuối.
pub fn vung(tab: &str, luoi: &[Vec<String>]) -> String {
    let rong = luoi.iter().map(Vec::len).max().unwrap_or(0).max(26);
    format!("'{}'!A:{}", tab.replace('\'', "''"), column_letter(rong - 1))
}

fn thieu(cot: &[String]) -> String {
    let con = cot.len().saturating_sub(4);
    format!("Thiếu cột: {}{}.", cot[..cot.len() - con].join(", "), if con > 0 { format!(" và {con} cột nữa") } else { String::new() })
}

/// Dòng tiêu đề hợp nhất trong các dòng đầu và vì sao chưa dùng được (rỗng = dùng được).
fn cot_can(kind: &str, luoi: &[Vec<String>]) -> Option<(usize, usize, String)> {
    (1..=luoi.len() as i32)
        .filter_map(|h| {
            let (sai_loai, r) = match Kind::parse(kind) {
                Some(k) => {
                    let (ma, r) = classify_refusal(k, luoi, h);
                    (ma == super::import::report::IssueCode::WrongSheet, r)
                }
                None => (false, bao_cao_cot(&crate::nang_luong::cot::theo_kind(kind)?.cot_sheet(), luoi, h)),
            };
            let r = r.filter(|r| r.matched > 0)?;
            let loi = if sai_loai { "Đây không phải bảng danh sách thiết bị.".into() } else if r.missing_required.is_empty() { String::new() } else { thieu(&r.missing_required) };
            Some((h as usize, r.matched, loi))
        })
        // Cùng số cột khớp thì lấy dòng trên
        .rev()
        .max_by_key(|x| (x.2.is_empty(), x.1))
}

fn nhan(kind: &str, tab: &str, luoi: &[Vec<String>]) -> TabXem {
    let mut x = nhan_chung(tab, luoi);
    if kind == "banquet" {
        // Đọc theo vị trí cột, không theo tên tiêu đề
        if !luoi.iter().any(|r| r.get(2).is_some_and(|c| parse_date(c).is_some())) {
            return TabXem::khong_lay(tab, "Các dòng đầu không có ngày ở cột C. Lịch Banquet cần C = ngày, D = giờ, E = sự kiện, F = số khách, G = sảnh.");
        }
        x = TabXem { ten: tab.into(), kieu: "Lịch Banquet".into(), hang: 1, ..Default::default() };
    } else if x.loi.is_empty() {
        match cot_can(kind, luoi) {
            None => return TabXem::khong_lay(tab, "Không có cột nào của loại dữ liệu này."),
            Some((_, _, loi)) if !loi.is_empty() => return TabXem::khong_lay(tab, loi),
            Some((h, n, _)) => (x.hang, x.kieu) = (h, format!("Khớp {n} cột, tiêu đề ở hàng {h}")),
        }
    }
    x.kem.insert("vung".into(), vung(tab, luoi));
    x
}

/// Tab đã là nguồn cùng loại: báo tên nguồn đó.
fn da_co<'a>(ds: &'a [SheetSourceRow], id: &str, tab: &str) -> Option<&'a str> {
    ds.iter().find(|s| s.sheet_id == id && range_tab(&s.sheet_range).is_some_and(|t| t.eq_ignore_ascii_case(tab))).map(|s| s.label.as_str())
}

/// Nguồn khai không ghi tên tab thì app đọc tab đầu tiên của file.
fn danh_dau(tep: &mut [TepXem], ds: &[SheetSourceRow]) {
    for f in tep {
        for (i, t) in f.tab.iter_mut().enumerate() {
            let dau = || ds.iter().find(|s| i == 0 && s.sheet_id == f.link && range_tab(&s.sheet_range).is_none()).map(|s| s.label.as_str());
            if let Some(ten) = da_co(ds, &f.link, &t.ten).or_else(dau) {
                t.loi = format!("Đã là nguồn “{ten}”.");
            }
        }
    }
}

/// Chỉ nhận Google Sheet: nguồn đồng bộ đọc lại nhiều lần, file trên máy thì không đọc lại được.
fn chi_sheet(links: &str) -> String {
    links.split_whitespace().filter(|l| !l.starts_with(DAU_TAM)).collect::<Vec<_>>().join("\n")
}

pub async fn nguon(pool: &PgPool, me: Uuid, kind: &str, links: &str) -> Result<Vec<TepXem>, sqlx::Error> {
    if let Some(so) = crate::the_tu_tao::so_cua(kind) {
        let Some(t) = super::the_tu_tao::mot(pool, so).await? else { return Ok(vec![]) };
        return nguon_voi(pool, me, kind, links, |tab, luoi| nhan_the(&t.the, tab, luoi)).await;
    }
    nguon_voi(pool, me, kind, links, |tab, luoi| nhan(kind, tab, luoi)).await
}

/// Tab của thẻ tự tạo: có cột trùng ô của thẻ.
fn nhan_the(the: &crate::the_tu_tao::TheTuTao, tab: &str, luoi: &[Vec<String>]) -> TabXem {
    let mut x = nhan_chung(tab, luoi);
    if x.loi.is_empty() {
        let c = super::the_nguon::tim(the, luoi, 0);
        let loi = super::the_nguon::loi_cot(the, c.as_ref());
        match c.filter(|_| loi.is_empty()) {
            None => return TabXem::khong_lay(tab, loi),
            Some(c) => (x.hang, x.kieu) = (c.hang + 1, format!("Khớp {} cột, tiêu đề ở hàng {}", c.cot.len(), c.hang + 1)),
        }
    }
    x.kem.insert("vung".into(), vung(tab, luoi));
    x
}

/// Như `nguon`, nơi gọi tự nhận tab (Vật tư ở khối thẻ).
pub async fn nguon_voi(pool: &PgPool, me: Uuid, kind: &str, links: &str, nhan: impl Fn(&str, &[Vec<String>]) -> TabXem) -> Result<Vec<TepXem>, sqlx::Error> {
    let ds: Vec<_> = sheet_sources::list(pool).await?.into_iter().filter(|s| s.kind == kind).collect();
    let mut tep = xem(pool, GoogleApp::from_source_kind(kind), me, &chi_sheet(links), |_, t, l| nhan(t, l)).await;
    danh_dau(&mut tep, &ds);
    Ok(tep)
}

/// Dữ liệu chung: ghép cột tự động theo tên tiêu đề. `kem.ghep` = các cột đã ghép, dạng JSON.
fn nhan_dlc(cot: &[Cot], tab: &str, luoi: &[Vec<String>]) -> TabXem {
    let mut x = nhan_chung(tab, luoi);
    if !x.loi.is_empty() {
        return x;
    }
    let tot = luoi
        .iter()
        .enumerate()
        .map(|(i, r)| {
            let ghep = super::du_lieu_chung::nguon::goi_y(cot, &r.iter().map(|c| clean(c)).filter(|c| !c.is_empty()).collect::<Vec<_>>());
            let thieu: Vec<String> = cot.iter().filter(|c| c.bat_buoc && !ghep.contains_key(&c.key)).map(|c| c.ten.clone()).collect();
            (i, ghep, thieu)
        })
        .rev()
        .max_by_key(|(_, g, t)| (t.is_empty(), g.len()));
    let Some((i, ghep, thieu)) = tot.filter(|t| !t.1.is_empty()) else { return TabXem::khong_lay(tab, "Không có tiêu đề nào giống cột của danh sách này. Thêm bằng “+ Thêm nguồn” để tự ghép cột.") };
    if !thieu.is_empty() {
        return TabXem::khong_lay(tab, format!("Chưa nhận ra cột: {}. Thêm bằng “+ Thêm nguồn” để tự ghép cột.", thieu.join(", ")));
    }
    let doi: Vec<String> = cot.iter().filter_map(|c| ghep.get(&c.key).map(|h| if *h == c.ten { h.clone() } else { format!("{} ← {h}", c.ten) })).collect();
    x.kieu = format!("Ghép được {}", ke_cot(&doi));
    x.hang = i + 1;
    x.kem = BTreeMap::from([("ghep".to_string(), serde_json::to_string(&ghep).unwrap_or_default())]);
    x
}

pub async fn dlc(pool: &PgPool, me: Uuid, danh_sach: &str, links: &str) -> Result<Vec<TepXem>, sqlx::Error> {
    let h = match Uuid::parse_str(danh_sach) {
        Ok(id) => super::du_lieu_chung::danh_sach::mot(pool, id).await?,
        Err(_) => None,
    };
    let Some(h) = h else { return Ok(vec![TepXem { ten: "Danh sách".into(), loi: "Không tìm thấy danh sách. Tải lại trang.".into(), ..Default::default() }]) };
    let co: Vec<Uuid> = super::du_lieu_chung::danh_sach::nguon(pool, Some(h.id)).await?.into_iter().map(|n| n.1).collect();
    let ds: Vec<_> = sheet_sources::list(pool).await?.into_iter().filter(|s| s.kind == KIND && co.contains(&s.id)).collect();
    let cot = h.cot();
    let mut tep = xem(pool, GoogleApp::CommonData, me, &chi_sheet(links), |_, t, l| nhan_dlc(&cot, t, l)).await;
    danh_dau(&mut tep, &ds);
    Ok(tep)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn luoi(d: &[&[&str]]) -> Vec<Vec<String>> {
        d.iter().map(|r| r.iter().map(|c| c.to_string()).collect()).collect()
    }

    #[test]
    fn nguon_theo_loai() {
        let can: Vec<&str> = super::super::sheet_sync::parse::expected_headers(Kind::MaintenanceLog).iter().map(|c| c.0).collect();
        let gia = vec!["x"; can.len()];
        let t = nhan("maintenance_log", "T'11", &luoi(&[&["LỊCH SỬ"], &can, &gia]));
        assert_eq!((t.loi.as_str(), t.hang, t.kem["vung"].as_str()), ("", 2, "'T''11'!A:Z"));
        let bat_buoc = super::super::sheet_sync::parse::expected_headers(Kind::MaintenanceLog).into_iter().find(|c| c.1).unwrap().0;
        let thieu: Vec<&str> = can.iter().copied().filter(|c| *c != bat_buoc).collect();
        let t = nhan("maintenance_log", "T", &luoi(&[&thieu, &gia]));
        assert!(t.loi.contains(bat_buoc), "{}", t.loi);
        assert!(!nhan("maintenance_log", "T", &luoi(&[&["Mùa", "Kwh"], &["a", "1"]])).loi.is_empty());
    }

    #[test]
    fn banquet_theo_vi_tri_cot() {
        let t = nhan("banquet", "T1", &luoi(&[&["", "", "NGÀY", "GIỜ"], &["", "", "05/01/2026", "18:00", "Tiệc", "100", "A"]]));
        assert_eq!((t.loi.as_str(), t.hang), ("", 1));
        assert!(nhan("banquet", "T1", &luoi(&[&["Ngày", "Giờ"], &["05/01/2026", "18:00"]])).loi.contains("cột C"));
    }

    #[test]
    fn dlc_tu_ghep_cot() {
        let cot = crate::api::du_lieu_chung::cot_goc(None);
        let t = nhan_dlc(&cot, "Kho", &luoi(&[&["DANH SÁCH", "", ""], &["STT", "Mã vật tư", "Tên vật tư", "Quy cách"], &["1", "A1", "Bơm", "x"]]));
        assert_eq!((t.loi.as_str(), t.hang), ("", 2), "{t:?}");
        let g: BTreeMap<String, String> = serde_json::from_str(&t.kem["ghep"]).unwrap();
        assert_eq!((g["ma"].as_str(), g["ten"].as_str()), ("Mã vật tư", "Tên vật tư"));
        // Bảng kiểm kê có cả mã lượt và mã hàng: lấy mã hàng
        let t = nhan_dlc(&cot, "KK", &luoi(&[&["ID KIỂM KÊ", "ID HANG", "TÊN THIẾT BỊ"], &["1", "D1", "Ổ cắm"]]));
        assert_eq!(serde_json::from_str::<BTreeMap<String, String>>(&t.kem["ghep"]).unwrap()["ma"], "ID HANG");
        assert!(!nhan_dlc(&cot, "X", &luoi(&[&["Mùa", "Kwh"], &["a", "1"]])).loi.is_empty());
    }

    #[test]
    fn rong_hon_cot_z() {
        assert_eq!(vung("A", &[vec![String::new(); 30]]), "'A'!A:AD");
    }
}
