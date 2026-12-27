//! Ghi: vật tư, kho, phiếu nhập, xuất, chuyển, kiểm kê. Xóa là xóa thật (người dùng chốt 25/12/2026); nhật ký giữ nội dung đã xóa.

use leptos::prelude::ServerFnError;
use serde_json::json;
use sqlx::types::Uuid;
use sqlx::{PgConnection, PgPool};

use super::{doc, loi_he_thong, nhat_ky, NHOM};
use crate::api::auth::feature_allowed;
use crate::api::equipment::MutationResult;
use crate::server::auth::users::AuthUser;
use crate::server::databases::routing;
use crate::server::han_sua;
use crate::server::import::text::clean;
use crate::vat_tu::api::*;
use crate::vat_tu::logic::{doc_so, viet_so};

/// Sai do người dùng nhập (câu báo) hoặc lỗi database.
pub enum Loi {
    Bao(String),
    /// Số đếm khác số sổ, phải chọn số để chốt
    Chot(f64, String),
    Db(sqlx::Error),
}

impl From<sqlx::Error> for Loi {
    fn from(e: sqlx::Error) -> Self {
        Loi::Db(e)
    }
}

fn bao<T>(s: impl Into<String>) -> Result<T, Loi> {
    Err(Loi::Bao(s.into()))
}

fn tra(kq: Result<(String, Uuid, Option<f64>, String), Loi>) -> Result<DaLuu, ServerFnError> {
    match kq {
        Ok((message, id, theo_so, chot)) => Ok(DaLuu { ok: true, message, id: id.to_string(), theo_so, chot }),
        Err(Loi::Bao(message)) => Ok(DaLuu { message, ..Default::default() }),
        Err(Loi::Chot(so, message)) => Ok(DaLuu { message, theo_so: Some(so), ..Default::default() }),
        Err(Loi::Db(e)) => Err(loi_he_thong(e)),
    }
}

fn tra_gon(kq: Result<String, Loi>) -> Result<MutationResult, ServerFnError> {
    match kq {
        Ok(message) => Ok(MutationResult { ok: true, message, code: String::new() }),
        Err(Loi::Bao(m) | Loi::Chot(_, m)) => Ok(MutationResult::failure(m)),
        Err(Loi::Db(e)) => Err(loi_he_thong(e)),
    }
}

fn chu(ten: &str, s: &str, toi_da: usize) -> Result<String, Loi> {
    let s = clean(s);
    if s.chars().count() > toi_da {
        return bao(format!("{ten} dài quá {toi_da} ký tự."));
    }
    Ok(s)
}

fn so(ten: &str, s: &str) -> Result<f64, Loi> {
    doc_so(s).map_or_else(|| bao(format!("{ten} phải là số, không âm.")), Ok)
}

async fn co_kho(c: &mut PgConnection, id: &str) -> Result<(Uuid, String), Loi> {
    let id = Uuid::parse_str(id).map_err(|_| Loi::Bao("Chọn kho.".into()))?;
    sqlx::query_as("SELECT id, ten FROM vat_tu_kho WHERE id = $1 FOR SHARE").bind(id).fetch_optional(c).await?.ok_or_else(|| Loi::Bao("Kho này không còn.".into()))
}

pub async fn phieu(user: &AuthUser, p: &LuuPhieu) -> Result<DaLuu, ServerFnError> {
    let w = routing::writer(NHOM).map_err(ServerFnError::new)?;
    tra(ghi_phieu(&w.pool, user.id, &user.full_name, p).await)
}

/// Số nào thành số còn sau lần đếm này, theo cách tính của vật tư.
async fn chon_chot(c: &mut PgConnection, vat_tu: Uuid, theo_so: Option<f64>, dem: f64, chon: &str) -> Result<&'static str, Loi> {
    let Some(ts) = theo_so.filter(|ts| (ts - dem).abs() >= 0.0005) else { return Ok("DEM") };
    Ok(match (doc::cach_cua(c, vat_tu).await?.as_str(), chon) {
        ("CHUAN", _) => "THIEU",
        ("SO", "DEM") => "DEM",
        ("SO", "SO") => "SO",
        ("SO", _) => return Err(Loi::Chot(ts, format!("Đếm được {}, sổ ghi {}. Chọn số để chốt.", viet_so(dem), viet_so(ts)))),
        _ => "DEM",
    })
}

pub async fn sua_phieu(user: &AuthUser, id: &str, p: &LuuPhieu) -> Result<DaLuu, ServerFnError> {
    let w = routing::writer(NHOM).map_err(ServerFnError::new)?;
    let kq = doi_phieu(&w.pool, user, id, p).await;
    drop(w);
    match kq {
        Ok((id, vat_tu, chu, theo_so, chot, cu)) => {
            nhat_ky(user.id, Some(vat_tu), "UPDATE", format!("Sửa {chu}"), Some(cu)).await;
            tra(Ok((format!("Đã sửa {chu}."), id, theo_so, chot.to_string())))
        }
        Err(e) => tra(Err(e)),
    }
}

const CUA_SHEET: &str = "Dòng này lấy từ Google Sheet. Sửa trên Sheet rồi đồng bộ.";

type DaDoi = (Uuid, Uuid, String, Option<f64>, &'static str, serde_json::Value);

/// Sửa tại chỗ, thời điểm của lượt giữ nguyên nên số còn tự tính lại.
pub async fn doi_phieu(pool: &PgPool, u: &AuthUser, id: &str, p: &LuuPhieu) -> Result<DaDoi, Loi> {
    let id = Uuid::parse_str(id).map_err(|_| Loi::Bao("Không tìm thấy dòng này.".into()))?;
    let mut tx = pool.begin().await?;
    #[derive(sqlx::FromRow)]
    struct Cu {
        vat_tu_id: Uuid,
        viec: String,
        kho_id: Uuid,
        kho_den: Option<Uuid>,
        theo_so: Option<f64>,
        nguoi_id: Option<Uuid>,
        tao_luc: chrono::DateTime<chrono::Utc>,
        tu_sheet: bool,
        ten: String,
        ca_dong: serde_json::Value,
    }
    // Khóa vật tư trước, cùng thứ tự với `ghi_phieu`
    let vt: Option<Uuid> = sqlx::query_scalar("SELECT id FROM vat_tu WHERE id = (SELECT vat_tu_id FROM vat_tu_phieu WHERE id = $1) FOR UPDATE").bind(id).fetch_optional(&mut *tx).await?;
    let cu: Option<Cu> = sqlx::query_as(
        "SELECT f.vat_tu_id, f.viec, f.kho_id, f.kho_den, f.theo_so::float8 AS theo_so, f.nguoi_id, f.tao_luc, f.nguon IS NOT NULL AS tu_sheet, v.ten, to_jsonb(f) - 'id' - 'stt' - 'vat_tu_id' - 'khoa_nhap' AS ca_dong \
         FROM vat_tu_phieu f JOIN vat_tu v ON v.id = f.vat_tu_id WHERE f.id = $1 AND f.vat_tu_id = $2",
    )
    .bind(id)
    .bind(vt)
    .fetch_optional(&mut *tx)
    .await?;
    let Some(cu) = cu else { return bao("Dòng này đã được xóa.") };
    if cu.tu_sheet {
        return bao(CUA_SHEET);
    }
    if !han_sua::duoc_sua(u, cu.nguoi_id, cu.tao_luc) {
        return bao(han_sua::HET_HAN);
    }
    let kiem = cu.viec == "KIEM";
    let sl = so("Số lượng", &p.so_luong)?;
    if sl == 0.0 && !kiem {
        return bao("Số lượng phải lớn hơn 0.");
    }
    let dung_cho = chu("Dùng cho", &p.dung_cho, 200)?;
    let ghi_chu = chu("Ghi chú", &p.ghi_chu, 500)?;
    let tinh_trang = if kiem { p.tinh_trang.trim() } else { "" };
    if !tinh_trang.is_empty() && !TINH_TRANG.contains(&tinh_trang) {
        return bao("Tình trạng không hợp lệ.");
    }
    // Số theo sổ của lần đếm gắn với kho lúc đếm nên kiểm kê không đổi kho
    let kho = if kiem { cu.kho_id } else { co_kho(&mut tx, &p.kho).await?.0 };
    let den = if cu.viec == "CHUYEN" { Some(co_kho(&mut tx, &p.kho_den).await?.0) } else { None };
    if den == Some(kho) {
        return bao("Kho chuyển đến phải khác kho lấy ra.");
    }
    let chot = if kiem { chon_chot(&mut tx, cu.vat_tu_id, cu.theo_so, sl, &p.chot).await? } else { "DEM" };
    let mut cac_kho = vec![cu.kho_id, kho];
    cac_kho.extend(cu.kho_den.into_iter().chain(den));
    cac_kho.sort();
    cac_kho.dedup();
    let mut truoc = Vec::new();
    for k in &cac_kho {
        truoc.push(doc::con_o_kho(&mut tx, cu.vat_tu_id, *k).await?.0.unwrap_or(0.0));
    }
    sqlx::query("UPDATE vat_tu_phieu SET so_luong = $2::float8::numeric, kho_id = $3, kho_den = $4, dung_cho = $5, ghi_chu = $6, tinh_trang = $7, chot = $8 WHERE id = $1")
        .bind(id)
        .bind(sl)
        .bind(kho)
        .bind(den)
        .bind(dung_cho)
        .bind(ghi_chu)
        .bind(tinh_trang)
        .bind(chot)
        .execute(&mut *tx)
        .await?;
    if !kiem {
        for (k, truoc) in cac_kho.iter().zip(truoc) {
            let (con, da_kiem) = doc::con_o_kho(&mut tx, cu.vat_tu_id, *k).await?;
            let con = con.unwrap_or(0.0);
            if da_kiem && con < -0.0005 && con < truoc {
                let ten: String = sqlx::query_scalar("SELECT ten FROM vat_tu_kho WHERE id = $1").bind(k).fetch_one(&mut *tx).await?;
                return bao(format!("Sửa như vậy thì {ten} còn {}, không đủ cho các lượt đã xuất.", viet_so(con)));
            }
        }
    }
    tx.commit().await?;
    Ok((id, cu.vat_tu_id, format!("lần {} {}: {}", ten_viec(&cu.viec).to_lowercase(), cu.ten, viet_so(sl)), cu.theo_so, chot, cu.ca_dong))
}

pub async fn ghi_phieu(pool: &PgPool, nguoi: Uuid, ten_nguoi: &str, p: &LuuPhieu) -> Result<(String, Uuid, Option<f64>, String), Loi> {
    let sl = so("Số lượng", &p.so_luong)?;
    let kiem = p.viec == "KIEM";
    if sl == 0.0 && !kiem {
        return bao("Số lượng phải lớn hơn 0.");
    }
    let dung_cho = chu("Dùng cho", &p.dung_cho, 200)?;
    let ghi_chu = chu("Ghi chú", &p.ghi_chu, 500)?;
    let tinh_trang = if kiem { p.tinh_trang.trim() } else { "" };
    if !tinh_trang.is_empty() && !TINH_TRANG.contains(&tinh_trang) {
        return bao("Tình trạng không hợp lệ.");
    }
    let id = Uuid::parse_str(&p.vat_tu).map_err(|_| Loi::Bao("Chọn vật tư trong danh sách.".into()))?;
    let mut tx = pool.begin().await?;
    // Khóa vật tư: hai người cùng xuất thì lần lượt, không xuất quá số còn
    let Some((ten, dvt)) = sqlx::query_as::<_, (String, String)>("SELECT ten, dvt FROM vat_tu WHERE id = $1 FOR UPDATE").bind(id).fetch_optional(&mut *tx).await? else {
        return bao("Vật tư này không còn trong danh sách.");
    };
    let (kho, ten_kho) = co_kho(&mut tx, &p.kho).await?;
    let den = if p.viec == "CHUYEN" { Some(co_kho(&mut tx, &p.kho_den).await?) } else { None };
    if den.as_ref().is_some_and(|d| d.0 == kho) {
        return bao("Kho chuyển đến phải khác kho lấy ra.");
    }
    let (con, da_kiem) = doc::con_o_kho(&mut tx, id, kho).await?;
    // Chưa kiểm kê lần nào thì chưa biết còn bao nhiêu, không chặn
    let con_so = con.unwrap_or(0.0);
    if matches!(p.viec.as_str(), "XUAT" | "CHUYEN") && da_kiem && sl > con_so {
        return bao(format!("{ten_kho} chỉ còn {} {dvt} theo sổ. Thực tế nhiều hơn thì kiểm kê kho này trước.", viet_so(con_so.max(0.0))));
    }
    // Lần đếm đầu ở một kho là số ban đầu của kho đó, không có gì để so
    let theo_so = con.filter(|_| kiem && da_kiem);
    let chot = chon_chot(&mut tx, id, theo_so, sl, &p.chot).await?;
    // `clock_timestamp`: hai phiếu chờ nhau vẫn đúng thứ tự thời gian
    let moi: Uuid = sqlx::query_scalar(
        "INSERT INTO vat_tu_phieu (vat_tu_id, viec, so_luong, kho_id, kho_den, theo_so, tinh_trang, dung_cho, ghi_chu, nguoi_id, nguoi_ten, chot, luc, tao_luc) \
         VALUES ($1, $2, $3::float8::numeric, $4, $5, $6::float8::numeric, $7, $8, $9, $10, $11, $12, clock_timestamp(), clock_timestamp()) RETURNING id",
    )
    .bind(id)
    .bind(&p.viec)
    .bind(sl)
    .bind(kho)
    .bind(den.as_ref().map(|d| d.0))
    .bind(theo_so)
    .bind(tinh_trang)
    .bind(dung_cho)
    .bind(ghi_chu)
    .bind(nguoi)
    .bind(ten_nguoi)
    .bind(chot)
    .fetch_one(&mut *tx)
    .await?;
    tx.commit().await?;
    let lech = theo_so.map_or(0.0, |ts| sl - ts);
    let sl = format!("{} {dvt}", viet_so(sl));
    Ok((
        match (p.viec.as_str(), den) {
            ("NHAP", _) => format!("Đã nhập {} {ten} vào {ten_kho}.", sl.trim()),
            ("XUAT", _) => format!("Đã xuất {} {ten} từ {ten_kho}.", sl.trim()),
            ("CHUYEN", Some(d)) => format!("Đã chuyển {} {ten} từ {ten_kho} sang {}.", sl.trim(), d.1),
            _ if chot == "THIEU" => format!("Đã lưu số đếm {ten} ở {ten_kho}: {} {} {dvt}, cần tìm lại.", if lech < 0.0 { "thiếu" } else { "thừa" }, viet_so(lech.abs())),
            _ if chot == "SO" => format!("Đã chốt {ten} ở {ten_kho} theo sổ: {} {dvt}.", viet_so(theo_so.unwrap_or_default())),
            _ => format!("Đã lưu số đếm {ten} ở {ten_kho}: {}.", sl.trim()),
        },
        moi,
        theo_so,
        chot.to_string(),
    ))
}

/// Quyền `vattu.sua` sửa mọi vật tư; quyền `vattu.them` chỉ sửa vật tư do mình thêm, còn trong hạn.
pub async fn duoc_sua_vat_tu(user: &AuthUser, id: &str) -> Result<bool, ServerFnError> {
    if sua_het(user).await? {
        return Ok(true);
    }
    let Ok(id) = Uuid::parse_str(id) else { return Ok(false) };
    Ok(feature_allowed(user, "vattu.them").await? && han_sua::cua_minh_theo_nhat_ky(crate::server::db::pool(), user, "vat_tu", id).await.map_err(loi_he_thong)?)
}

async fn sua_het(user: &AuthUser) -> Result<bool, ServerFnError> {
    Ok(user.role.can_edit() && feature_allowed(user, "vattu.sua").await?)
}

pub async fn vat_tu(user: &AuthUser, v: &LuuVatTu) -> Result<DaLuu, ServerFnError> {
    let mut v = v.clone();
    if !sua_het(user).await? {
        let duoc = if v.id.is_empty() { feature_allowed(user, "vattu.them").await? } else { duoc_sua_vat_tu(user, &v.id).await? };
        if !duoc {
            return Ok(DaLuu { message: if v.id.is_empty() { "Bạn không được thêm vật tư.".into() } else { format!("{} Vật tư này nhờ Người quản trị sửa.", han_sua::HET_HAN) }, ..Default::default() });
        }
        // Cách tính tồn thuộc quyền `vattu.sua`
        v.cach = match Uuid::parse_str(&v.id) {
            Ok(id) => sqlx::query_scalar("SELECT cach FROM vat_tu WHERE id = $1").bind(id).fetch_optional(&super::du_lieu()).await.map_err(loi_he_thong)?.unwrap_or_default(),
            Err(_) => String::new(),
        };
    }
    let v = &v;
    // Số đang có ghi thành một lần kiểm kê nên cần quyền kiểm kê
    if v.id.is_empty() && !v.so_dang_co.trim().is_empty() && !feature_allowed(user, "vattu.kiem_ghi").await? {
        return Ok(DaLuu { message: "Tài khoản này chưa có quyền kiểm kê, để trống Số đang có.".into(), ..Default::default() });
    }
    let w = routing::writer(NHOM).map_err(ServerFnError::new)?;
    let kq = luu_vat_tu(&w.pool, user.id, &user.full_name, v).await;
    drop(w);
    match kq {
        Ok((message, id, cu)) => {
            let viec = if v.id.is_empty() { "CREATE" } else { "UPDATE" };
            nhat_ky(user.id, Some(id), viec, message.trim_start_matches("Đã ").trim_end_matches('.').replacen("thêm", "Thêm", 1).replacen("lưu", "Sửa", 1), cu).await;
            tra(Ok((message, id, None, String::new())))
        }
        Err(e) => tra(Err(e)),
    }
}

fn trung_ma(e: sqlx::Error, ma: &str) -> Loi {
    match &e {
        sqlx::Error::Database(d) if d.is_unique_violation() => Loi::Bao(format!("Mã {ma} đã có trong danh sách.")),
        _ => Loi::Db(e),
    }
}

pub async fn luu_vat_tu(pool: &PgPool, nguoi: Uuid, ten_nguoi: &str, v: &LuuVatTu) -> Result<(String, Uuid, Option<serde_json::Value>), Loi> {
    let mut ma = chu("Mã", &v.ma, 60)?;
    let ten = chu("Tên", &v.ten, 200)?;
    if ten.is_empty() {
        return bao("Nhập tên vật tư.");
    }
    if !LOAI.iter().any(|l| l.0 == v.loai) {
        return bao("Chọn loại.");
    }
    if !v.cach.is_empty() && ten_cach(&v.cach).is_empty() {
        return bao("Cách tính không hợp lệ.");
    }
    let (quy_cach, nhom, dvt, ghi_chu) = (chu("Quy cách", &v.quy_cach, 300)?, chu("Nhóm", &v.nhom, 60)?, chu("Đơn vị tính", &v.dvt, 30)?, chu("Ghi chú", &v.ghi_chu, 500)?);
    let toi_thieu = if v.toi_thieu.trim().is_empty() { None } else { Some(so("Mức tối thiểu", &v.toi_thieu)?) };
    let mut tx = pool.begin().await?;
    if v.id.is_empty() {
        let dang_co = if v.so_dang_co.trim().is_empty() { None } else { Some((so("Số đang có", &v.so_dang_co)?, co_kho(&mut tx, &v.kho).await?.0)) };
        if ma.is_empty() {
            // Hai người thêm cùng lúc: lần lượt lấy số
            sqlx::query("SELECT pg_advisory_xact_lock(hashtextextended('vat_tu_ma', 0))").execute(&mut *tx).await?;
            let so: i64 = sqlx::query_scalar("SELECT coalesce(max(substring(upper(ma) FROM '^VT-([0-9]{1,9})$')::bigint), 0) + 1 FROM vat_tu").fetch_one(&mut *tx).await?;
            ma = format!("VT-{so:04}");
        }
        let id: Uuid = sqlx::query_scalar("INSERT INTO vat_tu (ma, ten, quy_cach, nhom, loai, dvt, toi_thieu, ghi_chu, cach) VALUES ($1, $2, $3, $4, $5, $6, $7::float8::numeric, $8, $9) RETURNING id")
            .bind(&ma)
            .bind(&ten)
            .bind(quy_cach)
            .bind(nhom)
            .bind(&v.loai)
            .bind(dvt)
            .bind(toi_thieu)
            .bind(ghi_chu)
            .bind(&v.cach)
            .fetch_one(&mut *tx)
            .await
            .map_err(|e| trung_ma(e, &ma))?;
        if let Some((sl, kho)) = dang_co {
            sqlx::query("INSERT INTO vat_tu_phieu (vat_tu_id, viec, so_luong, kho_id, nguoi_id, nguoi_ten) VALUES ($1, 'KIEM', $2::float8::numeric, $3, $4, $5)")
                .bind(id)
                .bind(sl)
                .bind(kho)
                .bind(nguoi)
                .bind(ten_nguoi)
                .execute(&mut *tx)
                .await?;
        }
        tx.commit().await?;
        return Ok((format!("Đã thêm vật tư {ma} · {ten}."), id, None));
    }
    let id = Uuid::parse_str(&v.id).map_err(|_| Loi::Bao("Không tìm thấy vật tư này.".into()))?;
    let cu: Option<(serde_json::Value, i32)> = sqlx::query_as("SELECT to_jsonb(v) - 'id' - 'tao_luc' - 'ban', ban FROM vat_tu v WHERE id = $1 FOR UPDATE").bind(id).fetch_optional(&mut *tx).await?;
    let Some((cu, ban)) = cu else { return bao("Vật tư này không còn trong danh sách.") };
    if ban != v.ban {
        return bao("Có người vừa sửa vật tư này. Tải lại trang rồi sửa tiếp.");
    }
    if ma.is_empty() {
        return bao("Nhập mã.");
    }
    sqlx::query("UPDATE vat_tu SET ma = $2, ten = $3, quy_cach = $4, nhom = $5, loai = $6, dvt = $7, toi_thieu = $8::float8::numeric, ghi_chu = $9, cach = $10, ban = ban + 1 WHERE id = $1")
        .bind(id)
        .bind(&ma)
        .bind(&ten)
        .bind(quy_cach)
        .bind(nhom)
        .bind(&v.loai)
        .bind(dvt)
        .bind(toi_thieu)
        .bind(ghi_chu)
        .bind(&v.cach)
        .execute(&mut *tx)
        .await
        .map_err(|e| trung_ma(e, &ma))?;
    tx.commit().await?;
    Ok((format!("Đã lưu vật tư {ma} · {ten}."), id, Some(cu)))
}

pub async fn xoa(user: &AuthUser, id: &str) -> Result<MutationResult, ServerFnError> {
    let w = routing::writer(NHOM).map_err(ServerFnError::new)?;
    let kq = xoa_vat_tu(&w.pool, id).await;
    drop(w);
    match kq {
        Ok((id, chu, cu)) => {
            nhat_ky(user.id, Some(id), "DELETE", format!("Xóa vật tư {chu}"), Some(cu)).await;
            tra_gon(Ok(format!("Đã xóa vật tư {chu}.")))
        }
        Err(e) => tra_gon(Err(e)),
    }
}

pub async fn xoa_vat_tu(pool: &PgPool, id: &str) -> Result<(Uuid, String, serde_json::Value), Loi> {
    let id = Uuid::parse_str(id).map_err(|_| Loi::Bao("Không tìm thấy vật tư này.".into()))?;
    let mut tx = pool.begin().await?;
    let cu: Option<(String, String, serde_json::Value, i64, i64)> = sqlx::query_as(
        "SELECT ma, ten, to_jsonb(v) - 'id' - 'ban', (SELECT count(*) FROM vat_tu_phieu WHERE vat_tu_id = v.id), (SELECT count(*) FROM vat_tu_anh WHERE vat_tu_id = v.id) \
         FROM vat_tu v WHERE id = $1 FOR UPDATE",
    )
    .bind(id)
    .fetch_optional(&mut *tx)
    .await?;
    let Some((ma, ten, cu, so_phieu, so_anh)) = cu else { return bao("Vật tư này đã được xóa.") };
    sqlx::query("DELETE FROM vat_tu WHERE id = $1").bind(id).execute(&mut *tx).await?;
    tx.commit().await?;
    Ok((id, format!("{ma} · {ten} (kèm {so_phieu} lần nhập, xuất, kiểm kê và {so_anh} ảnh)"), cu))
}

pub async fn xoa_phieu(user: &AuthUser, id: &str) -> Result<MutationResult, ServerFnError> {
    let Ok(id) = Uuid::parse_str(id) else { return Ok(MutationResult::failure("Không tìm thấy dòng này.")) };
    let w = routing::writer(NHOM).map_err(ServerFnError::new)?;
    let cu: Option<(Uuid, String, String, f64, serde_json::Value)> = sqlx::query_as(
        "DELETE FROM vat_tu_phieu f USING vat_tu v WHERE v.id = f.vat_tu_id AND f.id = $1 AND f.nguon IS NULL \
         RETURNING v.id, f.viec, v.ma || ' · ' || v.ten, f.so_luong::float8, to_jsonb(f) - 'id' - 'stt' - 'vat_tu_id' - 'khoa_nhap'",
    )
    .bind(id)
    .fetch_optional(&w.pool)
    .await
    .map_err(loi_he_thong)?;
    drop(w);
    let Some((vt, viec, ten, sl, cu)) = cu else {
        let con: Option<Uuid> = sqlx::query_scalar("SELECT id FROM vat_tu_phieu WHERE id = $1").bind(id).fetch_optional(&super::du_lieu()).await.map_err(loi_he_thong)?;
        return Ok(MutationResult::failure(if con.is_some() { CUA_SHEET } else { "Dòng này đã được xóa." }));
    };
    nhat_ky(user.id, Some(vt), "DELETE", format!("Xóa một lần {} {}: {ten}", ten_viec(&viec).to_lowercase(), viet_so(sl)), Some(cu)).await;
    tra_gon(Ok("Đã xóa, số còn đã tính lại.".into()))
}

pub async fn kho(user: &AuthUser, id: &str, ten: &str) -> Result<MutationResult, ServerFnError> {
    let w = routing::writer(NHOM).map_err(ServerFnError::new)?;
    let kq = luu_kho(&w.pool, id, ten).await;
    drop(w);
    if let Ok(m) = &kq {
        let viec = if id.is_empty() { "CREATE" } else if ten.trim().is_empty() { "DELETE" } else { "UPDATE" };
        nhat_ky(user.id, None, viec, m.trim_start_matches("Đã ").trim_end_matches('.').to_string(), None).await;
    }
    tra_gon(kq)
}

pub async fn luu_kho(pool: &PgPool, id: &str, ten: &str) -> Result<String, Loi> {
    let ten = chu("Tên kho", ten, 60)?;
    let trung = |e: sqlx::Error| match &e {
        sqlx::Error::Database(d) if d.is_unique_violation() => Loi::Bao(format!("Kho {ten} đã có.")),
        _ => Loi::Db(e),
    };
    if id.is_empty() {
        if ten.is_empty() {
            return bao("Nhập tên kho.");
        }
        sqlx::query("INSERT INTO vat_tu_kho (ten) VALUES ($1)").bind(&ten).execute(pool).await.map_err(trung)?;
        return Ok(format!("Đã thêm kho {ten}."));
    }
    let id = Uuid::parse_str(id).map_err(|_| Loi::Bao("Không tìm thấy kho này.".into()))?;
    if ten.is_empty() {
        // Khóa ngoại của phiếu chặn xóa kho đang có lịch sử
        return match sqlx::query_scalar::<_, String>("DELETE FROM vat_tu_kho WHERE id = $1 RETURNING ten").bind(id).fetch_optional(pool).await {
            Ok(Some(cu)) => Ok(format!("Đã xóa kho {cu}.")),
            Ok(None) => bao("Kho này đã được xóa."),
            Err(sqlx::Error::Database(d)) if d.is_foreign_key_violation() => bao("Kho này đã có phiếu, không xóa được."),
            Err(e) => Err(Loi::Db(e)),
        };
    }
    let mut tx = pool.begin().await?;
    let cu: Option<String> = sqlx::query_scalar("SELECT ten FROM vat_tu_kho WHERE id = $1 FOR UPDATE").bind(id).fetch_optional(&mut *tx).await?;
    let Some(cu) = cu else { return bao("Kho này đã được xóa.") };
    sqlx::query("UPDATE vat_tu_kho SET ten = $2 WHERE id = $1").bind(id).bind(&ten).execute(&mut *tx).await.map_err(trung)?;
    tx.commit().await?;
    Ok(format!("Đã đổi tên kho {cu} thành {ten}."))
}

/// Chọn cách tính tồn cho một loại hoặc một nhóm. Chỉ áp dụng từ lần kiểm kê sau, số đang có không đổi.
pub async fn cach(user: &AuthUser, loai: &str, nhom: &str, cach: &str) -> Result<MutationResult, ServerFnError> {
    if ten_loai(loai).is_empty() || (!cach.is_empty() && ten_cach(cach).is_empty()) {
        return Ok(MutationResult::failure("Cách tính không hợp lệ."));
    }
    let nhom = clean(nhom);
    let w = routing::writer(NHOM).map_err(ServerFnError::new)?;
    luu_cach(&w.pool, loai, &nhom, cach).await.map_err(loi_he_thong)?;
    drop(w);
    let ai = if nhom.is_empty() { ten_loai(loai).to_string() } else { format!("{}, nhóm {nhom}", ten_loai(loai)) };
    let ten = if !cach.is_empty() { ten_cach(cach) } else if nhom.is_empty() { "mặc định" } else { "theo loại" };
    nhat_ky(user.id, None, "UPDATE", format!("Cách tính tồn của {ai}: {ten}"), None).await;
    tra_gon(Ok(format!("{ai}: {}.", ten.to_lowercase())))
}

pub async fn luu_cach(p: &PgPool, loai: &str, nhom: &str, cach: &str) -> Result<(), sqlx::Error> {
    let q = if cach.is_empty() { "DELETE FROM vat_tu_cach WHERE loai = $1 AND nhom = $2 AND $3 = ''" } else { "INSERT INTO vat_tu_cach (loai, nhom, cach) VALUES ($1, $2, $3) ON CONFLICT (loai, nhom) DO UPDATE SET cach = excluded.cach" };
    sqlx::query(q).bind(loai).bind(nhom).bind(cach).execute(p).await?;
    Ok(())
}

/// Nội dung cho nhật ký khi đưa dữ liệu từ Sheet vào.
pub async fn nhat_ky_nhap(user: &AuthUser, ten_tab: &str, k: &KetQuaDoc) {
    let chu = format!("Đưa dữ liệu Vật tư từ tab {ten_tab}: {} vật tư mới, {} lượt kiểm kê, {} lượt nhập, {} lượt xuất", k.them, k.kiem, k.nhap, k.xuat);
    nhat_ky(user.id, None, "IMPORT", chu, Some(json!({ "bo_qua": k.bo.len() }))).await;
}
