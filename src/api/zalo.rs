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
    /// Nhóm chờ thêm đứng trước
    pub nhom: Vec<ZaloNhom>,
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
    /// Tài khoản app; rỗng = chưa cho gọi
    pub user_id: String,
    pub tai_khoan: String,
}

/// Các phần chọn được cho báo cáo tự gửi: (mã, tên).
pub const NOI_DUNG: &[(&str, &str)] = &[
    ("nang_luong", "Năng lượng"),
    ("viec", "Việc cần xử lý"),
    ("tiec", "Tiệc"),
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
