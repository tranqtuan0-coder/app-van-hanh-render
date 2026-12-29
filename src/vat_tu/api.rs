//! Kiểu dữ liệu và hàm server của Vật tư.

use leptos::prelude::*;
use serde::{Deserialize, Serialize};

use crate::api::equipment::MutationResult;
#[cfg(feature = "ssr")]
pub use crate::vat_tu::{logic::viet_so, server::{bong_bong, doc::danh_sach as tim_vat_tu}};
#[cfg(feature = "ssr")]
use crate::vat_tu::server;

/// (mã lưu, tên hiện)
pub const LOAI: [(&str, &str); 2] = [("VT", "Vật tư"), ("DC", "Thiết bị, dụng cụ")];
/// Như các giá trị trong bảng kiểm kê đang dùng
pub const TINH_TRANG: [&str; 3] = ["Đang lưu kho", "Đang sử dụng", "Hư hỏng"];
/// Cách tính tồn (người dùng 26/12/2026): (mã lưu, tên, giải thích)
pub const CACH: [(&str, &str, &str); 3] = [
    ("KIEM", "Theo kiểm kê", "Số đếm là số thật. Kỳ không đếm thì lấy kỳ có đếm gần nhất."),
    ("SO", "Theo sổ", "Tồn tháng trước + nhập − xuất. Kiểm kê lệch thì chọn số để chốt."),
    ("CHUAN", "Theo số ban đầu", "Giữ số sổ. Kiểm kê thiếu thì app báo cho tới khi tìm đủ."),
];

pub fn ten_cach(ma: &str) -> &'static str {
    CACH.iter().find(|c| c.0 == ma).map_or("", |c| c.1)
}

/// Một dòng của cửa sổ Cách tính tồn: cả loại (`nhom` rỗng) hoặc một nhóm.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DongCach {
    pub loai: String,
    pub nhom: String,
    pub so_vat_tu: i64,
    /// Rỗng = chưa chọn (nhóm theo loại, loại theo mặc định)
    pub cach: String,
    /// Cách đang áp dụng
    pub dung: String,
    pub de_xuat: String,
    pub ly_do: String,
}

pub const MOI_TRANG: usize = 50;

pub fn ten_loai(ma: &str) -> &'static str {
    LOAI.iter().find(|l| l.0 == ma).map_or("", |l| l.1)
}

/// Số còn ở một kho.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ConKho {
    pub kho_id: String,
    pub kho: String,
    pub con: f64,
    /// "13/12/2026"; rỗng = kho này chưa kiểm kê
    pub kiem: String,
    /// Lần đếm gần nhất lệch mà vẫn giữ số sổ: đếm − sổ. 0 = không lệch
    pub lech: f64,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct VatTu {
    pub id: String,
    pub ma: String,
    pub ten: String,
    pub quy_cach: String,
    pub nhom: String,
    pub loai: String,
    pub dvt: String,
    pub toi_thieu: Option<f64>,
    pub ghi_chu: String,
    pub anh: Option<String>,
    /// `None` = chưa kiểm kê lần nào
    pub con: Option<f64>,
    pub kho: Vec<ConKho>,
    /// Cách tính chọn riêng; rỗng = theo nhóm, theo loại
    pub cach: String,
    /// Cách đang áp dụng
    pub cach_dung: String,
    pub ban: i32,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Loc {
    pub tim: String,
    pub loai: String,
    pub nhom: String,
    pub kho: String,
    /// `logic::Muc::ma`, hoặc `lech` = kiểm kê lệch chưa tìm ra
    pub muc: String,
    pub trang: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct TrangVatTu {
    pub dong: Vec<VatTu>,
    pub tong: usize,
    pub trang: usize,
    pub so_trang: usize,
    /// Có vật tư nào trong app chưa (để phân biệt "chưa có" với "không tìm thấy")
    pub tat_ca: usize,
    pub con: ConLoc,
}

/// Bộ lọc có điều kiện (chốt 17/12/2026): mỗi ô chỉ còn giá trị có dữ liệu theo các ô khác đang chọn.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ConLoc {
    pub loai: Vec<String>,
    pub nhom: Vec<String>,
    /// (id, tên)
    pub kho: Vec<(String, String)>,
    pub muc: Vec<String>,
    pub viec: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Kho {
    pub id: String,
    pub ten: String,
    /// Số phiếu đã ghi ở kho này
    pub so_phieu: i64,
}

/// Cho các ô chọn.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct LuaChon {
    pub kho: Vec<Kho>,
    pub nhom: Vec<String>,
    pub dvt: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Phieu {
    pub id: String,
    /// NHAP | XUAT | CHUYEN | KIEM
    pub viec: String,
    pub vat_tu_id: String,
    pub ma: String,
    pub ten: String,
    pub dvt: String,
    pub so_luong: f64,
    pub theo_so: Option<f64>,
    /// Kiểm kê: DEM, SO, THIEU
    pub chot: String,
    pub kho: String,
    pub kho_den: String,
    /// "26/12/2026 09:10"
    pub luc: String,
    pub dung_cho: String,
    pub tinh_trang: String,
    pub ghi_chu: String,
    pub nguoi: String,
    pub anh: Vec<String>,
    #[serde(default)]
    pub kho_id: String,
    #[serde(default)]
    pub kho_den_id: String,
    /// Người đang xem sửa được dòng này (`server::han_sua`)
    #[serde(default)]
    pub editable: bool,
}

pub fn ten_viec(v: &str) -> &'static str {
    match v {
        "NHAP" => "Nhập",
        "XUAT" => "Xuất",
        "CHUYEN" => "Chuyển kho",
        _ => "Kiểm kê",
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct TrangPhieu {
    pub dong: Vec<Phieu>,
    pub tong: i64,
    pub trang: i64,
    pub so_trang: i64,
    pub ky: String,
    pub con: ConLoc,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct LocPhieu {
    pub ky: Option<String>,
    pub nam: Option<i32>,
    /// Rỗng = Nhập, Xuất, Chuyển kho
    pub viec: String,
    pub kho: String,
    pub tim: String,
    pub trang: i64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ChiTiet {
    pub vat_tu: VatTu,
    pub lich_su: Vec<Phieu>,
    /// Tổng số lần nhập, xuất, chuyển, kiểm (lịch sử chỉ gửi 200 dòng gần nhất)
    pub so_phieu: i64,
    pub so_anh: i64,
    /// Người đang xem sửa được thông tin vật tư này
    #[serde(default)]
    pub editable: bool,
}

/// Thêm (`id` rỗng) hoặc sửa một vật tư.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct LuuVatTu {
    pub id: String,
    pub ban: i32,
    /// Trống khi thêm = app tự đặt VT-0001…
    pub ma: String,
    pub ten: String,
    pub quy_cach: String,
    pub nhom: String,
    pub loai: String,
    pub dvt: String,
    pub toi_thieu: String,
    pub ghi_chu: String,
    /// Rỗng = theo nhóm, theo loại
    pub cach: String,
    /// Chỉ khi thêm: số đang có và ở kho nào (ghi thành một lần kiểm kê)
    pub so_dang_co: String,
    pub kho: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct LuuPhieu {
    pub viec: String,
    pub vat_tu: String,
    pub so_luong: String,
    pub kho: String,
    pub kho_den: String,
    pub dung_cho: String,
    pub tinh_trang: String,
    pub ghi_chu: String,
    /// Kiểm kê lệch của vật tư tính theo sổ: DEM hoặc SO
    pub chot: String,
}

/// Lưu xong; `id` để gửi ảnh kèm theo.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct DaLuu {
    pub ok: bool,
    pub message: String,
    pub id: String,
    /// Kiểm kê: số theo sổ ngay trước khi đếm. `ok` sai mà có số này = số đếm lệch, phải chọn số để chốt
    pub theo_so: Option<f64>,
    pub chot: String,
}

/// Một dòng của trang Kiểm kê.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DongKiem {
    pub vat_tu_id: String,
    pub ma: String,
    pub ten: String,
    pub dvt: String,
    pub anh: Option<String>,
    pub cach: String,
    /// Tồn đầu tháng, nhập (cả chuyển đến), xuất (cả chuyển đi) trong tháng ở kho này
    pub truoc: Option<f64>,
    pub nhap: f64,
    pub xuat: f64,
    /// Đã đếm trong tháng: số theo sổ ngay trước khi đếm. Chưa đếm: số theo sổ cuối tháng (tháng này: bây giờ).
    pub theo_so: Option<f64>,
    pub dem: Option<f64>,
    pub chot: String,
    /// Tính theo kiểm kê mà tháng đang xem không đếm: lấy số của kỳ có đếm gần nhất (số, ngày)
    pub lay_ky: Option<(f64, String)>,
    pub tinh_trang: String,
    pub nguoi: String,
    pub luc: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct BangKiem {
    pub kho: String,
    pub dong: Vec<DongKiem>,
    /// Tháng đang xem là tháng này: mới nhập số đếm được
    pub thang_nay: bool,
    /// Các tháng chọn được, mới nhất trước: ("2026-12", "Tháng 12/2026")
    pub cac_thang: Vec<(String, String)>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TongQuan {
    pub so_vat_tu: i64,
    pub het: i64,
    pub sap_het: i64,
    pub chua_kiem: i64,
    /// Kiểm kê lệch chưa tìm ra
    pub lech: i64,
    pub so_xuat: i64,
    pub ky: String,
    pub can_mua: Vec<VatTu>,
    /// (id, tên, đơn vị, số đã xuất trong kỳ)
    pub dung_nhieu: Vec<(String, String, String, f64)>,
}

/// Một mã mà bảng kiểm kê (hoặc app) ghi hai tên khác nhau.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct HaiTen {
    pub ma: String,
    pub ten: Vec<String>,
}

/// Một tab đưa vào Vật tư: loại của vật tư mới, hàng tiêu đề và cột người dùng đã chọn.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TabVao {
    pub link: String,
    pub tab: String,
    pub loai: String,
    pub hang: i32,
    pub ghep: crate::api::ghep_cot::Ghep,
}

/// Đưa dữ liệu từ Google Sheet, Excel: xem trước hoặc đã ghi xong.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct KetQuaDoc {
    pub ok: bool,
    pub message: String,
    pub them: usize,
    pub da_co: usize,
    pub kiem: usize,
    pub nhap: usize,
    pub xuat: usize,
    /// Lượt đã đưa vào lần trước
    pub luot_da_co: usize,
    pub kho: Vec<String>,
    /// (tab, số dòng trên Sheet, lý do không đưa vào)
    pub bo: Vec<(String, usize, String)>,
    pub hai_ten: Vec<HaiTen>,
    pub da_ghi: bool,
}

#[server(prefix = "/api/vattu")]
pub async fn vattu_overview(ky: Option<String>, nam: Option<i32>) -> Result<Option<TongQuan>, ServerFnError> {
    crate::api::auth::require_user().await?;
    server::doc::tong_quan(ky, nam).await.map(Some)
}

/// Thẻ ở Trang chủ: tháng này.
#[server(prefix = "/api/vattu")]
pub async fn vattu_home() -> Result<Option<TongQuan>, ServerFnError> {
    crate::api::auth::require_user().await?;
    server::doc::tong_quan(None, None).await.map(Some)
}

#[server(prefix = "/api/vattu")]
pub async fn vattu_danh_sach(loc: Loc) -> Result<TrangVatTu, ServerFnError> {
    crate::api::auth::require_user().await?;
    server::doc::danh_sach(&loc).await
}

#[server(prefix = "/api/vattu")]
pub async fn vattu_lua_chon() -> Result<LuaChon, ServerFnError> {
    crate::api::auth::require_user().await?;
    server::doc::lua_chon().await
}

#[server(prefix = "/api/vattu")]
pub async fn vattu_chi_tiet(id: String) -> Result<Option<ChiTiet>, ServerFnError> {
    let user = crate::api::auth::require_user().await?;
    let mut c = server::doc::chi_tiet(&id).await?;
    if let Some(c) = &mut c {
        c.editable = server::ghi::duoc_sua_vat_tu(&user, &c.vat_tu.id).await?;
        server::doc::sua_duoc(&user, &mut c.lich_su).await?;
    }
    Ok(c)
}

#[server(prefix = "/api/vattu")]
pub async fn vattu_phieu(loc: LocPhieu) -> Result<TrangPhieu, ServerFnError> {
    let user = crate::api::auth::require_user().await?;
    let mut t = server::doc::phieu(&loc).await?;
    server::doc::sua_duoc(&user, &mut t.dong).await?;
    Ok(t)
}

/// `thang`: "2026-12"; rỗng = tháng này.
#[server(prefix = "/api/vattu")]
pub async fn vattu_kiem_ke(kho: String, thang: String) -> Result<BangKiem, ServerFnError> {
    crate::api::auth::require_user().await?;
    server::doc::kiem_ke(&kho, &thang).await
}

/// Nhập, xuất, chuyển kho.
#[server(prefix = "/api/vattu")]
pub async fn vattu_ghi_phieu(p: LuuPhieu) -> Result<DaLuu, ServerFnError> {
    let user = crate::api::auth::require_user().await?;
    if !matches!(p.viec.as_str(), "NHAP" | "XUAT" | "CHUYEN") {
        return Err(ServerFnError::new("Yêu cầu không hợp lệ."));
    }
    server::ghi::phieu(&user, &p).await
}

#[server(prefix = "/api/vattu")]
pub async fn vattu_ghi_kiem(p: LuuPhieu) -> Result<DaLuu, ServerFnError> {
    let user = crate::api::auth::require_user().await?;
    if p.viec != "KIEM" {
        return Err(ServerFnError::new("Yêu cầu không hợp lệ."));
    }
    server::ghi::phieu(&user, &p).await
}

/// Sửa một lần nhập, xuất, chuyển, kiểm: số lượng, kho, nội dung. Vật tư và việc giữ nguyên.
#[server(prefix = "/api/vattu")]
pub async fn vattu_sua_phieu(id: String, p: LuuPhieu) -> Result<DaLuu, ServerFnError> {
    let user = crate::api::auth::require_user().await?;
    server::ghi::sua_phieu(&user, &id, &p).await
}

/// Thêm, sửa vật tư: `vattu.sua`, hoặc `vattu.them` với vật tư của mình; kiểm trong `ghi::vat_tu`.
#[server(prefix = "/api/vattu")]
pub async fn vattu_luu(v: LuuVatTu) -> Result<DaLuu, ServerFnError> {
    let user = crate::api::auth::require_user().await?;
    server::ghi::vat_tu(&user, &v).await
}

/// Xóa thật, cùng lịch sử và ảnh của vật tư.
#[server(prefix = "/api/vattu")]
pub async fn vattu_xoa(id: String) -> Result<MutationResult, ServerFnError> {
    let user = crate::api::auth::require_editor().await?;
    server::ghi::xoa(&user, &id).await
}

/// Xóa ảnh của vật tư (đặt ảnh mới: `POST /vat-tu/anh`).
#[server(prefix = "/api/vattu")]
pub async fn vattu_xoa_anh(id: String) -> Result<MutationResult, ServerFnError> {
    let user = crate::api::auth::require_user().await?;
    if !server::ghi::duoc_sua_vat_tu(&user, &id).await? {
        return Ok(MutationResult::failure("Bạn không được sửa vật tư này."));
    }
    server::anh::xoa(&user, &id).await
}

/// Xóa thật một lần nhập, xuất, chuyển, kiểm; số còn tự tính lại.
#[server(prefix = "/api/vattu")]
pub async fn vattu_xoa_phieu(id: String) -> Result<MutationResult, ServerFnError> {
    let user = crate::api::auth::require_editor().await?;
    server::ghi::xoa_phieu(&user, &id).await
}

/// `id` rỗng = thêm kho; `ten` rỗng = xóa kho (chỉ khi chưa có phiếu nào).
#[server(prefix = "/api/vattu")]
pub async fn vattu_luu_kho(id: String, ten: String) -> Result<MutationResult, ServerFnError> {
    let user = crate::api::auth::require_editor().await?;
    server::ghi::kho(&user, &id, &ten).await
}

#[server(prefix = "/api/vattu")]
pub async fn vattu_cach_tinh() -> Result<Vec<DongCach>, ServerFnError> {
    crate::api::auth::require_user().await?;
    server::doc::cach_tinh().await
}

/// `nhom` rỗng = cả loại; `cach` rỗng = bỏ chọn riêng.
#[server(prefix = "/api/vattu")]
pub async fn vattu_luu_cach(loai: String, nhom: String, cach: String) -> Result<MutationResult, ServerFnError> {
    let user = crate::api::auth::require_editor().await?;
    server::ghi::cach(&user, &loai, &nhom, &cach).await
}

/// Các tab của những link, file vừa thêm (mỗi dòng một link).
#[server(prefix = "/api/vattu")]
pub async fn vattu_xem_tab(links: String) -> Result<Vec<crate::api::nhieu_bang::TepXem>, ServerFnError> {
    let user = crate::api::auth::require_admin().await?;
    Ok(server::nhap_sheet::xem_tab(&user, &links).await)
}

/// Đọc các tab đã chọn ở mọi file, gộp lại rồi xem trước hoặc ghi (`ghi`).
/// `cung`: các mã hai tên mà Admin xác nhận là cùng một món.
#[server(prefix = "/api/vattu", input = server_fn::codec::Json)]
pub async fn vattu_doc_sheet(chon: Vec<TabVao>, cung: Vec<String>, ghi: bool) -> Result<KetQuaDoc, ServerFnError> {
    let user = crate::api::auth::require_admin().await?;
    server::nhap_sheet::doc(&user, &chon, &cung, ghi).await
}

/// Các tab của những Google Sheet vừa dán, để thêm nguồn đồng bộ. `kiem_ke`: đang thêm ở mục Kiểm kê.
#[server(prefix = "/api/vattu")]
pub async fn vattu_nguon_tab(links: String, kiem_ke: bool) -> Result<Vec<crate::api::nhieu_bang::TepXem>, ServerFnError> {
    let user = crate::api::auth::require_admin().await?;
    server::nhap_sheet::nguon_tab(&user, &links, kiem_ke).await
}

/// Nút "Kiểm tra dữ liệu" của nguồn (chỉ ADMIN).
#[server(prefix = "/api/vattu")]
pub async fn preview_vattu_sync(source_id: String) -> Result<crate::api::sheet_sync::SyncPreview, ServerFnError> {
    server::dong_bo::bam_tay(&source_id, false, false).await
}

/// Đồng bộ thật (chỉ ADMIN), sau khi đã xem kết quả kiểm tra.
#[server(prefix = "/api/vattu")]
pub async fn commit_vattu_sync(source_id: String, #[server(default)] confirm: bool) -> Result<crate::api::sheet_sync::SyncPreview, ServerFnError> {
    server::dong_bo::bam_tay(&source_id, true, confirm).await
}
