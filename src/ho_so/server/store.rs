//! Cài đặt nguồn dữ liệu và nhật ký của Hồ sơ kỹ thuật (bảng `ho_so_settings`, `ho_so_log`).

use sqlx::types::{Json, Uuid};
use sqlx::{PgPool, Row};

use crate::api::ghep_cot::{la_cot, CotCan, Ghep};
use crate::ho_so::api::{CaiDatHoSo, NguonHoSo};
use crate::ho_so::logic::parse_folder_input;

/// Một bảng trong Google Sheet: file, tab, hàng tiêu đề (0 = app tự tìm), cách ghép cột (rỗng = theo tên cột quen).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Nguon {
    pub sheet_id: String,
    pub tab: String,
    pub hang: i32,
    pub ghep: Ghep,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Settings {
    pub danh_muc: Nguon,
    /// `sheet_id` trống = cùng file với Danh mục hồ sơ; `tab` trống = chưa dùng
    pub huong_dan: Nguon,
    pub folder_id: String,
    /// Trống = thư mục app tự tạo trong thư mục gốc
    pub hd_folder_id: String,
    pub soon_days: i64,
}

impl Settings {
    /// Đã khai báo Sheet chưa (thiếu thì không có dữ liệu để hiện).
    pub fn has_sheet(&self) -> bool {
        !self.danh_muc.sheet_id.is_empty()
    }
    pub fn has_folder(&self) -> bool {
        !self.folder_id.is_empty()
    }
    /// File Sheet của Hướng dẫn vận hành; rỗng = chưa khai báo.
    pub fn hd_sheet(&self) -> &str {
        if self.huong_dan.sheet_id.is_empty() { &self.danh_muc.sheet_id } else { &self.huong_dan.sheet_id }
    }
    pub fn hd_co(&self) -> bool {
        !self.hd_sheet().is_empty() && !self.huong_dan.tab.is_empty()
    }
    pub fn hd_co_thu_muc(&self) -> bool {
        self.has_folder() || !self.hd_folder_id.is_empty()
    }
}

pub fn sheet_id(o: &str) -> Result<String, String> {
    if o.trim().is_empty() { Ok(String::new()) } else { crate::server::sheets::parse_sheet_input(o) }
}

fn nguon(ten: &str, o: &NguonHoSo, can: &[CotCan]) -> Result<Nguon, String> {
    let tab: String = o.tab.chars().filter(|c| !c.is_control()).collect::<String>().trim().to_string();
    if tab.chars().count() > 100 {
        return Err(format!("{ten}: tên tab không dài quá 100 ký tự."));
    }
    let ghep: Ghep = if o.ghep.is_empty() { Ghep::new() } else { serde_json::from_str(&o.ghep).map_err(|_| "Cách ghép cột không hợp lệ.".to_string())? };
    if !(0..=1000).contains(&o.hang) || (o.hang == 0 && !ghep.is_empty()) {
        return Err(format!("{ten}: hàng tiêu đề phải là số từ 1 đến 1000."));
    }
    let thieu: Vec<&str> = can.iter().filter(|c| c.bat_buoc && !ghep.is_empty() && !ghep.get(&c.khoa).is_some_and(|t| la_cot(t))).map(|c| c.ten.as_str()).collect();
    if !thieu.is_empty() {
        return Err(format!("{ten}: chưa chọn cột cho {}.", thieu.join(", ")));
    }
    Ok(Nguon { sheet_id: sheet_id(&o.sheet)?, tab, hang: o.hang, ghep })
}

/// Kiểm và chuẩn hóa dữ liệu form cài đặt (hàm thuần). Thư mục có thể để trống (chỉ xem danh sách, không có file).
pub fn validate(o: &CaiDatHoSo) -> Result<Settings, String> {
    let danh_muc = nguon("Danh mục hồ sơ", &o.danh_muc, &crate::ho_so::logic::cot_can())?;
    if danh_muc.tab.is_empty() {
        return Err("Danh mục hồ sơ: chưa chọn tab.".into());
    }
    let huong_dan = nguon("Hướng dẫn vận hành", &o.huong_dan, &crate::ho_so::huong_dan::cot_can())?;
    let thu_muc = |t: &str| if t.trim().is_empty() { Ok(String::new()) } else { parse_folder_input(t) };
    if !(1..=365).contains(&o.soon_days) {
        return Err("Ngưỡng \"sắp hết hạn\" phải từ 1 đến 365 ngày.".into());
    }
    Ok(Settings { danh_muc, huong_dan, folder_id: thu_muc(&o.folder)?, hd_folder_id: thu_muc(&o.hd_folder)?, soon_days: o.soon_days })
}

pub async fn load(pool: &PgPool) -> Result<Settings, sqlx::Error> {
    let r = sqlx::query(
        "SELECT sheet_id, tab_name, hang_tieu_de, ghep_cot, hd_sheet_id, hd_tab, hd_hang_tieu_de, hd_ghep_cot, folder_id, hd_folder_id, soon_days FROM ho_so_settings WHERE id",
    )
    .fetch_one(pool)
    .await?;
    let n = |i: usize| -> Result<Nguon, sqlx::Error> { Ok(Nguon { sheet_id: r.try_get(i)?, tab: r.try_get(i + 1)?, hang: r.try_get(i + 2)?, ghep: r.try_get::<Json<Ghep>, _>(i + 3)?.0 }) };
    Ok(Settings { danh_muc: n(0)?, huong_dan: n(4)?, folder_id: r.try_get(8)?, hd_folder_id: r.try_get(9)?, soon_days: r.try_get::<i32, _>(10)? as i64 })
}

pub async fn save(pool: &PgPool, user: Uuid, s: &Settings) -> Result<(), sqlx::Error> {
    sqlx::query(
        "UPDATE ho_so_settings SET sheet_id = $1, tab_name = $2, hang_tieu_de = $3, ghep_cot = $4, hd_sheet_id = $5, hd_tab = $6, hd_hang_tieu_de = $7, hd_ghep_cot = $8, \
         folder_id = $9, hd_folder_id = $10, soon_days = $11, updated_by = $12, updated_at = now() WHERE id",
    )
    .bind(&s.danh_muc.sheet_id)
    .bind(&s.danh_muc.tab)
    .bind(s.danh_muc.hang)
    .bind(Json(&s.danh_muc.ghep))
    .bind(&s.huong_dan.sheet_id)
    .bind(&s.huong_dan.tab)
    .bind(s.huong_dan.hang)
    .bind(Json(&s.huong_dan.ghep))
    .bind(&s.folder_id)
    .bind(&s.hd_folder_id)
    .bind(s.soon_days as i32)
    .bind(user)
    .execute(pool)
    .await
    .map(|_| ())
}

/// Bong bóng thông báo: file, hạng mục người khác thêm sau `tu`.
pub async fn bong_bong(user: Uuid, tu: chrono::DateTime<chrono::Utc>) -> Result<i64, leptos::prelude::ServerFnError> {
    sqlx::query_scalar("SELECT count(*) FROM ho_so_log WHERE created_at > $1 AND user_id IS DISTINCT FROM $2")
        .bind(tu)
        .bind(user)
        .fetch_one(&crate::server::databases::routing::pool("ho_so"))
        .await
        .map_err(|e| leptos::prelude::ServerFnError::new(e.to_string()))
}

pub struct LogEntry<'a> {
    pub user_id: Uuid,
    pub username: &'a str,
    /// "renew" | "new_item"
    pub action: &'a str,
    pub kind: &'a str,
    pub item: &'a str,
    pub file_name: &'a str,
    pub drive_file_id: &'a str,
    pub sheet_row: i32,
}

pub async fn log(pool: &PgPool, e: &LogEntry<'_>) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO ho_so_log (user_id, username, action, kind, item, file_name, drive_file_id, sheet_row) VALUES ($1, $2, $3, $4, $5, $6, $7, $8)",
    )
    .bind(e.user_id)
    .bind(e.username)
    .bind(e.action)
    .bind(e.kind)
    .bind(e.item)
    .bind(e.file_name)
    .bind(e.drive_file_id)
    .bind(e.sheet_row)
    .execute(pool)
    .await
    .map(|_| ())
}

#[cfg(test)]
mod tests {
    use super::*;
    const SHEET: &str = "TEST_sheet_id_0123456789abcdefABCDEF";
    const FOLDER: &str = "TEST_folder_id_0123456789abcdef";

    fn o(sheet: &str, tab: &str, folder: &str, soon_days: i64) -> CaiDatHoSo {
        CaiDatHoSo { danh_muc: NguonHoSo { sheet: sheet.into(), tab: tab.into(), ..Default::default() }, folder: folder.into(), soon_days, ..Default::default() }
    }

    #[test]
    fn settings_form_is_validated() {
        let ok = validate(&o(&format!("https://docs.google.com/spreadsheets/d/{SHEET}/edit"), " DANH MỤC HỒ SƠ ", &format!("https://drive.google.com/drive/folders/{FOLDER}?x=1"), 60)).unwrap();
        assert_eq!((ok.danh_muc.sheet_id.as_str(), ok.danh_muc.tab.as_str(), ok.folder_id.as_str(), ok.soon_days), (SHEET, "DANH MỤC HỒ SƠ", FOLDER, 60));
        assert!(ok.has_sheet() && ok.has_folder());
        // Hướng dẫn: chưa chọn tab là chưa dùng
        assert!(!ok.hd_co() && ok.hd_sheet() == SHEET);
        // thư mục trống được; Sheet trống thì coi là chưa khai báo
        let e = validate(&o("", "Tab", "", 30)).unwrap();
        assert!(!e.has_sheet() && !e.has_folder());
        for (s, t, f, d) in [("hello", "Tab", "", 60), (SHEET, "   ", "", 60), (SHEET, "Tab", "not a folder", 60), (SHEET, "Tab", "", 0), (SHEET, "Tab", "", 366)] {
            assert!(validate(&o(s, t, f, d)).is_err());
        }
        assert!(validate(&o(SHEET, "Tab", "", 365)).is_ok());
    }

    #[test]
    fn ghep_cot_phai_du_cot_bat_buoc() {
        let mut v = o(SHEET, "Tab", "", 60);
        v.huong_dan = NguonHoSo { sheet: String::new(), tab: "Tài liệu".into(), hang: 2, ghep: r#"{"Tên hướng dẫn":"Tên tài liệu","File":""}"#.into() };
        assert_eq!(validate(&v).unwrap_err(), "Hướng dẫn vận hành: chưa chọn cột cho File.");
        v.huong_dan.ghep = r#"{"Tên hướng dẫn":"Tên tài liệu","File":"Đính kèm"}"#.into();
        let s = validate(&v).unwrap();
        assert!(s.hd_co() && s.hd_sheet() == SHEET && s.huong_dan.ghep["File"] == "Đính kèm");
        v.huong_dan.hang = 0;
        assert!(validate(&v).is_err());
    }
}
