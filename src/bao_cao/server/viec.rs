//! Mở, lưu, đổi kỳ, cập nhật số liệu của một báo cáo.

use leptos::prelude::ServerFnError;
use sqlx::types::Uuid;
use sqlx::PgPool;

use super::kho::{self, So};
use super::{hong, ke_hoach, nguon};
use crate::bao_cao::api::BaoCao;
use crate::bao_cao::diem::dat_diem;
use crate::bao_cao::kieu::*;
use crate::server::auth::users::AuthUser;

pub const KHONG_QUYEN: &str = "Bạn chưa có quyền xem số liệu này";
const DA_XOA: &str = "Báo cáo này đã bị xóa.";
const NGUOI_KHAC: &str = "Người khác vừa sửa báo cáo này. Tải lại trang để lấy bản mới.";

fn p() -> &'static PgPool {
    crate::server::db::pool()
}

pub fn ma(id: &str) -> Result<Uuid, ServerFnError> {
    Uuid::parse_str(id).map_err(|_| ServerFnError::new(DA_XOA))
}

fn thieu_quyen(n: &NoiDung, duoc: &[String]) -> bool {
    n.slide.iter().any(|s| s.cac_bo().iter().any(|b| !b.is_empty() && !duoc.iter().any(|d| d == b)))
}

/// Các bộ số được xem, tính cả nguồn ngoài, phần ghép, phần so sánh của báo cáo này.
fn duoc_cua(n: &NoiDung, duoc: &[String]) -> Vec<String> {
    let mut v = duoc.to_vec();
    n.ket_hop.them_duoc(&mut v, n.slide.iter().flat_map(|s| s.cac_bo()));
    v
}

/// Che slide có số từ thẻ người này không được xem: bỏ số, nhận xét (nhận xét cũng có số) và giá trị lọc.
/// Nhận xét tự tính của slide Ô số lấy từ các slide khác nên tính lại từ phần còn thấy được.
pub fn che(n: &mut NoiDung, kq: &mut [KetQua], duoc: &[String]) {
    let duoc = &duoc_cua(n, duoc);
    if !thieu_quyen(n, duoc) {
        return;
    }
    let an = |b: &&str| !b.is_empty() && !duoc.iter().any(|d| d == b);
    for (s, k) in n.slide.iter_mut().zip(kq.iter_mut()) {
        if s.hien == Hien::KeHoach {
            s.viec.retain(|v| !an(&v.bo.as_str()));
        } else if matches!(s.hien, Hien::OSo | Hien::Nhieu) {
            if !s.cac_bo().iter().any(an) {
                continue;
            }
            // Ô, biểu đồ nào không được xem thì bỏ. Câu sửa tay có thể nhắc số bị che nên cũng bỏ
            if s.o.iter().any(|o| an(&o.bo.as_str())) {
                let giu: Vec<bool> = s.o.iter().map(|o| !an(&o.bo.as_str())).collect();
                let mut g = giu.iter();
                k.o.retain(|_| *g.next().unwrap_or(&false));
                let mut g = giu.iter();
                s.o.retain(|_| *g.next().unwrap_or(&false));
            }
            for (c, q) in s.con.iter_mut().zip(k.con.iter_mut()).filter(|(c, _)| an(&c.bo.as_str())) {
                (c.loc, *q) = (None, KetQua { trong: KHONG_QUYEN.into(), ..Default::default() });
            }
            s.nhan_xet = None;
            if s.o.is_empty() && s.con.iter().all(|c| an(&c.bo.as_str())) {
                *k = KetQua { trong: KHONG_QUYEN.into(), ..Default::default() };
            }
        } else if s.cac_bo().iter().any(an) {
            (s.nhan_xet, s.loc) = (None, None);
            if s.hien == Hien::TruocSau {
                s.anh.clear();
                s.tieu_de = s.hien.ten().into();
            }
            *k = KetQua { trong: KHONG_QUYEN.into(), ..Default::default() };
        }
    }
    dat_diem(n, kq);
}

fn theo_slide(n: &NoiDung, so: &mut So) -> Vec<KetQua> {
    n.slide.iter().map(|s| so.remove(&s.id).unwrap_or_else(|| if s.hien.khong_so() { KetQua::default() } else { KetQua { trong: "Chưa có số liệu, bấm Cập nhật số liệu".into(), ..Default::default() } })).collect()
}

fn thanh_so(n: &NoiDung, kq: Vec<KetQua>) -> So {
    n.slide.iter().map(|s| s.id).zip(kq).collect()
}

/// Báo cáo như người này được thấy.
pub async fn mo(u: &AuthUser, id: &str) -> Result<Option<BaoCao>, ServerFnError> {
    let id = ma(id)?;
    let Some(mut l) = kho::mot(p(), id).await.map_err(hong)? else { return Ok(None) };
    let duoc = duoc_cua(&l.noi, &nguon::khoa_duoc_xem(u).await?);
    let du_quyen = !thieu_quyen(&l.noi, &duoc);
    let mut kq = theo_slide(&l.noi, &mut l.so);
    che(&mut l.noi, &mut kq, &duoc);
    if !u.role.can_edit() {
        // Người chỉ xem không cần link, cách ghép của nguồn
        l.noi.ket_hop = Default::default();
    }
    Ok(Some(BaoCao { id: id.to_string(), ban: l.ban, noi: l.noi, kq, so_luc: kho::gio(l.so_luc), du_quyen }))
}

async fn can_quyen(u: &AuthUser, n: &NoiDung) -> Result<(), ServerFnError> {
    if thieu_quyen(n, &duoc_cua(n, &nguon::khoa_duoc_xem(u).await?)) {
        return Err(ServerFnError::new("Báo cáo có số liệu từ thẻ bạn chưa có quyền xem nên không sửa được."));
    }
    Ok(())
}

/// Lưu. Báo cáo có sẵn: slide không đổi cách lấy số thì giữ số cũ (số đứng yên tới khi bấm Cập nhật số liệu).
pub async fn luu(u: &AuthUser, id: Option<(&str, i32)>, mut n: NoiDung) -> Result<String, ServerFnError> {
    n.don_thua();
    n.kiem().map_err(ServerFnError::new)?;
    can_quyen(u, &n).await?;
    let Some((id, ban)) = id else {
        let so = thanh_so(&n, nguon::tinh(u, &n, false).await?);
        return kho::them(p(), u.id, &n, &so).await.map(|i| i.to_string()).map_err(hong);
    };
    let id = ma(id)?;
    let Some(mut cu) = kho::mot(p(), id).await.map_err(hong)? else { return Err(ServerFnError::new(DA_XOA)) };
    if cu.ban != ban {
        return Err(ServerFnError::new(NGUOI_KHAC));
    }
    can_quyen(u, &cu.noi).await?;
    let cung_ky = (cu.noi.ky, cu.noi.so_voi) == (n.ky, n.so_voi);
    let giu = |s: &Slide| cung_ky && cu.so.contains_key(&s.id) && cu.noi.slide.iter().any(|c| c.id == s.id && c.cung_so(s)) && cu.noi.phan_ket_hop(s) == n.phan_ket_hop(s);
    let doi: Vec<bool> = n.slide.iter().map(|s| !giu(s)).collect();
    let tinh_lai = n.slide.iter().zip(&doi).any(|(s, d)| *d && !s.hien.khong_so());
    let mut kq = if tinh_lai {
        // Chỉ đọc các bộ số của slide có đổi
        let con = NoiDung { slide: n.slide.iter().zip(&doi).filter(|(_, d)| **d).map(|(s, _)| s.clone()).collect(), ..n.clone() };
        cu.so.extend(thanh_so(&con, nguon::tinh(u, &con, false).await?));
        theo_slide(&n, &mut cu.so)
    } else {
        theo_slide(&n, &mut cu.so)
    };
    dat_diem(&n, &mut kq);
    if !kho::sua(p(), u.id, id, ban, &n, &thanh_so(&n, kq), tinh_lai).await.map_err(hong)? {
        return Err(ServerFnError::new(NGUOI_KHAC));
    }
    Ok(id.to_string())
}

/// Đọc lại số từ các thẻ, cách dựng giữ nguyên.
pub async fn cap_nhat(u: &AuthUser, id: &str) -> Result<(), ServerFnError> {
    let id = ma(id)?;
    let Some(l) = kho::mot(p(), id).await.map_err(hong)? else { return Err(ServerFnError::new(DA_XOA)) };
    can_quyen(u, &l.noi).await?;
    let so = thanh_so(&l.noi, nguon::tinh(u, &l.noi, true).await?);
    if !kho::sua(p(), u.id, id, l.ban, &l.noi, &so, true).await.map_err(hong)? {
        return Err(ServerFnError::new(NGUOI_KHAC));
    }
    Ok(())
}

/// Báo cáo mới từ báo cáo có sẵn, kỳ khác. Báo cáo cũ giữ nguyên.
pub async fn ky_moi(u: &AuthUser, id: &str, ky: KyBaoCao, so_voi: SoVoi) -> Result<String, ServerFnError> {
    let Some(mut l) = kho::mot(p(), ma(id)?).await.map_err(hong)? else { return Err(ServerFnError::new(DA_XOA)) };
    if l.noi.ky == ky {
        return Err(ServerFnError::new(format!("Báo cáo này đang là {}. Chọn kỳ khác, hoặc bấm Cập nhật số liệu.", ky.ten())));
    }
    l.noi.doi_ky(ky, so_voi);
    ke_hoach::theo_ky(u, &mut l.noi).await?;
    luu(u, None, l.noi).await
}
