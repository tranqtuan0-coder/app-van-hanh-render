//! Hàm máy chủ của thẻ Báo cáo. Quyền theo tên hàm ở `apps.rs` (`baocao.xem`, `baocao.sua`); số của từng thẻ còn kiểm quyền xem thẻ đó.

use leptos::prelude::*;
use serde::{Deserialize, Serialize};

use super::ket_hop::{KetHop, NguonNgoai};
use super::kieu::*;
use crate::api::nhieu_bang::{TabChon, TepXem};

#[cfg(feature = "ssr")]
use super::server::{hong, kho, ngoai, nguon, viec};
#[cfg(feature = "ssr")]
use crate::api::auth::{feature_allowed, require_editor, require_user};

/// Một dòng ở danh sách báo cáo.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TomTat {
    pub id: String,
    pub ten: String,
    pub ky: KyBaoCao,
    pub so_voi: SoVoi,
    /// Chỉ còn slide bìa, để vẽ ảnh nhỏ
    pub bia: NoiDung,
    pub so_slide: usize,
    pub nguoi: String,
    pub luc: String,
    pub so_luc: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DanhSach {
    pub ds: Vec<TomTat>,
    pub sua: bool,
    pub tai: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BaoCao {
    pub id: String,
    pub ban: i32,
    pub noi: NoiDung,
    /// Theo thứ tự slide
    pub kq: Vec<KetQua>,
    pub so_luc: String,
    /// Được xem số của mọi thẻ có trong báo cáo (cần để sửa)
    pub du_quyen: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MauLuu {
    pub id: String,
    pub ten: String,
    pub noi: NoiDung,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BangMauLuu {
    pub id: String,
    pub ten: String,
    pub mau: BangMau,
}

/// Thứ màn tạo báo cáo cần khi mở.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MoDau {
    pub hom_nay: crate::components::ui::day::Day,
    pub mau: Vec<MauLuu>,
    pub bang_mau: Vec<BangMauLuu>,
    /// Báo cáo đang sửa
    pub bao_cao: Option<BaoCao>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BoGoiY {
    pub ten: String,
    pub slide: Vec<Slide>,
}

#[cfg(feature = "ssr")]
fn p() -> &'static sqlx::PgPool {
    crate::server::db::pool()
}

#[cfg(feature = "ssr")]
fn ten_gon(ten: &str, toi_da: usize) -> Result<String, ServerFnError> {
    let t = ten.trim().to_string();
    if t.is_empty() || t.chars().count() > toi_da {
        return Err(ServerFnError::new(format!("Tên từ 1 đến {toi_da} ký tự.")));
    }
    Ok(t)
}

#[server(prefix = "/api/baocao")]
pub async fn baocao_ds() -> Result<DanhSach, ServerFnError> {
    let u = require_user().await?;
    Ok(DanhSach {
        ds: kho::ds(p()).await.map_err(hong)?,
        sua: u.role.can_edit() && feature_allowed(&u, "baocao.sua").await?,
        tai: feature_allowed(&u, "baocao.tai").await?,
    })
}

/// `None` = báo cáo đã bị xóa.
#[server(prefix = "/api/baocao")]
pub async fn baocao_mo(id: String) -> Result<Option<BaoCao>, ServerFnError> {
    viec::mo(&require_user().await?, &id).await
}

/// `id` rỗng = tạo mới.
#[server(prefix = "/api/baocao")]
pub async fn baocao_mo_dau(id: String) -> Result<MoDau, ServerFnError> {
    let u = require_editor().await?;
    let (bao_cao, mau, bang_mau) = tokio::join!(async { if id.is_empty() { Ok(None) } else { viec::mo(&u, &id).await } }, kho::mau(p()), kho::bang_mau(p()));
    let bao_cao = bao_cao?;
    if !id.is_empty() {
        let Some(b) = &bao_cao else { return Err(ServerFnError::new("Báo cáo này đã bị xóa.")) };
        if !b.du_quyen {
            return Err(ServerFnError::new("Báo cáo có số liệu từ thẻ bạn chưa có quyền xem nên không sửa được."));
        }
    }
    Ok(MoDau { hom_nay: crate::server::auto_plan::today_vn().into(), mau: mau.map_err(hong)?, bang_mau: bang_mau.map_err(hong)?, bao_cao })
}

#[cfg(feature = "ssr")]
fn ky_dung(ky: KyBaoCao) -> Result<KyBaoCao, ServerFnError> {
    if ky.hop_le() { Ok(ky) } else { Err(ServerFnError::new("Kỳ báo cáo không hợp lệ.")) }
}

/// Các nguồn trong app chọn được và nguồn ngoài, phần ghép, phần so sánh của báo cáo đang soạn, kèm số dòng của kỳ.
#[server(prefix = "/api/baocao", input = server_fn::codec::Json)]
pub async fn baocao_nguon(ky: KyBaoCao, ket_hop: KetHop) -> Result<Vec<BoSo>, ServerFnError> {
    let u = require_editor().await?;
    ket_hop.kiem().map_err(ServerFnError::new)?;
    nguon::cac_bo(&u, ky_dung(ky)?, &ket_hop).await
}

/// Các tab của Google Sheet vừa dán link, file Excel, CSV vừa chọn.
#[server(prefix = "/api/baocao", input = server_fn::codec::Json)]
pub async fn baocao_xem_tab(links: String) -> Result<Vec<TepXem>, ServerFnError> {
    let u = require_editor().await?;
    Ok(ngoai::cac_tab(p(), &u, &links).await)
}

/// Đưa một tab vào báo cáo đang soạn.
#[server(prefix = "/api/baocao", input = server_fn::codec::Json)]
pub async fn baocao_them_ngoai(tab: TabChon) -> Result<NguonNgoai, ServerFnError> {
    let u = require_editor().await?;
    ngoai::them(p(), &u, &tab).await.map_err(ServerFnError::new)
}

#[server(prefix = "/api/baocao", input = server_fn::codec::Json)]
pub async fn baocao_goi_y(ky: KyBaoCao, so_voi: SoVoi, nguon: Vec<String>, ket_hop: KetHop) -> Result<Vec<BoGoiY>, ServerFnError> {
    let u = require_editor().await?;
    ket_hop.kiem().map_err(ServerFnError::new)?;
    Ok(self::nguon::goi_y(&u, ky_dung(ky)?, so_voi, &nguon, &ket_hop).await?.into_iter().map(|(ten, slide)| BoGoiY { ten, slide }).collect())
}

/// Số của các slide gửi lên (đang soạn, chưa lưu).
#[server(prefix = "/api/baocao", input = server_fn::codec::Json)]
pub async fn baocao_tinh(noi: NoiDung) -> Result<Vec<KetQua>, ServerFnError> {
    let u = require_editor().await?;
    noi.kiem().map_err(ServerFnError::new)?;
    nguon::tinh(&u, &noi, false).await
}

/// Trả mã báo cáo. `id` rỗng = tạo mới; `ban` = bản đang sửa.
#[server(prefix = "/api/baocao", input = server_fn::codec::Json)]
pub async fn baocao_luu(id: String, ban: i32, noi: NoiDung) -> Result<String, ServerFnError> {
    let u = require_editor().await?;
    viec::luu(&u, (!id.is_empty()).then_some((id.as_str(), ban)), noi).await
}

#[server(prefix = "/api/baocao")]
pub async fn baocao_cap_nhat(id: String) -> Result<BaoCao, ServerFnError> {
    viec::cap_nhat(&require_editor().await?, &id).await
}

/// Tạo báo cáo kỳ khác từ báo cáo có sẵn; trả mã báo cáo mới.
#[server(prefix = "/api/baocao", input = server_fn::codec::Json)]
pub async fn baocao_ky_moi(id: String, ky: KyBaoCao, so_voi: SoVoi) -> Result<String, ServerFnError> {
    let u = require_editor().await?;
    let nay: crate::components::ui::day::Day = crate::server::auto_plan::today_vn().into();
    if ky_dung(ky)?.chua_bat_dau(nay.year, nay.month) {
        return Err(ServerFnError::new(format!("{} chưa bắt đầu.", ky.ten())));
    }
    viec::ky_moi(&u, &id, ky, so_voi).await
}

#[server(prefix = "/api/baocao", input = server_fn::codec::Json)]
pub async fn baocao_xoa(id: Vec<String>) -> Result<usize, ServerFnError> {
    let u = require_editor().await?;
    let id = id.iter().map(|i| viec::ma(i)).collect::<Result<Vec<_>, _>>()?;
    kho::xoa(p(), u.id, &id).await.map_err(hong)
}

#[server(prefix = "/api/baocao", input = server_fn::codec::Json)]
pub async fn baocao_luu_mau(ten: String, noi: NoiDung) -> Result<Vec<MauLuu>, ServerFnError> {
    let u = require_editor().await?;
    // Ảnh của phiếu, việc lấy từ thẻ thuộc kỳ này, không đi theo mẫu
    let mut noi = noi;
    noi.slide.retain(|s| s.hien != Hien::TruocSau || s.bo != BO_PHIEU);
    noi.slide.iter_mut().for_each(|s| s.viec.retain(|v| v.bo.is_empty()));
    noi.kiem().map_err(ServerFnError::new)?;
    kho::luu_mau(p(), u.id, &ten_gon(&ten, 80)?, &noi).await.map_err(hong)?;
    kho::mau(p()).await.map_err(hong)
}

/// Việc của kỳ tiếp lấy từ một thẻ.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct NhomViec {
    pub ten: String,
    pub viec: Vec<ViecKH>,
    /// Có chữ = chưa đọc được
    pub loi: String,
}

#[server(prefix = "/api/baocao", input = server_fn::codec::Json)]
pub async fn baocao_ke_hoach(ky: KyBaoCao) -> Result<Vec<NhomViec>, ServerFnError> {
    let u = require_editor().await?;
    Ok(super::server::ke_hoach::cac_nhom(&u, ky_dung(ky)?, None).await)
}

/// Phiếu sửa chữa báo trong kỳ có ảnh, để đưa vào slide trước / sau.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PhieuAnh {
    pub ma: String,
    pub ten: String,
    pub vi_tri: String,
    pub mo_ta: String,
    pub bao: String,
    /// Ngày đóng phiếu; rỗng = chưa đóng
    pub xong: String,
    /// Id ảnh ở thẻ Sửa chữa: lúc báo, lúc xong
    pub truoc: Vec<String>,
    pub sau: Vec<String>,
}

#[server(prefix = "/api/baocao", input = server_fn::codec::Json)]
pub async fn baocao_phieu_anh(ky: KyBaoCao) -> Result<Vec<PhieuAnh>, ServerFnError> {
    let u = require_editor().await?;
    super::server::anh::phieu(&u, ky_dung(ky)?).await
}

/// Chép ảnh của phiếu vào báo cáo, trả về đúng thứ tự.
#[server(prefix = "/api/baocao", input = server_fn::codec::Json)]
pub async fn baocao_lay_anh(id: Vec<String>) -> Result<Vec<AnhChen>, ServerFnError> {
    let u = require_editor().await?;
    super::server::anh::lay(p(), &u, &id).await
}

#[server(prefix = "/api/baocao")]
pub async fn baocao_xoa_mau(id: String) -> Result<Vec<MauLuu>, ServerFnError> {
    require_editor().await?;
    kho::xoa_mau(p(), viec::ma(&id)?).await.map_err(hong)?;
    kho::mau(p()).await.map_err(hong)
}

#[server(prefix = "/api/baocao", input = server_fn::codec::Json)]
pub async fn baocao_luu_bang_mau(ten: String, mau: BangMau) -> Result<Vec<BangMauLuu>, ServerFnError> {
    let u = require_editor().await?;
    if !mau.hop_le() {
        return Err(ServerFnError::new("Màu không hợp lệ."));
    }
    kho::luu_bang_mau(p(), u.id, &ten_gon(&ten, 40)?, &mau).await.map_err(hong)?;
    kho::bang_mau(p()).await.map_err(hong)
}

#[server(prefix = "/api/baocao")]
pub async fn baocao_xoa_bang_mau(id: String) -> Result<Vec<BangMauLuu>, ServerFnError> {
    require_editor().await?;
    kho::xoa_bang_mau(p(), viec::ma(&id)?).await.map_err(hong)?;
    kho::bang_mau(p()).await.map_err(hong)
}
