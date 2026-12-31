//! Hiểu câu hỏi gửi bot Zalo (mẫu câu, không dùng AI).

use chrono::{Datelike, Duration, NaiveDate};

use crate::components::ui::text_fold::fold;

#[derive(Clone, Debug, PartialEq)]
pub enum Cau {
    TroGiup,
    /// Việc cần xử lý hôm nay
    Viec,
    /// Tiệc từ ngày đến ngày
    Tiec(NaiveDate, NaiveDate),
    /// Chi tiết phiếu BEO: từ ngày, đến ngày, chữ có trong tên tiệc hoặc sảnh (đã bỏ dấu), chọn tiệc thứ mấy
    Beo(NaiveDate, NaiveDate, String, Option<usize>),
    Phieu,
    /// Chi tiết một phiếu sửa chữa theo mã
    PhieuMa(String),
    BaoTri,
    /// Số còn của vật tư theo mã, tên
    Ton(String),
    SapHet,
    HoSo,
    ThietBi(String),
    NangLuong,
    /// Hỏi tiệc, có nói ngày nhưng bot không hiểu
    ChuaRoNgay,
    KhongHieu,
}

/// Từ của câu hỏi: (nguyên văn, bỏ dấu chữ thường).
pub(super) fn cac_tu(cau: &str) -> Vec<(&str, String)> {
    cau.split_whitespace().map(|t| t.trim_matches(|c: char| "?!.,;:/\"'".contains(c))).filter(|t| !t.is_empty()).map(|t| (t, fold(t))).collect()
}

/// "31/12", "5/11/2026". Thiếu năm thì lấy năm gần hôm nay nhất.
fn ngay_ghi(t: &str, nay: NaiveDate) -> Option<NaiveDate> {
    let so: Vec<u32> = t.split(['/', '-', '.']).map(|x| x.parse().ok()).collect::<Option<_>>()?;
    match so[..] {
        [d, m] => (-1..=1).filter_map(|k| NaiveDate::from_ymd_opt(nay.year() + k, m, d)).min_by_key(|n| (*n - nay).num_days().abs()),
        [d, m, y] => NaiveDate::from_ymd_opt(if y < 100 { 2000 + y as i32 } else { y as i32 }, m, d),
        _ => None,
    }
}

/// Khoảng ngày để tìm phiếu BEO theo tên khi câu hỏi không nói ngày.
const BEO_TOI: i64 = 60;
/// Khoảng ngày dài nhất cho một câu hỏi về tiệc.
pub(super) const DAI_NHAT: i64 = 62;

/// Bỏ mọi cụm `cum` khỏi `chu`; `true` = có cụm đó. `chu` luôn có dấu cách ở hai đầu.
pub(super) fn bo_cum(chu: &mut String, cum: &str) -> bool {
    let c = format!(" {cum} ");
    let co = chu.contains(&c);
    while chu.contains(&c) {
        *chu = chu.replacen(&c, " ", 1);
    }
    co
}

fn so_chu(t: &str, dai: i64) -> Option<i64> {
    const SO: [&str; 10] = ["mot", "hai", "ba", "bon", "nam", "sau", "bay", "tam", "chin", "muoi"];
    t.parse().ok().or_else(|| SO.iter().position(|s| *s == t).map(|i| i as i64 + 1)).filter(|n| (1..=dai).contains(n))
}

/// Ngày nói trong câu (hôm nay, 7 ngày tới, tuần sau, thứ bảy, tháng 1, từ 1/1 đến 5/1...) và phần chữ còn lại, đã bỏ dấu. Dài nhất `dai` ngày.
pub(super) fn khoang_ngay(tu: &[(&str, String)], hom_nay: NaiveDate, dai: i64) -> (Option<(NaiveDate, NaiveDate)>, String) {
    let ngay = |n: i64| hom_nay + Duration::days(n);
    let thu_hai = ngay(-i64::from(hom_nay.weekday().num_days_from_monday()));
    let thang = |lech: i32| {
        let k = hom_nay.year() * 12 + hom_nay.month0() as i32 + lech;
        let dau = |k: i32| NaiveDate::from_ymd_opt(k.div_euclid(12), k.rem_euclid(12) as u32 + 1, 1).unwrap_or(hom_nay);
        (dau(k), dau(k + 1) - Duration::days(1))
    };
    let mut ghi: Vec<NaiveDate> = Vec::new();
    let mut con: Vec<&str> = Vec::new();
    for t in tu {
        match ngay_ghi(t.0, hom_nay) {
            Some(n) => ghi.push(n),
            None => con.push(&t.1),
        }
    }
    let mut chu = format!(" {} ", con.join(" "));
    if let (Some(a), Some(b)) = (ghi.iter().min(), ghi.iter().max()) {
        for c in ["tu", "den", "toi", "ngay"] {
            bo_cum(&mut chu, c);
        }
        return (Some((*a, (*b).min(*a + Duration::days(dai)))), chu.trim().into());
    }
    // "7 ngày tới", "2 tuần tới": tính cả hôm nay
    let ds: Vec<&str> = chu.split_whitespace().collect();
    for i in 0..ds.len().saturating_sub(1) {
        let Some(n) = so_chu(ds[i], dai) else { continue };
        // "thứ 7 tuần sau" không phải 7 tuần
        if i > 0 && ds[i - 1] == "thu" {
            continue;
        }
        let moi = match ds[i + 1] {
            "ngay" => n,
            "tuan" => n * 7,
            _ => continue,
        };
        let mut het = i + 2;
        // "7 ngày qua", "30 ngày gần đây": tính cả hôm nay
        let qua = ds.get(het).is_some_and(|t| ["qua", "truoc", "gan", "vua"].contains(t));
        while qua && ds.get(het).is_some_and(|t| ["qua", "truoc", "gan", "vua", "day", "nhat", "roi"].contains(t)) {
            het += 1;
        }
        while ds.get(het).is_some_and(|t| ["toi", "nua", "sap", "tiep", "theo", "sau"].contains(t)) {
            het += 1;
        }
        let bo_dau = if i > 0 && ds[i - 1] == "trong" { i - 1 } else { i };
        let con = [&ds[..bo_dau], &ds[het..]].concat().join(" ");
        let xa = moi.min(dai) - 1;
        return (Some(if qua { (ngay(-xa), hom_nay) } else { (hom_nay, ngay(xa)) }), con);
    }
    let mut khoang = None;
    // Thứ trong tuần: ngày gần nhất tới đây, hoặc trong tuần đang nói
    for (k, ten) in [["thu hai", "thu 2"], ["thu ba", "thu 3"], ["thu tu", "thu 4"], ["thu nam", "thu 5"], ["thu sau", "thu 6"], ["thu bay", "thu 7"], ["chu nhat", "cn"]].iter().enumerate() {
        if ten.iter().filter(|t| bo_cum(&mut chu, t)).count() > 0 {
            let nay = i64::from(hom_nay.weekday().num_days_from_monday());
            let d = if bo_cum(&mut chu, "tuan sau") || bo_cum(&mut chu, "tuan toi") {
                thu_hai + Duration::days(7 + k as i64)
            } else if bo_cum(&mut chu, "tuan nay") {
                thu_hai + Duration::days(k as i64)
            } else {
                ngay((k as i64 - nay).rem_euclid(7))
            };
            khoang = Some((d, d));
        }
    }
    let tuan = |lech: i64| (thu_hai + Duration::days(7 * lech), thu_hai + Duration::days(7 * lech + 6));
    let cuoi = |lech: i64| (thu_hai + Duration::days(7 * lech + 5), thu_hai + Duration::days(7 * lech + 6));
    for (cum, k) in [
        ("hom nay", (hom_nay, hom_nay)),
        ("hom qua", (ngay(-1), ngay(-1))),
        ("ngay mai", (ngay(1), ngay(1))),
        ("ngay mot", (ngay(2), ngay(2))),
        ("ngay kia", (ngay(2), ngay(2))),
        ("cuoi tuan sau", cuoi(1)),
        ("cuoi tuan toi", cuoi(1)),
        ("cuoi tuan nay", cuoi(0)),
        ("cuoi tuan", cuoi(0)),
        ("tuan nay", tuan(0)),
        ("tuan sau", tuan(1)),
        ("tuan toi", tuan(1)),
        ("tuan truoc", tuan(-1)),
        ("thang nay", thang(0)),
        ("thang sau", thang(1)),
        ("thang toi", thang(1)),
        ("thang truoc", thang(-1)),
    ] {
        if bo_cum(&mut chu, cum) {
            khoang.get_or_insert(k);
        }
    }
    // "tháng 1": tháng đó gần hôm nay nhất
    for t in 1..=12i32 {
        if bo_cum(&mut chu, &format!("thang {t}")) {
            let lech = (t - hom_nay.month() as i32 + 6).rem_euclid(12) - 6;
            khoang.get_or_insert(thang(lech));
        }
    }
    (khoang, chu.trim().into())
}

/// "chi tiết tiệc 31/12 felix số 2", "beo ngày mai", "beo Ngọc Lan".
fn hieu_beo(tu: &[(&str, String)], hom_nay: NaiveDate) -> Cau {
    let (khoang, con) = khoang_ngay(tu, hom_nay, DAI_NHAT);
    let mut con: Vec<&str> = con.split_whitespace().collect();
    let mut chon = None;
    if let Some(i) = (0..con.len().saturating_sub(1)).rfind(|i| con[*i] == "so" && con[i + 1].parse::<usize>().is_ok()) {
        chon = con[i + 1].parse().ok();
        con.drain(i..i + 2);
    }
    let mut chu = format!(" {} ", con.join(" "));
    for cum in ["cho toi", "cho anh", "cho em", "chi tiet", "thong tin", "noi dung", "su kien", "phieu", "beo", "tiec", "ngay", "gui", "xem"] {
        bo_cum(&mut chu, cum);
    }
    let tim = chu.trim().to_string();
    let (a, b) = khoang.unwrap_or(if tim.is_empty() { (hom_nay, hom_nay) } else { (hom_nay, hom_nay + Duration::days(BEO_TOI)) });
    Cau::Beo(a, b, tim, chon)
}

pub fn hieu(cau: &str, hom_nay: NaiveDate) -> Cau {
    let tu = cac_tu(cau);
    let gon = format!(" {} ", tu.iter().map(|t| t.1.as_str()).collect::<Vec<_>>().join(" "));
    let co = |ds: &[&str]| ds.iter().any(|c| gon.contains(&format!(" {c} ")));
    // Phần đứng sau câu mở đầu, giữ nguyên dấu người hỏi gõ
    let sau = |dau: &[&str]| {
        dau.iter().find(|d| gon.starts_with(&format!(" {d} "))).map(|d| tu[d.split(' ').count()..].iter().map(|t| t.0).collect::<Vec<_>>().join(" "))
    };

    if let Some(ten) = sau(&["ton kho", "ton", "con bao nhieu", "kho", "vat tu"]) {
        let t = fold(&ten);
        return if t.is_empty() || t.starts_with("sap het") || t.starts_with("het") || t.starts_with("con thieu") { Cau::SapHet } else { Cau::Ton(ten) };
    }
    if co(&["beo", "chi tiet tiec", "chi tiet su kien"]) {
        return hieu_beo(&tu, hom_nay);
    }
    if let Some(ma) = sau(&["chi tiet phieu sua chua", "chi tiet phieu", "phieu sua chua", "phieu"]) {
        if !ma.contains(' ') && ma.chars().any(|c| c.is_ascii_digit()) {
            return Cau::PhieuMa(ma);
        }
    }
    if co(&["ho so", "het han", "kiem dinh"]) {
        return Cau::HoSo;
    }
    if co(&["tiec", "su kien", "event"]) {
        let (khoang, con) = khoang_ngay(&tu, hom_nay, DAI_NHAT);
        if let Some((a, b)) = khoang {
            return Cau::Tiec(a, b);
        }
        let la = |ds: &[&str]| con.split_whitespace().any(|t| ds.contains(&t));
        if la(&["mai"]) {
            return Cau::Tiec(hom_nay + Duration::days(1), hom_nay + Duration::days(1));
        }
        // Có nói ngày mà bot chưa hiểu: hỏi lại, không tự lấy hôm nay
        if la(&["ngay", "tuan", "thang", "quy", "nam", "thu", "toi", "truoc", "qua"]) || con.chars().any(|c| c.is_ascii_digit()) {
            return Cau::ChuaRoNgay;
        }
        return Cau::Tiec(hom_nay, hom_nay);
    }
    if co(&["sap het", "het hang"]) {
        return Cau::SapHet;
    }
    if co(&["bao tri", "bao duong", "tre han"]) {
        return Cau::BaoTri;
    }
    if co(&["phieu", "sua chua", "chua sua", "dang sua"]) {
        return Cau::Phieu;
    }
    if let Some(ten) = sau(&["thiet bi"]) {
        return if ten.is_empty() { Cau::KhongHieu } else { Cau::ThietBi(ten) };
    }
    if co(&["dien", "nuoc", "nang luong"]) {
        return Cau::NangLuong;
    }
    if co(&["viec", "can xu ly", "hom nay"]) {
        return Cau::Viec;
    }
    if tu.is_empty() || co(&["tro giup", "giup", "help", "menu", "huong dan", "chao", "hi", "hello", "start"]) {
        return Cau::TroGiup;
    }
    // Chỉ gõ một ID
    if let [(ma, _)] = tu[..] {
        if ma.len() >= 4 && ma.chars().any(|c| c.is_ascii_digit()) && ma.chars().any(char::is_alphabetic) {
            return Cau::ThietBi(ma.into());
        }
    }
    Cau::KhongHieu
}

pub const TOI_DA: usize = 2000;

/// Tách thành nhiều tin ở ranh giới dòng, không bỏ dòng nào.
pub fn tach_tin(dong: &[String]) -> Vec<String> {
    let mut ra: Vec<String> = Vec::new();
    let mut dai = 0;
    for d in dong.iter().flat_map(|d| d.split('\n')) {
        let chu: Vec<char> = d.chars().collect();
        // Một dòng dài hơn cả tin thì cắt dòng đó
        for c in if chu.is_empty() { vec![&chu[..]] } else { chu.chunks(TOI_DA).collect() } {
            if ra.is_empty() || dai + 1 + c.len() > TOI_DA {
                ra.push(c.iter().collect());
                dai = c.len();
            } else if let Some(t) = ra.last_mut() {
                t.push('\n');
                t.extend(c);
                dai += 1 + c.len();
            }
        }
    }
    ra
}

/// Zalo nhận tối đa 2000 ký tự một tin: bớt dòng cuối, ghi còn bao nhiêu dòng.
pub fn gon_tin(dong: &[String]) -> String {
    let ca = dong.join("\n");
    if ca.chars().count() <= TOI_DA {
        return ca;
    }
    let (mut ra, mut dai, mut giu) = (String::new(), 0, 0);
    for d in dong {
        let d: String = d.chars().take(TOI_DA / 2).collect();
        let n = d.chars().count() + 1;
        if dai + n > TOI_DA - 50 {
            break;
        }
        ra += &d;
        ra.push('\n');
        dai += n;
        giu += 1;
    }
    if giu < dong.len() {
        ra += &format!("… còn {} dòng, xem trong app.", dong.len() - giu);
    }
    ra.trim_end().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(m: u32, n: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, m, n).unwrap()
    }

    #[test]
    fn hieu_cau_hoi() {
        // 29/12/2026 là thứ Ba
        let nay = d(12, 29);
        let nam_sau = |n| NaiveDate::from_ymd_opt(2027, 1, n).unwrap();
        for (cau, y) in [
            ("Tiệc hôm nay", Cau::Tiec(nay, nay)),
            ("  TIEC   ngay mai ?", Cau::Tiec(d(12, 30), d(12, 30))),
            ("mai có tiệc gì", Cau::Tiec(d(12, 30), d(12, 30))),
            ("tiệc tuần này", Cau::Tiec(d(12, 28), nam_sau(3))),
            ("tiệc tuần sau", Cau::Tiec(nam_sau(4), nam_sau(10))),
            ("tiệc 31/12", Cau::Tiec(d(12, 31), d(12, 31))),
            ("tiệc ngày 2/1", Cau::Tiec(nam_sau(2), nam_sau(2))),
            ("tiệc 5/11/2026", Cau::Tiec(d(11, 5), d(11, 5))),
            ("sự kiện", Cau::Tiec(nay, nay)),
            ("phiếu chưa sửa", Cau::Phieu),
            ("sửa chữa", Cau::Phieu),
            ("bảo trì trễ", Cau::BaoTri),
            ("tồn dây điện", Cau::Ton("dây điện".into())),
            ("Tồn kho bóng đèn", Cau::Ton("bóng đèn".into())),
            ("còn bao nhiêu bóng đèn?", Cau::Ton("bóng đèn".into())),
            ("vật tư VT0012", Cau::Ton("VT0012".into())),
            ("vật tư sắp hết", Cau::SapHet),
            ("sắp hết", Cau::SapHet),
            ("tồn kho", Cau::SapHet),
            ("hồ sơ sắp hết hạn", Cau::HoSo),
            ("hồ sơ", Cau::HoSo),
            ("thiết bị máy lạnh sảnh A", Cau::ThietBi("máy lạnh sảnh A".into())),
            ("KT-ML-0001", Cau::ThietBi("KT-ML-0001".into())),
            ("điện nước", Cau::NangLuong),
            ("năng lượng", Cau::NangLuong),
            ("việc hôm nay", Cau::Viec),
            ("cần xử lý", Cau::Viec),
            ("trợ giúp", Cau::TroGiup),
            ("chào bot", Cau::TroGiup),
            ("", Cau::TroGiup),
            ("hát một bài đi", Cau::KhongHieu),
            ("thiết bị", Cau::KhongHieu),
        ] {
            assert_eq!(hieu(cau, nay), y, "{cau}");
        }
    }

    #[test]
    fn moi_cau_mau_bot_deu_hieu() {
        use crate::api::zalo::{BOT_CO, NOI_DUNG};
        let nay = NaiveDate::from_ymd_opt(2026, 12, 31).unwrap();
        for b in BOT_CO {
            let (ten, cau) = (b.ten, b.cau);
            let loai: Vec<_> = cau.iter().map(|c| std::mem::discriminant(&hieu(c, nay))).collect();
            assert!(cau.iter().all(|c| !matches!(hieu(c, nay), Cau::KhongHieu | Cau::TroGiup)) && loai.windows(2).all(|x| x[0] == x[1]), "{ten}");
        }
        assert!(NOI_DUNG.iter().all(|(m, t)| BOT_CO.iter().any(|b| b.ma == *m && b.ten == *t)), "nội dung tự gửi phải có trong bảng");
    }

    #[test]
    fn hieu_cau_hoi_beo() {
        let d = |n: u32, t: u32| NaiveDate::from_ymd_opt(2026, t, n).unwrap();
        let nay = d(29, 12);
        let b = |a, b, t: &str, s| Cau::Beo(a, b, t.into(), s);
        for (cau, y) in [
            ("beo", b(nay, nay, "", None)),
            ("gửi beo hôm nay", b(nay, nay, "", None)),
            ("chi tiết tiệc ngày mai", b(d(30, 12), d(30, 12), "", None)),
            ("chi tiết tiệc 31/12 Felix 3 số 2", b(d(31, 12), d(31, 12), "felix 3", Some(2))),
            ("BEO tuần này", b(d(28, 12), nay + Duration::days(5), "", None)),
            ("beo Tuấn & Mai", b(nay, nay + Duration::days(60), "tuan & mai", None)),
            ("chi tiết phiếu beo hôm nay số 1", b(nay, nay, "", Some(1))),
            ("phiếu SC-0012", Cau::PhieuMa("SC-0012".into())),
            ("chi tiết phiếu sc-0012", Cau::PhieuMa("sc-0012".into())),
            ("phiếu chưa sửa", Cau::Phieu),
            ("tiệc 31/12", Cau::Tiec(d(31, 12), d(31, 12))),
        ] {
            assert_eq!(hieu(cau, nay), y, "{cau}");
        }
    }

    #[test]
    fn hieu_khoang_ngay() {
        let d = |n: u32, t: u32, y: i32| NaiveDate::from_ymd_opt(y, t, n).unwrap();
        // Thứ năm
        let nay = d(31, 12, 2026);
        let t = |a, b| Cau::Tiec(a, b);
        for (cau, y) in [
            // Đúng câu người dùng gõ 31/12/2026, bot trả lời nhầm là hôm nay
            ("gửi thông tin tiệc 7 ngày tới", t(nay, d(6, 1, 2027))),
            ("tiệc bảy ngày tới", t(nay, d(6, 1, 2027))),
            ("tiệc trong 3 ngày", t(nay, d(2, 1, 2027))),
            ("tiệc 7 ngày qua", t(d(25, 12, 2026), nay)),
            ("tiệc 2 tuần gần đây", t(d(18, 12, 2026), nay)),
            ("tiệc 2 tuần tới", t(nay, d(13, 1, 2027))),
            ("tiệc cuối tuần", t(d(2, 1, 2027), d(3, 1, 2027))),
            ("tiệc cuối tuần sau", t(d(9, 1, 2027), d(10, 1, 2027))),
            ("tiệc thứ bảy", t(d(2, 1, 2027), d(2, 1, 2027))),
            ("tiệc thứ 7 tuần sau", t(d(9, 1, 2027), d(9, 1, 2027))),
            ("tiệc thứ năm", t(nay, nay)),
            ("tiệc chủ nhật", t(d(3, 1, 2027), d(3, 1, 2027))),
            ("tiệc tháng này", t(d(1, 12, 2026), nay)),
            ("tiệc tháng 1", t(d(1, 1, 2027), d(31, 1, 2027))),
            ("tiệc từ 1/1 đến 5/1", t(d(1, 1, 2027), d(5, 1, 2027))),
            ("tiệc hôm qua", t(d(30, 12, 2026), d(30, 12, 2026))),
            ("tiệc mai", t(d(1, 1, 2027), d(1, 1, 2027))),
            ("tiệc", t(nay, nay)),
            ("có tiệc nào không", t(nay, nay)),
            ("tiệc quý sau", Cau::ChuaRoNgay),
            ("tiệc 99 ngày tới", Cau::ChuaRoNgay),
            ("beo 7 ngày tới felix", Cau::Beo(nay, d(6, 1, 2027), "felix".into(), None)),
            ("gửi chi tiết tiệc thứ bảy cho anh", Cau::Beo(d(2, 1, 2027), d(2, 1, 2027), String::new(), None)),
        ] {
            assert_eq!(hieu(cau, nay), y, "{cau}");
        }
    }

    #[test]
    fn tach_tin_khong_mat_dong() {
        let dong: Vec<String> = (0..100).map(|i| format!("{i:03} {}", "ế".repeat(46))).chain(["x".repeat(4500)]).collect();
        let t = tach_tin(&dong);
        assert!(t.iter().all(|x| x.chars().count() <= TOI_DA) && t[0].chars().count() > 1900);
        assert_eq!(t.concat().replace('\n', ""), dong.concat());
        assert_eq!(tach_tin(&["a".into(), "b\nc".into()]), ["a\nb\nc"]);
        assert!(tach_tin(&[]).is_empty());
    }

    #[test]
    fn tin_dai_bot_dong_cuoi() {
        let ngan: Vec<String> = vec!["a".into(), "b".into()];
        assert_eq!(gon_tin(&ngan), "a\nb");
        let dai: Vec<String> = (0..100).map(|i| format!("{i:03} {}", "ế".repeat(46))).collect();
        let t = gon_tin(&dai);
        assert!(t.chars().count() <= 2000 && t.starts_with("000 "), "{}", t.chars().count());
        let giu = t.lines().filter(|l| l.contains('ế')).count();
        assert!(t.ends_with(&format!("… còn {} dòng, xem trong app.", 100 - giu)), "{t}");
        // Một dòng quá dài vẫn gửi được
        assert!(gon_tin(&["x".repeat(3000)]).chars().count() <= 2000);
    }
}
