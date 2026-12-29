//! Kiểu dữ liệu và hàm server của Năng Lượng. Mỗi trang số liệu một hàm riêng để công tắc tính năng chặn đúng từng trang.

use std::collections::BTreeMap;

use leptos::prelude::*;
use serde::{Deserialize, Serialize};

#[cfg(feature = "ssr")]
pub use crate::nang_luong::server::{doc::{dung_the, tin_dinh_ky}, dong_bo::bong_bong, kiem::viec_hom_nay};
#[cfg(feature = "ssr")]
pub use crate::nang_luong::tin::KyTin;
pub use crate::nang_luong::kiem::Nguong;

use crate::api::equipment::MutationResult;
use crate::api::sheet_sync::SyncPreview;

/// So với kỳ trước hoặc cùng kỳ năm trước.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SoSanh {
    /// Phần trăm tăng (dương) / giảm (âm), đã làm tròn 1 số lẻ; `None` = kỳ kia chưa có số để so
    pub phan_tram: Option<f64>,
    /// Tăng (dương) / giảm (âm) bao nhiêu, cùng đơn vị với số
    pub chenh: Option<f64>,
    /// "tháng 11/2026", "quý 3/2026"
    pub voi: String,
    /// Số ngày kỳ kia thiếu số liệu, tính cả kỳ (phần trăm khi đó chỉ để tham khảo)
    pub thieu: u32,
}

/// Một số kèm hai dòng so sánh.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct OSo {
    pub ten: String,
    pub don_vi: String,
    /// `None` = kỳ này chưa có số liệu
    pub gia_tri: Option<f64>,
    /// Số ngày kỳ này thiếu số liệu (kỳ đang chạy: tính tới ngày có số gần nhất)
    pub thieu: u32,
    pub ky_truoc: SoSanh,
    pub nam_truoc: SoSanh,
}

/// Một dòng biểu đồ thanh ngang.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Dong {
    /// Ngày hoặc tháng có số
    /// `bat_thuong`: ngày bị báo số bất thường (chỉ kỳ tháng)
    /// `loai`: "Event", "Setup", "No event" (trống = chưa biết, hoặc kỳ quý); `muc`: trung bình tính cho riêng ngày / tháng này
    So { nhan: String, loai: String, gia_tri: f64, muc: Option<f64>, hom_nay: bool, bat_thuong: bool },
    /// Một ngày hoặc một đoạn ngày chưa có số liệu
    Trong { nhan: String },
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BieuDo {
    pub ten: String,
    /// "Tháng 12/2026 · Kw"
    pub pham_vi: String,
    pub don_vi: String,
    pub dong: Vec<Dong>,
    pub trung_binh: Vec<MucKy>,
}

/// Trung bình của một loại ngày trong kỳ đang lọc.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MucKy {
    /// "Event", "Setup", "No event"
    pub ten: String,
    pub ngay: u32,
    pub mot_ngay: f64,
    /// Cho 1 line; `None` = không có ngày nào có số line
    pub mot_line: Option<f64>,
    /// Số ngày có số line
    pub ngay_line: u32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TongQuan {
    /// Đã khai báo ít nhất một nguồn Google Sheet
    pub co_nguon: bool,
    pub o_so: Vec<OSo>,
    pub bieu_do: Vec<BieuDo>,
    /// "Tháng 12/2026"
    pub ky: String,
    /// Số liệu bất thường trong kỳ, ngày mới nhất trước
    pub bat_thuong: Vec<BatThuong>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum KieuBatThuong {
    Cao,
    Thap,
    /// Số line, sự kiện khác Lịch tiệc
    Lech,
}

/// Một dòng của khung "số liệu bất thường".
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BatThuong {
    /// "14/12/2026"
    pub ngay: String,
    /// Trang số liệu (`FileNangLuong::slug`), tháng (`t12`) và năm để mở đúng chỗ
    pub slug: String,
    pub ky: String,
    pub nam: i32,
    /// "Nước thủy cục"
    pub ten: String,
    pub dien: bool,
    pub kieu: KieuBatThuong,
    /// "312 m³, hơn trung bình 162 m³ (108%). Event: 10 line × 15 m³ = 150 m³"
    pub loi: String,
    pub nguoi_nhap: String,
}

/// Điều kiện kiểm tra (Cài đặt › Cài đặt dữ liệu › Năng Lượng).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct KiemCaiDat {
    pub luu: KiemLuu,
    /// Kỳ tính trung bình: "Tháng 12/2026"
    pub ky: String,
    /// Trung bình từng loại ngày: Event, Setup, No event
    pub trung_binh: Vec<TrungBinhLoai>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TrungBinhLoai {
    pub ten: String,
    /// Theo thứ tự `cot::FILES`
    pub file: Vec<MucKy>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct KiemLuu {
    /// Từ ngày này (yyyy-mm-dd) Sự kiện và Số line sảnh tự lấy từ Lịch tiệc
    pub tu_ngay: String,
    /// Đối chiếu chữ, số line gõ tay với Lịch tiệc
    pub doi_su_kien: bool,
    pub doi_line: bool,
    /// Số line được lệch
    pub lech_line: i32,
    /// Theo thứ tự `cot::FILES`
    pub nguong: Vec<Nguong>,
}


/// Thẻ Năng Lượng ở Trang chủ (tháng này).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TheTrangChu {
    pub co_nguon: bool,
    pub nhan: String,
    /// Điện, W Cafe, Nước
    pub so: Vec<OSo>,
}

/// Một ngày của trang số liệu; `so` theo thứ tự cột ở `cot.rs`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Ngay {
    /// "14/12/2026"
    pub ngay: String,
    pub su_kien: String,
    pub nguoi_nhap: String,
    /// Tổng line sảnh của các tiệc trong ngày
    pub line: Option<f64>,
    pub so: Vec<Option<f64>>,
    /// Trung bình tính cho riêng ngày này; `None` = chưa có gì để so
    pub muc: Option<f64>,
    /// Người đang xem sửa được ngày này (`server::han_sua`)
    #[serde(default)]
    pub editable: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SoLieu {
    pub co_nguon: bool,
    /// "Tháng 12/2026"
    pub ky: String,
    /// Mới nhất trên cùng
    pub ngay: Vec<Ngay>,
    /// Trung bình từng loại ngày trong kỳ
    pub trung_binh: Vec<MucKy>,
    /// Nhập, sửa được trong app: có đúng một nguồn loại này đang bật
    pub nhap: bool,
    /// Vì sao chưa nhập được; rỗng khi `nhap`
    pub vi_sao: String,
    /// Hôm nay theo giờ Việt Nam, yyyy-mm-dd
    pub hom_nay: String,
    /// Từ ngày này (yyyy-mm-dd) Sự kiện, Số line sảnh tự lấy từ Lịch tiệc, form không hỏi
    pub tu_lich: String,
    /// Số liệu đã nhập hoặc sửa trong app, chưa lên Sheet
    pub cho: Vec<DongCho>,
    pub thieu: CotThieu,
}

/// Các cột mà mọi file đang bật của một loại đều không có.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct CotThieu {
    /// Người dùng chọn bỏ qua (vị trí trong `FileNangLuong::so`): trang không hiện cột
    pub bo: Vec<usize>,
    /// Khóa ô nhập (`ONhap::khoa`) không có cột để ghi: form không hỏi
    pub o: Vec<String>,
}

/// Một việc đang chờ ghi lên Google Sheet.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct DongCho {
    pub id: String,
    /// "24/12/2026"
    pub ngay: String,
    /// Ngày mới (tự ghi); không thì là sửa (chờ duyệt)
    pub moi: bool,
    pub xung_dot: bool,
    /// Người đang xem bỏ được dòng này
    #[serde(default)]
    pub cua_minh: bool,
    /// "Chỉ số mới: 3.379" hoặc "Chỉ số mới: 3.379 → 3.380"
    pub noi_dung: String,
    pub loi: String,
}

/// Form Thêm ngày / Sửa: giá trị các ô theo khóa `cot::ONhap::khoa`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct NhapNgay {
    /// `FileNangLuong::slug`
    pub loai: String,
    /// yyyy-mm-dd
    pub ngay: String,
    pub sua: bool,
    pub o: BTreeMap<String, String>,
}

/// Số liệu ngày gần nhất trước một ngày.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct NgayTruoc {
    pub ngay: String,
    pub so: Vec<Option<f64>>,
}

/// Trang Tổng quan. `None` = không có quyền.
#[server(prefix = "/api/nangluong")]
pub async fn nangluong_overview(ky: Option<String>, nam: Option<i32>) -> Result<Option<TongQuan>, ServerFnError> {
    crate::nang_luong::server::doc::tong_quan(ky, nam).await
}

/// Thẻ Trang chủ. `None` = không có quyền Tổng quan (không hiện thẻ).
#[server(prefix = "/api/nangluong")]
pub async fn nangluong_home() -> Result<Option<TheTrangChu>, ServerFnError> {
    crate::nang_luong::server::doc::the_trang_chu().await
}

#[server(prefix = "/api/nangluong")]
pub async fn nangluong_dien(ky: Option<String>, nam: Option<i32>) -> Result<Option<SoLieu>, ServerFnError> {
    crate::nang_luong::server::doc::so_lieu(crate::nang_luong::cot::DIEN, ky, nam).await
}

#[server(prefix = "/api/nangluong")]
pub async fn nangluong_nuoc_cap(ky: Option<String>, nam: Option<i32>) -> Result<Option<SoLieu>, ServerFnError> {
    crate::nang_luong::server::doc::so_lieu(crate::nang_luong::cot::NUOC_CAP, ky, nam).await
}

#[server(prefix = "/api/nangluong")]
pub async fn nangluong_w_cafe(ky: Option<String>, nam: Option<i32>) -> Result<Option<SoLieu>, ServerFnError> {
    crate::nang_luong::server::doc::so_lieu(crate::nang_luong::cot::W_CAFE, ky, nam).await
}

#[server(prefix = "/api/nangluong")]
pub async fn nangluong_nuoc_thai(ky: Option<String>, nam: Option<i32>) -> Result<Option<SoLieu>, ServerFnError> {
    crate::nang_luong::server::doc::so_lieu(crate::nang_luong::cot::NUOC_THAI, ky, nam).await
}

/// Xem trước đồng bộ một nguồn Năng Lượng (chỉ ADMIN). Không ghi gì.
#[server(prefix = "/api/nangluong")]
pub async fn preview_energy_sync(source_id: String) -> Result<SyncPreview, ServerFnError> {
    crate::nang_luong::server::dong_bo::bam_tay(source_id, false, false).await
}

/// Đồng bộ thật: đọc lại Sheet, kiểm tra lại từ đầu rồi lưu (chỉ ADMIN). `confirm` = đã xem và đồng ý khi mất nhiều dòng.
#[server(prefix = "/api/nangluong")]
pub async fn commit_energy_sync(source_id: String, #[server(default)] confirm: bool) -> Result<SyncPreview, ServerFnError> {
    crate::nang_luong::server::dong_bo::bam_tay(source_id, true, confirm).await
}

/// Lưu form Thêm ngày / Sửa: ngày mới tự ghi lên Sheet, sửa chờ Admin duyệt.
#[server(prefix = "/api/nangluong")]
pub async fn nangluong_luu(nhap: NhapNgay) -> Result<MutationResult, ServerFnError> {
    crate::nang_luong::server::nhap::bam_luu(nhap).await
}

#[server(prefix = "/api/nangluong")]
pub async fn nangluong_truoc(loai: String, ngay: String) -> Result<Option<NgayTruoc>, ServerFnError> {
    crate::nang_luong::server::nhap::ngay_truoc(loai, ngay).await
}

/// Bỏ một ngày mới chưa ghi được lên Sheet.
#[server(prefix = "/api/nangluong")]
pub async fn nangluong_bo(id: String) -> Result<MutationResult, ServerFnError> {
    crate::nang_luong::server::nhap::bo(id).await
}

/// Điều kiện kiểm tra và trung bình theo loại ngày (chỉ Admin).
#[server(prefix = "/api/nangluong")]
pub async fn nangluong_kiem() -> Result<KiemCaiDat, ServerFnError> {
    crate::nang_luong::server::kiem::xem_cai_dat().await
}

#[server(prefix = "/api/nangluong", input = server_fn::codec::Json)]
pub async fn nangluong_kiem_luu(cai_dat: KiemLuu) -> Result<MutationResult, ServerFnError> {
    crate::nang_luong::server::kiem::bam_luu(cai_dat).await
}
