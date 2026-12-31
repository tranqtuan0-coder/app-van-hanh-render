//! Bot Zalo (`server/zalo`): admin gốc gắn bot và thêm người. Không hàm nào trả ra token, mã bí mật.

use leptos::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ZaloNguoi {
    pub zalo_id: String,
    /// Tên trên Zalo
    pub ten: String,
    /// Mã bot đã báo cho người đó
    pub ma: String,
    /// Rỗng = chờ thêm
    pub user_id: String,
    pub tai_khoan: String,
    /// Tài khoản app đang bị khóa hoặc đã xóa
    pub khoa: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ZaloCaiDat {
    pub co_bot: bool,
    pub ten: String,
    /// Địa chỉ đã báo cho Zalo; rỗng = chưa báo được, bot chưa trả lời
    pub dia_chi: String,
    pub loi: String,
    /// Người chờ thêm đứng trước
    pub nguoi: Vec<ZaloNguoi>,
    /// Tài khoản đang dùng app: (id, tên)
    pub tai_khoan: Vec<(String, String)>,
    pub bao_cao: Vec<ZaloBaoCao>,
    pub tu_bao: Vec<ZaloTuBao>,
    /// Nhóm chờ thêm đứng trước
    pub nhom: Vec<ZaloNhom>,
    /// Những nội dung đã chỉnh
    pub noi_dung: Vec<ZaloNoiDung>,
    /// Mọi nội dung bot có
    pub co: Vec<ZaloCo>,
}

/// Một nội dung bot có, đã gộp `BOT_CO` với các bảng tra cứu (`server/zalo/bang.rs`, gồm cả thẻ tự tạo).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ZaloCo {
    pub ma: String,
    pub ten: String,
    pub cau: Vec<String>,
    pub nguon: String,
    /// (mã, tên); bảng tra cứu thì hỏi `zalo_cot` khi mở cửa sổ chọn
    pub chi_tiet: Vec<(String, String)>,
    pub bang: bool,
}

/// Nhóm chat đã mời bot vào.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ZaloNhom {
    pub chat: String,
    pub ten: String,
    /// Mã bot đã báo trong nhóm
    pub ma: String,
    /// `false` = chờ admin gốc thêm
    pub duyet: bool,
    /// Người đã gọi bot trong nhóm, chờ cho phép đứng trước
    pub goi: Vec<ZaloNhomGoi>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ZaloNhomGoi {
    pub zalo_id: String,
    pub ten: String,
    /// Được gọi bot trong nhóm
    pub cho: bool,
}

/// Một nội dung bot có.
pub struct BotCo {
    pub ma: &'static str,
    pub ten: &'static str,
    /// Các câu hỏi được
    pub cau: &'static [&'static str],
    /// Lấy số từ thẻ nào
    pub nguon: &'static str,
    /// Chi tiết bật, tắt được: (mã, tên)
    pub chi_tiet: &'static [(&'static str, &'static str)],
}

/// Các câu hỏi có lời trả lời riêng. Mọi bảng khác của app hỏi được theo tên: `server/zalo/bang.rs`.
pub const BOT_CO: &[BotCo] = &[
    BotCo { ma: "viec", ten: "Việc cần xử lý", cau: &["việc hôm nay"], nguon: "Trang chủ", chi_tiet: &[] },
    BotCo { ma: "tiec", ten: "Tiệc", cau: &["tiệc hôm nay", "tiệc ngày mai", "tiệc 7 ngày tới", "tiệc tuần sau", "tiệc cuối tuần", "tiệc tháng này", "tiệc 31/12"], nguon: "Lịch tiệc", chi_tiet: &[("gio", "Giờ"), ("sanh", "Sảnh")] },
    BotCo {
        ma: "beo",
        ten: "Chi tiết tiệc (phiếu BEO)",
        cau: &["beo hôm nay", "beo ngày mai", "beo 31/12", "beo 31/12 felix", "chi tiết tiệc hôm nay"],
        nguon: "Lịch tiệc",
        chi_tiet: &[
            ("vi_tri", "Vị trí"),
            ("gio", "Giờ sự kiện"),
            ("setup", "Giờ set up"),
            ("khach", "Số khách"),
            ("cu_the", "Cụ thể"),
            ("thuc_don", "Thực đơn"),
            ("thuc_uong", "Thức uống"),
            ("sap_xep", "Sắp xếp"),
            ("phuc_vu", "Hình thức phục vụ"),
            ("ky_thuat", "Kỹ thuật"),
            ("so_tam", "Số tấm sân khấu, catwalk"),
            ("bieu_ngu", "Biểu ngữ & phông màn"),
            ("huong_dan", "Thông tin hướng dẫn"),
            ("hop_dong", "Số hợp đồng, lần sửa"),
        ],
    },
    BotCo {
        ma: "phieu",
        ten: "Phiếu chưa sửa",
        cau: &["phiếu chưa sửa"],
        nguon: "Sửa chữa",
        chi_tiet: &[("cho", "Phiếu chờ xử lý"), ("dang", "Phiếu đang sửa"), ("duyet", "Phiếu chờ duyệt"), ("mo_ta", "Mô tả"), ("vi_tri", "Vị trí"), ("qua_han", "Quá hạn")],
    },
    BotCo {
        ma: "phieu_ct",
        ten: "Chi tiết phiếu sửa chữa",
        cau: &["phiếu SC-2026-000001"],
        nguon: "Sửa chữa",
        chi_tiet: &[
            ("trang_thai", "Trạng thái"),
            ("mo_ta", "Mô tả"),
            ("vi_tri", "Vị trí"),
            ("so_luong", "Số lượng"),
            ("uu_tien", "Mức ưu tiên"),
            ("nguoi_bao", "Người báo, bộ phận, lúc báo"),
            ("nguoi_nhan", "Người nhận sửa"),
            ("phan_hoi", "Phản hồi của kỹ thuật"),
        ],
    },
    BotCo { ma: "bao_tri", ten: "Bảo trì trễ", cau: &["bảo trì trễ"], nguon: "Bảo trì", chi_tiet: &[("tre", "Danh sách trễ hạn"), ("sap_toi", "Danh sách 7 ngày tới")] },
    BotCo {
        ma: "ton",
        ten: "Số còn của vật tư",
        cau: &["tồn bóng đèn", "tồn VT0012"],
        nguon: "Vật tư",
        chi_tiet: &[("ma", "Mã"), ("quy_cach", "Quy cách"), ("kho", "Số còn từng kho"), ("toi_thieu", "Số tối thiểu")],
    },
    BotCo {
        ma: "sap_het",
        ten: "Vật tư sắp hết",
        cau: &["vật tư sắp hết"],
        nguon: "Vật tư",
        chi_tiet: &[("ma", "Mã"), ("quy_cach", "Quy cách"), ("kho", "Số còn từng kho"), ("toi_thieu", "Số tối thiểu")],
    },
    BotCo { ma: "ho_so", ten: "Hồ sơ sắp hết hạn", cau: &["hồ sơ sắp hết hạn"], nguon: "Hồ sơ", chi_tiet: &[("loai", "Loại hồ sơ"), ("ngay", "Ngày hết hạn"), ("con", "Số ngày còn lại")] },
    BotCo {
        ma: "thiet_bi",
        ten: "Thiết bị",
        cau: &["thiết bị máy lạnh", "thiết bị KT-ML-0001"],
        nguon: "Danh sách thiết bị",
        chi_tiet: &[("nhom", "Nhóm"), ("vi_tri", "Vị trí"), ("tan_suat", "Tần suất bảo trì"), ("bao_tri", "Lần bảo trì gần nhất, lần tới")],
    },
    BotCo { ma: "nang_luong", ten: "Năng lượng", cau: &["điện nước"], nguon: "Năng Lượng", chi_tiet: &[("dien", "Điện"), ("w_cafe", "W Cafe"), ("nuoc", "Nước")] },
];

/// Cài đặt của một nội dung; chưa lưu lần nào = trả lời đủ.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ZaloNoiDung {
    pub ma: String,
    pub bat: bool,
    /// Mã chi tiết không gửi
    pub tat: Vec<String>,
}

/// Các phần chọn được cho báo cáo tự gửi: (mã, tên).
pub const NOI_DUNG: &[(&str, &str)] = &[
    ("nang_luong", "Năng lượng"),
    ("viec", "Việc cần xử lý"),
    ("tiec", "Tiệc"),
    ("beo", "Chi tiết tiệc (phiếu BEO)"),
    ("phieu", "Phiếu chưa sửa"),
    ("bao_tri", "Bảo trì trễ"),
    ("sap_het", "Vật tư sắp hết"),
    ("ho_so", "Hồ sơ sắp hết hạn"),
];
pub const THU: [&str; 7] = ["Thứ hai", "Thứ ba", "Thứ tư", "Thứ năm", "Thứ sáu", "Thứ bảy", "Chủ nhật"];

/// Một báo cáo bot tự gửi theo lịch.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ZaloBaoCao {
    /// Rỗng = báo cáo mới
    pub id: String,
    pub ten: String,
    /// Mã trong `NOI_DUNG`
    pub noi_dung: Vec<String>,
    /// "ngay", "tuan", "thang"
    pub kieu: String,
    /// 0 = Thứ hai
    pub thu: i16,
    pub ngay: i16,
    /// "07:00", giờ Việt Nam
    pub gio: String,
    /// `ZaloNguoi::zalo_id` của người nhận
    pub nguoi: Vec<String>,
    /// `ZaloNhom::chat` của nhóm nhận
    pub nhom: Vec<String>,
    pub bat: bool,
    /// Chỉ để hiện: lần gửi tới, lần gửi gần nhất và kết quả
    pub lan_toi: String,
    pub gan_nhat: String,
}

impl ZaloBaoCao {
    /// "Thứ hai hằng tuần lúc 07:00"
    pub fn lich(&self) -> String {
        match self.kieu.as_str() {
            "tuan" => format!("{} hằng tuần lúc {}", THU[self.thu.clamp(0, 6) as usize], self.gio),
            "thang" => format!("Ngày {} hằng tháng lúc {}", self.ngay, self.gio),
            _ => format!("Hằng ngày lúc {}", self.gio),
        }
    }
}

/// Bot tự báo khi nội dung đã chọn có thay đổi.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ZaloTuBao {
    /// Rỗng = mục mới
    pub id: String,
    pub ten: String,
    /// "beo" hoặc `ZaloCo::ma` của bảng
    pub noi_dung: Vec<String>,
    /// Báo khi có dòng mới, dòng sửa, dòng xóa
    pub moi: bool,
    pub sua: bool,
    pub xoa: bool,
    pub nguoi: Vec<String>,
    pub nhom: Vec<String>,
    pub bat: bool,
    /// Chỉ để hiện: lần báo gần nhất và kết quả
    pub gan_nhat: String,
}

impl ZaloCo {
    /// Theo dõi được thay đổi: mọi bảng và phiếu BEO.
    pub fn tu_bao_duoc(&self) -> bool {
        self.bang || self.ma == "beo"
    }
}

#[cfg(feature = "ssr")]
fn ma(id: &str) -> Result<sqlx::types::Uuid, ServerFnError> {
    id.parse().map_err(|_| ServerFnError::new("Chọn tài khoản trước."))
}

#[server]
pub async fn zalo_xem() -> Result<ZaloCaiDat, ServerFnError> {
    crate::api::auth::require_root_admin().await?;
    crate::server::zalo::xem(crate::server::db::pool()).await.map_err(ServerFnError::new)
}

/// `token` rỗng = kiểm tra lại bot đang gắn.
#[server]
pub async fn zalo_luu(token: String) -> Result<(), ServerFnError> {
    let u = crate::api::auth::require_root_admin().await?;
    let h: axum::http::HeaderMap = leptos_axum::extract().await?;
    let goc = crate::server::dia_chi::dia_chi(&h).ok_or_else(|| ServerFnError::new("Yêu cầu không hợp lệ."))?;
    crate::server::zalo::luu(crate::server::db::pool(), u.id, &token, &goc).await.map_err(ServerFnError::new)
}

#[server]
pub async fn zalo_xoa() -> Result<(), ServerFnError> {
    let u = crate::api::auth::require_root_admin().await?;
    crate::server::zalo::xoa(crate::server::db::pool(), u.id).await.map_err(ServerFnError::new)
}

#[server]
pub async fn zalo_them(zalo_id: String, user_id: String) -> Result<(), ServerFnError> {
    let u = crate::api::auth::require_root_admin().await?;
    crate::server::zalo::them(crate::server::db::pool(), u.id, &zalo_id, ma(&user_id)?).await.map_err(ServerFnError::new)
}

#[server]
pub async fn zalo_bo(zalo_id: String) -> Result<(), ServerFnError> {
    let u = crate::api::auth::require_root_admin().await?;
    crate::server::zalo::bo(crate::server::db::pool(), u.id, &zalo_id).await.map_err(ServerFnError::new)
}

#[server(input = server_fn::codec::Json)]
pub async fn zalo_bao_cao_luu(bc: ZaloBaoCao) -> Result<(), ServerFnError> {
    let u = crate::api::auth::require_root_admin().await?;
    crate::server::zalo::bao_cao::luu(crate::server::db::pool(), u.id, &bc).await.map_err(ServerFnError::new)
}

#[server]
pub async fn zalo_bao_cao_xoa(id: String) -> Result<(), ServerFnError> {
    let u = crate::api::auth::require_root_admin().await?;
    let id = id.parse().map_err(|_| ServerFnError::new("Yêu cầu không hợp lệ."))?;
    crate::server::zalo::bao_cao::xoa(crate::server::db::pool(), u.id, id).await.map_err(ServerFnError::new)
}

/// Các tin báo cáo này gửi lúc này, theo quyền của người đang bấm. `gui` = gửi luôn vào Zalo của người đó.
#[server(input = server_fn::codec::Json)]
pub async fn zalo_bao_cao_thu(bc: ZaloBaoCao, gui: bool) -> Result<Vec<String>, ServerFnError> {
    let u = crate::api::auth::require_root_admin().await?;
    crate::server::zalo::bao_cao::thu(crate::server::db::pool(), &u, &bc, gui).await.map_err(ServerFnError::new)
}

#[server(input = server_fn::codec::Json)]
pub async fn zalo_tu_bao_luu(tb: ZaloTuBao) -> Result<(), ServerFnError> {
    let u = crate::api::auth::require_root_admin().await?;
    crate::server::zalo::tu_bao::luu(crate::server::db::pool(), u.id, &tb).await.map_err(ServerFnError::new)
}

#[server]
pub async fn zalo_tu_bao_xoa(id: String) -> Result<(), ServerFnError> {
    let u = crate::api::auth::require_root_admin().await?;
    let id = id.parse().map_err(|_| ServerFnError::new("Yêu cầu không hợp lệ."))?;
    crate::server::zalo::tu_bao::xoa(crate::server::db::pool(), u.id, id).await.map_err(ServerFnError::new)
}

/// Thêm nhóm đang chờ, hoặc sửa tên và người được gọi bot của nhóm đã thêm.
#[server(input = server_fn::codec::Json)]
pub async fn zalo_nhom_luu(nhom: ZaloNhom) -> Result<(), ServerFnError> {
    let u = crate::api::auth::require_root_admin().await?;
    crate::server::zalo::nhom::luu(crate::server::db::pool(), u.id, &nhom).await.map_err(ServerFnError::new)
}

#[server]
pub async fn zalo_nhom_bo(chat: String) -> Result<(), ServerFnError> {
    let u = crate::api::auth::require_root_admin().await?;
    crate::server::zalo::nhom::bo(crate::server::db::pool(), u.id, &chat).await.map_err(ServerFnError::new)
}

#[server(input = server_fn::codec::Json)]
pub async fn zalo_noi_dung_luu(nd: ZaloNoiDung) -> Result<(), ServerFnError> {
    let u = crate::api::auth::require_root_admin().await?;
    crate::server::zalo::noi_dung::luu(crate::server::db::pool(), &u, &nd).await.map_err(ServerFnError::new)
}

/// Các cột của một bảng tra cứu.
#[server]
pub async fn zalo_cot(ma: String) -> Result<Vec<String>, ServerFnError> {
    let u = crate::api::auth::require_root_admin().await?;
    crate::server::zalo::noi_dung::cot(crate::server::db::pool(), &u, &ma).await.map_err(ServerFnError::new)
}

/// Các tin bot sẽ trả lời câu này, theo quyền của người đang bấm. Không gửi gì vào Zalo.
#[server]
pub async fn zalo_hoi_thu(cau: String) -> Result<Vec<String>, ServerFnError> {
    let u = crate::api::auth::require_root_admin().await?;
    Ok(crate::server::zalo::tra_loi::tra_loi(&u, &cau.chars().take(300).collect::<String>()).await)
}
