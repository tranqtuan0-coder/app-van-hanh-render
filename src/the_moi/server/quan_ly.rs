//! Cài đặt dữ liệu › Thêm thẻ: danh sách thẻ, lưu, xóa. Chỉ Admin (kiểm ở `api`).

use leptos::prelude::ServerFnError;
use sqlx::types::Uuid;

use super::{hong, ket_qua, p, sheet};
use crate::api::equipment::MutationResult;
use crate::components::nav::card_order;
use crate::giao_dien::{dang, mau_goc};
use crate::api::auth::is_root_admin;
use crate::server::apps;
use crate::server::databases::{store, transfer};
use crate::server::auth::users::AuthUser;
use crate::server::giao_dien;
use crate::server::the_tu_tao::{self as kho, Loi};
use crate::the_moi::api::*;
use crate::the_tu_tao::{khoa, KieuNoi};

async fn vai_tro(bang: &str, cot: &str, k: &str) -> Result<Vec<String>, ServerFnError> {
    let r: Option<Vec<String>> = sqlx::query_scalar(&format!("SELECT allowed_roles FROM {bang} WHERE {cot} = $1")).bind(k).fetch_optional(p()).await.map_err(hong)?;
    Ok(r.unwrap_or_else(|| ["ADMIN", "EDITOR", "VIEWER"].map(String::from).to_vec()))
}

pub async fn ds_db(u: &AuthUser) -> Result<Vec<(String, String)>, ServerFnError> {
    if !is_root_admin(u) {
        return Ok(vec![]);
    }
    let ds = store::list(p()).await.map_err(hong)?;
    let mut ra = Vec::new();
    for d in ds {
        if transfer::database_in_use(p(), d.id).await.map_err(hong)?.is_none() {
            ra.push((d.id.to_string(), d.name));
        }
    }
    Ok(ra)
}

pub async fn ds(u: &AuthUser) -> Result<Vec<TheQuanLy>, ServerFnError> {
    let vi_tri = transfer::locations(p()).await.map_err(hong)?;
    let ten_db: std::collections::HashMap<Uuid, String> = store::list(p()).await.map_err(hong)?.into_iter().map(|d| (d.id, d.name)).collect();
    let thu_tu = card_order(&[]);
    let mut ra = Vec::new();
    for t in kho::ds(p()).await.map_err(hong)? {
        let k = khoa(t.so);
        // Database giữ dữ liệu của một thẻ mất kết nối thì trang vẫn mở, thẻ đó báo lỗi
        let (dem, co_du_lieu, sheet) = tokio::join!(kho::dem(p(), t.so), kho::o_co_du_lieu(p(), t.so), super::tinh_trang(&t));
        let loi_db = match (&dem, &co_du_lieu, &sheet) {
            (Ok(_), Ok(_), Ok(_)) => false,
            (a, b, c) => {
                tracing::error!("Thẻ {k}: không đọc được dữ liệu: {:?} {:?} {:?}", a.as_ref().err(), b.as_ref().err(), c.as_ref().err());
                true
            }
        };
        let (so_dong, so_tep) = dem.unwrap_or_default();
        ra.push(TheQuanLy {
            so: t.so,
            ban: t.ban,
            so_dong,
            so_tep,
            loi_db,
            db: vi_tri.get(&k).and_then(|l| l.database_id).and_then(|i| ten_db.get(&i).cloned()).unwrap_or_else(|| "Database chính".into()),
            goc: is_root_admin(u),
            co_du_lieu: co_du_lieu.unwrap_or_default(),
            mau: dang().mau_the.get(&k).cloned().unwrap_or_else(|| mau_goc(&k).to_string()),
            vi_tri: thu_tu.iter().position(|c| *c == k).unwrap_or(thu_tu.len()),
            vai_tro: vai_tro("app_settings", "app_key", &k).await?,
            vai_tro_nhap: vai_tro("feature_settings", "feature_key", &format!("{k}.nhap")).await?,
            sheet: sheet.unwrap_or_default(),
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
    if let Err(c) = sheet::kiem(l.so, &the).await {
        return bao(c);
    }
    let moi = l.so == 0;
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
    // Sau cùng: chép dữ liệu vừa đưa vào sang database đã chọn, chạy nền như nút Chuyển dữ liệu
    if moi && !l.db.is_empty() && is_root_admin(u) {
        let r = match Uuid::parse_str(&l.db) {
            Ok(id) => transfer::start(p(), Some(u.id), &k, Some(id)).await,
            Err(_) => Err("Database không hợp lệ.".into()),
        };
        nhac.push(match r {
            Ok(_) => "Đang chuyển thẻ sang database đã chọn, xem tiến độ ở Kết nối › D.".into(),
            Err(c) => format!("Thẻ đang ở Database chính, chưa chuyển được: {c}"),
        });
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
