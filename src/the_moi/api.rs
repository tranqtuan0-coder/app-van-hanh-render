//! Hàm server của thẻ tự tạo. Dùng chung cho mọi thẻ nên không nằm dưới đường dẫn của app nào: mỗi hàm tự kiểm quyền theo
//! số của thẻ (`tt<số>.<tính năng>`).

use std::collections::BTreeMap;

use leptos::prelude::*;
use serde::{Deserialize, Serialize};

use crate::api::equipment::MutationResult;
use crate::api::nhieu_bang::TepXem;
use crate::api::sheet_sync::SyncPreview;
use crate::components::ui::DeviceChoice;
use crate::the_tu_tao::{Dong, TheTuTao};

#[cfg(feature = "ssr")]
use super::server;

pub const MOI_TRANG: usize = 20;

/// Người đang xem được làm gì ở thẻ này.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Quyen {
    pub xem: bool,
    pub nhap: bool,
    /// Sửa, xóa dòng của người khác
    pub sua: bool,
    pub xuat: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct DongXem {
    pub id: i64,
    pub ban: i32,
    /// "25/12/2026"
    pub ngay: String,
    pub nguoi: String,
    /// Người đang xem sửa, xóa được dòng này
    pub sua: bool,
    pub d: Dong,
    /// Mã file → tên file
    pub tep: BTreeMap<String, String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct TrangDong {
    pub the: TheTuTao,
    pub quyen: Quyen,
    pub dong: Vec<DongXem>,
    pub tong: usize,
    pub trang: usize,
    pub so_trang: usize,
    /// "Tháng 12/2026"
    pub ky: String,
    /// Thẻ có dòng nào chưa, ở mọi kỳ
    pub co_dong: bool,
    pub sheet: TinhTrangSheet,
}

/// Lần đọc, ghi Google Sheet gần nhất của thẻ.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct TinhTrangSheet {
    pub luc: String,
    pub loi: String,
    /// Dòng chưa ghi lên Sheet
    pub cho: i64,
}

/// Bảng "mỗi người một dòng".
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct BangGom {
    pub cot: Vec<String>,
    pub dong: Vec<Vec<String>>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct TongQuanThe {
    pub the: TheTuTao,
    pub quyen: Quyen,
    /// (tên, số đã viết)
    pub so: Vec<(String, String)>,
    pub gom: Option<BangGom>,
    pub gan_day: Vec<DongXem>,
    pub ky: String,
    pub co_dong: bool,
}

/// Mọi thứ màn nhập cần.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct MauNhap {
    pub the: TheTuTao,
    /// Tên người đang nhập
    pub toi: String,
    /// "2026-12-25"
    pub nay: String,
    /// Chỉ có khi thẻ có ô Thiết bị
    pub thiet_bi: Vec<DeviceChoice>,
}

/// Số của một thẻ tự tạo trên Trang chủ.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SoTrangChu {
    pub khoa: String,
    pub so: Vec<(String, String)>,
}

/// Một thẻ ở Cài đặt dữ liệu.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct TheQuanLy {
    pub so: i32,
    pub ban: i32,
    pub the: TheTuTao,
    pub so_dong: i64,
    pub so_tep: i64,
    /// Chưa đọc được dữ liệu của thẻ (database giữ thẻ mất kết nối)
    pub loi_db: bool,
    /// Tên database đang giữ dữ liệu của thẻ
    pub db: String,
    /// Người xem là admin gốc: đổi được database
    pub goc: bool,
    /// Mã các ô đang có dữ liệu
    pub co_du_lieu: Vec<String>,
    pub mau: String,
    /// Vị trí trong thứ tự thẻ, đếm từ 0
    pub vi_tri: usize,
    pub vai_tro: Vec<String>,
    pub vai_tro_nhap: Vec<String>,
    pub sheet: TinhTrangSheet,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct LuuThe {
    /// 0 = thêm mới
    pub so: i32,
    pub ban: i32,
    pub the: TheTuTao,
    /// Đã xác nhận xóa dữ liệu của các ô bị bỏ
    pub dong_y_xoa: bool,
    pub mau: String,
    pub vi_tri: usize,
    pub vai_tro: Vec<String>,
    pub vai_tro_nhap: Vec<String>,
    /// Tab đã chọn ở "Đã có sẵn file": tạo thẻ xong thì đưa dữ liệu vào luôn. Mỗi mục (link hoặc mã file, tab)
    pub dua_vao: Vec<(String, String)>,
    /// Thêm mới: database giữ dữ liệu của thẻ (chỉ admin gốc chọn được); rỗng = Database chính
    #[serde(default)]
    pub db: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct KetQuaLuu {
    pub ok: bool,
    pub message: String,
    pub so: i32,
}

/// Nội dung đọc được của một tab: ô đoán từ các cột và vài hàng đầu.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct DocTab {
    pub the: TheTuTao,
    pub cot: Vec<String>,
    pub mau: Vec<Vec<String>>,
    pub so_hang: usize,
}

#[server]
pub async fn the_moi_tong_quan(so: i32, ky: Option<String>, nam: Option<i32>) -> Result<Option<TongQuanThe>, ServerFnError> {
    let user = crate::api::auth::require_user().await?;
    server::doc::tong_quan(&user, so, ky, nam).await
}

#[server]
pub async fn the_moi_danh_sach(so: i32, ky: Option<String>, nam: Option<i32>, tim: String, trang: usize) -> Result<Option<TrangDong>, ServerFnError> {
    let user = crate::api::auth::require_user().await?;
    server::doc::danh_sach(&user, so, ky, nam, &tim, trang).await
}

#[server]
pub async fn the_moi_mau_nhap(so: i32) -> Result<Option<MauNhap>, ServerFnError> {
    let user = crate::api::auth::require_user().await?;
    server::doc::mau_nhap(&user, so).await
}

/// Số trên Trang chủ của mọi thẻ tự tạo người này được xem.
#[server]
pub async fn the_moi_trang_chu() -> Result<Vec<SoTrangChu>, ServerFnError> {
    let user = crate::api::auth::require_user().await?;
    server::doc::trang_chu(&user).await
}

/// `id` = 0 là nhập dòng mới. Trả về mã dòng ở `code` để gửi ảnh.
#[server(input = server_fn::codec::Json)]
pub async fn the_moi_luu_dong(so: i32, id: i64, ban: i32, d: Dong) -> Result<MutationResult, ServerFnError> {
    let user = crate::api::auth::require_user().await?;
    server::ghi::luu_dong(&user, so, id, ban, &d).await
}

/// Xóa thật một dòng cùng ảnh, file.
#[server]
pub async fn the_moi_xoa_dong(so: i32, id: i64, ban: i32) -> Result<MutationResult, ServerFnError> {
    let user = crate::api::auth::require_user().await?;
    server::ghi::xoa_dong(&user, so, id, ban).await
}

#[server]
pub async fn the_moi_xoa_tep(so: i32, id: String) -> Result<MutationResult, ServerFnError> {
    let user = crate::api::auth::require_user().await?;
    server::ghi::xoa_tep(&user, so, &id).await
}

#[server]
pub async fn the_moi_ds() -> Result<Vec<TheQuanLy>, ServerFnError> {
    let user = crate::api::auth::require_admin().await?;
    server::quan_ly::ds(&user).await
}

/// Các database phụ còn trống (mã, tên) để chọn cho thẻ mới. Không phải admin gốc thì danh sách rỗng.
#[server]
pub async fn the_moi_ds_db() -> Result<Vec<(String, String)>, ServerFnError> {
    let user = crate::api::auth::require_admin().await?;
    server::quan_ly::ds_db(&user).await
}

#[server(input = server_fn::codec::Json)]
pub async fn the_moi_luu(l: LuuThe) -> Result<KetQuaLuu, ServerFnError> {
    let user = crate::api::auth::require_admin().await?;
    server::quan_ly::luu(&user, l).await
}

/// Xóa thật thẻ cùng mọi dòng, ảnh, file.
#[server]
pub async fn the_moi_xoa(so: i32) -> Result<MutationResult, ServerFnError> {
    let user = crate::api::auth::require_admin().await?;
    server::quan_ly::xoa(&user, so).await
}

/// Các tab của những link vừa thêm (mỗi dòng một link). `so` = 0: thẻ chưa tạo.
#[server]
pub async fn the_moi_xem_tab(#[server(default)] so: i32, links: String) -> Result<Vec<TepXem>, ServerFnError> {
    let user = crate::api::auth::require_admin().await?;
    Ok(server::sheet::xem_tab(&user, so, &links).await)
}

#[server]
pub async fn the_moi_doc_tab(#[server(default)] so: i32, link: String, tab: String) -> Result<DocTab, ServerFnError> {
    let user = crate::api::auth::require_admin().await?;
    server::sheet::doc_tab(&user, so, &link, &tab).await
}

/// Đưa dữ liệu của một tab vào thẻ đang có; cột ghép theo tên ô.
#[server]
pub async fn the_moi_dua_vao(so: i32, link: String, tab: String) -> Result<MutationResult, ServerFnError> {
    let user = crate::api::auth::require_admin().await?;
    server::sheet::dua_vao(&user, so, &link, &tab).await
}

/// "Kiểm tra dữ liệu" của thẻ ghi ra Google Sheet: còn dòng nào chưa lên Sheet không.
#[server]
pub async fn the_moi_kiem_tra(so: i32) -> Result<MutationResult, ServerFnError> {
    crate::api::auth::require_admin().await?;
    server::sheet::kiem_tra(so).await
}

/// Đọc hoặc ghi Google Sheet của thẻ ngay, không đợi lịch.
#[server]
pub async fn the_moi_dong_bo(so: i32) -> Result<MutationResult, ServerFnError> {
    let user = crate::api::auth::require_admin().await?;
    server::sheet::dong_bo_ngay(&user, so).await
}

/// Nút "Kiểm tra dữ liệu" của một nguồn thuộc thẻ tự tạo (chỉ ADMIN).
#[server]
pub async fn preview_the_sync(source_id: String) -> Result<SyncPreview, ServerFnError> {
    crate::api::auth::require_admin().await?;
    server::sheet::bam_tay(&source_id, false, false).await
}

/// Đồng bộ thật (chỉ ADMIN), sau khi đã xem kết quả kiểm tra.
#[server]
pub async fn commit_the_sync(source_id: String, #[server(default)] confirm: bool) -> Result<SyncPreview, ServerFnError> {
    crate::api::auth::require_admin().await?;
    server::sheet::bam_tay(&source_id, true, confirm).await
}
