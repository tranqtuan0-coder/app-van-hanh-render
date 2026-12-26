//! Kiểu dữ liệu của Tool hỗ trợ › Chèn ảnh vào ô.

use serde::{Deserialize, Serialize};

/// Số ảnh ghi trong một lượt; nhiều hơn thì ghi xong lấy tiếp.
pub const ANH_TOI_DA: usize = 1000;
/// File nhận ảnh, file có ảnh. File vừa chèn nhiều ảnh phải mở lại được.
pub const MB_TOI_DA: usize = 40;
/// Tổng dung lượng ảnh của một lượt ghi (MB): ảnh và file cùng nằm trong bộ nhớ máy chủ.
pub const MB_ANH: usize = 25;

/// Cạnh dài của ảnh ghi vào ô (px), nhỏ dần khi nhiều ảnh để file không quá nặng.
pub fn canh_anh(so_anh: usize) -> f64 {
    match so_anh {
        0..=100 => 1000.0,
        101..=200 => 800.0,
        201..=500 => 500.0,
        _ => 320.0,
    }
}

/// Một ô có link: link trong chữ của ô, trong công thức IMAGE, HYPERLINK, hoặc gắn vào ô. Dòng, cột đếm từ 0.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct LinkTrongO {
    pub dong: u32,
    pub cot: u32,
    /// Link đầu tiên của ô
    pub link: String,
    /// Số link trong ô
    pub so: u32,
}

/// App giữ file gốc của mỗi lần chèn bấy nhiêu ngày.
pub const GIU_NGAY: i64 = 30;

/// File đang mở để chèn, hoặc file Excel để lấy ảnh.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct TepMo {
    pub id: String,
    pub ten: String,
    pub drive: bool,
    /// Google Sheet gốc (không phải file Excel): ghi đè nội dung bằng bản Excel
    pub sheet: bool,
    /// Link mở file trên Google; rỗng = file trong máy
    pub link: String,
    pub trang: Vec<String>,
}

/// Ảnh đang có trong một trang: ô (dòng, cột đếm từ 0) và tên phần chứa ảnh trong file.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct AnhTrongO {
    pub dong: u32,
    pub cot: u32,
    pub phan: String,
    /// Ảnh nằm vắt qua hai dòng: không chắc thuộc dòng nào
    #[serde(default)]
    pub vat: bool,
}

/// Nội dung một trang để chọn cột và ghép ảnh. Dòng, cột đếm từ 0.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct BangXem {
    pub dong: Vec<Vec<String>>,
    /// Dòng tiêu đề đoán được
    pub tieu_de: usize,
    pub anh: Vec<AnhTrongO>,
    /// Ô gộp: dòng đầu, cột đầu, dòng cuối, cột cuối
    pub gop: Vec<(u32, u32, u32, u32)>,
    pub dong_an: Vec<u32>,
    pub cot_an: Vec<u32>,
    pub cat_bot: bool,
}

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
pub struct AnhVaoO {
    pub anh: String,
    pub dong: u32,
    pub cot: u32,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct YeuCau {
    pub tep: String,
    pub trang: String,
    pub anh: Vec<AnhVaoO>,
    pub thay: bool,
    /// Nâng dòng thấp hơn mức này (pt); 0 = giữ nguyên
    pub cao: u32,
}

/// Một lần chèn trong lịch sử.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct LanChen {
    pub id: String,
    pub luc: String,
    pub nguoi: String,
    pub ten: String,
    pub trang: String,
    pub so_anh: i32,
    /// Rỗng = file trong máy
    pub link: String,
    /// File gốc còn được giữ
    pub con_goc: bool,
    pub da_tra_lai: String,
    /// Chưa biết chắc Google đã nhận file hay chưa
    pub do_dang: bool,
}
