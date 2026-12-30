//! Hàm máy chủ của Tool hỗ trợ (`/api/tool/…`). Công tắc và quyền ở `apps.rs` (`tool.dlc`, `tool.dlc_sync`) do lớp `guard` chặn.

use leptos::prelude::*;

use crate::api::du_lieu_chung::{DanhSach, LocLan, LocSoSanh, MucInput, MucLichSu, SoSanh, ThayDoi, TraVe, TrangLan, TrangTrung};
use crate::api::equipment::MutationResult;
use crate::api::sheet_sync::SyncPreview;

#[cfg(feature = "ssr")]
use crate::server::{db::pool, du_lieu_chung as dlc};

#[cfg(feature = "ssr")]
fn loi_db(e: sqlx::Error) -> ServerFnError {
    leptos::logging::error!("tool hỗ trợ: {e}");
    ServerFnError::new("Không đọc được dữ liệu. Thử lại sau.")
}

/// Các danh sách dùng chung và nguồn của từng danh sách.
#[server(prefix = "/api/tool")]
pub async fn tool_dlc_danh_sach() -> Result<Vec<DanhSach>, ServerFnError> {
    crate::api::auth::require_user().await?;
    dlc::danh_sach::tat_ca(pool()).await.map_err(loi_db)
}

/// So hai nguồn của một danh sách. `None` = không có danh sách hoặc nguồn này.
#[server(prefix = "/api/tool")]
pub async fn tool_dlc_so_sanh(loc: LocSoSanh) -> Result<Option<SoSanh>, ServerFnError> {
    crate::api::auth::require_user().await?;
    dlc::so_sanh::trang(pool(), &loc, crate::api::du_lieu_chung::MOI_TRANG).await.map_err(loi_db)
}

/// Các lần có thay đổi, mới nhất trước.
#[server(prefix = "/api/tool")]
pub async fn tool_dlc_lich_su(loc: LocLan) -> Result<TrangLan, ServerFnError> {
    crate::api::auth::require_user().await?;
    dlc::lich_su::cac_lan(pool(), &loc).await.map_err(loi_db)
}

/// Các mục đổi trong một lần (tối đa `lich_su::XEM_TOI_DA`).
#[server(prefix = "/api/tool")]
pub async fn tool_dlc_mot_lan(id: String) -> Result<Vec<ThayDoi>, ServerFnError> {
    crate::api::auth::require_user().await?;
    dlc::lich_su::mot_lan(pool(), &id).await.map_err(loi_db)
}

/// Lịch sử của mục có ID Hạng mục `ma` trong danh sách `ds`.
#[server(prefix = "/api/tool")]
pub async fn tool_dlc_mot_muc(ds: String, ma: String) -> Result<Vec<MucLichSu>, ServerFnError> {
    crate::api::auth::require_user().await?;
    dlc::lich_su::mot_muc(pool(), &ds, &ma).await.map_err(loi_db)
}

/// Các mã có ở từ hai nguồn trở lên của danh sách `ds`.
#[server(prefix = "/api/tool")]
pub async fn tool_dlc_trung(ds: String, trang: i64) -> Result<Option<TrangTrung>, ServerFnError> {
    crate::api::auth::require_user().await?;
    dlc::muc::trung(pool(), &ds, trang).await.map_err(loi_db)
}

/// "Đồng bộ theo bản này": chép nội dung của mục sang mục cùng mã ở các nguồn Hai chiều khác.
#[server(prefix = "/api/tool")]
pub async fn tool_dlc_theo_ban_nay(id: String) -> Result<MutationResult, ServerFnError> {
    let me = crate::api::auth::require_editor().await?;
    crate::api::du_lieu_chung::chay_het(async move { dlc::sua::theo_ban_nay(pool(), me.id, &id).await }).await
}

/// Sửa một mục mã trùng.
#[server(prefix = "/api/tool")]
pub async fn tool_dlc_sua_muc(muc: MucInput) -> Result<MutationResult, ServerFnError> {
    let me = crate::api::auth::require_editor().await?;
    crate::api::du_lieu_chung::chay_het(async move { dlc::sua::luu(pool(), me.id, &muc).await }).await
}

/// Xóa một mục mã trùng: chờ duyệt ở "Chờ duyệt ghi Sheet".
#[server(prefix = "/api/tool")]
pub async fn tool_dlc_xoa_muc(id: String) -> Result<MutationResult, ServerFnError> {
    let me = crate::api::auth::require_editor().await?;
    crate::api::du_lieu_chung::chay_het(async move { dlc::sua::xoa(pool(), me.id, &id).await }).await
}

/// "Khôi phục bản này" của một mục.
#[server(prefix = "/api/tool")]
pub async fn tool_dlc_khoi_phuc(khoa: String) -> Result<MutationResult, ServerFnError> {
    let me = crate::api::auth::require_editor().await?;
    crate::api::du_lieu_chung::chay_het(async move { dlc::sua::khoi_phuc(pool(), me.id, &khoa).await }).await
}

/// "Trả về trước lần này": `luu` = false chỉ đếm.
#[server(prefix = "/api/tool")]
pub async fn tool_dlc_tra_ve(lan: String, luu: bool) -> Result<TraVe, ServerFnError> {
    let me = crate::api::auth::require_editor().await?;
    crate::api::du_lieu_chung::chay_het(async move { dlc::sua::tra_ve(pool(), me.id, &lan, luu).await }).await
}

/// "Đồng bộ lại" một nguồn: `luu` = false chỉ xem trước. `xac_nhan` = đã đồng ý khi mất nhiều mục.
#[server(prefix = "/api/tool")]
pub async fn tool_dlc_dong_bo(nguon: String, luu: bool, xac_nhan: bool) -> Result<SyncPreview, ServerFnError> {
    let me = crate::api::auth::require_editor().await?;
    dlc::dong_bo::bam_tay(pool(), me.id, &nguon, luu, xac_nhan).await.map_err(loi_db)
}

// ---- Chuyển đổi dữ liệu. Mỗi người chỉ mở được bản nháp của mình (kiểm trong `phien::mo`). ----

#[cfg(feature = "ssr")]
use crate::server::chuyen_doi as cd;
#[cfg(feature = "ssr")]
use crate::server::nhieu_bang as nb;
use crate::api::nhieu_bang::TepXem;
use super::kieu::{BangDb, KeXem, KetQua, KhopXem, Lenh, LocLichSu, LocSo, MotLan, Phien, SoXem, TrangLichSu};

/// Bản nháp đang làm của người gọi. `moi` = bỏ bản đang làm, bắt đầu lại.
#[server(prefix = "/api/tool")]
pub async fn tool_cd_mo(moi: bool) -> Result<Phien, ServerFnError> {
    let me = crate::api::auth::require_user().await?;
    if me.xem_thu {
        return cd::phien::xem(pool(), me.id).await.map_err(loi_db);
    }
    cd::phien::dang_lam(pool(), me.id, moi).await.map_err(loi_db)
}

/// Các tab của những link, file vừa thêm (mỗi dòng một link). Nhận mọi bảng có tiêu đề.
#[server(prefix = "/api/tool")]
pub async fn tool_cd_xem_tab(links: String) -> Result<Vec<TepXem>, ServerFnError> {
    let me = crate::api::auth::require_user().await?;
    Ok(nb::xem(pool(), cd::nguon::KHOA, me.id, &links, |_, t, l| nb::nhan_chung(t, l)).await)
}

/// Thêm các tab đã chọn thành một nguồn. Nhiều tab thì nối dòng thành một bảng chỉ đọc.
#[server(prefix = "/api/tool", input = server_fn::codec::Json)]
pub async fn tool_cd_them_tab(phien: String, chon: Vec<(String, String)>) -> Result<KetQua, ServerFnError> {
    let me = crate::api::auth::require_user().await?;
    Ok(match cd::nguon::doc_nhieu(pool(), me.id, &chon).await {
        Ok(n) => cd::phien::them_nguon(pool(), me.id, &phien, n).await.map_err(loi_db)?,
        Err(m) => KetQua::loi(m),
    })
}

/// Email của khóa Google mà tool đang dùng, để người dùng chia sẻ Sheet cho đúng tài khoản. `None` = chưa có khóa.
#[server(prefix = "/api/tool")]
pub async fn tool_cd_email() -> Result<Option<String>, ServerFnError> {
    crate::api::auth::require_user().await?;
    Ok(crate::server::sheets::service_account_email(cd::nguon::KHOA))
}

/// Các bảng trên Database người gọi đọc được.
#[server(prefix = "/api/tool")]
pub async fn tool_cd_cac_bang() -> Result<Vec<BangDb>, ServerFnError> {
    let me = crate::api::auth::require_user().await?;
    let quyen = crate::api::auth::allowed_features(&me).await.map_err(loi_db)?;
    cd::nguon::cac_bang(pool(), &quyen).await.map_err(loi_db)
}

#[server(prefix = "/api/tool")]
pub async fn tool_cd_them_bang(phien: String, ma: String) -> Result<KetQua, ServerFnError> {
    let me = crate::api::auth::require_user().await?;
    let quyen = crate::api::auth::allowed_features(&me).await.map_err(loi_db)?;
    Ok(match cd::nguon::doc_db(pool(), &ma, &me, &quyen).await {
        Ok(n) => cd::phien::them_nguon(pool(), me.id, &phien, n).await.map_err(loi_db)?,
        Err(m) => KetQua::loi(m),
    })
}

/// Sửa bản nháp. Chưa đụng tới nguồn nào.
#[server(prefix = "/api/tool", input = server_fn::codec::Json)]
pub async fn tool_cd_lam(phien: String, lenh: Lenh) -> Result<KetQua, ServerFnError> {
    let me = crate::api::auth::require_user().await?;
    cd::phien::lam(pool(), me.id, &phien, lenh).await.map_err(loi_db)
}

#[server(prefix = "/api/tool")]
pub async fn tool_cd_khop(phien: String, phu: String) -> Result<Option<KhopXem>, ServerFnError> {
    let me = crate::api::auth::require_user().await?;
    cd::phien::khop(pool(), me.id, &phien, phu).await.map_err(loi_db)
}

#[server(prefix = "/api/tool")]
pub async fn tool_cd_so(loc: LocSo) -> Result<Option<SoXem>, ServerFnError> {
    let me = crate::api::auth::require_user().await?;
    cd::phien::so(pool(), me.id, loc).await.map_err(loi_db)
}

#[server(prefix = "/api/tool")]
pub async fn tool_cd_ke(phien: String, chi_doi: bool, trang: usize) -> Result<Option<KeXem>, ServerFnError> {
    let me = crate::api::auth::require_user().await?;
    cd::phien::ke(pool(), me.id, &phien, chi_doi, trang).await.map_err(loi_db)
}

/// Chạy bản nháp đúng như mẫu đã xem (`phien_ban`). Ghi vào bảng cần thêm quyền `tool.cd_ghi`.
#[server(prefix = "/api/tool")]
pub async fn tool_cd_chay(phien: String, phien_ban: i32) -> Result<KetQua, ServerFnError> {
    let me = crate::api::auth::require_user().await?;
    let ghi = crate::api::auth::feature_allowed(&me, "tool.cd_ghi").await?;
    cd::chay::chay(pool(), &me, &phien, phien_ban, ghi).await.map_err(loi_db)
}

/// Admin thấy mọi lần, người khác chỉ thấy lần của mình.
#[server(prefix = "/api/tool")]
pub async fn tool_cd_lich_su(loc: LocLichSu) -> Result<TrangLichSu, ServerFnError> {
    let me = crate::api::auth::require_user().await?;
    cd::lich_su::cac_lan(pool(), &me, &loc, cd::lich_su::MAC_DINH).await.map_err(loi_db)
}

#[server(prefix = "/api/tool")]
pub async fn tool_cd_mot_lan(id: String, trang: usize) -> Result<Option<MotLan>, ServerFnError> {
    let me = crate::api::auth::require_user().await?;
    cd::lich_su::mot_lan(pool(), &me, &id, trang, cd::lich_su::MAC_DINH).await.map_err(loi_db)
}

#[server(prefix = "/api/tool")]
pub async fn tool_cd_tra_lai(id: String) -> Result<KetQua, ServerFnError> {
    let me = crate::api::auth::require_editor().await?;
    cd::chay::tra_lai(pool(), &me, &id).await.map_err(loi_db)
}

/// Admin cho phép hoặc thôi cho phép ghi vào một bảng tự tạo.
#[server(prefix = "/api/tool")]
pub async fn tool_cd_cho_ghi(ma: String, co: bool) -> Result<(), ServerFnError> {
    crate::api::auth::require_admin().await?;
    cd::nguon::dat_cho_ghi(pool(), &ma, co).await.map_err(loi_db)
}

// ---- Tạo mã QR code. Quyền: `tool.qr` xem, in, tải; `tool.qr_sua` tạo, sửa, xóa mẫu. ----

#[cfg(feature = "ssr")]
use crate::server::ma_qr as qr;
use super::kieu_qr::{BanMau, CauHinh, KiemMau, KiemNguon, LanIn, LanQuet, LocMa, LocQr, MauChiTiet, MauDong, NguonQr, TrangLs, TrangMa, XemIn, YeuCauIn};

/// Địa chỉ app ghi vào mã, lấy từ yêu cầu của người đang dùng.
#[cfg(feature = "ssr")]
async fn dia_chi_app() -> Result<String, ServerFnError> {
    let h: axum::http::HeaderMap = leptos_axum::extract().await?;
    qr::tai::dia_chi(&h).ok_or_else(|| ServerFnError::new("Yêu cầu không hợp lệ."))
}

#[server(prefix = "/api/tool")]
pub async fn tool_qr_mau() -> Result<Vec<MauDong>, ServerFnError> {
    crate::api::auth::require_user().await?;
    qr::mau::cac_mau(pool()).await.map_err(loi_db)
}

/// Cài đặt của một mẫu; `ban` = một bản cũ.
#[server(prefix = "/api/tool")]
pub async fn tool_qr_mot(id: String, ban: Option<i32>) -> Result<Option<MauChiTiet>, ServerFnError> {
    crate::api::auth::require_user().await?;
    qr::mau::mot(pool(), &id, ban).await.map_err(loi_db)
}

/// Các bảng người gọi đọc được, và email phải chia sẻ Google Sheet.
#[server(prefix = "/api/tool")]
pub async fn tool_qr_bang() -> Result<(Vec<BangDb>, Option<String>), ServerFnError> {
    let me = crate::api::auth::require_editor().await?;
    let quyen = crate::api::auth::allowed_features(&me).await.map_err(loi_db)?;
    let bang = cd::nguon::cac_bang(pool(), &quyen).await.map_err(loi_db)?;
    Ok((bang, crate::server::sheets::service_account_email(cd::nguon::KHOA)))
}

/// Các tab của những link, file vừa thêm.
#[server(prefix = "/api/tool")]
pub async fn tool_qr_xem_tab(links: String) -> Result<Vec<TepXem>, ServerFnError> {
    let me = crate::api::auth::require_editor().await?;
    Ok(nb::xem(pool(), cd::nguon::KHOA, me.id, &links, |_, t, l| nb::nhan_chung(t, l)).await)
}

/// Đưa các tab đã chọn của file Excel, CSV vào app thành một bảng. `ma` = mã bảng. `danh_so`: app thêm cột mã đánh số.
#[server(prefix = "/api/tool", input = server_fn::codec::Json)]
pub async fn tool_qr_tu_file(chon: Vec<(String, String)>, danh_so: bool) -> Result<KetQua, ServerFnError> {
    let me = crate::api::auth::require_editor().await?;
    match cd::nguon::doc_nhieu(pool(), me.id, &chon).await {
        Ok(n) => qr::tep::tao_bang(pool(), &me, &n, danh_so).await.map_err(loi_db),
        Err(m) => Ok(KetQua::loi(m)),
    }
}

#[server(prefix = "/api/tool")]
pub async fn tool_qr_nguon(nguon: NguonQr) -> Result<KiemNguon, ServerFnError> {
    let me = crate::api::auth::require_editor().await?;
    let quyen = crate::api::auth::allowed_features(&me).await.map_err(loi_db)?;
    Ok(qr::mau::kiem_nguon(pool(), &me, &quyen, &nguon).await)
}

/// Kiểm tra trước khi lưu, kèm tem mẫu. Chưa lưu gì.
#[server(prefix = "/api/tool", input = server_fn::codec::Json)]
pub async fn tool_qr_kiem(id: String, ten: String, cau_hinh: CauHinh) -> Result<KiemMau, ServerFnError> {
    let me = crate::api::auth::require_editor().await?;
    let quyen = crate::api::auth::allowed_features(&me).await.map_err(loi_db)?;
    Ok(qr::mau::kiem_mau(pool(), &me, &quyen, &id, &ten, &cau_hinh, &dia_chi_app().await?).await.map_err(loi_db)?.kq)
}

/// Kiểm lại rồi lưu thành một bản mới. `tu_ban` = bản cũ được khôi phục hoặc sao chép.
#[server(prefix = "/api/tool", input = server_fn::codec::Json)]
pub async fn tool_qr_luu(id: String, ten: String, cau_hinh: CauHinh, tu_ban: String) -> Result<KetQua, ServerFnError> {
    let me = crate::api::auth::require_editor().await?;
    let quyen = crate::api::auth::allowed_features(&me).await.map_err(loi_db)?;
    let k = qr::mau::kiem_mau(pool(), &me, &quyen, &id, &ten, &cau_hinh, &dia_chi_app().await?).await.map_err(loi_db)?;
    qr::mau::luu(pool(), &me, &id, &ten, k, &tu_ban).await.map_err(loi_db)
}

#[server(prefix = "/api/tool")]
pub async fn tool_qr_xoa(id: String) -> Result<KetQua, ServerFnError> {
    let me = crate::api::auth::require_editor().await?;
    qr::mau::xoa(pool(), &me, &id).await.map_err(loi_db)
}

/// Tắt mã hoặc bật dùng lại; `ma` rỗng = cả mẫu.
#[server(prefix = "/api/tool", input = server_fn::codec::Json)]
pub async fn tool_qr_bat_tat(mau: String, ma: Vec<String>, tat: bool) -> Result<KetQua, ServerFnError> {
    let me = crate::api::auth::require_editor().await?;
    qr::bat_tat::dat(pool(), &me, &mau, &ma, tat).await.map_err(loi_db)
}

/// Đọc lại nguồn để cập nhật danh sách mã.
#[server(prefix = "/api/tool")]
pub async fn tool_qr_doc_lai(id: String) -> Result<KetQua, ServerFnError> {
    let me = crate::api::auth::require_editor().await?;
    let quyen = crate::api::auth::allowed_features(&me).await.map_err(loi_db)?;
    qr::mau::doc_lai(pool(), &me, &quyen, &id, &dia_chi_app().await?).await.map_err(loi_db)
}

#[server(prefix = "/api/tool")]
pub async fn tool_qr_ma(loc: LocMa) -> Result<Option<TrangMa>, ServerFnError> {
    crate::api::auth::require_user().await?;
    qr::mau::trang_ma(pool(), &loc).await.map_err(loi_db)
}

/// Mọi mã theo bộ lọc, để chọn hết.
#[server(prefix = "/api/tool")]
pub async fn tool_qr_ma_het(loc: LocMa) -> Result<Vec<String>, ServerFnError> {
    crate::api::auth::require_user().await?;
    qr::mau::het_ma(pool(), &loc).await.map_err(loi_db)
}

/// Đọc lại từng mã và trang xem trước. Chưa in, chưa tải.
#[server(prefix = "/api/tool", input = server_fn::codec::Json)]
pub async fn tool_qr_xem(yeu_cau: YeuCauIn) -> Result<XemIn, ServerFnError> {
    crate::api::auth::require_user().await?;
    qr::tai::xem(pool(), &yeu_cau, &dia_chi_app().await?).await.map_err(loi_db)
}

#[server(prefix = "/api/tool")]
pub async fn tool_qr_ls_ban(loc: LocQr) -> Result<TrangLs<BanMau>, ServerFnError> {
    crate::api::auth::require_user().await?;
    qr::lich_su::cac_ban(pool(), &loc).await.map_err(loi_db)
}

#[server(prefix = "/api/tool")]
pub async fn tool_qr_ls_quet(loc: LocQr) -> Result<TrangLs<LanQuet>, ServerFnError> {
    crate::api::auth::require_user().await?;
    qr::lich_su::cac_quet(pool(), &loc).await.map_err(loi_db)
}

#[server(prefix = "/api/tool")]
pub async fn tool_qr_ls_tat(loc: LocQr) -> Result<TrangLs<LanQuet>, ServerFnError> {
    crate::api::auth::require_user().await?;
    qr::lich_su::cac_tat(pool(), &loc).await.map_err(loi_db)
}

#[server(prefix = "/api/tool")]
pub async fn tool_qr_ls_in(loc: LocQr) -> Result<TrangLs<LanIn>, ServerFnError> {
    crate::api::auth::require_user().await?;
    qr::lich_su::cac_in(pool(), &loc).await.map_err(loi_db)
}

// Form tự tạo của mẫu QR

use super::kieu_form::{Noi, BanForm, CauHinhForm, FormChiTiet, FormDong, KiemForm, LocGui, TrangGui};

#[server(prefix = "/api/tool")]
pub async fn tool_qrf_cac(mau: String) -> Result<Vec<FormDong>, ServerFnError> {
    crate::api::auth::require_user().await?;
    qr::form::cac_form(pool(), &mau).await.map_err(loi_db)
}

/// Cài đặt của một form; `ban` = một bản cũ.
#[server(prefix = "/api/tool")]
pub async fn tool_qrf_mot(id: String, ban: Option<i32>) -> Result<Option<FormChiTiet>, ServerFnError> {
    crate::api::auth::require_user().await?;
    qr::form::mot(pool(), &id, ban).await.map_err(loi_db)
}

/// Các cột đang có ở nơi lưu ngoài app, để ghép với ô của form.
#[server(prefix = "/api/tool", input = server_fn::codec::Json)]
pub async fn tool_qrf_noi_luu(noi: Noi, nguon: NguonQr) -> Result<KiemNguon, ServerFnError> {
    crate::api::auth::require_editor().await?;
    qr::form_ghi::doc_noi(pool(), noi, &nguon, &[]).await.map_err(loi_db)
}

/// Ghi ngay các dòng đang giữ ra nơi lưu.
#[server(prefix = "/api/tool")]
pub async fn tool_qrf_thu_lai(id: String) -> Result<KetQua, ServerFnError> {
    crate::api::auth::require_editor().await?;
    qr::form_ghi::thu_lai(pool(), &id).await.map_err(loi_db)
}

/// Kiểm tra trước khi lưu, kèm form xem trước. Chưa lưu gì.
#[server(prefix = "/api/tool", input = server_fn::codec::Json)]
pub async fn tool_qrf_kiem(mau: String, id: String, ten: String, cau_hinh: CauHinhForm) -> Result<KiemForm, ServerFnError> {
    let me = crate::api::auth::require_editor().await?;
    let quyen = crate::api::auth::allowed_features(&me).await.map_err(loi_db)?;
    Ok(qr::form::kiem(pool(), &me, &quyen, &mau, &id, &ten, &cau_hinh).await.map_err(loi_db)?.kq)
}

#[server(prefix = "/api/tool", input = server_fn::codec::Json)]
pub async fn tool_qrf_luu(mau: String, id: String, ten: String, cau_hinh: CauHinhForm, tu_ban: String, dang_nhap: Option<bool>) -> Result<KetQua, ServerFnError> {
    let me = crate::api::auth::require_editor().await?;
    let quyen = crate::api::auth::allowed_features(&me).await.map_err(loi_db)?;
    let k = qr::form::kiem(pool(), &me, &quyen, &mau, &id, &ten, &cau_hinh).await.map_err(loi_db)?;
    qr::form::luu(pool(), &me, &id, &ten, k, &tu_ban, dang_nhap).await.map_err(loi_db)
}

#[server(prefix = "/api/tool")]
pub async fn tool_qrf_xoa(id: String) -> Result<KetQua, ServerFnError> {
    let me = crate::api::auth::require_editor().await?;
    qr::form::xoa(pool(), &me, &id).await.map_err(loi_db)
}

#[server(prefix = "/api/tool")]
pub async fn tool_qrf_ls(loc: LocQr) -> Result<TrangLs<BanForm>, ServerFnError> {
    crate::api::auth::require_user().await?;
    qr::lich_su::cac_ban_form(pool(), &loc).await.map_err(loi_db)
}

/// Dữ liệu người quét đã gửi qua một form.
#[server(prefix = "/api/tool")]
pub async fn tool_qrf_da_gui(loc: LocGui) -> Result<Option<TrangGui>, ServerFnError> {
    crate::api::auth::require_user().await?;
    qr::form_gui::trang(pool(), &loc).await.map_err(loi_db)
}

// ---- Chèn ảnh vào ô. Quyền: `tool.anh`; mỗi người chỉ dùng file, ảnh của mình, Admin xem được lịch sử của mọi người. ----

#[cfg(feature = "ssr")]
use crate::server::chen_anh as ca;
use super::kieu_chen_anh::{AnhDrive, BangXem, LanChen, LinkTrongO, TepMo, YeuCau};

/// Email phải được chia sẻ file.
#[server(prefix = "/api/tool")]
pub async fn tool_ca_email() -> Result<Option<String>, ServerFnError> {
    crate::api::auth::require_editor().await?;
    Ok(crate::server::sheets::service_account_email(cd::nguon::KHOA))
}

/// Mở file trên Google Drive theo link. `de_ghi = false`: chỉ lấy ảnh trong file.
#[server(prefix = "/api/tool")]
pub async fn tool_ca_mo(link: String, de_ghi: bool) -> Result<Result<TepMo, String>, ServerFnError> {
    let me = crate::api::auth::require_editor().await?;
    ca::viec::mo_drive(pool(), me.id, &link, de_ghi).await.map_err(loi_db)
}

#[server(prefix = "/api/tool", output = leptos::server_fn::codec::Json)]
pub async fn tool_ca_bang(tep: String, trang: String) -> Result<Result<BangXem, String>, ServerFnError> {
    let me = crate::api::auth::require_editor().await?;
    ca::viec::bang(pool(), me.id, &tep, trang).await.map_err(loi_db)
}

/// Các ô có link trong một trang của file đang mở.
#[server(prefix = "/api/tool", output = leptos::server_fn::codec::Json)]
pub async fn tool_ca_link(tep: String, trang: String) -> Result<Result<Vec<LinkTrongO>, String>, ServerFnError> {
    let me = crate::api::auth::require_editor().await?;
    ca::viec::cac_link(pool(), me.id, &tep, trang).await.map_err(loi_db)
}

/// Ảnh theo link dán vào: thư mục Google Drive, từng ảnh trên Drive, trên web; `true` = còn ảnh chưa lấy.
#[server(prefix = "/api/tool")]
pub async fn tool_ca_thu_muc(link: String) -> Result<Result<(Vec<AnhDrive>, bool), String>, ServerFnError> {
    crate::api::auth::require_editor().await?;
    Ok(ca::link::cac_anh(&link).await)
}

/// Tìm ảnh trong thư mục Drive theo đường dẫn ghi ở từng ô: (ID ảnh, lỗi) theo thứ tự `duong`.
#[server(prefix = "/api/tool", input = leptos::server_fn::codec::Json)]
pub async fn tool_ca_tim_anh(thu_muc: String, duong: Vec<String>) -> Result<Result<Vec<(String, String)>, String>, ServerFnError> {
    crate::api::auth::require_editor().await?;
    if duong.len() > 5000 {
        return Ok(Err("Quá nhiều dòng trong một lượt.".into()));
    }
    Ok(ca::link::tim_trong_thu_muc(&thu_muc, &duong).await)
}

/// Chạy trong tác vụ riêng: người dùng đóng trang thì vẫn ghi cho xong.
#[server(prefix = "/api/tool", input = leptos::server_fn::codec::Json)]
pub async fn tool_ca_ghi(y: YeuCau) -> Result<KetQua, ServerFnError> {
    let me = crate::api::auth::require_editor().await?;
    crate::api::du_lieu_chung::chay_het(async move { ca::viec::ghi(pool(), &me, y).await }).await
}

#[server(prefix = "/api/tool")]
pub async fn tool_ca_lich_su(trang: i64) -> Result<(i64, Vec<LanChen>), ServerFnError> {
    let me = crate::api::auth::require_editor().await?;
    ca::viec::cac_lan(pool(), &me, trang).await.map_err(loi_db)
}

#[server(prefix = "/api/tool")]
pub async fn tool_ca_tra_lai(id: String, van_tra: bool) -> Result<KetQua, ServerFnError> {
    let me = crate::api::auth::require_editor().await?;
    crate::api::du_lieu_chung::chay_het(async move { ca::viec::tra_lai(pool(), &me, &id, van_tra).await }).await
}

// ---- Đổi ID thiết bị. Quyền: `tool.doi_ma` soạn bảng; đổi, làm tiếp, trả lại chỉ Admin (19/12/2026: mỗi lần đổi mã phải được Admin xác nhận). ----

#[cfg(feature = "ssr")]
use crate::server::doi_ma as dm;
#[cfg(feature = "ssr")]
use super::kieu_doi_ma::{KEM_COT, KEM_DOAN};
use super::kieu_doi_ma::{CotDoi, DongLan, DongThieu, TrangThieu, LanDoi, LocDoi, TrangDoi, XemDoi};

#[server(prefix = "/api/tool")]
pub async fn tool_dm_trang(loc: LocDoi) -> Result<TrangDoi, ServerFnError> {
    let me = crate::api::auth::require_user().await?;
    dm::soan::trang(pool(), me.id, &loc).await.map_err(loi_db)
}

#[server(prefix = "/api/tool")]
pub async fn tool_dm_sua(id: String, ma_moi: String, ten_moi: String) -> Result<KetQua, ServerFnError> {
    let me = crate::api::auth::require_editor().await?;
    dm::soan::sua(pool(), me.id, &id, &ma_moi, &ten_moi).await.map_err(loi_db)
}

/// Điền ID gợi ý cho các dòng theo bộ lọc còn trống ID mới.
#[server(prefix = "/api/tool")]
pub async fn tool_dm_goi_y(loc: LocDoi, dau: String) -> Result<KetQua, ServerFnError> {
    let me = crate::api::auth::require_editor().await?;
    dm::soan::goi_y(pool(), me.id, &loc, &dau).await.map_err(loi_db)
}

#[server(prefix = "/api/tool")]
pub async fn tool_dm_bo_het() -> Result<KetQua, ServerFnError> {
    let me = crate::api::auth::require_editor().await?;
    dm::soan::bo_het(pool(), me.id).await.map_err(loi_db)
}

/// Các tab của những link, file vừa thêm; tab có dữ liệu là lấy được, người dùng chọn cột.
#[server(prefix = "/api/tool")]
pub async fn tool_dm_xem_tab(links: String) -> Result<Vec<TepXem>, ServerFnError> {
    let me = crate::api::auth::require_editor().await?;
    Ok(nb::xem(pool(), cd::nguon::KHOA, me.id, &links, |_, t, l| {
        let mut x = nb::nhan_chung(t, l);
        if x.loi.is_empty() {
            let (hang, cot, doan) = dm::soan::doan_cot(l, x.hang - 1);
            x.hang = hang + 1;
            x.kem = [(KEM_COT, serde_json::to_string(&cot)), (KEM_DOAN, serde_json::to_string(&doan))].map(|(k, v)| (k.to_string(), v.unwrap_or_default())).into();
        }
        x
    })
    .await)
}

#[server(prefix = "/api/tool")]
pub async fn tool_dm_nhan(link: String, tab: String, cot: CotDoi) -> Result<KetQua, ServerFnError> {
    let me = crate::api::auth::require_editor().await?;
    match cd::nguon::doc_tab(pool(), me.id, &link, &tab).await {
        Ok(n) => dm::soan::nhan(pool(), me.id, &n, &cot).await.map_err(loi_db),
        Err(m) => Ok(KetQua::loi(m)),
    }
}

#[server(prefix = "/api/tool")]
pub async fn tool_dm_xem() -> Result<XemDoi, ServerFnError> {
    let me = crate::api::auth::require_user().await?;
    dm::chay::xem(pool(), me.id).await.map_err(loi_db)
}

/// Đổi đúng bảng đã xem. Chạy trong tác vụ riêng: người dùng đóng trang thì vẫn đổi cho xong.
#[server(prefix = "/api/tool")]
pub async fn tool_dm_chay(dau: String) -> Result<KetQua, ServerFnError> {
    let me = crate::api::auth::require_admin().await?;
    crate::api::du_lieu_chung::chay_het(async move { dm::chay::chay(pool(), &me, &dau).await }).await
}

/// Trả lời "ID đổi trên Google Sheet": `ma_cu` = thiết bị cũ đổi sang ID này, rỗng = thiết bị mới.
#[server(prefix = "/api/tool")]
pub async fn tool_dm_tu_sheet(id: String, ma_cu: String) -> Result<KetQua, ServerFnError> {
    use crate::server::ghi_sheet::nghi_doi_id as nghi;
    let me = crate::api::auth::require_admin().await?;
    let Ok(id) = id.parse::<sqlx::types::Uuid>() else { return Ok(KetQua::loi("Dòng không hợp lệ.")) };
    crate::api::du_lieu_chung::chay_het(async move {
        let Some((nguon, ma_moi, uv)) = nghi::mot(pool(), id).await? else { return Ok(KetQua::loi("Dòng này đã được trả lời. Danh sách đã tải lại.")) };
        if !ma_cu.is_empty() {
            if !uv.contains(&ma_cu) {
                return Ok(KetQua::loi("Chọn một ID cũ trong danh sách."));
            }
            let k = dm::chay::tu_sheet(pool(), &me, &ma_cu, &ma_moi).await?;
            if k.ok {
                nghi::xong(pool(), id, me.id, "DOI").await?;
                return Ok(KetQua { message: format!("Đã đổi ID {ma_cu} thành {ma_moi}."), ..k });
            }
            return Ok(k);
        }
        nghi::xong(pool(), id, me.id, "MOI").await?;
        // Thêm luôn bằng một lượt đồng bộ; không chạy được thì lượt sau tự thêm
        let them = crate::server::sheet_sync::db::run(pool(), me.id, nguon, &crate::server::sheet_sync::db::RunOpts::auto()).await.is_ok_and(|p| p.ok);
        Ok(KetQua { ok: true, message: if them { format!("Đã thêm thiết bị {ma_moi}.") } else { format!("Đã ghi nhận {ma_moi} là thiết bị mới, lượt đồng bộ tới sẽ thêm.") }, ..Default::default() })
    })
    .await
}

/// Mở Google Sheet, so với app: dòng nào chưa nhận, vì sao; thiết bị nào chỉ có trong app.
#[server(prefix = "/api/tool", output = leptos::server_fn::codec::Json)]
pub async fn tool_dm_thieu(dau: String) -> Result<TrangThieu, ServerFnError> {
    let me = crate::api::auth::require_editor().await?;
    dm::thieu::xem(pool(), me.id, &dau).await.map_err(loi_db)
}

/// Ghi ID vào ô ID của các dòng đã xem rồi đồng bộ. Chạy trong tác vụ riêng: người dùng đóng trang thì vẫn ghi cho xong.
#[server(prefix = "/api/tool", input = leptos::server_fn::codec::Json)]
pub async fn tool_dm_thieu_ghi(ds: Vec<DongThieu>) -> Result<KetQua, ServerFnError> {
    let me = crate::api::auth::require_admin().await?;
    crate::api::du_lieu_chung::chay_het(async move { dm::thieu::ghi(pool(), &me, ds).await }).await
}

#[server(prefix = "/api/tool")]
pub async fn tool_dm_lam_tiep() -> Result<KetQua, ServerFnError> {
    let me = crate::api::auth::require_admin().await?;
    crate::api::du_lieu_chung::chay_het(async move { dm::chay::lam_tiep(pool(), &me).await }).await
}

#[server(prefix = "/api/tool")]
pub async fn tool_dm_tra_lai(id: String) -> Result<KetQua, ServerFnError> {
    let me = crate::api::auth::require_admin().await?;
    crate::api::du_lieu_chung::chay_het(async move { dm::chay::tra_lai(pool(), &me, &id).await }).await
}

/// (tổng số lần, các lần của trang)
#[server(prefix = "/api/tool")]
pub async fn tool_dm_lich_su(trang: i64) -> Result<(i64, Vec<LanDoi>), ServerFnError> {
    crate::api::auth::require_user().await?;
    dm::chay::cac_lan(pool(), trang).await.map_err(loi_db)
}

#[server(prefix = "/api/tool")]
pub async fn tool_dm_mot_lan(id: String) -> Result<Vec<DongLan>, ServerFnError> {
    crate::api::auth::require_user().await?;
    dm::chay::mot_lan(pool(), &id).await.map_err(loi_db)
}

// ---- Tên, ID khác nhau (cùng trang Đổi ID thiết bị). Đổi, chấp nhận, trả lại chỉ Admin. ----

use super::kieu_doi_ma::{KhoaKhac, LanKhac, TrangKhac};

#[server(prefix = "/api/tool")]
pub async fn tool_dm_khac(da_nhan: bool, trang: usize) -> Result<TrangKhac, ServerFnError> {
    crate::api::auth::require_user().await?;
    dm::khac_ten::trang(pool(), da_nhan, trang).await.map_err(loi_db)
}

#[server(prefix = "/api/tool", input = leptos::server_fn::codec::Json)]
pub async fn tool_dm_khac_doi(khoa: Vec<KhoaKhac>) -> Result<KetQua, ServerFnError> {
    let me = crate::api::auth::require_admin().await?;
    crate::api::du_lieu_chung::chay_het(async move { dm::khac_ten::doi(pool(), &me, &khoa).await }).await
}

#[server(prefix = "/api/tool", input = leptos::server_fn::codec::Json)]
pub async fn tool_dm_khac_nhan(khoa: Vec<KhoaKhac>, nhan: bool) -> Result<KetQua, ServerFnError> {
    let me = crate::api::auth::require_admin().await?;
    dm::khac_ten::nhan(pool(), &me, &khoa, nhan).await.map_err(loi_db)
}

#[server(prefix = "/api/tool")]
pub async fn tool_dm_lay_ten(id: String, ten: String) -> Result<KetQua, ServerFnError> {
    let me = crate::api::auth::require_editor().await?;
    dm::khac_ten::lay_ten(pool(), &me, &id, &ten).await.map_err(loi_db)
}

#[server(prefix = "/api/tool")]
pub async fn tool_dm_khac_lan() -> Result<Vec<LanKhac>, ServerFnError> {
    crate::api::auth::require_user().await?;
    dm::khac_ten::cac_lan(pool()).await.map_err(loi_db)
}

#[server(prefix = "/api/tool")]
pub async fn tool_dm_khac_tra_lai(id: String) -> Result<KetQua, ServerFnError> {
    let me = crate::api::auth::require_admin().await?;
    crate::api::du_lieu_chung::chay_het(async move { dm::khac_ten::tra_lai(pool(), &me, &id).await }).await
}
