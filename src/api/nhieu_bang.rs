//! Lấy dữ liệu dạng bảng từ nhiều file, nhiều tab một lượt (người dùng yêu cầu 26/12/2026: "điều kiện đầu tiên của tất cả file dạng bảng").
//! Kiểu dữ liệu chung cho máy chủ (`server/nhieu_bang.rs`) và giao diện (`components/nhieu_bang.rs`).

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// Số file đọc trong một lượt.
pub const TEP_TOI_DA: usize = 10;
/// File đọc từ Google Drive (MB). File vừa chèn nhiều ảnh phải mở lại được.
pub const MB_DRIVE: usize = 40;
/// Đầu mã của file Excel, CSV đang giữ tạm; không có đầu này là link hoặc ID Google Sheet.
pub const DAU_TAM: &str = "tam:";
pub const DUOI_BANG: [&str; 6] = ["xlsx", "xlsm", "xls", "ods", "csv", "txt"];

/// Một ảnh trong thư mục Google Drive.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct AnhDrive {
    pub id: String,
    pub ten: String,
    /// "2026:12:21 10:30:05" hoặc rỗng
    pub chup: String,
    /// Ảnh ngoài Google Drive: link của ảnh (`id` rỗng)
    #[serde(default)]
    pub link: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TabXem {
    pub ten: String,
    /// App nhận ra nội dung gì, hoặc các cột đọc được
    pub kieu: String,
    /// Vì sao không lấy được; có thì không tick được
    pub loi: String,
    /// Dòng tiêu đề, đếm từ 1
    pub hang: usize,
    /// Các tiêu đề cột
    pub cot: Vec<String>,
    /// Riêng từng nơi dùng: loại vật tư, vùng đọc, các cột đã tự ghép
    pub kem: BTreeMap<String, String>,
}

impl TabXem {
    pub fn khong_lay(ten: &str, loi: impl Into<String>) -> Self {
        TabXem { ten: ten.into(), loi: loi.into(), ..Default::default() }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TepXem {
    /// ID Google Sheet, hoặc `tam:<mã>`
    pub link: String,
    pub ten: String,
    /// Không đọc được cả file
    pub loi: String,
    pub tab: Vec<TabXem>,
}

impl TepXem {
    pub fn la_file(&self) -> bool {
        self.link.starts_with(DAU_TAM)
    }
}

/// Một tab đã tick.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct TabChon {
    pub link: String,
    pub tep: String,
    pub tab: TabXem,
}

impl TabChon {
    pub fn ten(&self) -> String {
        if self.tep.is_empty() { self.tab.ten.clone() } else { format!("{} › {}", self.tep, self.tab.ten) }
    }
}

/// Các tab có cùng cột (không phân biệt hoa thường, thứ tự): nối dòng vào một bảng được.
pub fn cung_cot<'a>(ds: impl IntoIterator<Item = &'a TabXem>) -> bool {
    let bo = |t: &TabXem| t.cot.iter().map(|c| c.trim().to_lowercase()).filter(|c| !c.is_empty()).collect::<std::collections::BTreeSet<_>>();
    let mut ds = ds.into_iter().map(bo);
    ds.next().is_some_and(|dau| !dau.is_empty() && ds.all(|b| b == dau))
}
