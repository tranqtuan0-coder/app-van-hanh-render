//! Kiểu dữ liệu của Đổi ID thiết bị, dùng chung cho máy chủ và giao diện.

use serde::{Deserialize, Serialize};

pub const MOI_TRANG: usize = 50;

/// Bộ lọc của bảng đang soạn. `xem`: rỗng = tất cả, "doi" = có thay đổi, "loi" = có lỗi, "nhac" = có lời nhắc.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct LocDoi {
    #[serde(default)]
    pub tim: String,
    #[serde(default)]
    pub nhom: String,
    #[serde(default)]
    pub xem: String,
    #[serde(default)]
    pub trang: usize,
}

/// Một thiết bị trong bảng đang soạn. `ma_moi`, `ten_moi` rỗng = giữ nguyên.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct DongDoi {
    pub id: String,
    pub ma: String,
    pub ten: String,
    pub nhom: String,
    pub vi_tri: String,
    pub ma_moi: String,
    pub ten_moi: String,
    pub loi: String,
    /// Không chặn, chỉ nhắc
    pub nhac: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct TrangDoi {
    pub dong: Vec<DongDoi>,
    /// Số thiết bị theo bộ lọc, và trên toàn bảng
    pub tong: usize,
    pub tat_ca: usize,
    pub so_doi: usize,
    pub so_loi: usize,
    pub so_nhac: usize,
    pub nhom: Vec<String>,
    /// Đầu mã đặt sẵn cho Gợi ý ID (đang dùng nhiều nhất; trống = người dùng chọn) và mã các bộ phận để chọn
    pub dau_ma: String,
    pub dau_ma_ds: Vec<String>,
    /// Lần đổi dở dang, phải làm tiếp trước khi đổi lần khác
    pub do_dang: bool,
}

/// Xem trước: sẽ đổi những gì. `dau` = dấu của đúng bảng này, gửi lại khi bấm đồng ý.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct XemDoi {
    pub dau: String,
    pub so_ma: usize,
    pub so_ten: usize,
    pub bao_tri: i64,
    pub sua_chua: i64,
    pub anh: i64,
    pub qr: i64,
    /// Các nguồn Google Sheet sẽ có dòng chờ duyệt
    pub sheet: Vec<String>,
    /// Lý do chưa đổi được; rỗng = đổi được
    pub chan: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct LanDoi {
    pub id: String,
    pub luc: String,
    pub nguoi: String,
    pub so_ma: i64,
    pub so_ten: i64,
    pub tra_lai: bool,
    pub da_tra_lai: bool,
    pub xong: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct DongLan {
    pub ma_cu: String,
    pub ma_moi: String,
    pub ten_cu: String,
    pub ten_moi: String,
}

/// Một chỗ ghi khác Danh sách thiết bị. `ma_khac` rỗng = cùng ID mà khác tên; có chữ = cùng tên mà ID đó không có trong Danh sách.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct KhoaKhac {
    pub thiet_bi: String,
    pub ma_khac: String,
    /// Tên đã đưa về chữ thường, một khoảng trắng
    pub ten: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct DongKhac {
    pub khoa: KhoaKhac,
    pub ma: String,
    pub ten: String,
    pub ten_khac: String,
    /// (nơi, số dòng)
    pub noi: Vec<(String, usize)>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct TrangKhac {
    pub dong: Vec<DongKhac>,
    /// Số dòng đang chờ, và đã chấp nhận
    pub cho: usize,
    pub nhan: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct LanKhac {
    pub id: String,
    pub luc: String,
    pub nguoi: String,
    pub so: usize,
    pub da_tra_lai: bool,
    /// Vài dòng đầu, chữ để đọc
    pub ke: Vec<String>,
}

/// Một cột đã chọn: vị trí đếm từ 0 và tiêu đề, để biết file có đổi cột sau khi xem không.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct OCot {
    pub o: usize,
    pub ten: String,
}

/// Người dùng chọn cột nào của tab là nội dung nào; tên cột trong file đặt sao cũng được.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CotDoi {
    /// ID đang dùng
    pub cu: Option<OCot>,
    pub moi: Option<OCot>,
    pub ten: Option<OCot>,
}

impl CotDoi {
    /// Còn thiếu gì; rỗng = đủ để đưa vào bảng.
    pub fn thieu(&self) -> &'static str {
        let ds: Vec<usize> = [&self.cu, &self.moi, &self.ten].into_iter().flatten().map(|c| c.o).collect();
        if self.cu.is_none() {
            "Chọn cột ID đang dùng."
        } else if ds.len() == 1 {
            "Chọn cột ID mới hoặc Tên mới. File chưa có hai cột này thì bấm Gợi ý ID, hoặc gõ ngay trong bảng bên dưới."
        } else if ds.iter().enumerate().any(|(i, c)| ds[..i].contains(c)) {
            "Mỗi nội dung chọn một cột khác nhau."
        } else {
            ""
        }
    }
}

/// Khóa trong `TabXem::kem`: các cột của tab và cột app đoán sẵn (JSON).
pub const KEM_COT: &str = "cot";
pub const KEM_DOAN: &str = "doan";
