//! Giao diện theo mùa: danh mục mùa, luật chọn mùa theo ngày, server function. Vẽ ở `components/mua.rs`.

use leptos::prelude::*;
use serde::{Deserialize, Serialize};

use super::{am_lich, mua_canh};

/// `yearly`: lặp hằng năm, ngày dạng "MM-DD". Không lặp (theo âm lịch): để rỗng thì app tự tính (`lunar_range`), Admin vẫn
/// nhập được "YYYY-MM-DD" cho năm nào muốn khác.
pub struct Season {
    pub key: &'static str,
    pub name: &'static str,
    pub yearly: bool,
    pub from: &'static str,
    pub to: &'static str,
    pub text: &'static str,
    pub shape: &'static str,
    /// Ảnh nền (`mua_canh::SCENES`); rỗng = đổi theo ngày
    pub scene: &'static str,
}

/// Kiểu hình chuyển động: (khóa, tên). Vẽ ở `components::mua::sprites` và `public/xem/mua/canh3d.js`.
pub const SHAPES: &[(&str, &str)] =
    &[
        ("phao_hoa", "Pháo hoa nổ"),
        ("hoa", "Hoa mai, hoa đào"),
        ("sen", "Cánh sen"),
        ("li_xi", "Lì xì, đồng xu"),
        ("long_den", "Đèn trời, lồng đèn"),
        ("tuyet", "Bông tuyết"),
        ("phao_giay", "Pháo giấy"),
        ("sao", "Sao vàng"),
        ("tim", "Trái tim"),
        ("bong_bay", "Bong bóng bay"),
        ("bi_ngo", "Bí ngô"),
    ];

/// Khóa của ngày lễ Admin tự thêm bắt đầu bằng đoạn này.
pub const OWN: &str = "rieng_";

/// Khóa của ngày thường: hiện khi không phải ngày lễ nào.
const DAILY: &str = "ngay_thuong";

const fn season(key: &'static str, name: &'static str, days: (&'static str, &'static str), text: &'static str, shape: &'static str, scene: &'static str) -> Season {
    Season { key, name, yearly: !days.0.is_empty(), from: days.0, to: days.1, text, shape, scene }
}

/// Các mùa có sẵn, trùng ngày thì mùa đứng trước được ưu tiên. Ngày lễ khác thì Admin tự thêm trong app, không cần sửa code.
/// Ngày rỗng = theo âm lịch.
pub const SEASONS: &[Season] = &[
    season("giang_sinh", "Giáng Sinh", ("12-15", "12-26"), "Giáng Sinh An Lành", "tuyet", "giang_sinh"),
    season("nam_moi", "Năm mới", ("12-30", "01-02"), "Chúc Mừng Năm Mới", "phao_hoa", "nam_moi"),
    season("tet", "Tết Nguyên đán", ("", ""), "Chúc Mừng Năm Mới", "hoa", ""),
    season("tinh_nhan", "Valentine 14/2", ("02-14", "02-14"), "Ngày của yêu thương", "tim", "tinh_nhan"),
    season("phu_nu_8_3", "Quốc tế Phụ nữ 8/3", ("03-07", "03-08"), "Mừng ngày Phụ nữ", "hoa", "phu_nu"),
    season("gio_to", "Giỗ Tổ Hùng Vương", ("", ""), "Giỗ Tổ Hùng Vương", "sen", "gio_to"),
    season("le_30_4", "30/4 – 1/5", ("04-28", "05-01"), "Mừng ngày lễ lớn", "sao", "le_lon"),
    season("thieu_nhi", "Quốc tế Thiếu nhi 1/6", ("06-01", "06-01"), "Ngày hội thiếu nhi", "bong_bay", "thieu_nhi"),
    season("vu_lan", "Lễ Vu Lan", ("", ""), "Mùa Vu Lan báo hiếu", "sen", "vu_lan"),
    season("quoc_khanh", "Quốc khánh 2/9", ("08-31", "09-02"), "Mừng Quốc khánh 2/9", "sao", "le_lon"),
    season("trung_thu", "Trung thu", ("", ""), "Trung Thu Vui Vẻ", "long_den", "trung_thu"),
    season("phu_nu_20_10", "Phụ nữ Việt Nam 20/10", ("10-19", "10-20"), "Mừng ngày Phụ nữ", "hoa", "phu_nu"),
    season("halloween", "Halloween 31/10", ("10-30", "10-31"), "Halloween vui vẻ", "bi_ngo", "halloween"),
    season("nha_giao", "Nhà giáo Việt Nam 20/11", ("11-19", "11-20"), "Tri ân thầy cô", "hoa", "nha_giao"),
    season(DAILY, "Ngày thường", ("01-01", "12-31"), "Chúc một ngày tốt lành", "hoa", ""),
];

/// Khoảng ngày của lễ âm lịch trong năm dương `year`, tính bằng số ngày Julius.
fn lunar_range(key: &str, year: i64) -> Option<(i64, i64)> {
    match key {
        // 23 tháng Chạp tới mùng 7
        "tet" => Some((am_lich::lunar(23, 12, year - 1), am_lich::lunar(7, 1, year))),
        "gio_to" => Some((am_lich::lunar(9, 3, year), am_lich::lunar(10, 3, year))),
        "vu_lan" => Some((am_lich::lunar(14, 7, year), am_lich::lunar(15, 7, year))),
        "trung_thu" => Some((am_lich::lunar(13, 8, year), am_lich::lunar(15, 8, year))),
        _ => None,
    }
}

/// Khoảng ngày app tự tính cho lễ âm lịch: năm nay, qua rồi thì năm sau. Trả ("YYYY-MM-DD", "YYYY-MM-DD").
pub fn auto_range(key: &str, today: &str) -> Option<(String, String)> {
    let (day, year) = (am_lich::parse(today)?, today.get(..4)?.parse::<i64>().ok()?);
    let range = lunar_range(key, year)?;
    let (from, to) = if range.1 < day { lunar_range(key, year + 1)? } else { range };
    Some((am_lich::ymd(from), am_lich::ymd(to)))
}

pub const TEXT_MAX: usize = 40;

pub fn find(key: &str) -> Option<&'static Season> {
    SEASONS.iter().find(|s| s.key == key)
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SeasonSetting {
    pub key: String,
    pub name: String,
    pub yearly: bool,
    pub shape: String,
    pub on: bool,
    pub from: String,
    pub to: String,
    pub text: String,
    /// Ảnh nền Admin chọn; rỗng = theo ngày lễ
    #[serde(default)]
    pub scene: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SeasonSettings {
    /// Công tắc cho cả app
    pub on: bool,
    /// Đủ mọi mùa có sẵn, đúng thứ tự `SEASONS`, rồi tới ngày lễ tự thêm
    pub list: Vec<SeasonSetting>,
}

impl SeasonSetting {
    pub fn is_own(&self) -> bool {
        self.key.starts_with(OWN)
    }
}

impl From<&Season> for SeasonSetting {
    fn from(s: &Season) -> Self {
        SeasonSetting { key: s.key.into(), name: s.name.into(), yearly: s.yearly, shape: s.shape.into(), on: true, from: s.from.into(), to: s.to.into(), text: s.text.into(), scene: String::new() }
    }
}

impl Default for SeasonSettings {
    fn default() -> Self {
        SeasonSettings { on: true, list: SEASONS.iter().map(SeasonSetting::from).collect() }
    }
}

/// Mùa đang hiện, gửi xuống trình duyệt (cả trang đăng nhập): chỉ có kiểu hình, câu chúc, ảnh nền.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SeasonNow {
    pub shape: String,
    pub text: String,
    /// Tên ngày ("Mùng 1 Tết"); rỗng = ngày thường
    pub label: String,
    pub scene: String,
}

impl SeasonSetting {
    /// Cảnh của mùa này vào ngày `today`.
    pub fn now(&self, today: &str) -> SeasonNow {
        let def = find(&self.key);
        let mut n = SeasonNow { shape: self.shape.clone(), text: self.text.clone(), label: self.name.clone(), scene: self.scene.clone() };
        if self.key == DAILY {
            n.label.clear();
        }
        let mut scene = def.map_or("", |d| d.scene);
        if let (Some(def), "tet") = (def, self.key.as_str()) {
            let (off, last) = tet_day(today).unwrap_or((0, 30));
            let (canh, ten, chuc, hinh) = mua_canh::of_tet(off, last);
            (scene, n.label) = (canh, ten);
            // Admin đổi câu chúc, hình rơi thì dùng của Admin cho cả đợt
            if self.text == def.text {
                n.text = chuc.into();
            }
            if self.shape == def.shape {
                n.shape = hinh.into();
            }
        }
        if n.scene.is_empty() {
            n.scene = if scene.is_empty() { mua_canh::of_month(today) } else { scene }.into();
        }
        n
    }
}

/// (Số ngày từ mùng 1 Tết, ngày cuối tháng Chạp).
fn tet_day(today: &str) -> Option<(i64, i64)> {
    let (day, year) = (am_lich::parse(today)?, today.get(..4)?.parse::<i64>().ok()?);
    let first = am_lich::lunar(1, 1, year);
    Some((day - first, first - am_lich::lunar(1, 12, year - 1)))
}

impl SeasonSettings {
    /// Mùa của ngày `today` ("YYYY-MM-DD"). Trùng ngày thì ngày lễ tự thêm được ưu tiên.
    pub fn at(&self, today: &str) -> Option<SeasonNow> {
        if !self.on {
            return None;
        }
        let hit = |own: bool| self.list.iter().find(|s| s.is_own() == own && s.on && in_range(s, today));
        hit(true).or_else(|| hit(false)).map(|s| s.now(today))
    }
}

fn in_range(s: &SeasonSetting, today: &str) -> bool {
    // Lễ âm lịch: chưa nhập ngày, hoặc ngày đã nhập qua rồi (năm trước) thì tự tính
    if !s.yearly && (s.to.is_empty() || s.to.as_str() < today) {
        return auto_range(&s.key, today).is_some_and(|(from, to)| from.as_str() <= today && today <= to.as_str());
    }
    let (from, to) = (s.from.as_str(), s.to.as_str());
    let day = if s.yearly { today.get(5..).unwrap_or("") } else { today };
    // Khoảng vắt qua năm mới (30/12 – 02/01)
    if from <= to { from <= day && day <= to } else { day >= from || day <= to }
}

fn valid_md(md: &str) -> bool {
    let Some((m, d)) = md.split_once('-') else { return false };
    let (Ok(m), Ok(d)) = (m.parse::<u32>(), d.parse::<u32>()) else { return false };
    let days = match m {
        2 => 29,
        4 | 6 | 9 | 11 => 30,
        1..=12 => 31,
        _ => return false,
    };
    md.len() == 5 && (1..=days).contains(&d)
}

fn valid_ymd(s: &str) -> bool {
    s.len() == 10 && s.is_char_boundary(5) && s.as_bytes()[4] == b'-' && s[..4].parse::<u32>().is_ok() && valid_md(&s[5..])
}

/// "15/12" hoặc "5/1" → "12-15", "01-05".
pub fn md_from_text(text: &str) -> Option<String> {
    let (d, m) = text.trim().split_once('/')?;
    let md = format!("{:02}-{:02}", m.trim().parse::<u32>().ok()?, d.trim().parse::<u32>().ok()?);
    valid_md(&md).then_some(md)
}

/// "12-15" → "15/12"
pub fn md_to_text(md: &str) -> String {
    md.split_once('-').map(|(m, d)| format!("{d}/{m}")).unwrap_or_default()
}

fn tidy(text: &str, what: &str) -> Result<String, String> {
    let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if text.is_empty() || text.chars().count() > TEXT_MAX {
        return Err(format!("{what} từ 1 đến {TEXT_MAX} ký tự."));
    }
    Ok(text)
}

/// Kiểm một dòng trước khi lưu (trình duyệt và máy chủ dùng chung). Khóa rỗng = ngày lễ mới.
pub fn clean(s: &SeasonSetting) -> Result<SeasonSetting, String> {
    // Mùa có sẵn: tên và kiểu lặp theo danh mục
    let (name, yearly) = match find(&s.key) {
        Some(def) => (def.name.to_string(), def.yearly),
        None if s.key.is_empty() || s.is_own() => (tidy(&s.name, "Tên ngày lễ")?, s.yearly),
        None => return Err("Ngày lễ không hợp lệ.".into()),
    };
    let text = tidy(&s.text, "Câu chúc")?;
    if !SHAPES.iter().any(|h| h.0 == s.shape) {
        return Err("Chọn hình rơi.".into());
    }
    if !s.scene.is_empty() && mua_canh::find(&s.scene).is_none() {
        return Err("Chọn ảnh nền.".into());
    }
    if yearly {
        if !valid_md(&s.from) || !valid_md(&s.to) {
            return Err("Ngày ghi dạng ngày/tháng, ví dụ 15/12.".into());
        }
    } else if !(find(&s.key).is_some() && s.from.is_empty() && s.to.is_empty()) {
        if !valid_ymd(&s.from) || !valid_ymd(&s.to) {
            return Err("Chọn đủ ngày bắt đầu và ngày kết thúc.".into());
        }
        if s.from > s.to {
            return Err("Ngày kết thúc phải sau ngày bắt đầu.".into());
        }
    }
    Ok(SeasonSetting { name, yearly, text, ..s.clone() })
}

/// Mùa đang hiện hôm nay (giờ Việt Nam). Trang đăng nhập cũng dùng nên không đòi phiên; chỉ trả câu chúc, không có dữ liệu
/// của app. Lỗi đọc thì coi như không có mùa: phần trang trí không được làm hỏng trang.
#[server]
pub async fn mua_hien_tai() -> Result<Option<SeasonNow>, ServerFnError> {
    Ok(crate::server::mua::now().await)
}

#[server]
pub async fn mua_cai_dat() -> Result<SeasonSettings, ServerFnError> {
    crate::api::auth::require_admin().await?;
    crate::server::mua::settings().await
}

/// Công tắc cho cả app.
#[server]
pub async fn mua_bat_chung(on: bool) -> Result<(), ServerFnError> {
    let user = crate::api::auth::require_admin().await?;
    crate::server::mua::save_master(&user, on).await
}

/// Lưu một dòng; `key` rỗng = thêm ngày lễ mới.
#[server]
pub async fn mua_luu(row: SeasonSetting) -> Result<(), ServerFnError> {
    let user = crate::api::auth::require_admin().await?;
    crate::server::mua::save(&user, row).await
}

/// Bật, tắt các loại đã chọn cùng lúc ("Tất cả" hoặc từng loại).
#[server]
pub async fn mua_bat_loai(khoa: Vec<String>, bat: bool) -> Result<(), ServerFnError> {
    let user = crate::api::auth::require_admin().await?;
    crate::server::mua::bat_loai(&user, &khoa, bat).await
}

/// Xóa một ngày lễ tự thêm (mùa có sẵn thì chỉ tắt được).
#[server]
pub async fn mua_xoa(key: String) -> Result<(), ServerFnError> {
    let user = crate::api::auth::require_admin().await?;
    crate::server::mua::delete(&user, &key).await
}

/// Tự tắt / bật giao diện theo mùa cho chính tài khoản đang đăng nhập.
#[server]
pub async fn mua_tat_rieng(off: bool) -> Result<(), ServerFnError> {
    let user = crate::api::auth::require_user().await?;
    crate::server::mua::save_personal(user.id, off).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chon_mua_theo_ngay() {
        let mut s = SeasonSettings::default();
        let key = |s: &SeasonSettings, d: &str| s.at(d).map(|n| (n.scene, n.shape)).unwrap_or_default();
        let is = |a: &str, b: &str| (a.to_string(), b.to_string());
        for (day, scene, shape) in [
            ("2026-12-14", "hoi_an_dem", "hoa"), ("2026-12-15", "giang_sinh", "tuyet"), ("2026-12-26", "giang_sinh", "tuyet"), ("2026-12-27", "hoi_an_dem", "hoa"),
            ("2026-12-30", "nam_moi", "phao_hoa"), ("2027-01-02", "nam_moi", "phao_hoa"), ("2027-01-03", "da_lat", "hoa"),
            // Tết 2027: 23 tháng Chạp là 30/1, mùng 1 là 6/2; mỗi ngày một cảnh, tự tính
            ("2027-01-29", "da_lat", "hoa"), ("2027-01-30", "ong_tao", "hoa"), ("2027-02-05", "giao_thua", "phao_hoa"), ("2027-02-06", "mung_1", "hoa"), ("2027-02-12", "mung_7", "hoa"),
            ("2027-02-13", "ong_tao", "hoa"), ("2027-02-14", "tinh_nhan", "tim"), ("2027-04-16", "gio_to", "sen"), ("2027-05-01", "le_lon", "sao"),
            ("2027-08-16", "vu_lan", "sen"), ("2027-09-02", "le_lon", "sao"), ("2027-09-15", "trung_thu", "long_den"),
        ] {
            assert_eq!(key(&s, day), is(scene, shape), "{day}");
        }
        assert_eq!(s.at("2027-02-06").unwrap().label, "Mùng 1 Tết");
        assert_eq!(s.at("2027-06-15").unwrap().label, "", "ngày thường không có nhãn");
        // Admin nhập ngày riêng cho năm nay: theo ngày nhập, sang năm tự tính lại
        s.list[2].from = "2027-02-05".into();
        s.list[2].to = "2027-02-08".into();
        s.list[2].text = "Xuân".into();
        assert_eq!((key(&s, "2027-01-30").0, s.at("2027-02-06").unwrap().text), ("da_lat".to_string(), "Xuân".to_string()));
        assert_eq!(key(&s, "2028-01-26").0, "mung_1");
        // Ngày lễ tự thêm trùng ngày với mùa có sẵn thì được ưu tiên
        s.list.push(SeasonSetting { key: "rieng_1".into(), name: "Kỷ niệm".into(), yearly: true, shape: "phao_giay".into(), on: true, from: "12-24".into(), to: "12-24".into(), text: "a".into(), scene: "cau_vang".into() });
        assert_eq!((key(&s, "2026-12-24"), key(&s, "2026-12-25")), (is("cau_vang", "phao_giay"), is("giang_sinh", "tuyet")));
        s.list.pop();
        s.list[0].on = false;
        assert_eq!(key(&s, "2026-12-24").0, "hoi_an_dem");
        s.list.last_mut().unwrap().on = false;
        assert_eq!(key(&s, "2026-12-24").0, "", "tắt cả ngày thường thì giao diện như cũ");
        s.on = false;
        assert_eq!(key(&s, "2027-01-01").0, "");
    }

    #[test]
    fn mua_nao_cung_co_anh_va_hinh() {
        for s in SEASONS {
            assert!(s.scene.is_empty() || mua_canh::find(s.scene).is_some(), "{}", s.key);
            assert!(SHAPES.iter().any(|h| h.0 == s.shape), "{}", s.key);
        }
        assert_eq!(SEASONS.last().unwrap().key, DAILY, "ngày thường đứng cuối");
    }

    #[test]
    fn kiem_dong_truoc_khi_luu() {
        let row = |key: &str, from: &str, to: &str, text: &str| SeasonSetting { key: key.into(), name: "Lễ".into(), yearly: true, shape: "sao".into(), on: true, from: from.into(), to: to.into(), text: text.into(), scene: String::new() };
        assert_eq!(clean(&row("giang_sinh", "12-20", "12-26", "  Noel   vui ")).unwrap().text, "Noel vui");
        assert!(clean(&row("giang_sinh", "13-20", "12-26", "a")).is_err());
        assert!(clean(&row("giang_sinh", "", "", "a")).is_err());
        assert!(clean(&row("giang_sinh", "12-20", "12-26", " ")).is_err());
        assert!(clean(&row("giang_sinh", "12-20", "12-26", &"a".repeat(41))).is_err());
        assert!(clean(&row("tet", "", "", "a")).is_ok());
        assert!(clean(&row("tet", "2027-02-01", "", "a")).is_err());
        assert!(clean(&row("tet", "2027-02-10", "2027-02-01", "a")).is_err());
        assert!(clean(&row("tet", "2027-é2-1", "2027-02-01", "a")).is_err());
        assert!(clean(&row("", "03-08", "03-08", "a")).is_ok());
        assert!(clean(&SeasonSetting { name: " ".into(), ..row("", "03-08", "03-08", "a") }).is_err());
        assert!(clean(&SeasonSetting { yearly: false, ..row("rieng_1", "", "", "a") }).is_err());
        assert!(clean(&SeasonSetting { shape: "x".into(), ..row("tet", "", "", "a") }).is_err());
        assert!(clean(&SeasonSetting { scene: "x".into(), ..row("tet", "", "", "a") }).is_err());
        assert!(clean(&row("xyz", "12-20", "12-26", "a")).is_err());
        assert_eq!((md_from_text(" 5/1 "), md_from_text("31/4"), md_to_text("12-15")), (Some("01-05".into()), None, "15/12".to_string()));
        for s in SeasonSettings::default().list {
            clean(&s).unwrap();
        }
    }
}
