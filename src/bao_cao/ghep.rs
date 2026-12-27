//! Đọc bảng của nguồn ngoài, ghép nhiều bảng, đặt hai bảng cạnh nhau để so sánh. Hàm thuần, không đọc database.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::Arc;

use serde_json::Value;

use super::ket_hop::*;
use super::kieu::*;
use super::so::viet;
use super::tinh::{doc_ngay, doc_so, nhan_cot, Bang};
use crate::components::ui::day::Day;
use crate::server::doc_bang::dong_tieu_de;

type Luoi = Vec<Vec<String>>;

/// Số ghi vào ô: dấu phẩy thập phân, không dấu nghìn (`doc_so` đọc lại đúng).
pub fn so_chu(v: f64) -> String {
    let v = (v * 1e6).round() / 1e6;
    format!("{}", if v == 0.0 { 0.0 } else { v }).replace('.', ",")
}

fn gon(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Mã để ghép: không phân biệt hoa thường, khoảng trắng; ngày thì bỏ giờ.
fn chuan(s: &str) -> String {
    doc_ngay(s).map_or_else(|| gon(s).to_lowercase(), |d| d.dmy())
}

/// Hai cột trùng tên thì cột sau thêm số, để chọn đúng cột.
pub fn khac_ten(ten: &mut [String]) {
    for i in 1..ten.len() {
        let (goc, mut n) = (ten[i].clone(), 2);
        while ten[..i].contains(&ten[i]) {
            ten[i] = format!("{goc} ({n})");
            n += 1;
        }
    }
}

// ---- Nguồn ngoài ----

/// Google Sheet: chữ như đang hiện, còn số và ngày lấy giá trị thật nên không phụ thuộc cách file định dạng.
pub fn gop_sheet(chu: Luoi, that: &[Vec<Value>]) -> Luoi {
    let mot = |s: String, v: Option<&Value>| {
        let Some(n) = v.and_then(Value::as_f64) else { return s };
        let so: String = s.chars().filter(char::is_ascii_digit).collect();
        if so.is_empty() || so.len() > 1 && so.starts_with('0') && s.trim().len() == so.len() {
            return s;
        }
        if s.trim_end().ends_with('%') {
            return so_chu(n * 100.0);
        }
        // Các chữ số đang hiện khác hẳn giá trị thật: ô này là ngày
        let nguyen = format!("{}", n.abs().trunc());
        let lam_tron = format!("{}", n.abs().round());
        if so.starts_with(&nguyen) || so.starts_with(&lam_tron) || !(1.0..2_958_466.0).contains(&n) {
            return if s.contains(':') { s } else { so_chu(n) };
        }
        let moc = chrono::NaiveDate::from_ymd_opt(1899, 12, 30).and_then(|m| m.checked_add_signed(chrono::Duration::days(n.trunc() as i64)));
        match moc.filter(|_| (20_000.0..80_000.0).contains(&n)) {
            Some(d) => Day::from(d).dmy(),
            None => so_chu(n),
        }
    };
    chu.into_iter().enumerate().map(|(i, r)| r.into_iter().enumerate().map(|(j, s)| mot(s, that.get(i).and_then(|r| r.get(j)))).collect()).collect()
}

/// File Excel ghi số lẻ với dấu chấm: 1.234 là một phẩy hai ba bốn, không phải một nghìn hai trăm.
pub fn gop_excel(mut l: Luoi) -> Luoi {
    for o in l.iter_mut().flatten() {
        if o.matches('.').count() == 1 && !o.contains(',') && o.parse::<f64>().is_ok() {
            *o = o.replace('.', ",");
        }
    }
    l
}

/// File CSV không ghi kiểu số: nhìn cả file xem dấu phẩy là hàng nghìn (kiểu Mỹ) hay số lẻ (kiểu Việt Nam). Không rõ thì theo kiểu Việt Nam.
pub fn gop_csv(mut l: Luoi) -> Luoi {
    let la_so = |s: &str| s.bytes().any(|b| b.is_ascii_digit()) && s.bytes().all(|b| b.is_ascii_digit() || matches!(b, b'.' | b',' | b'-'));
    let (mut my, mut viet) = (0, 0);
    for o in l.iter().flatten().map(|s| s.trim()).filter(|s| la_so(s)) {
        match (o.find(','), o.rfind('.')) {
            (Some(p), Some(c)) => if p < c { my += 1 } else { viet += 1 },
            (Some(_), None) if o.matches(',').count() > 1 => my += 1,
            (Some(p), None) if o.len() - p != 4 => viet += 1,
            (None, Some(_)) if o.matches('.').count() > 1 => viet += 1,
            (None, Some(c)) if o.len() - c != 4 => my += 1,
            _ => {}
        }
    }
    if my > viet {
        for o in l.iter_mut().flatten().filter(|s| la_so(s.trim())) {
            *o = o.replace(',', "").replace('.', ",");
        }
    }
    l
}

/// Lưới chữ thành bảng: tìm dòng tiêu đề, bỏ dòng trống, cột trống; ngày gõ kiểu khác đổi về ngày/tháng/năm.
pub fn doc_ngoai(mut l: Luoi) -> Result<Bang, String> {
    let td = dong_tieu_de(&l);
    let mut dong = if l.len() > td { l.split_off(td) } else { Vec::new() };
    if dong.len() < 2 {
        return Err("Tab này chưa có dữ liệu.".into());
    }
    let dau = dong.remove(0);
    dong.retain(|r| r.iter().any(|c| !c.trim().is_empty()));
    let rong = dong.iter().map(Vec::len).max().unwrap_or(0).max(dau.len());
    let co: Vec<usize> = (0..rong).filter(|j| dong.iter().any(|r| r.get(*j).is_some_and(|c| !c.trim().is_empty()))).collect();
    if co.is_empty() {
        return Err("Tab này chưa có dữ liệu.".into());
    }
    let mut ten: Vec<String> = co.iter().map(|j| dau.get(*j).map(|t| gon(t)).filter(|t| !t.is_empty()).unwrap_or_else(|| format!("Cột {}", crate::server::sheets::column_letter(*j)))).collect();
    khac_ten(&mut ten);
    let mut dong: Luoi = dong.into_iter().map(|mut r| co.iter().map(|j| r.get_mut(*j).map(|c| bo_don_vi(std::mem::take(c))).unwrap_or_default()).collect()).collect();
    for j in 0..ten.len() {
        sua_ngay(&mut dong, j);
    }
    Ok(nhan_cot(ten, dong, &[]))
}

/// "1.234 ₫" → "1.234"
fn bo_don_vi(s: String) -> String {
    let t = s.trim();
    let so = ["₫", "đ", "VND", "VNĐ", "vnđ", "%"].iter().find_map(|d| t.strip_suffix(d)).map(str::trim_end);
    match so {
        Some(x) if doc_so(x).is_some() => x.to_string(),
        _ => t.to_string(),
    }
}

/// Cột ngày ghi "2026-12-14" hoặc tháng trước ngày sau ("12/14/2026").
fn sua_ngay(dong: &mut Luoi, j: usize) {
    let tach = |s: &str| -> Option<(u32, u32, i32, bool)> {
        let s = s.split([' ', 'T']).next()?;
        let p: Vec<&str> = s.split(['/', '-', '.']).collect();
        let [a, b, c] = p[..] else { return None };
        let so = |x: &str| x.parse::<u32>().ok();
        if a.len() == 4 { Some((so(b)?, so(c)?, a.parse().ok()?, true)) } else { Some((so(a)?, so(b)?, c.parse::<i32>().ok().map(|n| if n < 100 { n + 2000 } else { n })?, false)) }
    };
    let gt: Vec<_> = dong.iter().filter(|r| !r[j].is_empty()).map(|r| tach(&r[j])).collect();
    let duoc = gt.iter().flatten().count();
    if duoc == 0 || duoc * 10 < gt.len() * 9 {
        return;
    }
    // Có số thứ hai trên 12 mà không có số thứ nhất trên 12: tháng đứng trước
    let ngoai = |f: fn(&(u32, u32, i32, bool)) -> u32| gt.iter().flatten().any(|x| !x.3 && f(x) > 12);
    let thang_truoc = ngoai(|x| x.1) && !ngoai(|x| x.0);
    for r in dong.iter_mut() {
        if let Some((a, b, nam, iso)) = tach(&r[j]) {
            let (thang, ngay) = if iso || thang_truoc { (a, b) } else { (b, a) };
            if let Some(d) = doc_ngay(&format!("{ngay:02}/{thang:02}/{nam}")) {
                r[j] = d.dmy();
            }
        }
    }
}

/// Đặt cột ngày đã chọn: các cột ngày khác coi như chữ để biểu đồ dùng đúng cột. `Some("")` = không cột nào.
pub fn chon_cot_ngay(b: &mut Bang, chon: &Option<String>) {
    let Some(c) = chon else { return };
    b.cot.iter_mut().filter(|x| x.1 == LoaiCot::Ngay && x.0 != *c).for_each(|x| x.1 = LoaiCot::Chu);
}

fn thu_tu(d: Day) -> (i32, u32, u32) {
    (d.year, d.month, d.day)
}

/// Các dòng thuộc kỳ. Bảng không có cột ngày thì giữ nguyên.
pub fn loc_ky(b: &Bang, ky: KyBaoCao) -> Bang {
    let Some(i) = b.cot_ngay() else { return b.clone() };
    let trong = |r: &&Vec<String>| r.get(i).and_then(|v| doc_ngay(v)).is_some_and(|d| d.year == ky.nam && ky.thang().contains(&d.month));
    Bang { cot: b.cot.clone(), dong: b.dong.iter().filter(trong).cloned().collect() }
}

/// "Có số từ 01/11/2026 đến 30/11/2026"
pub fn khoang_ngay(b: &Bang) -> String {
    let Some(i) = b.cot_ngay() else { return String::new() };
    let mut d: Vec<Day> = b.dong.iter().filter_map(|r| doc_ngay(r.get(i)?)).collect();
    d.sort_by_key(|d| thu_tu(*d));
    match (d.first(), d.last()) {
        (Some(a), Some(b)) => format!("Có số từ {} đến {}", a.dmy(), b.dmy()),
        _ => String::new(),
    }
}

// ---- Ghép nguồn ----

/// Giá trị của một mã sau khi cộng các dòng trùng.
struct Gom {
    khoa: String,
    o: Vec<String>,
    so_dong: usize,
}

fn gom_o(loai: LoaiCot, v: &[&str]) -> String {
    if loai == LoaiCot::So {
        let so: Vec<f64> = v.iter().filter_map(|x| doc_so(x)).collect();
        return if so.is_empty() { String::new() } else { so_chu(so.iter().sum()) };
    }
    let mut khac: Vec<&str> = Vec::new();
    for x in v.iter().map(|x| x.trim()).filter(|x| !x.is_empty()) {
        if !khac.contains(&x) {
            khac.push(x);
        }
    }
    let du = khac.len() > 3;
    khac.truncate(3);
    khac.join(", ") + if du { "…" } else { "" }
}

/// Gom theo mã: (theo thứ tự gặp, mã → vị trí, số dòng trống mã).
fn gom(b: &Bang, khoa: usize, cot: &[usize]) -> (Vec<Gom>, HashMap<String, usize>, usize) {
    let (mut thu_tu, mut m, mut trong): (Vec<(String, Vec<&Vec<String>>)>, HashMap<String, usize>, usize) = Default::default();
    for r in &b.dong {
        let goc = r.get(khoa).map_or("", |s| s.trim());
        if goc.is_empty() {
            trong += 1;
            continue;
        }
        let i = *m.entry(chuan(goc)).or_insert_with(|| {
            thu_tu.push((doc_ngay(goc).map_or_else(|| goc.to_string(), |d| d.dmy()), Vec::new()));
            thu_tu.len() - 1
        });
        thu_tu[i].1.push(r);
    }
    let ds = thu_tu
        .into_iter()
        .map(|(khoa, r)| Gom { khoa, so_dong: r.len(), o: cot.iter().map(|j| gom_o(b.cot[*j].1, &r.iter().filter_map(|r| r.get(*j).map(String::as_str)).collect::<Vec<_>>())).collect() })
        .collect();
    (ds, m, trong)
}

/// Lấy bảng của một bộ số theo khóa.
type LayBang<'a> = dyn Fn(&str) -> Option<Arc<Bang>> + 'a;

/// Trả bảng ghép và câu báo số dòng khớp, không khớp.
pub fn ghep(g: &Ghep, bang: &LayBang<'_>, ten: &dyn Fn(&str) -> String) -> Result<(Bang, String), String> {
    let mut phan = Vec::new();
    for p in &g.phan {
        let b = bang(&p.bo).ok_or_else(|| format!("Chưa đọc được “{}”.", ten(&p.bo)))?;
        phan.push((p, b, ten(&p.bo)));
    }
    if phan.is_empty() {
        return Err("Chưa chọn nguồn để ghép.".into());
    }
    if g.noi { Ok(noi(&phan)) } else { theo_cot(g, &phan) }
}

fn cot_lay(p: &Phan, b: &Bang, tru: Option<usize>) -> Vec<usize> {
    (0..b.cot.len()).filter(|j| Some(*j) != tru && (p.lay.is_empty() || p.lay.contains(&b.cot[*j].0))).collect()
}

fn theo_cot(g: &Ghep, phan: &[(&Phan, Arc<Bang>, String)]) -> Result<(Bang, String), String> {
    let mut cac = Vec::new();
    for (p, b, ten) in phan {
        // Kỳ này nguồn chưa có dòng nào thì cũng chưa có cột
        let k = match b.vi_tri(&p.cot) {
            Some(k) => k,
            None if b.dong.is_empty() => 0,
            None => return Err(format!("“{ten}” không còn cột “{}”.", p.cot)),
        };
        let lay = cot_lay(p, b, Some(k));
        let (ds, m, trong) = gom(b, k, &lay);
        cac.push((k, lay, ds, m, trong));
    }
    let goc = &phan[0].1;
    // Cột: mã, các cột lấy của từng nguồn, số dòng của từng nguồn (để đếm sau khi cộng)
    let mut cot = vec![(phan[0].0.cot.clone(), goc.cot.get(cac[0].0).map_or(LoaiCot::Chu, |c| c.1))];
    for ((_, b, ten), x) in phan.iter().zip(&cac) {
        for j in &x.1 {
            let c = &b.cot[*j];
            let t = if cot.iter().any(|x| x.0 == c.0) { format!("{} ({ten})", c.0) } else { c.0.clone() };
            cot.push((t, c.1));
        }
    }
    let dem: Vec<usize> = (0..phan.len()).filter(|i| *i > 0 || !g.giu_trung).collect();
    cot.extend(dem.iter().map(|i| (format!("Số dòng ({})", phan[*i].2), LoaiCot::So)));
    let mut t: Vec<String> = cot.iter().map(|c| c.0.clone()).collect();
    khac_ten(&mut t);
    cot.iter_mut().zip(t).for_each(|(c, t)| c.0 = t);

    let mut khoa: Vec<String> = Vec::new();
    let mut thay = BTreeSet::new();
    for x in &cac {
        for d in &x.2 {
            let k = chuan(&d.khoa);
            if thay.insert(k.clone()) {
                khoa.push(k);
            }
        }
    }
    let du = |k: &String| cac.iter().all(|x| x.3.contains_key(k));
    let hang = |k: &String, dau: Option<&Vec<String>>| {
        let lay = |i: usize| cac[i].3.get(k).map(|j| &cac[i].2[*j]);
        let hien = (0..cac.len()).find_map(lay).map(|d| d.khoa.clone()).unwrap_or_default();
        let mut r = vec![hien];
        for (i, x) in cac.iter().enumerate() {
            match (i, dau, lay(i)) {
                (0, Some(d), _) => r.extend(x.1.iter().map(|j| d.get(*j).cloned().unwrap_or_default())),
                (_, _, Some(d)) => r.extend(d.o.iter().cloned()),
                _ => r.extend(x.1.iter().map(|_| String::new())),
            }
        }
        r.extend(dem.iter().map(|i| lay(*i).map_or("0".into(), |d| d.so_dong.to_string())));
        r
    };
    let mut dong = Vec::new();
    if g.giu_trung {
        for d in &goc.dong {
            let k = chuan(d.get(cac[0].0).map_or("", |s| s.trim()));
            if !k.is_empty() && (!g.bo_le || du(&k)) {
                dong.push(hang(&k, Some(d)));
            }
        }
        dong.extend(khoa.iter().filter(|k| !g.bo_le && !cac[0].3.contains_key(*k)).map(|k| hang(k, None)));
    } else {
        dong.extend(khoa.iter().filter(|k| !g.bo_le || du(k)).map(|k| hang(k, None)));
    }

    let n = |x: usize| viet(x as f64, 0);
    let dv = if goc.cot.get(cac[0].0).is_some_and(|c| c.1 == LoaiCot::Ngay) { "ngày" } else { "mã" };
    let (dau, m0) = (&phan[0].2, &cac[0].3);
    let mut bao: Vec<String> = (1..cac.len())
        .map(|i| {
            let khop = cac[i].3.keys().filter(|k| m0.contains_key(*k)).count();
            let (a, b) = (m0.len() - khop, cac[i].3.len() - khop);
            let mut c = format!("{} {dv} khớp giữa “{dau}” và “{}”", n(khop), phan[i].2);
            if a + b > 0 {
                c += &format!(", không khớp {} {dv} bên “{dau}”, {} {dv} bên “{}”", n(a), n(b), phan[i].2);
            }
            c
        })
        .collect();
    bao.extend(cac.iter().zip(phan).filter(|(x, _)| x.4 > 0).map(|(x, p)| format!("“{}” có {} dòng trống cột ghép, không lấy", p.2, n(x.4))));
    if g.giu_trung && cac[0].2.iter().any(|d| d.so_dong > 1) {
        bao.push(format!("số của nguồn sau lặp lại ở các dòng trùng mã của “{dau}”, cộng lại sẽ lớn hơn số thật"));
    }
    Ok((Bang { cot, dong }, bao.join("; ")))
}

/// Nối tiếp các dòng: cột cùng tên vào cùng một cột, cột ngày của các nguồn là một cột.
fn noi(phan: &[(&Phan, Arc<Bang>, String)]) -> (Bang, String) {
    let mut cot: Vec<(String, LoaiCot)> = Vec::new();
    let mut ngay: Option<usize> = None;
    let mut cho = Vec::new();
    for (p, b, _) in phan {
        let mut c = Vec::new();
        for j in cot_lay(p, b, None) {
            let (ten, loai) = &b.cot[j];
            let la_ngay = b.cot_ngay() == Some(j);
            let i = ngay.filter(|_| la_ngay).or_else(|| cot.iter().position(|x| chuan(&x.0) == chuan(ten))).unwrap_or_else(|| {
                cot.push((ten.clone(), *loai));
                cot.len() - 1
            });
            if la_ngay {
                ngay = ngay.or(Some(i));
            }
            if cot[i].1 != *loai && !b.dong.is_empty() {
                cot[i].1 = LoaiCot::Chu;
            }
            c.push((j, i));
        }
        cho.push(c);
    }
    let rong = cot.len();
    let mut dong = Vec::new();
    for ((_, b, ten), c) in phan.iter().zip(&cho) {
        for r in &b.dong {
            let mut d = vec![String::new(); rong + 1];
            for (j, i) in c {
                d[*i] = r.get(*j).cloned().unwrap_or_default();
            }
            d[rong] = ten.clone();
            dong.push(d);
        }
    }
    cot.push((COT_NGUON.into(), LoaiCot::Chu));
    let bao = phan.iter().map(|(_, b, ten)| format!("{} dòng từ “{ten}”", viet(b.dong.len() as f64, 0))).collect::<Vec<_>>().join(", ");
    (Bang { cot, dong }, bao)
}

// ---- So sánh chéo ----

#[derive(Default)]
struct MotBen {
    /// Có dòng nào không
    co: bool,
    tong: f64,
    so: usize,
    dong: usize,
    nhom: String,
}

/// Bảng so sánh: mỗi ngày (hoặc mỗi mã) một dòng, số bên A, số bên B, chênh lệch.
pub fn so_sanh(c: &Cheo, bang: &LayBang<'_>, ten: &dyn Fn(&str) -> String) -> Result<(Bang, String), String> {
    let mut m: BTreeMap<(i32, u32, u32, usize), (String, MotBen, MotBen)> = BTreeMap::new();
    let mut thu: HashMap<String, usize> = HashMap::new();
    let mut co_dong = [false; 2];
    for (i, b) in [&c.a, &c.b].into_iter().enumerate() {
        let t = bang(&b.bo).ok_or_else(|| format!("Chưa đọc được “{}”.", ten(&b.bo)))?;
        if t.dong.is_empty() {
            continue;
        }
        let khong = |cot: &str| format!("“{}” không còn cột “{cot}”.", ten(&b.bo));
        let kh = if c.theo_cot { t.vi_tri(&b.cot).ok_or_else(|| khong(&b.cot))? } else { t.cot_ngay().ok_or_else(|| format!("“{}” không có cột ngày nên không so theo ngày được.", ten(&b.bo)))? };
        let so = if b.so.is_empty() { None } else { Some(t.vi_tri(&b.so).ok_or_else(|| khong(&b.so))?) };
        let nhom = c.nhom.as_ref().filter(|n| n.0 == (i == 0)).and_then(|n| t.vi_tri(&n.1));
        for r in t.loc(&b.loc) {
            let goc = r.get(kh).map_or("", |s| s.trim());
            let (khoa, hien) = if c.theo_cot {
                if goc.is_empty() {
                    continue;
                }
                let n = thu.len();
                ((0, 0, 0, *thu.entry(chuan(goc)).or_insert(n)), goc.to_string())
            } else {
                let Some(d) = doc_ngay(goc) else { continue };
                let (y, mo, da) = thu_tu(d);
                ((y, mo, da, 0), d.dmy())
            };
            co_dong[i] = true;
            let o = m.entry(khoa).or_insert_with(|| (hien, MotBen::default(), MotBen::default()));
            let o = if i == 0 { &mut o.1 } else { &mut o.2 };
            o.co = true;
            o.dong += 1;
            if let Some(v) = so.and_then(|s| doc_so(r.get(s)?)) {
                o.tong += v;
                o.so += 1;
            }
            if let Some(v) = nhom.and_then(|j| r.get(j)).map(|v| v.trim()).filter(|v| !v.is_empty() && o.nhom.is_empty()) {
                o.nhom = v.to_string();
            }
        }
    }
    let gia = |b: &Ben, i: usize, x: &MotBen| match (b.so.is_empty() || b.tinh == Tinh::Dem, b.tinh) {
        // Đếm: không có dòng nào là 0, miễn là nguồn đó có số trong kỳ
        (true, _) => co_dong[i].then_some(x.dong as f64),
        (_, Tinh::TrungBinh) => (x.so > 0).then(|| x.tong / x.so as f64),
        _ => (x.so > 0).then_some(x.tong),
    };
    let [khoa, ten_a, ten_b, ten_nhom] = c.ten_cot();
    let (mut du, mut chi_a, mut chi_b) = (0, 0, 0);
    let o = |v: Option<f64>| v.map(so_chu).unwrap_or_default();
    let dong = m
        .into_values()
        .map(|(hien, a, b)| {
            let (x, y) = (gia(&c.a, 0, &a), gia(&c.b, 1, &b));
            let lech = x.zip(y).map(|(x, y)| x - y);
            let doi = match (a.co, b.co) {
                (true, false) => {
                    chi_a += 1;
                    format!("Chỉ có {ten_a}")
                }
                (false, _) => {
                    chi_b += 1;
                    format!("Chỉ có {ten_b}")
                }
                _ => {
                    du += 1;
                    match lech {
                        Some(l) if l.abs() < 1e-6 => "Khớp",
                        Some(_) => "Lệch",
                        None => "Thiếu số",
                    }
                    .into()
                }
            };
            let mut r = vec![hien, o(x), o(y), o(lech), o(lech.map(f64::abs)), doi];
            if c.nhom.is_some() {
                r.push(if a.nhom.is_empty() { b.nhom } else { a.nhom });
            }
            r
        })
        .collect();
    let mut cot = vec![(khoa, if c.theo_cot { LoaiCot::Chu } else { LoaiCot::Ngay }), (ten_a.clone(), LoaiCot::So), (ten_b.clone(), LoaiCot::So), (COT_LECH.into(), LoaiCot::So), (COT_MUC_LECH.into(), LoaiCot::So), (COT_DOI_CHIEU.into(), LoaiCot::Chu)];
    if c.nhom.is_some() {
        cot.push((ten_nhom, LoaiCot::Chu));
    }
    let dv = if c.theo_cot { "mã" } else { "ngày" };
    let mut bao = format!("{du} {dv} có đủ hai bên");
    for (n, t) in [(chi_a, &ten_a), (chi_b, &ten_b)] {
        if n > 0 {
            bao += &format!(", {n} {dv} chỉ có {t}");
        }
    }
    Ok((Bang { cot, dong }, bao))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn l(d: &[&[&str]]) -> Luoi {
        d.iter().map(|r| r.iter().map(|c| c.to_string()).collect()).collect()
    }
    fn b(d: &[&[&str]]) -> Bang {
        doc_ngoai(l(d)).unwrap()
    }
    fn ten(k: &str) -> String {
        k.to_uppercase()
    }

    #[test]
    fn sheet_lay_so_va_ngay_that() {
        let that = [vec![serde_json::json!(46370), serde_json::json!(1234.5), serde_json::json!("001"), serde_json::json!(0.45), serde_json::json!(46370), serde_json::json!(7), serde_json::json!(0.5)]];
        let r = gop_sheet(l(&[&["12/14/2026", "1,234.5 ₫", "001", "45%", "46,370", "0007", "12:00"]]), &that).remove(0);
        assert_eq!(r, ["14/12/2026", "1234,5", "001", "45", "46370", "0007", "12:00"]);
        assert_eq!(gop_sheet(l(&[&["1,235"]]), &[vec![serde_json::json!(1234.6)]])[0][0], "1234,6", "ô đang làm tròn vẫn lấy số thật");
    }

    #[test]
    fn excel_csv_dung_dau_so() {
        assert_eq!(gop_excel(l(&[&["1.234", "1.234.567", "TB.01"]]))[0], ["1,234", "1.234.567", "TB.01"]);
        assert_eq!(gop_csv(l(&[&["1,234", "12.50", "1,234,567"]]))[0], ["1234", "12,50", "1234567"]);
        assert_eq!(gop_csv(l(&[&["1.234", "12,5", "1.234.567"]]))[0], ["1.234", "12,5", "1.234.567"]);
    }

    #[test]
    fn doc_bang_ngoai_tim_tieu_de_va_ngay() {
        let t = b(&[&["BÁO CÁO KHÁCH", "", ""], &["Ngày", "", "Số  khách", "Ghi chú"], &["12/14/2026", "A", "100 đ", ""], &["", "", "", ""], &["12/01/2026", "B", "50", ""]]);
        assert_eq!(t.cot, [("Ngày".into(), LoaiCot::Ngay), ("Cột B".into(), LoaiCot::Chu), ("Số khách".into(), LoaiCot::So)]);
        assert_eq!(t.dong, l(&[&["14/12/2026", "A", "100"], &["01/12/2026", "B", "50"]]));
        assert_eq!(khoang_ngay(&t), "Có số từ 01/12/2026 đến 14/12/2026");
        assert_eq!(b(&[&["Ngày", "SL"], &["2026-12-05", "1"]]).dong[0][0], "05/12/2026");
        let ky = |m: &str| KyBaoCao::tu_ma(m, 2026).unwrap();
        assert_eq!((loc_ky(&t, ky("t12")).dong.len(), loc_ky(&t, ky("t11")).dong.len()), (2, 0));
        let mut k = t.clone();
        chon_cot_ngay(&mut k, &Some(String::new()));
        assert_eq!(loc_ky(&k, ky("t11")).dong.len(), 2, "không lọc theo ngày thì kỳ nào cũng đủ dòng");
        assert!(doc_ngoai(l(&[&["Ngày"]])).is_err() && doc_ngoai(vec![]).is_err());
    }

    fn g(bo_le: bool, giu_trung: bool) -> Ghep {
        let p = |bo: &str, cot: &str| Phan { bo: bo.into(), cot: cot.into(), lay: vec![] };
        Ghep { id: 1, ten: "G".into(), phan: vec![p("a", "Mã"), p("b", "ID")], bo_le, giu_trung, noi: false }
    }

    #[test]
    fn ghep_theo_cot_chung() {
        let x = b(&[&["Mã", "Tên", "SL"], &["TB1", "Bơm", "2"], &["tb1 ", "Bơm", "3,5"], &["TB2", "Quạt", "1"], &["", "Lẻ", "9"]]);
        let y = b(&[&["ID", "SL", "Nhóm"], &["TB1", "10", "Nước"], &["TB3", "4", "Điện"]]);
        let lay = |k: &str| Some(Arc::new(if k == "a" { x.clone() } else { y.clone() }));
        let (t, bao) = ghep(&g(false, false), &lay, &ten).unwrap();
        assert_eq!(t.cot.iter().map(|c| c.0.as_str()).collect::<Vec<_>>(), ["Mã", "Tên", "SL", "SL (B)", "Nhóm", "Số dòng (A)", "Số dòng (B)"]);
        assert_eq!(t.dong, l(&[&["TB1", "Bơm", "5,5", "10", "Nước", "2", "1"], &["TB2", "Quạt", "1", "", "", "1", "0"], &["TB3", "", "", "4", "Điện", "0", "1"]]));
        assert_eq!(bao, "1 mã khớp giữa “A” và “B”, không khớp 1 mã bên “A”, 1 mã bên “B”; “A” có 1 dòng trống cột ghép, không lấy");
        assert_eq!(ghep(&g(true, false), &lay, &ten).unwrap().0.dong.len(), 1);
        let (t, bao) = ghep(&g(false, true), &lay, &ten).unwrap();
        assert_eq!((t.dong.len(), t.dong[1][2].as_str(), t.dong[1][3].as_str()), (4, "3,5", "10"));
        assert!(bao.contains("lặp lại"));
        // Cột đã bị xóa ở nguồn: nói rõ, không ghép sai
        let mut h = g(false, false);
        h.phan[1].cot = "Mã số".into();
        assert_eq!(ghep(&h, &lay, &ten).unwrap_err(), "“B” không còn cột “Mã số”.");
    }

    #[test]
    fn noi_tiep_chung_cot_ngay() {
        let x = b(&[&["Ngày", "SL"], &["01/12/2026", "2"]]);
        let y = b(&[&["Ngày nhập", "sl", "Kho"], &["02/12/2026", "3", "A"]]);
        let (t, bao) = ghep(&Ghep { noi: true, ..g(false, false) }, &|k: &str| Some(Arc::new(if k == "a" { x.clone() } else { y.clone() })), &ten).unwrap();
        assert_eq!(t.cot.iter().map(|c| c.0.as_str()).collect::<Vec<_>>(), ["Ngày", "SL", "Kho", COT_NGUON]);
        assert_eq!(t.dong, l(&[&["01/12/2026", "2", "", "A"], &["02/12/2026", "3", "A", "B"]]));
        assert_eq!(bao, "1 dòng từ “A”, 1 dòng từ “B”");
    }

    #[test]
    fn so_sanh_theo_ngay_va_theo_ma() {
        let dien = b(&[&["Ngày", "Sự kiện", "Tổng"], &["01/12/2026", "Event", "100"], &["02/12/2026", "Setup", "50"], &["03/12/2026", "Event", ""]]);
        let tiec = b(&[&["NGÀY", "KHÁCH"], &["01/12/2026", "200"], &["01/12/2026", "300"], &["04/12/2026", "10"]]);
        let ben = |bo: &str, ten: &str, so: &str| Ben { bo: bo.into(), ten: ten.into(), so: so.into(), tinh: if so.is_empty() { Tinh::Dem } else { Tinh::Tong }, ..Default::default() };
        let lay = |k: &str| Some(Arc::new(if k == "d" { dien.clone() } else { tiec.clone() }));
        let mut c = Cheo { id: 1, ten: "S".into(), a: ben("d", "Điện", "Tổng"), b: ben("t", "Khách", "KHÁCH"), nhom: Some((true, "Sự kiện".into())), ..Default::default() };
        let (t, bao) = so_sanh(&c, &lay, &ten).unwrap();
        assert_eq!(t.cot.iter().map(|c| c.0.as_str()).collect::<Vec<_>>(), ["Ngày", "Điện", "Khách", COT_LECH, COT_MUC_LECH, COT_DOI_CHIEU, "Sự kiện"]);
        assert_eq!(t.dong[0], ["01/12/2026", "100", "500", "-400", "400", "Lệch", "Event"]);
        assert_eq!(t.dong[3], ["04/12/2026", "", "10", "", "", "Chỉ có Khách", ""]);
        assert_eq!(bao, "1 ngày có đủ hai bên, 2 ngày chỉ có Điện, 1 ngày chỉ có Khách");
        // Đếm tiệc: ngày không có tiệc là 0
        c.b = ben("t", "Tiệc", "");
        let t = so_sanh(&c, &lay, &ten).unwrap().0;
        assert_eq!((t.dong[0][2].as_str(), t.dong[1][2].as_str(), t.dong[1][3].as_str()), ("2", "0", "50"));
        // Chia: tổng chia tổng, chỉ lấy ngày có đủ hai số
        let s = Slide { bo: "x".into(), so: "Điện".into(), chia: "Tiệc".into(), tinh: Tinh::TyLe, ..Default::default() };
        let k = super::super::tinh::tinh_slide(&s, &|_| Some(&t), &|_| None, KyBaoCao::tu_ma("t12", 2026).unwrap(), None);
        assert_eq!((k.chuoi[0].so[0], k.chuoi[0].so[1], k.nhan_xet[0].as_str()), (Some(50.0), None, "Cả kỳ 75"));
        // Đối chiếu theo mã, tên cột hai bên khác nhau
        let (x, y) = (b(&[&["Mã", "SL"], &["A", "5"], &["B", "2"]]), b(&[&["Mã hàng", "Tồn"], &["b", "2"], &["A", "4"], &["C", "1"]]));
        let mut c = Cheo { a: ben("a", "Sheet", "SL"), b: ben("b", "App", "Tồn"), theo_cot: true, ..Default::default() };
        (c.a.cot, c.b.cot) = ("Mã".into(), "Mã hàng".into());
        let (t, bao) = so_sanh(&c, &|k: &str| Some(Arc::new(if k == "a" { x.clone() } else { y.clone() })), &ten).unwrap();
        assert_eq!(t.dong.iter().map(|r| r[5].as_str()).collect::<Vec<_>>(), ["Lệch", "Khớp", "Chỉ có App"]);
        assert_eq!(bao, "2 mã có đủ hai bên, 1 mã chỉ có App");
        assert!(so_sanh(&Cheo { theo_cot: false, ..c }, &|_: &str| Some(Arc::new(x.clone())), &ten).unwrap_err().contains("không có cột ngày"));
    }
}
