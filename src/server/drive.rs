//! Đọc, ghi đè file Excel và đọc thư mục ảnh trên Google Drive bằng khóa của Dữ liệu chung (khóa của mọi tool đọc link).
//! Địa chỉ gốc đổi được bằng `GOOGLE_DRIVE_API_BASE` CHỈ để kiểm thử với máy Google giả.

use std::time::Duration;

use serde_json::Value;

use crate::api::nhieu_bang::{AnhDrive, MB_DRIVE as MB_TOI_DA};
use crate::server::sheets::{self, GoogleApp, SheetError};

/// Khóa Google của mọi tool đọc link (chọn ở Quản trị › Google).
const KHOA: GoogleApp = GoogleApp::CommonData;
const QUYEN: &str = "https://www.googleapis.com/auth/drive";
const MIME_SHEET: &str = "application/vnd.google-apps.spreadsheet";
const MIME_XLSX: &str = "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet";
/// Số ảnh liệt kê trong một thư mục.
const THU_MUC_TOI_DA: usize = 5000;
/// Số file bảng liệt kê trong một thư mục.
const BANG_TOI_DA: usize = 100;
pub const MIME_THU_MUC: &str = "application/vnd.google-apps.folder";

pub struct Drive {
    c: reqwest::Client,
    token: String,
    goc: String,
    khoa: GoogleApp,
}

#[derive(Clone)]
pub struct Tin {
    pub ten: String,
    pub mime: String,
    pub dau: String,
    pub sua_duoc: bool,
    pub dai: u64,
    /// Lần sửa gần nhất (RFC 3339)
    pub sua_luc: String,
}

impl Tin {
    pub fn la_sheet(&self) -> bool {
        self.mime == MIME_SHEET
    }

    pub fn la_thu_muc(&self) -> bool {
        self.mime == MIME_THU_MUC
    }

    /// Google Sheet, hoặc file có đuôi đọc được thành bảng.
    pub fn la_bang(&self) -> bool {
        self.la_sheet() || self.ten.rsplit_once('.').is_some_and(|(_, d)| crate::api::nhieu_bang::DUOI_BANG.contains(&d.to_lowercase().as_str()))
    }
}

/// ID trong link Drive, link Google Sheet, hoặc chính ID.
pub fn doc_link(s: &str) -> Result<String, String> {
    let s = s.trim();
    let sau = |k: &str| s.find(k).map(|i| &s[i + k.len()..]);
    let id = sau("/folders/").or_else(|| sau("/d/")).or_else(|| sau("?id=")).or_else(|| sau("&id=")).unwrap_or(s);
    let id = &id[..id.find(['/', '?', '#', '&']).unwrap_or(id.len())];
    let dung = (15..=120).contains(&id.len()) && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_');
    dung.then(|| id.to_string()).ok_or("Link Google Drive không hợp lệ.".into())
}

fn email(khoa: GoogleApp) -> String {
    sheets::service_account_email(khoa).unwrap_or_else(|| "email của khóa Google".into())
}

fn loi(khoa: GoogleApp, ma: u16, than: &str) -> String {
    let tat = than.contains("SERVICE_DISABLED") || than.contains("accessNotConfigured") || than.contains("has not been used in project");
    match ma {
        403 if tat => "Dự án Google Cloud của khóa này chưa bật Google Drive API.".into(),
        403 if than.contains("exportSizeLimitExceeded") => "Google Sheet này quá lớn (Google chỉ cho lấy bản Excel tối đa 10 MB).".into(),
        403 if than.contains("torageQuota") => "Google báo hết dung lượng Drive.".into(),
        429 => "Google đang giới hạn số lần gọi. Chờ một phút rồi thử lại.".into(),
        403 if than.contains("ateLimitExceeded") => "Google đang giới hạn số lần gọi. Chờ một phút rồi thử lại.".into(),
        403 => format!("Chưa đủ quyền. Mở file trên Drive, bấm Chia sẻ, thêm {} với quyền Người chỉnh sửa.", email(khoa)),
        404 => format!("Không thấy file, thư mục này, hoặc chưa chia sẻ cho {}.", email(khoa)),
        401 => "Khóa Google không dùng được. Nhờ Admin kiểm tra khóa.".into(),
        m => format!("Google trả lỗi {m}. Thử lại sau."),
    }
}

const MANG: &str = "Không kết nối được Google. Thử lại sau.";

impl Drive {
    pub async fn noi() -> Result<Drive, String> {
        Self::noi_bang(KHOA).await
    }

    /// Dùng khóa của ứng dụng `khoa` (Sheet của ứng dụng chỉ chia sẻ cho khóa đó).
    pub async fn noi_bang(khoa: GoogleApp) -> Result<Drive, String> {
        let c = reqwest::Client::builder().timeout(Duration::from_secs(120)).build().map_err(|_| MANG)?;
        let token = sheets::access_token_scoped(&c, khoa, QUYEN).await.map_err(|e| match e {
            SheetError::Network => MANG,
            _ => "App chưa có khóa Google dùng được. Nhờ Admin thêm khóa.",
        })?;
        let goc = std::env::var("GOOGLE_DRIVE_API_BASE").ok().filter(|s| !s.trim().is_empty()).unwrap_or_else(|| "https://www.googleapis.com".into());
        Ok(Drive { c, token, goc: goc.trim_end_matches('/').to_string(), khoa })
    }

    async fn goi(&self, r: reqwest::RequestBuilder) -> Result<reqwest::Response, String> {
        let r = r.bearer_auth(&self.token).query(&[("supportsAllDrives", "true")]).send().await.map_err(|e| {
            tracing::warn!("chèn ảnh: gọi Drive lỗi: {}", e.without_url());
            MANG
        })?;
        if r.status().is_success() {
            return Ok(r);
        }
        let ma = r.status().as_u16();
        let than: String = r.text().await.unwrap_or_default().chars().take(600).collect();
        tracing::warn!("chèn ảnh: Drive trả {ma}: {than}");
        Err(loi(self.khoa, ma, &than))
    }

    async fn json(&self, r: reqwest::RequestBuilder) -> Result<Value, String> {
        self.goi(r).await?.json().await.map_err(|_| MANG.into())
    }

    fn tin_tu(v: &Value) -> Tin {
        let s = |k: &str| v[k].as_str().unwrap_or_default().to_string();
        Tin {
            ten: s("name"),
            mime: s("mimeType"),
            dau: [s("sha256Checksum"), s("md5Checksum"), s("headRevisionId"), s("modifiedTime")].into_iter().find(|x| !x.is_empty()).unwrap_or_default(),
            sua_duoc: v["capabilities"]["canEdit"].as_bool().unwrap_or(false),
            sua_luc: s("modifiedTime"),
            dai: v["size"].as_str().and_then(|x| x.parse().ok()).unwrap_or(0),
        }
    }

    pub async fn tin(&self, id: &str) -> Result<Tin, String> {
        const F: &str = "id,name,mimeType,size,sha256Checksum,md5Checksum,headRevisionId,modifiedTime,capabilities(canEdit)";
        Ok(Self::tin_tu(&self.json(self.c.get(format!("{}/drive/v3/files/{id}", self.goc)).query(&[("fields", F)])).await?))
    }

    /// Google Sheet, Excel, CSV nằm ngay trong thư mục, theo tên: (ID, thông tin). `bool`: còn file nữa chưa lấy.
    pub async fn bang_trong(&self, thu_muc: &str) -> Result<(Vec<(String, Tin)>, bool), String> {
        let q = format!("'{thu_muc}' in parents and trashed = false and mimeType != '{MIME_THU_MUC}'");
        let r = self.c.get(format!("{}/drive/v3/files", self.goc)).query(&[
            ("q", q.as_str()),
            ("fields", "nextPageToken,files(id,name,mimeType,size)"),
            ("orderBy", "name_natural"),
            ("pageSize", "1000"),
            ("includeItemsFromAllDrives", "true"),
        ]);
        let v = self.json(r).await?;
        let mut ds: Vec<(String, Tin)> =
            v["files"].as_array().into_iter().flatten().filter_map(|f| Some((f["id"].as_str()?.to_string(), Self::tin_tu(f)))).filter(|(_, t)| t.la_bang()).collect();
        let con = ds.len() > BANG_TOI_DA || v["nextPageToken"].is_string();
        ds.truncate(BANG_TOI_DA);
        Ok((ds, con))
    }

    pub async fn tai(&self, id: &str, mb: usize) -> Result<Vec<u8>, String> {
        self.doc_het(self.c.get(format!("{}/drive/v3/files/{id}", self.goc)).query(&[("alt", "media")]), mb).await
    }

    async fn doc_het(&self, r: reqwest::RequestBuilder, mb: usize) -> Result<Vec<u8>, String> {
        let mut r = self.goi(r).await?;
        let mut b = Vec::new();
        while let Some(m) = r.chunk().await.map_err(|_| MANG)? {
            b.extend_from_slice(&m);
            if b.len() > mb * 1024 * 1024 {
                return Err(crate::components::gui_tep::qua_lon(mb));
            }
        }
        Ok(b)
    }

    /// Mở file Excel: (thông tin, nội dung). `de_ghi`: file sẽ được chèn ảnh nên phải có quyền sửa.
    pub async fn mo(&self, id: &str, de_ghi: bool) -> Result<(Tin, Vec<u8>), String> {
        let t = self.tin(id).await?;
        if t.mime == MIME_THU_MUC {
            return Err("Link này là thư mục, không phải file.".into());
        }
        if de_ghi && !t.sua_duoc {
            return Err(loi(self.khoa, 403, ""));
        }
        if t.dai > (MB_TOI_DA * 1024 * 1024) as u64 {
            return Err(crate::components::gui_tep::qua_lon(MB_TOI_DA));
        }
        crate::server::tien_do::bao("Đang tải file từ Drive", 0, 0);
        // Google Sheet gốc: lấy bản Excel của nó, chèn xong ghi đè lại vào chính Sheet đó
        let b = if t.la_sheet() {
            self.doc_het(self.c.get(format!("{}/drive/v3/files/{id}/export", self.goc)).query(&[("mimeType", MIME_XLSX)]), MB_TOI_DA).await?
        } else {
            self.tai(id, MB_TOI_DA).await?
        };
        // File đổi đúng lúc đang tải: lấy lại dấu để so
        let sau = self.tin(id).await?;
        if sau.dau != t.dau {
            return Err("File vừa được sửa trong lúc đọc. Bấm Mở file lần nữa.".into());
        }
        Ok((t, b))
    }

    /// Ghi đè nội dung file, giữ nguyên ID, link, tên, quyền chia sẻ. Trả về dấu của file mới.
    pub async fn ghi(&self, id: &str, t: &Tin, nd: Vec<u8>) -> Result<String, String> {
        let r = self
            .c
            .patch(format!("{}/upload/drive/v3/files/{id}", self.goc))
            .query(&[("uploadType", "media"), ("fields", "id,name,mimeType,size,sha256Checksum,md5Checksum,headRevisionId,modifiedTime")])
            .header("Content-Type", if t.la_sheet() { MIME_XLSX } else { t.mime.as_str() })
            .body(nd);
        Ok(Self::tin_tu(&self.json(r).await?).dau)
    }

    pub async fn ten_thu_muc(&self, id: &str) -> Result<String, String> {
        let t = self.tin(id).await?;
        if t.mime != MIME_THU_MUC {
            return Err("Link này không phải thư mục Google Drive.".into());
        }
        Ok(t.ten)
    }

    /// ID của thư mục con tên `ten` (không phân biệt hoa thường).
    pub async fn thu_muc_con(&self, cha: &str, ten: &str) -> Result<Option<String>, String> {
        let q = format!("'{cha}' in parents and trashed = false and mimeType = '{MIME_THU_MUC}'");
        let r = self.c.get(format!("{}/drive/v3/files", self.goc)).query(&[("q", q.as_str()), ("fields", "files(id,name)"), ("pageSize", "1000"), ("includeItemsFromAllDrives", "true")]);
        let v = self.json(r).await?;
        let cac: Vec<&str> = v["files"].as_array().into_iter().flatten().filter(|f| f["name"].as_str().is_some_and(|n| n.trim().to_lowercase() == ten.trim().to_lowercase())).filter_map(|f| f["id"].as_str()).collect();
        match cac.as_slice() {
            [] => Ok(None),
            [i] => Ok(Some(i.to_string())),
            _ => Err(format!("Có nhiều thư mục cùng tên \"{ten}\". Hãy dán link của đúng thư mục chứa ảnh.")),
        }
    }

    /// Ảnh trong một thư mục, theo tên. `bool`: còn ảnh nữa chưa lấy.
    pub async fn anh_trong(&self, thu_muc: &str) -> Result<(Vec<AnhDrive>, bool), String> {
        let t = self.tin(thu_muc).await?;
        if t.mime != MIME_THU_MUC {
            return Err("Link này không phải thư mục Google Drive.".into());
        }
        let q = format!("'{thu_muc}' in parents and trashed = false and mimeType contains 'image/'");
        let (mut ra, mut sau) = (Vec::new(), None::<String>);
        let s = |x: &Value| x.as_str().unwrap_or_default().to_string();
        loop {
            let mut r = self.c.get(format!("{}/drive/v3/files", self.goc)).query(&[
                ("q", q.as_str()),
                ("fields", "nextPageToken,files(id,name,imageMediaMetadata(time))"),
                ("orderBy", "name_natural"),
                ("pageSize", "1000"),
                ("includeItemsFromAllDrives", "true"),
            ]);
            if let Some(t) = &sau {
                r = r.query(&[("pageToken", t)]);
            }
            let v = self.json(r).await?;
            ra.extend(v["files"].as_array().into_iter().flatten().map(|f| AnhDrive { id: s(&f["id"]), ten: s(&f["name"]), chup: s(&f["imageMediaMetadata"]["time"]), ..Default::default() }));
            sau = v["nextPageToken"].as_str().map(String::from);
            if sau.is_none() || ra.len() >= THU_MUC_TOI_DA {
                return Ok((ra, sau.is_some()));
            }
        }
    }

    /// Nội dung một ảnh.
    pub async fn anh(&self, id: &str) -> Result<Vec<u8>, String> {
        if !self.tin(id).await?.mime.starts_with("image/") {
            return Err("File này không phải ảnh.".into());
        }
        self.tai(id, 25).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn doc_link_drive() {
        let id = "1AbCdEfGhIjKlMnOpQrStUv_-x";
        for s in [
            format!("https://docs.google.com/spreadsheets/d/{id}/edit?gid=1#gid=1"),
            format!("https://docs.google.com/spreadsheets/u/0/d/{id}/edit"),
            format!("https://drive.google.com/file/d/{id}/view?usp=sharing"),
            format!("https://drive.google.com/open?id={id}&x=1"),
            format!("https://drive.google.com/drive/u/1/folders/{id}?usp=sharing"),
            format!(" {id} "),
        ] {
            assert_eq!(doc_link(&s).as_deref(), Ok(id), "{s}");
        }
        for s in ["", "https://example.com/", "abc", "https://docs.google.com/spreadsheets/d/../../x/edit", "1AbCdEfGhIjKlMnOpQ' or '1'='1"] {
            assert!(doc_link(s).is_err(), "{s}");
        }
    }
}
