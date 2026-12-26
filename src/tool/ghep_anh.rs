//! Ghép ảnh với dòng của bảng theo ID, tên, thời gian chụp, hoặc lần lượt. Không đoán: chỗ nào có từ hai cách hiểu thì
//! để trống và nói lý do, người dùng tự chọn ô.

use std::collections::{HashMap, HashSet};

use super::kieu_chen_anh::BangXem;

/// Ngày (số ngày từ 1970-01-01) và giây trong ngày.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Luc {
    pub ngay: i64,
    pub giay: Option<i64>,
}

fn so_ngay(n: i64, t: i64, d: i64) -> Option<i64> {
    let nhuan = n % 4 == 0 && (n % 100 != 0 || n % 400 == 0);
    let cuoi = [31, if nhuan { 29 } else { 28 }, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
    if !(1970..=2200).contains(&n) || !(1..=12).contains(&t) || d < 1 || d > cuoi[t as usize - 1] {
        return None;
    }
    let y = if t <= 2 { n - 1 } else { n };
    let (era, m) = (y / 400, (t + 9) % 12);
    let (yoe, doy) = (y - era * 400, (153 * m + 2) / 5 + d - 1);
    Some(era * 146_097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719_468)
}

fn giay(h: i64, m: i64, s: i64) -> Option<i64> {
    ((0..24).contains(&h) && (0..60).contains(&m) && (0..60).contains(&s)).then_some(h * 3600 + m * 60 + s)
}

impl Luc {
    /// "21/12/2026 10:30"
    pub fn chu(&self) -> String {
        let z = self.ngay + 719_468;
        let era = z.div_euclid(146_097);
        let doe = z.rem_euclid(146_097);
        let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let (d, t) = (doy - (153 * mp + 2) / 5 + 1, if mp < 10 { mp + 3 } else { mp - 9 });
        let n = yoe + era * 400 + i64::from(t <= 2);
        let gio = self.giay.map(|g| format!(" {:02}:{:02}", g / 3600, g / 60 % 60)).unwrap_or_default();
        format!("{d:02}/{t:02}/{n}{gio}")
    }
}

/// Các cụm chữ số: (giá trị, số chữ số).
fn cum_so(s: &str) -> Vec<(i64, usize)> {
    s.split(|c: char| !c.is_ascii_digit()).filter(|x| !x.is_empty()).map(|x| (x.parse().unwrap_or(-1), x.len())).collect()
}

/// Giờ có chữ SA/CH, AM/PM ở sau thì đổi về 24 giờ.
fn gio_24(h: i64, chu: &str) -> i64 {
    let c = chu.to_lowercase();
    let co = |x: &str| c.split(|c: char| !c.is_alphabetic()).any(|w| w == x);
    match h {
        1..=11 if co("pm") || co("ch") => h + 12,
        12 if co("am") || co("sa") => 0,
        _ => h,
    }
}

/// Ngày giờ trong EXIF: "2026:12:21 10:30:05".
pub fn tu_exif(s: &str) -> Option<Luc> {
    let c: Vec<i64> = cum_so(s).iter().map(|x| x.0).collect();
    Some(Luc { ngay: so_ngay(*c.first()?, *c.get(1)?, *c.get(2)?)?, giay: giay(*c.get(3)?, *c.get(4)?, *c.get(5).unwrap_or(&0)) })
}

/// Ngày dạng số/số/năm trong một chuỗi: (số đầu, số hai).
fn hai_so(s: &str) -> Option<(i64, i64)> {
    let c = cum_so(s);
    c.windows(3).find(|w| w[0].1 <= 2 && w[1].1 <= 2 && w[2].1 == 4 && (1970..=2200).contains(&w[2].0)).map(|w| (w[0].0, w[1].0))
}

/// Trong nhóm này tháng có đứng trước ngày không ("12-21-2026"). Không có bằng chứng thì ngày đứng trước.
pub fn thang_truoc<'a>(ds: impl Iterator<Item = &'a str>) -> bool {
    let (mut truoc, mut sau) = (false, false);
    for (a, b) in ds.filter_map(hai_so) {
        truoc |= a <= 12 && b > 12;
        sau |= a > 12 && b <= 12;
    }
    truoc && !sau
}

/// Ngày giờ viết trong tên ảnh hoặc trong ô: "IMG_20261221_103005", "2026-12-21 10.30", "12-21-2026 10-30", "21/12/2026 8h30".
pub fn tu_chu(s: &str, thang_truoc: bool) -> Option<Luc> {
    let c = cum_so(s);
    for i in 0..c.len() {
        let (a, na) = c[i];
        // Sau ngày là giờ: 103005, 1030, hoặc 10 30 [05]
        let gio = |j: usize| -> Option<i64> {
            let (h, n) = *c.get(j)?;
            match n {
                6 => giay(h / 10_000, h / 100 % 100, h % 100),
                4 => giay(h / 100, h % 100, 0),
                1 | 2 => {
                    let (m, nm) = *c.get(j + 1).unwrap_or(&(0, 2));
                    if nm != 2 {
                        return None;
                    }
                    giay(gio_24(h, s), m, c.get(j + 2).filter(|x| x.1 == 2).map_or(0, |x| x.0))
                }
                _ => None,
            }
        };
        if na == 8 {
            if let Some(ngay) = so_ngay(a / 10_000, a / 100 % 100, a % 100) {
                return Some(Luc { ngay, giay: gio(i + 1) });
            }
        }
        if na == 14 {
            if let Some(ngay) = so_ngay(a / 10_000_000_000, a / 100_000_000 % 100, a / 1_000_000 % 100) {
                return Some(Luc { ngay, giay: giay(a / 10_000 % 100, a / 100 % 100, a % 100) });
            }
        }
        let (Some(&(b, nb)), Some(&(d, nd))) = (c.get(i + 1), c.get(i + 2)) else { continue };
        if nb > 2 {
            continue;
        }
        let ngay = if na == 4 && nd <= 2 {
            so_ngay(a, b, d)
        } else if na <= 2 && nd == 4 {
            let (x, y) = if thang_truoc { (b, a) } else { (a, b) };
            so_ngay(d, y, x).or_else(|| so_ngay(d, x, y))
        } else {
            None
        };
        if let Some(ngay) = ngay {
            // Ô chỉ có giờ của Excel hiện thành ngày 30, 31/12/1899: đã bị so_ngay loại
            return Some(Luc { ngay, giay: gio(i + 3) });
        }
    }
    None
}

/// Chỉ giờ: "08:30", "8h30", "31/12/1899 08:30" (ô chỉ có giờ của Excel).
pub fn chi_gio(s: &str) -> Option<i64> {
    let s = s.trim();
    let g = s.rsplit_once(' ').filter(|(d, _)| d.contains("/18") || d.contains("/19")).map_or(s, |x| x.1);
    let c = cum_so(g);
    let (h, m) = (c.first()?, c.get(1).copied().unwrap_or((0, 2)));
    if h.1 > 2 || m.1 > 2 || !g.contains([':', 'h', 'H', 'g']) {
        return None;
    }
    giay(gio_24(h.0, g), m.0, c.get(2).map_or(0, |x| x.0))
}

/// Chữ thường; `bo_dau`: bỏ luôn dấu tiếng Việt.
fn chu_thuong(s: &str, bo_dau: bool) -> String {
    let mut x = String::with_capacity(s.len());
    for c in s.chars().flat_map(char::to_lowercase) {
        if !bo_dau {
            x.push(c);
            continue;
        }
        // Dấu rời (tên file từ iPhone, máy Mac)
        if ('\u{300}'..='\u{36f}').contains(&c) {
            continue;
        }
        x.push(match c {
            'à'..='å' | 'ă' | 'ạ' | 'ả' | 'ấ' | 'ầ' | 'ẩ' | 'ẫ' | 'ậ' | 'ắ' | 'ằ' | 'ẳ' | 'ẵ' | 'ặ' => 'a',
            'è'..='ë' | 'ẹ' | 'ẻ' | 'ẽ' | 'ế' | 'ề' | 'ể' | 'ễ' | 'ệ' => 'e',
            'ì'..='ï' | 'ĩ' | 'ỉ' | 'ị' => 'i',
            'ò'..='ö' | 'ơ' | 'ọ' | 'ỏ' | 'ố' | 'ồ' | 'ổ' | 'ỗ' | 'ộ' | 'ớ' | 'ờ' | 'ở' | 'ỡ' | 'ợ' => 'o',
            'ù'..='ü' | 'ũ' | 'ư' | 'ụ' | 'ủ' | 'ứ' | 'ừ' | 'ử' | 'ữ' | 'ự' => 'u',
            'ý' | 'ỳ' | 'ỵ' | 'ỷ' | 'ỹ' => 'y',
            'đ' => 'd',
            c => c,
        });
    }
    x
}

/// Một mảnh của tên: "TB001" có hai mảnh "tb", "001", nên "TB-001" là một nhưng "TB-1-12" khác "TB-11-2".
#[derive(Clone, Debug, PartialEq)]
struct Manh {
    chu: String,
    /// Chữ hay số liền trước cùng từ
    lien: bool,
    /// Nối với từ trước bằng đúng một dấu "-", "." hoặc "/"
    noi: bool,
}

impl Manh {
    fn so(&self) -> bool {
        self.chu.starts_with(|c: char| c.is_ascii_digit())
    }
    /// Ngày giờ dán vào tên ảnh: 20261221, 103005
    fn dau_gio(&self) -> bool {
        self.so() && self.chu.len() >= 6
    }
}

fn tach(s: &str) -> Vec<Manh> {
    let mut ra: Vec<Manh> = Vec::new();
    // Các dấu nằm giữa từ trước và từ này
    let mut giua = String::new();
    for c in s.chars() {
        if !c.is_alphanumeric() {
            giua.push(c);
            continue;
        }
        let so = c.is_ascii_digit();
        match ra.last_mut() {
            Some(m) if giua.is_empty() && m.so() == so => m.chu.push(c),
            t => {
                let lien = t.is_some() && giua.is_empty();
                // "-5" khác "5"
                if ra.is_empty() && so && giua.ends_with('-') {
                    ra.push(Manh { chu: "-".into(), lien: false, noi: false });
                }
                ra.push(Manh { chu: c.into(), lien, noi: matches!(giua.as_str(), "-" | "." | "/") });
            }
        }
        giua.clear();
    }
    ra
}

/// Tên ảnh không có đuôi file và "(2)" do máy tự thêm.
fn ten_goc(ten: &str) -> &str {
    let t = match ten.rsplit_once('.') {
        Some((a, d)) if !a.is_empty() && d.len() <= 5 && d.chars().all(|c| c.is_ascii_alphanumeric()) && d.chars().any(|c| c.is_ascii_alphabetic()) => a,
        _ => ten,
    };
    let t = t.trim_end();
    match t.strip_suffix(')').and_then(|x| x.rsplit_once('(')) {
        Some((a, so)) if !a.trim().is_empty() && so.chars().all(|c| c.is_ascii_digit()) => a.trim_end(),
        _ => t,
    }
}

/// Mã trong tên ảnh do AppSheet đặt: "AT00039.LINK HINH.070547.jpg" → "AT00039" (mã, tên cột, 6 số).
fn ma_appsheet(ten: &str) -> Option<&str> {
    let (dau, so) = ten_goc(ten).rsplit_once('.')?;
    let (ma, cot) = dau.rsplit_once('.')?;
    (so.len() == 6 && so.chars().all(|c| c.is_ascii_digit()) && cot.chars().any(char::is_alphabetic) && !ma.trim().is_empty()).then_some(ma)
}

/// Tên file ảnh bỏ thư mục và đuôi, chữ thường; `None` = không phải tên file ảnh.
fn ten_file(s: &str) -> Option<String> {
    let t = s.trim().rsplit(['/', '\\']).next()?;
    let (a, d) = t.rsplit_once('.')?;
    (!a.is_empty() && ["jpg", "jpeg", "png", "webp", "gif", "bmp", "heic", "heif"].contains(&d.to_lowercase().as_str())).then(|| a.to_lowercase())
}

/// Tên ảnh, giá trị một ô: đã tách sẵn để so nhiều lần.
struct Ten {
    goc: String,
    /// Mảnh bỏ dấu, chỉ để so
    manh: Vec<Manh>,
    /// Chữ thường còn dấu; rỗng khi viết không dấu
    co_dau: Vec<Manh>,
}

impl Ten {
    fn moi(s: &str) -> Ten {
        let (thuong, khong) = (chu_thuong(s, false), chu_thuong(s, true));
        let co_dau = if thuong == khong { vec![] } else { tach(&thuong) };
        Ten { goc: s.split_whitespace().collect::<Vec<_>>().join(" "), manh: tach(&khong), co_dau }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Khop {
    /// Giống một phần, không được tự chèn
    Ngo,
    /// Tên ảnh có chứa trọn mã
    CoMa,
    /// Trùng cả tên, chỉ khác dấu câu, hoa thường
    Trung,
    TrungHoa,
    Y,
}

/// Tên ảnh `t` có đúng là của giá trị `o` không. Không chắc thì là `Ngo`: chèn sai dòng là hỏng dữ liệu.
fn khop(t: &Ten, o: &Ten) -> Option<Khop> {
    if o.manh.is_empty() || t.manh.is_empty() {
        return None;
    }
    if t.goc == o.goc {
        return Some(Khop::Y);
    }
    let cung = |a: &[Manh], b: &[Manh]| a.len() == b.len() && a.iter().zip(b).all(|(x, y)| x.chu == y.chu);
    // Tên ảnh có dấu thì phải đúng dấu: "Tủ" khác "Tư"
    let dung_dau = |tu: usize, n: usize| t.co_dau.is_empty() || (t.co_dau.len() == t.manh.len() && cung(&t.co_dau[tu..tu + n], if o.co_dau.is_empty() { &o.manh } else { &o.co_dau }));
    let chac = |k: Khop, tu: usize, n: usize| Some(if dung_dau(tu, n) { k } else { Khop::Ngo });
    if t.goc.to_lowercase() == o.goc.to_lowercase() {
        return Some(Khop::TrungHoa);
    }
    if cung(&t.manh, &o.manh) {
        return chac(Khop::Trung, 0, t.manh.len());
    }
    // Giá trị chỉ toàn số ("1", "2026") dễ trùng ngày giờ, số thứ tự trong tên ảnh: phải trùng cả tên
    if o.manh.iter().all(|m| m.so() || m.chu == "-") {
        return None;
    }
    // Bỏ ngày giờ ở đầu, cuối tên ảnh rồi vẫn phải trùng cả tên
    let dau = t.manh.iter().take_while(|m| m.dau_gio()).count();
    let cuoi = t.manh.iter().rev().take_while(|m| m.dau_gio()).count();
    if (dau + cuoi) < t.manh.len() && cung(&t.manh[dau..t.manh.len() - cuoi], &o.manh) {
        return chac(Khop::Trung, dau, o.manh.len());
    }
    let n = o.manh.len();
    // Mã là một chữ liền có cả chữ và số ("TB-001"); tên thường ("Bơm nước") nằm trong "Bơm nước thải" là máy khác
    let la_ma = !o.goc.contains(' ') && o.manh.iter().any(Manh::so);
    let mut kq = None;
    for i in 0..(t.manh.len() + 1).saturating_sub(n) {
        let (truoc, sau) = (i.checked_sub(1).map(|k| &t.manh[k]), t.manh.get(i + n));
        if t.manh[i].lien || sau.is_some_and(|m| m.lien) || !cung(&t.manh[i..i + n], &o.manh) {
            continue;
        }
        // "TB-1" trong "TB-1-12", "TB-1 2", "HN-TB-1": có thể là mã khác
        let ro = |k: Option<&Manh>, noi: bool| k.is_none_or(|m| m.dau_gio() || (!noi && !m.so()));
        if la_ma && ro(truoc, t.manh[i].noi) && ro(sau, sau.is_some_and(|m| m.noi)) {
            return chac(Khop::CoMa, i, n);
        }
        kq = Some(Khop::Ngo);
    }
    kq
}

#[derive(Clone, Debug, PartialEq)]
pub struct Anh {
    pub ten: String,
    pub luc: Option<Luc>,
}

/// Một dòng nhận ảnh được: giá trị các cột căn cứ và thời gian.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Dong {
    pub so: u32,
    pub chu: Vec<String>,
    pub luc: Option<Luc>,
}

/// `lech`: ô có cả giờ thì lệch tối đa bao nhiêu giây.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CanCu {
    pub theo_chu: bool,
    pub theo_gio: bool,
    pub lech: i64,
}

/// Kết quả cho từng ảnh: số dòng, hoặc lý do chưa khớp. Có từ hai dòng cùng hợp thì không tự chọn.
pub fn ghep(anh: &[Anh], dong: &[Dong], c: CanCu) -> Vec<Result<u32, String>> {
    let ten_dong: Vec<Vec<Ten>> = if c.theo_chu { dong.iter().map(|d| d.chu.iter().map(|x| Ten::moi(x)).collect()).collect() } else { vec![] };
    let mut kq: Vec<Result<u32, String>> = vec![Err(String::new()); anh.len()];
    // (khoảng cách giờ, ảnh, dòng)
    let mut cap: Vec<(i64, usize, usize)> = Vec::new();
    let nhieu = |n: usize| format!("Có {n} dòng cùng hợp, hãy chọn ô");
    for (i, a) in anh.iter().enumerate() {
        let mut ung: Vec<usize> = (0..dong.len()).collect();
        if c.theo_chu {
            let appsheet = ma_appsheet(&a.ten);
            let ten = Ten::moi(appsheet.unwrap_or_else(|| ten_goc(&a.ten)));
            // Mọi cột căn cứ phải có trong tên ảnh, ít nhất một cột khớp chắc chắn
            let diem: Vec<(usize, Khop)> = ten_dong
                .iter()
                .enumerate()
                .filter_map(|(j, d)| Some((j, d.iter().map(|o| khop(&ten, o)).collect::<Option<Vec<_>>>()?.into_iter().max()?)))
                // Tên do AppSheet đặt có trọn mã ở đầu: chỉ chứa mã thôi là mã khác
                .map(|(j, k)| (j, if appsheet.is_some() && k == Khop::CoMa { Khop::Ngo } else { k }))
                .collect();
            let cao = diem.iter().map(|x| x.1).max();
            ung = diem.iter().filter(|x| Some(x.1) == cao).map(|x| x.0).collect();
            if cao.is_none_or(|k| k == Khop::Ngo) {
                kq[i] = Err(match ung.as_slice() {
                    [] => KHONG_TRUNG.into(),
                    [j] => format!("Chỉ gần giống dòng {}, hãy chọn ô", dong[*j].so + 1),
                    _ => format!("Gần giống {} dòng, hãy chọn ô", ung.len()),
                });
                continue;
            }
            // AppSheet giữ cả ảnh cũ của cùng một dòng: không biết ảnh nào đang dùng
            if let Some(ma) = appsheet {
                let n = anh.iter().filter(|x| ma_appsheet(&x.ten).is_some_and(|m| m.eq_ignore_ascii_case(ma))).count();
                if n > 1 {
                    kq[i] = Err(format!("Có {n} ảnh cùng mã {ma}, hãy chọn ảnh đúng"));
                    continue;
                }
            }
            // Tên ảnh còn nhắc tới mã của dòng khác ("TB-10 TB-001"): không biết lấy mã nào
            if cao == Some(Khop::CoMa) {
                let gop = |j: usize| ten_dong[j].iter().flat_map(|t| &t.manh).map(|m| m.chu.as_str()).collect::<Vec<_>>();
                let lay = gop(ung[0]);
                let khac = diem.iter().filter(|x| x.1 == Khop::Ngo).map(|x| gop(x.0)).find(|g| !lay.windows(g.len()).any(|w| w == g.as_slice()));
                if khac.is_some() {
                    kq[i] = Err("Tên ảnh giống nhiều dòng, hãy chọn ô".into());
                    continue;
                }
            }
        }
        let mut cach = 0;
        if c.theo_gio {
            let Some(l) = a.luc else {
                kq[i] = Err("Ảnh không có giờ chụp".into());
                continue;
            };
            ung.retain(|j| dong[*j].luc.is_some_and(|d| d.ngay == l.ngay || (d.giay.is_some() && l.giay.is_some() && (d.ngay - l.ngay).abs() == 1)));
            let gan: Vec<(i64, usize)> = ung
                .iter()
                .filter_map(|j| {
                    let d = dong[*j].luc?;
                    Some((((d.ngay - l.ngay) * 86_400 + d.giay? - l.giay?).abs(), *j))
                })
                .filter(|x| x.0 <= c.lech)
                .collect();
            if let Some(min) = gan.iter().map(|x| x.0).min() {
                // Chỉ nhận dòng gần nhất; dòng đó có ảnh khác rồi thì không đẩy sang dòng kế
                cach = min;
                ung = gan.into_iter().filter(|x| x.0 == min).map(|x| x.1).collect();
            } else {
                // Dòng chỉ ghi ngày, không ghi giờ
                let cung_ngay = ung.iter().any(|j| dong[*j].luc.is_some_and(|d| d.ngay == l.ngay));
                ung.retain(|j| dong[*j].luc.is_some_and(|d| d.ngay == l.ngay && (d.giay.is_none() || l.giay.is_none())));
                if ung.is_empty() {
                    kq[i] = Err(if cung_ngay { "Không có dòng nào gần giờ chụp" } else { "Không có dòng nào cùng ngày chụp" }.into());
                    continue;
                }
            }
        }
        match ung.as_slice() {
            [j] => cap.push((cach, i, *j)),
            _ => kq[i] = Err(nhieu(ung.len())),
        }
    }
    let mut dung: std::collections::HashMap<usize, usize> = Default::default();
    cap.sort();
    for (_, i, j) in cap {
        kq[i] = match dung.entry(j) {
            std::collections::hash_map::Entry::Occupied(_) => Err(da_co(anh, &dung, j)),
            std::collections::hash_map::Entry::Vacant(v) => {
                v.insert(i);
                Ok(dong[j].so)
            }
        };
    }
    kq
}

fn da_co(anh: &[Anh], dung: &std::collections::HashMap<usize, usize>, j: usize) -> String {
    format!("Dòng này đã nhận ảnh {}", dung.get(&j).map_or("khác", |i| anh[*i].ten.as_str()))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cach {
    CanCu,
    LanLuot,
    TuChon,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThuTu {
    Chon,
    Ten,
    Gio,
}

/// Lựa chọn ở bước 3. Cột đếm từ 0; `None` = không dùng căn cứ đó.
#[derive(Clone, Debug, PartialEq)]
pub struct ChonGhep {
    pub cach: Cach,
    pub id: Option<usize>,
    pub ten: Option<usize>,
    pub ngay: Option<usize>,
    /// Cột giờ khi giờ nằm riêng một cột
    pub gio: Option<usize>,
    pub lech_phut: i64,
    pub thu_tu: ThuTu,
    pub thay: bool,
}

const KHONG_TRUNG: &str = "Không có dòng nào trùng tên ảnh";

/// So tên theo kiểu người đọc: "ảnh 2" trước "ảnh 10".
fn so_ten(a: &str, b: &str) -> std::cmp::Ordering {
    let cat = |s: &str| {
        let mut ra: Vec<(u64, String)> = Vec::new();
        for c in s.chars().flat_map(char::to_lowercase) {
            match (c.to_digit(10), ra.last_mut()) {
                (Some(d), Some(x)) if x.1.is_empty() => x.0 = x.0.saturating_mul(10).saturating_add(d as u64),
                (Some(d), _) => ra.push((d as u64, String::new())),
                (None, Some(x)) if !x.1.is_empty() => x.1.push(c),
                (None, _) => ra.push((u64::MAX, c.to_string())),
            }
        }
        ra
    };
    cat(a).cmp(&cat(b))
}

/// Bảng có cột ghi tên file ảnh ("ẢNH/AT00002.LINK HINH.022202.jpg"): dòng ghi đúng tên file là dòng của ảnh, chắc hơn mã
/// trong tên ảnh (mã có thể đã đổi sau khi chụp).
fn theo_ten_file(b: &BangXem, dung: &[usize], anh: &[Anh], kq: &mut [Result<u32, String>]) {
    let (mut cua, mut file_cua) = (HashMap::<String, Vec<u32>>::new(), HashMap::<u32, &str>::new());
    for d in dung {
        for o in &b.dong[*d] {
            let Some(t) = ten_file(o) else { continue };
            let v = cua.entry(t).or_default();
            if !v.contains(&(*d as u32)) {
                v.push(*d as u32);
            }
            file_cua.entry(*d as u32).or_insert(o.trim().rsplit(['/', '\\']).next().unwrap_or_default());
        }
    }
    if cua.is_empty() {
        return;
    }
    let ten: Vec<Option<String>> = anh.iter().map(|a| ten_file(&a.ten)).collect();
    for (i, k) in kq.iter_mut().enumerate() {
        let Some(t) = &ten[i] else { continue };
        *k = match cua.get(t).map(Vec::as_slice) {
            Some([_]) if ten.iter().filter(|x| x.as_ref() == Some(t)).count() > 1 => Err("Có nhiều ảnh cùng tên file này, hãy chọn ảnh đúng".into()),
            Some([d]) => Ok(*d),
            Some(v) => Err(format!("Tên file này ghi ở {} dòng, hãy chọn ô", v.len())),
            // Mã giống nhưng dòng đó đang ghi file khác: ảnh cũ, hoặc mã đã đổi sang thiết bị khác
            None => match (&*k, ma_appsheet(&anh[i].ten)) {
                (Ok(d), Some(_)) if file_cua.contains_key(d) => Err(format!("Dòng {} ghi file ảnh khác: {}", d + 1, file_cua[d])),
                _ => continue,
            },
        };
    }
}

/// Các dòng có thể là của ảnh, giống nhất đứng trước: để hiện đầu bảng chọn ô.
pub fn goi_y(b: &BangXem, tieu_de: usize, ten: &str, c: &ChonGhep) -> Vec<u32> {
    let (file, t) = (ten_file(ten), Ten::moi(ma_appsheet(ten).unwrap_or_else(|| ten_goc(ten))));
    let mut v: Vec<(u8, u32)> = (tieu_de + 1..b.dong.len())
        .filter_map(|d| {
            let r = &b.dong[d];
            if file.is_some() && r.iter().any(|o| ten_file(o) == file) {
                return Some((0, d as u32));
            }
            let cao = [c.id, c.ten].into_iter().flatten().filter_map(|k| khop(&t, &Ten::moi(r.get(k)?))).max()?;
            Some((if cao == Khop::Ngo { 2 } else { 1 }, d as u32))
        })
        .collect();
    v.sort();
    v.into_iter().map(|x| x.1).collect()
}

/// Dòng nhận từng ảnh (đếm từ 0), hoặc lý do chưa chèn. `tay`: dòng người dùng tự chọn; `Some(None)` = bỏ ảnh này.
pub fn ke_hoach(b: &BangXem, tieu_de: usize, cot: usize, anh: &[Anh], tay: &[Option<Option<u32>>], c: &ChonGhep) -> Vec<Result<u32, String>> {
    let cot_n = cot as u32;
    let goc = |d: u32| b.gop.iter().find(|g| (g.0..=g.2).contains(&d) && (g.1..=g.3).contains(&cot_n)).map_or((d, cot_n), |g| (g.0, g.1));
    let co_anh: HashSet<(u32, u32)> = b.anh.iter().map(|a| (a.dong, a.cot)).collect();
    let dong_an: HashSet<u32> = b.dong_an.iter().copied().collect();
    let cot_an = b.cot_an.contains(&cot_n);
    let o = |d: usize, k: Option<usize>| k.and_then(|k| b.dong.get(d)?.get(k)).map_or("", String::as_str);
    // Dòng có dữ liệu, dưới tiêu đề; ô gộp chỉ tính một lần
    let dung: Vec<usize> = (tieu_de + 1..b.dong.len()).filter(|d| b.dong[*d].iter().any(|x| !x.trim().is_empty()) && goc(*d as u32) == (*d as u32, cot_n)).collect();
    let mut kq: Vec<Result<u32, String>> = match c.cach {
        Cach::TuChon => vec![Err("Chưa chọn ô".into()); anh.len()],
        Cach::LanLuot => {
            let da_lay: HashSet<u32> = tay.iter().filter_map(|t| (*t)?).collect();
            let mut trong = dung.iter().map(|d| *d as u32).filter(|d| !dong_an.contains(d) && !da_lay.contains(d) && (c.thay || (!co_anh.contains(&(*d, cot_n)) && o(*d as usize, Some(cot)).trim().is_empty())));
            let mut tt: Vec<usize> = (0..anh.len()).filter(|i| tay[*i].is_none()).collect();
            match c.thu_tu {
                ThuTu::Chon => {}
                ThuTu::Ten => tt.sort_by(|a, b| so_ten(&anh[*a].ten, &anh[*b].ten)),
                // Ảnh không có giờ chụp thì để sau cùng
                ThuTu::Gio => tt.sort_by_key(|i| (anh[*i].luc.is_none(), anh[*i].luc)),
            }
            let mut kq = vec![Err("Hết ô trống".to_string()); anh.len()];
            for i in tt {
                if let Some(d) = trong.next() {
                    kq[i] = Ok(d);
                }
            }
            // Tên ảnh đã nói rõ là của dòng khác thì không chèn vào dòng này
            if c.id.is_some() || c.ten.is_some() {
                let ds: Vec<Dong> = dung.iter().map(|d| Dong { so: *d as u32, chu: [c.id, c.ten].into_iter().flatten().map(|k| o(*d, Some(k)).to_string()).collect(), luc: None }).collect();
                let theo_ten = ghep(anh, &ds, CanCu { theo_chu: true, theo_gio: false, lech: 0 });
                for (k, t) in kq.iter_mut().zip(theo_ten) {
                    let Ok(d) = *k else { continue };
                    match t {
                        Ok(dung) if dung != d => *k = Err(format!("Tên ảnh là của dòng {}, không phải dòng {}", dung + 1, d + 1)),
                        // Tên giống nhiều dòng, chỉ gần giống: không chắc thì người dùng chọn ô
                        Err(e) if e != KHONG_TRUNG => *k = Err(e),
                        _ => {}
                    }
                }
            }
            kq
        }
        Cach::CanCu if c.id.is_none() && c.ten.is_none() && c.ngay.is_none() => vec![Err("Chưa chọn căn cứ để ghép".into()); anh.len()],
        Cach::CanCu => {
            let dau = thang_truoc(dung.iter().map(|d| o(*d, c.ngay)));
            let ds: Vec<Dong> = dung
                .iter()
                .map(|d| {
                    let mut luc = tu_chu(o(*d, c.ngay), dau);
                    if let (Some(l), Some(g)) = (luc.as_mut(), chi_gio(o(*d, c.gio))) {
                        l.giay = Some(g);
                    }
                    Dong { so: *d as u32, chu: [c.id, c.ten].into_iter().flatten().map(|k| o(*d, Some(k)).to_string()).collect(), luc }
                })
                .collect();
            ghep(anh, &ds, CanCu { theo_chu: c.id.is_some() || c.ten.is_some(), theo_gio: c.ngay.is_some(), lech: c.lech_phut * 60 })
        }
    };
    if c.cach == Cach::CanCu && c.ngay.is_none() && (c.id.is_some() || c.ten.is_some()) {
        theo_ten_file(b, &dung, anh, &mut kq);
    }
    for (k, t) in kq.iter_mut().zip(tay) {
        match t {
            Some(Some(d)) => *k = Ok(*d),
            Some(None) => *k = Err("Bỏ ảnh này".into()),
            None => {}
        }
    }
    // Ô người dùng tự chọn được ưu tiên trước ô tự ghép
    let mut nhan: HashMap<u32, usize> = tay.iter().enumerate().rev().filter_map(|(i, t)| Some(((*t)??, i))).collect();
    for (i, k) in kq.iter_mut().enumerate() {
        let Ok(d) = *k else { continue };
        let g = goc(d);
        let ai = *nhan.entry(d).or_insert(i);
        if ai != i {
            *k = Err(format!("Dòng này đã nhận ảnh {}", anh[ai].ten));
        } else if cot_an || dong_an.contains(&g.0) {
            *k = Err("Ô đang bị ẩn trong file".into());
        } else if !c.thay && co_anh.contains(&g) {
            *k = Err("Ô đã có ảnh".into());
        }
    }
    kq
}

/// Một nơi nhận ảnh: một sheet của một file, có dòng tiêu đề, cột ảnh, căn cứ riêng.
pub struct Noi<'a> {
    pub ten: String,
    pub bang: &'a BangXem,
    pub tieu_de: usize,
    pub cot: usize,
    pub chon: &'a ChonGhep,
}

/// Ảnh có dòng hợp ở nơi này nhưng vướng (ô đã có ảnh, hai dòng cùng hợp…), khác với nơi không có dòng nào của ảnh.
fn vuong(loi: &str) -> bool {
    let khong = [KHONG_TRUNG, "Không có dòng nào", "Chỉ gần giống", "Gần giống", "Ảnh không có giờ", "Chưa chọn", "Hết ô trống"];
    !khong.iter().any(|k| loi.starts_with(k)) && !loi.contains("ghi file ảnh khác")
}

/// Ghép một nhóm ảnh với nhiều nơi. Kết quả từng ảnh: các (nơi, dòng), hoặc lý do chưa chèn.
/// `tay`: ô đã biết chắc; `Some(None)` = bỏ ảnh. Ảnh hợp từ hai nơi trở lên thì không tự chọn, trừ khi `vao_het`.
pub fn ke_hoach_nhieu(noi: &[Noi], anh: &[Anh], tay: &[Option<Option<(usize, u32)>>], vao_het: bool) -> Vec<Result<Vec<(usize, u32)>, String>> {
    // Ô đã biết chắc ở nơi khác thì ở nơi này coi như bỏ
    let tay_cua = |j: usize| -> Vec<Option<Option<u32>>> { tay.iter().map(|t| t.map(|t| t.filter(|x| x.0 == j).map(|x| x.1))).collect() };
    let ghep = |j: usize, t: &[Option<Option<u32>>]| ke_hoach(noi[j].bang, noi[j].tieu_de, noi[j].cot, anh, t, noi[j].chon);
    let lan_luot = noi.iter().any(|n| n.chon.cach == Cach::LanLuot);
    let mut kq: Vec<Vec<Result<u32, String>>> = Vec::with_capacity(noi.len());
    for j in 0..noi.len() {
        let mut t = tay_cua(j);
        if lan_luot {
            // Xếp hết nơi trước rồi mới sang nơi sau
            for (i, x) in t.iter_mut().enumerate() {
                if x.is_none() && kq.iter().any(|k| !k[i].as_ref().is_err_and(|e| !vuong(e))) {
                    *x = Some(None);
                }
            }
        }
        kq.push(ghep(j, &t));
    }
    // Xếp lần lượt mà tên ảnh là của nơi khác thì không xếp vào đây
    let theo_ten: Vec<Vec<Result<u32, String>>> = if lan_luot && noi.len() > 1 {
        noi.iter().map(|n| ke_hoach(n.bang, n.tieu_de, n.cot, anh, &vec![None; anh.len()], &ChonGhep { cach: Cach::CanCu, ngay: None, gio: None, ..n.chon.clone() })).collect()
    } else {
        vec![]
    };
    let o = |j: usize, i: usize| match &kq[j][i] {
        Ok(d) => format!("{} dòng {}", noi[j].ten, d + 1),
        Err(_) => noi[j].ten.clone(),
    };
    let co_ten = |j: usize, e: &str| if noi.len() > 1 { format!("{}: {e}", noi[j].ten) } else { e.to_string() };
    (0..anh.len())
        .map(|i| {
            match tay[i] {
                Some(None) => return Err("Bỏ ảnh này".into()),
                Some(Some((j, _))) => return kq.get(j).map_or_else(|| Err("Chưa chọn ô".into()), |k| k[i].clone().map(|d| vec![(j, d)]).map_err(|e| co_ten(j, &e))),
                None => {}
            }
            let duoc: Vec<(usize, u32)> = (0..noi.len()).filter_map(|j| Some((j, *kq[j][i].as_ref().ok()?))).collect();
            if lan_luot {
                if let Some((j, _)) = duoc.first() {
                    if let Some(k) = theo_ten.iter().enumerate().position(|(k, t)| k != *j && t[i].as_ref().map_or_else(|e| vuong(e), |_| true)) {
                        return Err(format!("Tên ảnh hợp với {}, hãy chọn ô", noi[k].ten));
                    }
                    return Ok(duoc);
                }
                let j = (0..noi.len()).find(|j| kq[*j][i].as_ref().is_err_and(|e| vuong(e)));
                return Err(j.map_or_else(|| "Hết ô trống".into(), |j| co_ten(j, kq[j][i].as_ref().unwrap_err())));
            }
            if vao_het && !duoc.is_empty() {
                return Ok(duoc);
            }
            let hop: Vec<usize> = (0..noi.len()).filter(|j| kq[*j][i].as_ref().map_or_else(|e| vuong(e), |_| true)).collect();
            match (hop.as_slice(), duoc.is_empty()) {
                ([_], false) => Ok(duoc),
                ([j], true) => Err(co_ten(*j, kq[*j][i].as_ref().unwrap_err())),
                ([], _) => Err((0..noi.len()).find_map(|j| kq[j][i].as_ref().err().filter(|e| *e != KHONG_TRUNG && !e.starts_with("Chưa chọn")).map(|e| co_ten(j, e))).or_else(|| kq.iter().find_map(|k| k[i].as_ref().err().filter(|e| *e == KHONG_TRUNG).cloned())).or_else(|| kq.first().and_then(|k| k[i].clone().err())).unwrap_or_default()),
                (v, _) => Err(format!("Hợp ở {} nơi ({}), hãy chọn ô", v.len(), v.iter().take(3).map(|j| o(*j, i)).collect::<Vec<_>>().join(", "))),
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn l(s: &str) -> Option<Luc> {
        tu_chu(s, false)
    }
    fn hien(x: Option<Luc>) -> String {
        x.map(|l| l.chu()).unwrap_or_default()
    }

    #[test]
    fn doc_ngay_gio() {
        for (s, r) in [
            ("IMG_20261221_103005.jpg", "21/12/2026 10:30"),
            ("20261221103005.jpg", "21/12/2026 10:30"),
            ("2026-12-21 10.30.05.png", "21/12/2026 10:30"),
            ("21-12-2026 8-05.jpg", "21/12/2026 08:05"),
            ("12-21-2026 10-30.jpg", "21/12/2026 10:30"),
            ("Screenshot 2026-02-28 at 3.05 PM", "28/02/2026 15:05"),
            ("21/12/2026", "21/12/2026"),
            ("1/3/2024 8h30", "01/03/2024 08:30"),
            ("29/02/2024", "29/02/2024"),
            ("29/02/2026", ""),
            ("31/12/1899 08:30", ""),
            ("TB-001.jpg", ""),
            ("IMG_4021.jpg", ""),
            ("0912345678", ""),
        ] {
            assert_eq!(hien(l(s)), r, "{s}");
        }
        assert_eq!(hien(tu_exif("2026:12:21 10:30:05")), "21/12/2026 10:30");
        // Tên ảnh kiểu tháng trước: nhờ ảnh khác trong nhóm mới biết
        let ten = ["12-21-2026 10-30.jpg", "11-08-2026 2-05.jpg"];
        assert!(thang_truoc(ten.into_iter()));
        assert_eq!(hien(tu_chu(ten[1], true)), "08/11/2026 02:05");
        assert!(!thang_truoc(["21-12-2026", "11-08-2026"].into_iter()));
        assert!(!thang_truoc(["12-21-2026", "21-12-2026"].into_iter()));
        for (s, g) in [("08:30", Some(30600)), ("8h30", Some(30600)), ("8h", Some(28800)), ("31/12/1899 08:30", Some(30600)), ("2:15 PM", Some(51300)), ("2:15 CH", Some(51300)), ("12:05 SA", Some(300)), ("25:00", None), ("830", None), ("ghi chú", None)] {
            assert_eq!(chi_gio(s), g, "{s}");
        }
    }

    fn anh(ten: &str) -> Anh {
        Anh { ten: ten.into(), luc: l(ten) }
    }
    fn dong(ds: &[(&[&str], &str)]) -> Vec<Dong> {
        ds.iter().enumerate().map(|(i, (c, t))| Dong { so: i as u32 + 1, chu: c.iter().map(|s| s.to_string()).collect(), luc: l(t) }).collect()
    }
    fn chay(ten: &[&str], d: &[Dong], theo_chu: bool, theo_gio: bool) -> Vec<Option<u32>> {
        ghep(&ten.iter().map(|t| anh(t)).collect::<Vec<_>>(), d, CanCu { theo_chu, theo_gio, lech: 900 }).into_iter().map(Result::ok).collect()
    }

    #[test]
    fn theo_id_va_ten() {
        let d = dong(&[(&["TB-1"], ""), (&["TB-10"], ""), (&["TB-001"], ""), (&["Máy bơm"], ""), (&["Máy bơm nước"], ""), (&["7"], ""), (&[""], "")]);
        assert_eq!(chay(&["TB-10.jpg", "tb_1 (2).jpg", "TB001.png", "may bom nuoc.jpg", "Máy Bơm.jpg", "7.jpg", "IMG_7.jpg", "TB-100.jpg"], &d, true, false), [Some(2), Some(1), Some(3), Some(5), Some(4), Some(6), None, None]);
        // Không chắc thì không chèn: máy khác, mã khác, sai dấu
        assert_eq!(chay(&["Máy bơm nước thải.jpg", "Máy bơm 2.jpg", "Mây bơm.jpg", "TB-1-12.jpg", "TB-1 2.jpg", "HN-TB-1.jpg", "TB-1.5.jpg", "TB-01.jpg", "Ma\u{301}y bo\u{31b}m.jpg"], &d, true, false), [None; 9]);
        assert_eq!(chay(&["TB-10 mặt trước.jpg", "TB-001_20261221_103005.jpg", "20261221-TB-1.jpg", "Máy bơm_20261221_103005.jpg"], &d, true, false), [Some(2), Some(3), Some(1), Some(4)]);
        let ly_do = |t: &str, d: &[Dong]| ghep(&[anh(t)], d, CanCu { theo_chu: true, theo_gio: false, lech: 0 }).remove(0).unwrap_err();
        assert_eq!(ly_do("HN-TB-001.jpg", &d), "Chỉ gần giống dòng 4, hãy chọn ô");
        // Dấu chấm, gạch, khoảng trắng làm nên mã khác nhau
        let k = dong(&[(&["TB-1-12"], ""), (&["TB-11-2"], ""), (&["1.5 Years"], ""), (&["15 Years"], ""), (&["-512"], ""), (&["512"], ""), (&["w ord"], ""), (&["Word"], ""), (&["10:30 A"], ""), (&["10:30 a"], "")]);
        assert_eq!(chay(&["TB-1-12.jpg", "TB-11-2.jpg", "15 Years.jpg", "1.5 Years.jpg", "512.jpg", "-512.jpg", "w ord.jpg", "word.jpg", "10:30 a.jpg", "TB-1.jpg"], &k, true, false), [Some(1), Some(2), Some(4), Some(3), Some(6), Some(5), Some(7), Some(8), Some(10), None]);
        // Trong tên ảnh có hai mã
        assert_eq!(chay(&["TB-10 TB-001.jpg"], &d, true, false), [None]);
        // Hai ảnh cùng một mã: ảnh sau không đè ảnh trước
        assert_eq!(chay(&["TB-1.jpg", "TB-1 (1).jpg"], &d, true, false), [Some(1), None]);
        // Mã có ở hai dòng, không đoán, kể cả khi số ảnh bằng số dòng
        let d = dong(&[(&["A5"], ""), (&["A5"], "")]);
        assert_eq!(chay(&["A5.jpg"], &d, true, false), [None]);
        assert_eq!(chay(&["A5 a.jpg", "A5 b.jpg"], &d, true, false), [None, None]);
        // Căn cứ cả ID lẫn tên
        let d = dong(&[(&["A5", "Quạt"], ""), (&["A5", "Đèn"], "")]);
        assert_eq!(chay(&["A5 den.jpg", "A5.jpg"], &d, true, false), [Some(2), None]);
    }

    #[test]
    fn ten_anh_appsheet() {
        let d = dong(&[(&["AT00039"], ""), (&["AT00040"], ""), (&["AT0004"], ""), (&["N139498"], "")]);
        assert_eq!(chay(&["AT00039.LINK HINH.070547.jpg", "at00040.LINK HINH.023343.jpg", "N139498.LINK HINH.1.jpg", "X AT0004.LINK HINH.000001.jpg"], &d, true, false), [Some(1), Some(2), None, None]);
        // Hai ảnh của cùng một mã: không biết ảnh nào mới
        assert_eq!(chay(&["AT00039.LINK HINH.070547.jpg", "AT00039.LINK HINH.080000.jpg"], &d, true, false), [None, None]);

        let mut b = BangXem { dong: ["ID|TÊN|LINK HINH|ẢNH", "A1|Tủ|ẢNH/N9.LINK HINH.000001.jpg|", "A2|Kệ|ẢNH/A2.LINK HINH.000002.jpg|", "A3|Ghế||", "A4|Bàn|x/T.png|", "A5|Đèn|x/T.png|"].iter().map(|r| r.split('|').map(String::from).collect()).collect(), ..Default::default() };
        let c = ChonGhep { cach: Cach::CanCu, id: Some(0), ten: None, ngay: None, gio: None, lech_phut: 0, thu_tu: ThuTu::Ten, thay: false };
        let ds: Vec<Anh> = ["N9.LINK HINH.000001.jpg", "A2.LINK HINH.000009.jpg", "A3.LINK HINH.000003.jpg", "T.jpg", "A2.LINK HINH.000002.jpg"].map(anh).into();
        let k = ke_hoach(&b, 0, 3, &ds[..4], &[None; 4], &c);
        assert_eq!(k, [Ok(1), Err("Dòng 3 ghi file ảnh khác: A2.LINK HINH.000002.jpg".into()), Ok(3), Err("Tên file này ghi ở 2 dòng, hãy chọn ô".into())]);
        assert_eq!(ke_hoach(&b, 0, 3, &ds[4..], &[None], &c), [Ok(2)]);
        assert_eq!(goi_y(&b, 0, "N9.LINK HINH.000001.jpg", &c), [1]);
        // Gợi ý ở xa vẫn có, dòng khớp chắc đứng trước dòng gần giống
        b.dong.extend((0..300).map(|i| vec![format!("Z{i}")]));
        b.dong.push(vec!["AT-7".into()]);
        b.dong.insert(1, vec!["AT".into()]);
        assert_eq!(goi_y(&b, 0, "AT-7 1.jpg", &c), [1, 307]);
        assert_eq!(goi_y(&b, 0, "AT-7.jpg", &c), [307, 1]);
    }

    #[test]
    fn theo_gio_chup() {
        let d = dong(&[(&["A"], "21/12/2026 08:00"), (&["A"], "21/12/2026 10:30"), (&["B"], "22/12/2026"), (&["B"], "")]);
        assert_eq!(chay(&["20261221_103500.jpg", "20261221_075500.jpg", "20261221_140000.jpg", "20261222_090000.jpg", "20261223_090000.jpg", "IMG_1.jpg"], &d, false, true), [Some(2), Some(1), None, Some(3), None, None]);
        // Cùng giờ gần một dòng: ảnh gần hơn được
        assert_eq!(chay(&["20261221_080900.jpg", "20261221_080100.jpg"], &d, false, true), [None, Some(1)]);
        // Qua nửa đêm
        let d2 = dong(&[(&[""], "22/12/2026 00:05")]);
        assert_eq!(chay(&["20261221_235800.jpg"], &d2, false, true), [Some(1)]);
        // Không đẩy ảnh sang dòng kế; cách đều hai dòng thì không chọn
        let d5 = dong(&[(&["A"], "21/12/2026 08:00"), (&["A"], "21/12/2026 08:10")]);
        assert_eq!(chay(&["20261221_080100.jpg", "20261221_080200.jpg", "20261221_080500.jpg"], &d5, false, true), [Some(1), None, None]);
        // Ngày có hai dòng: không đoán
        let d3 = dong(&[(&["A"], "21/12/2026"), (&["B"], "21/12/2026")]);
        assert_eq!(chay(&["20261221_100000.jpg"], &d3, false, true), [None]);
        assert_eq!(chay(&["20261221_100000.jpg", "20261221_090000.jpg"], &d3, false, true), [None, None]);
        // Cả ID lẫn ngày
        let d4 = dong(&[(&["A1"], "21/12/2026"), (&["A1"], "22/12/2026"), (&["A2"], "21/12/2026")]);
        assert_eq!(chay(&["A1 20261222_100000.jpg", "A2 20261221_100000.jpg", "A2 20261222_100000.jpg"], &d4, true, true), [Some(2), Some(3), None]);
    }

    #[test]
    fn ke_hoach_chen() {
        use super::super::kieu_chen_anh::AnhTrongO;
        let hang = |r: &str| r.split('|').map(String::from).collect::<Vec<_>>();
        let b = BangXem {
            dong: ["KIỂM KÊ", "Mã|Tên|Hình|Ngày|Giờ", "A1|Tủ||21/12/2026|8:00", "A2|Kệ||21/12/2026|10:30", "A3|Ghế||22/12/2026|9:00", "||||", "A4|Bàn||24/12/2026|9:00", "A5|Đèn||23/12/2026|9:00", "|||23/12/2026|"].iter().map(|r| hang(r)).collect(),
            tieu_de: 1,
            anh: vec![AnhTrongO { dong: 3, cot: 2, phan: "xl/media/a.png".into(), vat: false }],
            // C8:C9 gộp
            gop: vec![(7, 2, 8, 2)],
            dong_an: vec![6],
            ..Default::default()
        };
        let mac = ChonGhep { cach: Cach::CanCu, id: Some(0), ten: None, ngay: None, gio: None, lech_phut: 15, thu_tu: ThuTu::Chon, thay: false };
        let anh_ = |t: &[&str]| t.iter().map(|t| anh(t)).collect::<Vec<_>>();
        let chay = |t: &[&str], tay: &[Option<Option<u32>>], c: ChonGhep| ke_hoach(&b, 1, 2, &anh_(t), tay, &c);
        let k = chay(&["A1.jpg", "A2.jpg", "A4.jpg", "A5.jpg", "A9.jpg"], &[None; 5], mac.clone());
        assert_eq!(k, [Ok(2), Err("Ô đã có ảnh".into()), Err("Ô đang bị ẩn trong file".into()), Ok(7), Err(KHONG_TRUNG.into())]);
        assert_eq!(chay(&["A2.jpg"], &[None], ChonGhep { thay: true, ..mac.clone() }), [Ok(3)]);
        // Tự chọn đè lên ghép tự động; hai ảnh một ô thì ảnh tự chọn được
        let k = chay(&["A1.jpg", "x.jpg", "A5.jpg"], &[None, Some(Some(2)), Some(None)], mac.clone());
        assert_eq!(k, [Err("Dòng này đã nhận ảnh x.jpg".into()), Ok(2), Err("Bỏ ảnh này".into())]);
        // Lần lượt: bỏ ô đã có ảnh, dòng trống, dòng ẩn, ô gộp chỉ một lần; sắp theo tên kiểu người đọc
        let l = ChonGhep { cach: Cach::LanLuot, thu_tu: ThuTu::Ten, ..mac.clone() };
        assert_eq!(chay(&["ảnh 10", "ảnh 2", "ảnh 1", "ảnh 11"], &[None; 4], l), [Ok(7), Ok(4), Ok(2), Err("Hết ô trống".into())]);
        // Lần lượt nhưng tên ảnh nói là của dòng khác, hoặc hai ảnh cùng một mã: không chèn
        let l = ChonGhep { cach: Cach::LanLuot, ..mac.clone() };
        let k = chay(&["A1.jpg", "A5.jpg", "IMG_9.jpg"], &[None; 3], l.clone());
        assert_eq!(k, [Ok(2), Err("Tên ảnh là của dòng 8, không phải dòng 5".into()), Ok(7)]);
        assert!(chay(&["A1.jpg", "A1 (1).jpg"], &[None; 2], l)[1].is_err());
        // Thời gian chụp, giờ nằm riêng một cột
        let g = ChonGhep { id: None, ngay: Some(3), gio: Some(4), ..mac.clone() };
        assert_eq!(chay(&["20261221_080500.jpg", "20261222_090500.jpg", "20261223_120000.jpg"], &[None; 3], g), [Ok(2), Ok(4), Err("Không có dòng nào gần giờ chụp".into())]);
        assert!(chay(&["A1.jpg"], &[None], ChonGhep { id: None, ..mac })[0].is_err());
        assert!(ke_hoach(&BangXem::default(), 0, 0, &anh_(&["a"]), &[None], &ChonGhep { cach: Cach::LanLuot, id: None, ten: None, ngay: None, gio: None, lech_phut: 0, thu_tu: ThuTu::Gio, thay: false })[0].is_err());
    }

    #[test]
    fn nhieu_noi() {
        let b = |r: &[&str]| BangXem { dong: r.iter().map(|r| r.split('|').map(String::from).collect()).collect(), ..Default::default() };
        // Hai file khác cột: mã ở cột A và ở cột B; A3 có ở cả hai
        let (x, mut y) = (b(&["Mã|Ảnh", "A1|", "A2|", "A3|"]), b(&["STT|Mã|Tên|Hình", "1|B1|Tủ|", "2|A3|Kệ|", "3|B2|Bơm|"]));
        let c = ChonGhep { cach: Cach::CanCu, id: Some(0), ten: None, ngay: None, gio: None, lech_phut: 0, thu_tu: ThuTu::Chon, thay: false };
        let c2 = ChonGhep { id: Some(1), ..c.clone() };
        let ds = |t: &[&str]| t.iter().map(|t| anh(t)).collect::<Vec<_>>();
        let chay = |y: &BangXem, c: &ChonGhep, c2: &ChonGhep, t: &[&str], tay: &[Option<Option<(usize, u32)>>], het: bool| {
            ke_hoach_nhieu(&[Noi { ten: "X".into(), bang: &x, tieu_de: 0, cot: 1, chon: c }, Noi { ten: "Y".into(), bang: y, tieu_de: 0, cot: 3, chon: c2 }], &ds(t), tay, het)
        };
        let t = ["A1.jpg", "B1.jpg", "A3.jpg", "C9.jpg", "HN-B2.jpg"];
        assert_eq!(chay(&y, &c, &c2, &t, &[None; 5], false), [Ok(vec![(0, 1)]), Ok(vec![(1, 1)]), Err("Hợp ở 2 nơi (X dòng 4, Y dòng 3), hãy chọn ô".into()), Err(KHONG_TRUNG.into()), Err("Y: Chỉ gần giống dòng 4, hãy chọn ô".into())]);
        assert_eq!(chay(&y, &c, &c2, &t, &[None; 5], true)[2], Ok(vec![(0, 3), (1, 2)]));
        // Người dùng chọn nơi: chỉ vào nơi đó; bỏ ảnh thì không vào đâu
        let k = chay(&y, &c, &c2, &t, &[Some(None), None, Some(Some((1, 2))), Some(Some((0, 2))), None], true);
        assert_eq!(k[..4], [Err("Bỏ ảnh này".into()), Ok(vec![(1, 1)]), Ok(vec![(1, 2)]), Ok(vec![(0, 2)])]);
        // Một nơi đã có ảnh ở dòng đó: vẫn là hai nơi cùng hợp, không tự chèn vào nơi còn lại
        y.anh = vec![super::super::kieu_chen_anh::AnhTrongO { dong: 2, cot: 3, ..Default::default() }];
        assert!(chay(&y, &c, &c2, &["A3.jpg"], &[None], false)[0].is_err());
        assert_eq!(chay(&y, &c, &c2, &["A3.jpg"], &[None], true)[0], Ok(vec![(0, 3)]));
        // Lần lượt: hết nơi trước mới sang nơi sau, một ảnh một ô; tên ảnh là của nơi khác thì không xếp
        let (l, l2) = (ChonGhep { cach: Cach::LanLuot, ..c.clone() }, ChonGhep { cach: Cach::LanLuot, ..c2.clone() });
        assert_eq!(chay(&y, &l, &l2, &["1", "2", "3", "4", "5", "6"], &[None; 6], true), [Ok(vec![(0, 1)]), Ok(vec![(0, 2)]), Ok(vec![(0, 3)]), Ok(vec![(1, 1)]), Ok(vec![(1, 3)]), Err("Hết ô trống".into())]);
        assert_eq!(chay(&y, &l, &l2, &["B2.jpg"], &[None], false), [Err("Tên ảnh hợp với Y, hãy chọn ô".into())]);
        // Một nơi: y như ghép một bảng
        let mot = |t: &[&str]| ke_hoach_nhieu(&[Noi { ten: "X".into(), bang: &x, tieu_de: 0, cot: 1, chon: &c }], &ds(t), &vec![None; t.len()], false);
        assert_eq!(mot(&["A1.jpg", "Z.jpg", "HN-A2.jpg"]), [Ok(vec![(0, 1)]), Err(KHONG_TRUNG.into()), Err("Chỉ gần giống dòng 3, hãy chọn ô".into())]);
    }
}
