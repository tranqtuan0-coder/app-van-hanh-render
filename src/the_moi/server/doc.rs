//! Số liệu cho các trang của thẻ và cho Trang chủ.

use chrono::NaiveDate;
use leptos::prelude::ServerFnError;

use super::{duoc, hong, p, quyen, the, tinh_trang};
use crate::server::han_sua;
use crate::components::ui::day::Day;
use crate::components::ui::{Period, PeriodQuery};
use crate::server::auth::users::AuthUser;
use crate::server::auto_plan::today_vn;
use crate::server::the_tu_tao::{self as kho, DongLuu, The};
use crate::the_moi::api::*;
use crate::the_tu_tao::tinh::{bang_gom, tinh_so, viet_ket_qua, DongNgay};
use crate::the_tu_tao::{khoa, Ky, LoaiO, TheTuTao, TinhSo, TrangKhac};

const GAN_DAY: usize = 10;

pub(super) fn ky_cua(ky: Option<&str>, nam: Option<i32>) -> Period {
    PeriodQuery::from_raw(ky, nam).resolve(Day::from(today_vn()))
}

/// Từ ngày đầu tới trước ngày sau cùng.
fn khoang(k: Period) -> (Option<NaiveDate>, Option<NaiveDate>) {
    let (dau, cuoi) = k.range();
    (dau.to_naive(), cuoi.to_naive().and_then(|d| d.succ_opt()))
}

async fn dong_trong(so: i32, k: Period) -> Result<Vec<DongLuu>, ServerFnError> {
    let (dau, cuoi) = khoang(k);
    kho::ds_dong(p(), so, dau, cuoi).await.map_err(hong)
}

fn xem(u: &AuthUser, q: &Quyen, d: DongLuu) -> DongXem {
    DongXem {
        id: d.id,
        ban: d.ban,
        ngay: Day::from(d.ngay).dmy(),
        sua: !d.tu_sheet && (q.sua || (q.nhap && d.nguoi_id == Some(u.id) && han_sua::duoc_sua(u, d.nguoi_id, d.luc))),
        nguoi: d.nguoi,
        d: d.d,
        tep: d.tep.into_iter().collect(),
    }
}

/// Dòng có chữ đang tìm ở ô bất kỳ, theo đúng chữ đang hiện.
fn co_chu(t: &TheTuTao, d: &DongLuu, tim: &str) -> bool {
    let ma = t.o.iter().filter(|o| !o.loai.la_tep()).map(|o| &o.ma).chain(t.tinh_dong.iter().map(|x| &x.ma));
    tim.split_whitespace().all(|tu| d.nguoi.to_lowercase().contains(tu) || ma.clone().any(|m| t.hien(m, &d.d).to_lowercase().contains(tu)))
}

/// Dòng trong kỳ, đã lọc; dùng chung cho danh sách và xuất file.
pub(super) async fn loc(the: &The, k: Period, tim: &str) -> Result<Vec<DongLuu>, ServerFnError> {
    let mut ds = dong_trong(the.so, k).await?;
    let tim = tim.trim().to_lowercase();
    if !tim.is_empty() {
        ds.retain(|d| co_chu(&the.the, d, &tim));
    }
    Ok(ds)
}

async fn co_dong(so: i32) -> Result<bool, ServerFnError> {
    Ok(kho::dem(p(), so).await.map_err(hong)?.0 > 0)
}

pub async fn danh_sach(u: &AuthUser, so: i32, ky: Option<String>, nam: Option<i32>, tim: &str, trang: usize) -> Result<Option<TrangDong>, ServerFnError> {
    if !duoc(u, so, "view").await? {
        return Ok(None);
    }
    let Some(the) = the(so).await? else { return Ok(None) };
    let k = ky_cua(ky.as_deref(), nam);
    let q = quyen(u, &the).await?;
    let (ds, sheet) = futures_util::try_join!(loc(&the, k, tim), async { tinh_trang(&the).await.map_err(hong) })?;
    let tong = ds.len();
    let so_trang = tong.div_ceil(MOI_TRANG).max(1);
    let trang = trang.clamp(1, so_trang);
    Ok(Some(TrangDong {
        dong: ds.into_iter().skip((trang - 1) * MOI_TRANG).take(MOI_TRANG).map(|d| xem(u, &q, d)).collect(),
        co_dong: tong > 0 || co_dong(so).await?,
        quyen: q,
        tong,
        trang,
        so_trang,
        ky: k.label(),
        the: the.the,
        sheet,
    }))
}

/// Số lấy của thẻ khác trong kỳ. `None` = người này không được xem thẻ đó, hoặc chưa có số.
async fn trang_khac(t: TrangKhac, k: Period) -> Option<f64> {
    let (ky, nam) = (Some(k.ky.param()), Some(k.year));
    let so = match t {
        TrangKhac::BaoTri => crate::api::maintenance_overview::maintenance_overview(ky, nam).await.map(|o| o.map(|o| o.done as f64)),
        TrangKhac::SuaXong => crate::sua_chua::api::suachua_overview(ky, nam).await.map(|o| o.map(|o| o.closed as f64)),
        TrangKhac::Tiec => crate::event_visual::api::events_overview(ky, nam).await.map(|o| o.map(|o| o.tong as f64)),
        TrangKhac::Dien => crate::nang_luong::api::nangluong_overview(ky, nam).await.map(|o| o.and_then(|o| o.o_so.first().and_then(|s| s.gia_tri))),
    };
    so.unwrap_or_else(|e| {
        tracing::warn!("Thẻ tự tạo: không lấy được số {}: {e}", t.ten());
        None
    })
}

fn dong_ngay(ds: &[DongLuu]) -> Vec<(String, &DongLuu)> {
    ds.iter().map(|d| (Day::from(d.ngay).iso(), d)).collect()
}

async fn cac_so(t: &TheTuTao, so: &[&TinhSo], ds: &[DongNgay<'_>], k: Period) -> Vec<(String, String)> {
    let nay = Day::from(today_vn()).iso();
    let (dau, cuoi) = k.range();
    let (dau, cuoi) = (dau.iso(), cuoi.iso());
    let mut ra = Vec::new();
    for s in so {
        let v = match s.trang_khac {
            Some(khac) => trang_khac(khac, k).await,
            None => tinh_so(t, s, ds.iter(), (&dau, &cuoi), &nay),
        };
        ra.push((s.ten.clone(), viet_ket_qua(s, v)));
    }
    ra
}

/// Các dòng cần để tính: có số "Từ trước đến nay" hoặc "Hôm nay" thì phải đọc rộng hơn kỳ đang chọn.
fn khoang_tinh(so: &[&TinhSo], k: Period) -> (Option<NaiveDate>, Option<NaiveDate>) {
    if so.iter().any(|s| s.trang_khac.is_none() && s.ky != Ky::Thang) { (None, None) } else { khoang(k) }
}

async fn dong_de_tinh(the: &The, so: &[&TinhSo], k: Period) -> Result<Vec<DongLuu>, ServerFnError> {
    let (dau, cuoi) = khoang_tinh(so, k);
    kho::ds_dong(p(), the.so, dau, cuoi).await.map_err(hong)
}

pub async fn tong_quan(u: &AuthUser, so: i32, ky: Option<String>, nam: Option<i32>) -> Result<Option<TongQuanThe>, ServerFnError> {
    if !duoc(u, so, "overview").await? {
        return Ok(None);
    }
    let Some(the) = the(so).await? else { return Ok(None) };
    let k = ky_cua(ky.as_deref(), nam);
    let q = quyen(u, &the).await?;
    let so_can: Vec<&TinhSo> = the.the.so.iter().collect();
    let ds = dong_de_tinh(&the, &so_can, k).await?;
    let (dau, cuoi) = k.range();
    let (dau, cuoi) = (dau.iso(), cuoi.iso());
    let ngay = dong_ngay(&ds);
    let dn: Vec<DongNgay> = ngay.iter().map(|(n, d)| DongNgay { ngay: n, d: &d.d }).collect();
    let cac = cac_so(&the.the, &so_can, &dn, k).await;
    let gom = (!the.the.gom.is_empty()).then(|| {
        let minh: Vec<&TinhSo> = the.the.so.iter().filter(|s| s.trang_khac.is_none()).collect();
        let hom_nay = Day::from(today_vn()).iso();
        BangGom {
            cot: std::iter::once(the.the.ten_o(&the.the.gom).to_string()).chain(minh.iter().map(|s| s.ten.clone())).collect(),
            dong: bang_gom(&the.the, &dn, (&dau, &cuoi), &hom_nay)
                .into_iter()
                .map(|(ten, v)| std::iter::once(if ten.is_empty() { "(để trống)".into() } else { ten }).chain(minh.iter().zip(v).map(|(s, v)| viet_ket_qua(s, v))).collect())
                .collect(),
        }
    });
    drop(dn);
    drop(ngay);
    let co = !ds.is_empty() || co_dong(so).await?;
    let gan_day = if q.xem { ds.into_iter().filter(|d| { let n = Day::from(d.ngay).iso(); n >= dau && n <= cuoi }).take(GAN_DAY).map(|d| xem(u, &q, d)).collect() } else { vec![] };
    Ok(Some(TongQuanThe { so: cac, gom, gan_day, ky: k.label(), co_dong: co, quyen: q, the: the.the }))
}

pub async fn mau_nhap(u: &AuthUser, so: i32) -> Result<Option<MauNhap>, ServerFnError> {
    let Some(the) = the(so).await? else { return Ok(None) };
    let q = quyen(u, &the).await?;
    if !q.nhap && !q.sua {
        return Ok(None);
    }
    let thiet_bi = if the.the.o.iter().any(|o| o.loai == LoaiO::ThietBi) { crate::server::history::device_options(p()).await.map_err(hong)? } else { vec![] };
    Ok(Some(MauNhap { the: the.the, toi: u.full_name.clone(), nay: Day::from(today_vn()).iso(), thiet_bi }))
}

pub async fn trang_chu(u: &AuthUser) -> Result<Vec<SoTrangChu>, ServerFnError> {
    let k = ky_cua(None, None);
    let mut duoc_xem = Vec::new();
    for the in kho::ds(p()).await.map_err(hong)? {
        if duoc(u, the.so, "overview").await? {
            duoc_xem.push(the);
        }
    }
    let mut ra = Vec::new();
    // Hai thẻ một lượt: nhanh hơn từng thẻ mà vẫn chừa kết nối cho các ô khác của Trang chủ
    for cap in duoc_xem.chunks(2) {
        let (a, b) = futures_util::join!(so_trang_chu(&cap[0], k), async { match cap.get(1) { Some(t) => so_trang_chu(t, k).await, None => None } });
        ra.extend(a.into_iter().chain(b));
    }
    Ok(ra)
}

/// Như `dong_de_tinh`, không đọc tên người (Trang chủ chỉ hiện số).
async fn dong_trang_chu(the: &The, so: &[&TinhSo], k: Period) -> Result<Vec<DongLuu>, ServerFnError> {
    let (dau, cuoi) = khoang_tinh(so, k);
    kho::ds_dong_khong_ten(p(), the.so, dau, cuoi).await.map_err(hong)
}

/// `None` = đọc lỗi (đã ghi log); Trang chủ vẫn hiện các thẻ khác.
async fn so_trang_chu(the: &The, k: Period) -> Option<SoTrangChu> {
    let so: Vec<&TinhSo> = the.the.so.iter().filter(|s| s.trang_chu).collect();
    let ds = if so.iter().any(|s| s.trang_khac.is_none()) { dong_trang_chu(the, &so, k).await.ok()? } else { vec![] };
    let ngay = dong_ngay(&ds);
    let dn: Vec<DongNgay> = ngay.iter().map(|(n, d)| DongNgay { ngay: n, d: &d.d }).collect();
    Some(SoTrangChu { khoa: khoa(the.so), so: cac_so(&the.the, &so, &dn, k).await })
}
