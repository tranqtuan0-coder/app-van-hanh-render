//! Luật của Đổi ID thiết bị: kiểm tra bảng đang soạn và gợi ý ID theo mẫu `đầu mã-nhóm-cột lọc đang chọn-4 số` (30/12/2026, thay mẫu 4 phần 24/12).
//! Đầu mã do người dùng chọn (28/12/2026, L064), không viết cứng.

use std::collections::{BTreeMap, HashMap, HashSet};

use sqlx::types::Uuid;

use crate::api::validate::{check_code, check_name};
use crate::server::import::text::clean;
use crate::server::ma_thiet_bi::{chu_dau, so_tiep_n, BangMa};

/// Đầu mã người dùng gõ → chữ in hoa; `None` = trống, có ký tự lạ hoặc quá 12 ký tự.
pub fn dau_ma(s: &str) -> Option<String> {
    let s = s.trim().to_uppercase();
    ((1..=12).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_uppercase() || b.is_ascii_digit())).then_some(s)
}

/// Đầu mã đang dùng nhiều nhất trong các ID đúng mẫu; chưa có ID nào đúng mẫu thì trống (để người dùng chọn).
pub fn dau_dang_dung(ds: &[Tb]) -> String {
    let mut dem: BTreeMap<&str, usize> = BTreeMap::new();
    for tb in ds {
        if let [dau, _, .., so] = tb.ma.split('-').collect::<Vec<_>>()[..] {
            if la_so(so) && dau_ma(dau).as_deref() == Some(dau) {
                *dem.entry(dau).or_default() += 1;
            }
        }
    }
    dem.into_iter().rev().max_by_key(|x| x.1).map(|x| x.0.to_string()).unwrap_or_default()
}

#[derive(Clone, Debug, PartialEq)]
pub struct Tb {
    pub id: Uuid,
    pub ma: String,
    pub ten: String,
    pub nhom: String,
    pub loai: String,
    pub vi_tri: String,
}

/// Một thiết bị sẽ đổi: ID, tên trước và sau (giữ nguyên thì trước = sau).
#[derive(Clone, Debug, PartialEq)]
pub struct Doi {
    pub id: Uuid,
    pub ma_cu: String,
    pub ma_moi: String,
    pub ten_cu: String,
    pub ten_moi: String,
}

/// Dòng đang soạn → thay đổi. `None` = để trống hoặc giống hệt hiện tại.
pub fn doi_cua(tb: &Tb, ma_moi: &str, ten_moi: &str) -> Option<Doi> {
    let giu = |moi: String, cu: &str| if moi.is_empty() { cu.to_string() } else { moi };
    let d = Doi { id: tb.id, ma_cu: tb.ma.clone(), ten_cu: tb.ten.clone(), ma_moi: giu(clean(ma_moi).to_uppercase(), &tb.ma), ten_moi: giu(clean(ten_moi), &tb.ten) };
    (d.ma_cu != d.ma_moi || d.ten_cu != d.ten_moi).then_some(d)
}

/// Lỗi của từng thiết bị sẽ đổi. `la` = các ID (in hoa) đang có ở nơi khác mà không thuộc thiết bị nào trong danh sách:
/// thiết bị đã ẩn, lịch sử chưa có thiết bị.
pub fn loi(ds: &[Tb], doi: &[Doi], bang: &BangMa, la: &HashSet<String>) -> HashMap<Uuid, String> {
    let dang: HashMap<String, &Tb> = ds.iter().map(|t| (t.ma.to_uppercase(), t)).collect();
    let mut ve: HashMap<&str, Vec<&Doi>> = HashMap::new();
    for d in doi.iter().filter(|d| d.ma_moi != d.ma_cu) {
        ve.entry(&d.ma_moi).or_default().push(d);
    }
    let xet = |d: &Doi| -> Option<String> {
        if d.ten_moi != d.ten_cu {
            if let Err(m) = check_name(&d.ten_moi) {
                return Some(m);
            }
        }
        if d.ma_moi == d.ma_cu {
            return None;
        }
        if let Err(m) = check_code(&d.ma_moi) {
            return Some(m);
        }
        let khac: Vec<&str> = ve[d.ma_moi.as_str()].iter().filter(|x| x.id != d.id).map(|x| x.ma_cu.as_str()).collect();
        if !khac.is_empty() {
            return Some(format!("Trùng ID mới với {}", khac.join(", ")));
        }
        let moi = d.ma_moi.to_uppercase();
        if let Some(t) = dang.get(&moi).filter(|t| t.id != d.id) {
            return Some(format!("ID này đang là của {}", t.ten));
        }
        let nay = bang.nay(&moi).to_uppercase();
        if nay != moi && nay != d.ma_cu.to_uppercase() {
            return Some(format!("ID này là ID cũ của {nay}"));
        }
        // ID cũ của chính thiết bị này thì dùng lại được
        (la.contains(&moi) && nay != d.ma_cu.to_uppercase()).then(|| "ID này đã có trong lịch sử hoặc của thiết bị đã ẩn".to_string())
    };
    doi.iter().filter_map(|d| xet(d).map(|m| (d.id, m))).collect()
}

pub const GHI_CHU: &str = "Giống ghi chú, không giống ID";

fn co_dau(ma: &str) -> bool {
    ma.chars().any(|c| c.is_alphabetic() && !c.is_ascii())
}

/// Chữ trong ô ID mới là ghi chú ("VP CŨ"), không phải ID: chữ có dấu, trong khi ID đang dùng không cái nào có dấu.
/// Nơi đặt ID có dấu thì không xét (ID viết kiểu nào cũng nhận, 28/12/2026).
pub fn la_ghi_chu(ds: &[Tb]) -> impl Fn(&str) -> bool {
    let quen = ds.iter().any(|t| co_dau(&t.ma));
    move |ma| !quen && co_dau(ma)
}

/// Phần chữ của ID: đầu mã, nhóm của thiết bị, rồi các cột lọc khác người dùng đang chọn (`TEC-DL`, `TEC-DL-VP`).
/// Không ghép tên thiết bị (người dùng, 30/12/2026).
pub(super) fn tien_to(dau: &str, nhom: &str, loc: &[&str]) -> String {
    let chu = std::iter::once(nhom).chain(loc.iter().copied()).map(|s| chu_dau(s, 2).chars().take(4).collect::<String>());
    std::iter::once(dau.to_string()).chain(chu.filter(|s| !s.is_empty())).collect::<Vec<_>>().join("-")
}

fn la_so(s: &str) -> bool {
    matches!(s.len(), 4 | 5) && s.bytes().all(|b| b.is_ascii_digit())
}

/// Đúng phần chữ `dau`, số 4 chữ số; giữa hai phần có thể còn chữ của cột lọc khác (`TEC-DL-VP-0001` với `TEC-DL`).
fn dung_mau(ma: &str, dau: &str) -> bool {
    let Some(s) = ma.strip_prefix(dau).and_then(|s| s.strip_prefix('-')) else { return false };
    let (giua, so) = s.rsplit_once('-').unwrap_or(("", s));
    so.len() == 4 && la_so(so) && giua.bytes().all(|b| b.is_ascii_uppercase() || b == b'-')
}

/// ID đang soạn là do Gợi ý ID điền (mẫu này hay mẫu 4 phần cũ), không phải gõ tay: bấm gợi ý lại thì thay được.
pub fn la_goi_y(ma: &str, nhom: &str) -> bool {
    let p: Vec<&str> = ma.split('-').collect();
    let chu = chu_dau(nhom, 2);
    p.len() >= 3 && la_so(p[p.len() - 1]) && dau_ma(p[0]).is_some() && (chu.is_empty() || p[1] == chu)
}

/// ID gợi ý cho các thiết bị trong `chon` (theo thứ tự ID cũ). `da_co` = mọi ID không được dùng lại.
/// Thiết bị đã đúng mẫu thì bỏ qua; từng có ID đúng mẫu (đã trả lại như cũ) thì lấy lại ID đó.
pub fn goi_y(dau_ma: &str, loc: &[&str], chon: &[&Tb], mut da_co: Vec<String>, bang: &BangMa) -> Vec<(Uuid, String)> {
    let mut ra = Vec::new();
    for tb in chon {
        let dau = tien_to(dau_ma, &tb.nhom, loc);
        if dung_mau(&tb.ma, &dau) {
            continue;
        }
        let ma = bang.moi_ma(&tb.ma).into_iter().find(|m| dung_mau(m, &dau)).unwrap_or_else(|| so_tiep_n(&dau, &da_co, 4));
        da_co.push(ma.clone());
        ra.push((tb.id, ma));
    }
    ra
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tb(n: u8, ma: &str, ten: &str, nhom: &str) -> Tb {
        Tb { id: Uuid::from_bytes([n; 16]), ma: ma.into(), ten: ten.into(), nhom: nhom.into(), loai: String::new(), vi_tri: String::new() }
    }

    #[test]
    fn goi_y_theo_cot_loc() {
        let ds = [tb(1, "A1", "Máy lạnh 1", "Điện lạnh"), tb(2, "A2", "Dàn nóng", "Điện lạnh"), tb(3, "TEC-DL-0007", "Tủ mát", "Điện lạnh"), tb(4, "A4", "Loa", "Âm thanh"), tb(5, "TEC-DL-VP-0003", "Quạt", "Điện lạnh"), tb(6, "A6", "123", "")];
        let co: Vec<String> = ds.iter().map(|t| t.ma.clone()).collect();
        let g = |loc: &[&str]| goi_y("TEC", loc, &ds.iter().collect::<Vec<_>>(), co.clone(), &BangMa::default()).into_iter().map(|x| x.1).collect::<Vec<_>>();
        assert_eq!(g(&[]), ["TEC-DL-0008", "TEC-DL-0009", "TEC-AT-0001", "TEC-0001"], "số theo nhóm, không có tên thiết bị");
        assert_eq!(g(&["Văn phòng"])[..3], ["TEC-DL-VP-0004", "TEC-DL-VP-0005", "TEC-DL-VP-0006"]);
        // Gợi ý lại thay được ID do gợi ý điền, không thay ID gõ tay
        assert!(la_goi_y("TEC-DL-DLDTNWC-00001", "Điện lạnh") && la_goi_y("TEC-DL-0001", "Điện lạnh"));
        assert!(!la_goi_y("DL0001", "Điện lạnh") && !la_goi_y("MAY-CU-0001", "Điện lạnh"));
    }

    #[test]
    fn dau_ma_do_nguoi_dung_chon() {
        let ds = [tb(1, "A1", "Loa", "Điện"), tb(2, "KT-DI-0004", "Loa", "Điện")];
        let g = goi_y("TECH", &[], &ds.iter().collect::<Vec<_>>(), vec![], &BangMa::default());
        assert_eq!(g.iter().map(|x| x.1.as_str()).collect::<Vec<_>>(), ["TECH-DI-0001", "TECH-DI-0002"]);
        assert_eq!(dau_ma(" tech "), Some("TECH".into()));
        assert!([" ", "K-T", "KỸ", "ABCDEFGHIJKLM"].iter().all(|s| dau_ma(s).is_none()));
        let m = |v: &[&str]| dau_dang_dung(&v.iter().map(|m| tb(1, m, "", "")).collect::<Vec<_>>());
        assert_eq!(m(&["A1", "N9-1"]), "");
        assert_eq!(m(&["KT-DI-0001", "AV-DI-VP-0001", "AV-DI-LOA-00002", "X-1"]), "AV");
    }

    #[test]
    fn goi_y_lay_lai_id_cua_chinh_no() {
        let ds = [tb(1, "A1", "Loa", "Điện"), tb(2, "A2", "Loa", "Điện")];
        let bang = BangMa::thu(&[("A2", "A2", "A2"), ("KT-DI-0002", "A2", "A2")]);
        let g = goi_y("KT", &[], &ds.iter().collect::<Vec<_>>(), vec!["KT-DI-0002".into()], &bang);
        assert_eq!(g.iter().map(|x| x.1.as_str()).collect::<Vec<_>>(), ["KT-DI-0003", "KT-DI-0002"]);
    }

    #[test]
    fn chu_ghi_chu_khong_phai_id() {
        let ds = [tb(1, "DL0001", "Dàn lạnh", "Điện")];
        let g = la_ghi_chu(&ds);
        assert!(g("VP CŨ") && g("CHUYỂN HVT") && !g("A 1") && !g("K-1.2/3") && !g(""));
        assert!(!la_ghi_chu(&[tb(1, "Bơm 1", "Bơm", "")])("VP CŨ"), "nơi đặt ID có dấu");
    }

    #[test]
    fn chan_id_trung() {
        let ds = [tb(1, "A1", "Một", "N"), tb(2, "A2", "Hai", "N"), tb(3, "A3", "Ba", "N")];
        let bang = BangMa::thu(&[("CU-2", "A2", "CU-2"), ("A2", "A2", "CU-2")]);
        let la = HashSet::from(["ẨN".to_string(), "LS-9".to_string(), "CU-2".to_string()]);
        let xet = |v: &[(usize, &str, &str)]| {
            let doi: Vec<Doi> = v.iter().filter_map(|(i, m, t)| doi_cua(&ds[*i], m, t)).collect();
            let l = loi(&ds, &doi, &bang, &la);
            v.iter().map(|(i, ..)| l.get(&ds[*i].id).cloned().unwrap_or_default()).collect::<Vec<_>>()
        };
        // Hai ID cũ về một ID mới: báo cả hai (3a)
        assert_eq!(xet(&[(0, "x1", ""), (1, "X1", "")]), ["Trùng ID mới với A2", "Trùng ID mới với A1"]);
        assert_eq!(xet(&[(0, "A2", "")]), ["ID này đang là của Hai"]);
        // Đổi vòng cũng bị chặn: A2 vẫn là ID cũ của thiết bị kia
        assert_eq!(xet(&[(0, "A2", ""), (1, "B2", "")])[0], "ID này đang là của Hai");
        assert_eq!(xet(&[(0, "CU-2", "")]), ["ID này là ID cũ của A2"]);
        assert_eq!(xet(&[(1, "CU-2", "")]), [""]);
        assert_eq!(xet(&[(0, "LS-9", "")]), ["ID này đã có trong lịch sử hoặc của thiết bị đã ẩn"]);
        assert!(xet(&[(0, &"B".repeat(65), "")])[0].starts_with("ID thiết bị dài"));
        assert_eq!(xet(&[(0, "", "Tên mới")]), [""]);
        assert_eq!(doi_cua(&ds[0], " a1 ", "Một"), None);
    }
}
