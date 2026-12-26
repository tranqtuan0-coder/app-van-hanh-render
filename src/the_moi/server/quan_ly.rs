//! Cài đặt dữ liệu › Thêm thẻ: danh sách thẻ, lưu, xóa. Chỉ Admin (kiểm ở `api`).

use leptos::prelude::ServerFnError;

use super::{hong, ket_qua, p, sheet};
use crate::api::equipment::MutationResult;
use crate::components::nav::card_order;
use crate::giao_dien::{dang, mau_goc};
use crate::server::apps;
use crate::server::auth::users::AuthUser;
use crate::server::giao_dien;
use crate::server::the_tu_tao::{self as kho, Loi};
use crate::the_moi::api::*;
use crate::the_tu_tao::{khoa, KieuNoi};

async fn vai_tro(bang: &str, cot: &str, k: &str) -> Result<Vec<String>, ServerFnError> {
    let r: Option<Vec<String>> = sqlx::query_scalar(&format!("SELECT allowed_roles FROM {bang} WHERE {cot} = $1")).bind(k).fetch_optional(p()).await.map_err(hong)?;
    Ok(r.unwrap_or_else(|| ["ADMIN", "EDITOR", "VIEWER"].map(String::from).to_vec()))
}

pub async fn ds() -> Result<Vec<TheQuanLy>, ServerFnError> {
    let thu_tu = card_order(&[]);
    let mut ra = Vec::new();
    for t in kho::ds(p()).await.map_err(hong)? {
        let k = khoa(t.so);
        let (so_dong, so_tep) = kho::dem(p(), t.so).await.map_err(hong)?;
        let (luc, loi, cho) = if t.the.noi.co_sheet() { kho::tinh_trang_sheet(p(), t.so).await.map_err(hong)? } else { Default::default() };
        ra.push(TheQuanLy {
            so: t.so,
            ban: t.ban,
            so_dong,
            so_tep,
            co_du_lieu: kho::o_co_du_lieu(p(), t.so).await.map_err(hong)?,
            mau: dang().mau_the.get(&k).cloned().unwrap_or_else(|| mau_goc(&k).to_string()),
            vi_tri: thu_tu.iter().position(|c| *c == k).unwrap_or(thu_tu.len()),
            vai_tro: vai_tro("app_settings", "app_key", &k).await?,
            vai_tro_nhap: vai_tro("feature_settings", "feature_key", &format!("{k}.nhap")).await?,
            sheet: TinhTrangSheet { luc, loi, cho },
            the: t.the,
        });
    }
    Ok(ra)
}

/// Menu, quyền, tên thẻ đọc từ bộ nhớ: nạp lại sau mỗi lần thêm, sửa, xóa thẻ.
async fn nap() -> Result<(), ServerFnError> {
    giao_dien::nap(p()).await.map_err(hong)?;
    apps::invalidate();
    Ok(())
}

pub async fn luu(u: &AuthUser, l: LuuThe) -> Result<KetQuaLuu, ServerFnError> {
    let bao = |message: String| Ok(KetQuaLuu { message, ..Default::default() });
    let the = match l.the.sach() {
        Ok(t) => t,
        Err(c) => return bao(c),
    };
    if let Err(c) = sheet::kiem(&the).await {
        return bao(c);
    }
    let moi = l.so == 0;
    // Đọc từ Sheet thì mỗi lần đọc thay hết dòng cũ: dữ liệu đã nhập trong app sẽ mất, phải xác nhận trước
    if let Some(cu) = super::the(l.so).await?.filter(|c| c.the.noi.kieu != KieuNoi::DocSheet && the.noi.kieu == KieuNoi::DocSheet && !l.dong_y_xoa) {
        let (dong, tep) = kho::dem(p(), cu.so).await.map_err(hong)?;
        if dong > 0 {
            return bao(format!("Chuyển sang đọc từ Google Sheet sẽ xóa {dong} dòng, {tep} ảnh và file đang có trong app. Cần xác nhận."));
        }
    }
    let kq = if moi { kho::them(p(), u.id, the.clone()).await } else { kho::sua(p(), u.id, l.so, l.ban, the.clone(), l.dong_y_xoa).await.map(|_| l.so) };
    let so = match kq {
        Ok(so) => so,
        Err(Loi::Bao(c)) => return bao(c),
        Err(Loi::Db(e)) => return Err(hong(e)),
    };
    nap().await?;

    // Thẻ đã lưu; phần dưới hỏng thì báo rõ phần nào, không coi như chưa lưu
    let k = khoa(so);
    let mut nhac = Vec::new();
    let mut g = (*dang()).clone();
    if l.mau != mau_goc(&k) {
        g.mau_the.insert(k.clone(), l.mau.clone());
    } else {
        g.mau_the.remove(&k);
    }
    let cu: Vec<String> = card_order(&[]).into_iter().map(String::from).collect();
    let mut thu_tu: Vec<String> = cu.iter().filter(|c| **c != k).cloned().collect();
    thu_tu.insert(l.vi_tri.min(thu_tu.len()), k.clone());
    if thu_tu != cu {
        g.thu_tu = thu_tu;
    }
    match g.sach() {
        Ok(g) => giao_dien::luu(p(), u.id, g).await.map_err(hong)?,
        Err(c) => nhac.push(format!("Màu, thứ tự chưa đổi: {c}")),
    }
    if apps::set_roles(p(), u.id, &k, &l.vai_tro).await.is_err() || apps::set_feature_roles(p(), u.id, &format!("{k}.nhap"), &l.vai_tro_nhap).await.is_err() {
        nhac.push("Quyền chưa đổi. Đặt lại ở Cài đặt giao diện.".into());
    }
    for (link, tab) in &l.dua_vao {
        let r = sheet::dua_vao(u, so, link, tab).await?;
        nhac.push(if r.ok { r.message } else { format!("Chưa đưa được tab {tab} vào: {}", r.message) });
    }
    if the.noi.kieu != KieuNoi::App {
        let r = sheet::dong_bo_ngay(u, so).await?;
        nhac.push(r.message);
    }
    let dau = if moi { format!("Đã thêm thẻ {}.", the.ten) } else { format!("Đã lưu thẻ {}.", the.ten) };
    Ok(KetQuaLuu { ok: true, message: std::iter::once(dau).chain(nhac.into_iter().filter(|c| !c.is_empty())).collect::<Vec<_>>().join(" "), so })
}

pub async fn xoa(u: &AuthUser, so: i32) -> Result<MutationResult, ServerFnError> {
    let ten = super::the(so).await?.map(|t| t.the.ten).unwrap_or_default();
    let r = ket_qua(kho::xoa(p(), u.id, so).await, |_| MutationResult { ok: true, message: format!("Đã xóa thẻ {ten}."), code: String::new() })?;
    if r.ok {
        nap().await?;
    }
    Ok(r)
}
