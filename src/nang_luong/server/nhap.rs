//! Form Thêm ngày / Sửa số liệu: kiểm rồi đưa vào hàng chờ ghi Sheet. Số trong app chỉ đổi sau khi Sheet đã đổi.

use chrono::{Datelike, NaiveDate};
use leptos::prelude::ServerFnError;
use serde_json::{json, Value};
use sqlx::types::Uuid;
use sqlx::PgPool;

use super::doc_sheet::{doc_so, O};
use super::ghi::{hien, mo_ta, Nhap};
use super::{loi_he_thong, NHOM};
use crate::api::auth::{feature_allowed, require_user};
use crate::server::han_sua;
use crate::server::auth::users::AuthUser;
use crate::api::equipment::MutationResult;
use crate::api::ghep_cot::la_cot;
use crate::nang_luong::api::{DongCho, NgayTruoc, NhapNgay};
use crate::nang_luong::cot::{FileNangLuong, FILES};
use crate::server::auto_plan::today_vn;
use crate::server::databases::routing;
use crate::server::ghi_sheet::ghi::{ngay_hien, nhat_ky};
use crate::server::ghi_sheet::hang_cho::{self, Viec, ViecMoi};
use crate::server::ghi_sheet::ghi_nen;
use crate::server::import::text::clean;

/// Tính năng "Nhập, sửa số liệu": quyền xem trang thôi thì chưa được nhập.
const NHAP: &str = "nangluong.nhap";
/// Số lớn hơn mức này chắc chắn gõ nhầm (và vượt cỡ số hiển thị được).
const SO_TOI_DA: f64 = 1e12;

async fn duoc_nhap(toi: &AuthUser, f: &FileNangLuong) -> Result<bool, ServerFnError> {
    Ok(feature_allowed(toi, NHAP).await? && feature_allowed(toi, f.feature).await?)
}

fn file(slug: &str) -> Result<&'static FileNangLuong, ServerFnError> {
    FILES.iter().find(|f| f.slug == slug).ok_or_else(|| ServerFnError::new("Trang không hợp lệ."))
}

/// Nguồn nhận ngày mới: file duy nhất đang bật, hoặc file Admin chọn "Nhận dòng mới".
pub async fn nguon_nhap(pool: &PgPool, f: &FileNangLuong) -> Result<Option<Uuid>, sqlx::Error> {
    sqlx::query_scalar("SELECT nguon_nhan_dong($1)").bind(f.kind).fetch_one(pool).await
}

/// Vì sao chưa nhập được trong app: nút thêm ngày không tự biến mất mà không có lời nào (người dùng 29/12/2026).
/// `du_cot`: file có cột chỉ số để ghi. `None` = nhập được.
pub async fn vi_sao_khong_nhap(pool: &PgPool, f: &FileNangLuong, du_cot: bool) -> Result<Option<&'static str>, sqlx::Error> {
    let (co, bat, nhan): (i64, i64, Option<Uuid>) =
        sqlx::query_as("SELECT count(*), count(*) FILTER (WHERE is_active), nguon_nhan_dong($1) FROM sheet_sources WHERE kind = $1").bind(f.kind).fetch_one(pool).await?;
    Ok(match (co, bat, nhan) {
        (0, ..) => Some("Chưa nối file Google Sheet"),
        (_, 0, _) => Some("File Google Sheet đang tắt"),
        (.., None) => Some("Chưa chọn file nhận dòng mới"),
        _ if !du_cot => Some("File không có cột chỉ số"),
        _ => None,
    })
}

pub async fn dang_cho(pool: &PgPool, f: &FileNangLuong) -> Result<Vec<DongCho>, sqlx::Error> {
    type Dong = (Uuid, String, String, String, String, String, String, String);
    let ds: Vec<Dong> = sqlx::query_as(
        "SELECT id, viec, ma, khoa, cu, moi, trang_thai, loi FROM sheet_cho_ghi \
         WHERE kind = $1 AND trang_thai IN ('CHO_GHI', 'CHO_DUYET', 'XUNG_DOT') ORDER BY ma DESC, khoa",
    )
    .bind(f.kind)
    .fetch_all(pool)
    .await?;
    let o = f.o_nhap();
    Ok(ds
        .into_iter()
        .map(|(id, viec, ma, khoa, cu, moi, trang_thai, loi)| {
            let noi_dung = match o.iter().find(|o| o.khoa == khoa) {
                Some(o) => format!("{}: {} → {}", o.ten, hien(o, &cu), hien(o, &moi)),
                None => moi,
            };
            DongCho { id: id.to_string(), ngay: ngay_hien(&ma), moi: viec == "THEM", xung_dot: trang_thai == "XUNG_DOT", noi_dung, loi, cua_minh: false }
        })
        .collect())
}

/// Các ngày ("24/12/2026") do người này nhập trong app, còn trong hạn sửa.
pub async fn ngay_cua_minh(pool: &PgPool, f: &FileNangLuong, toi: &AuthUser) -> Result<Vec<String>, sqlx::Error> {
    let ma: Vec<String> = sqlx::query_scalar("SELECT ma FROM sheet_cho_ghi WHERE kind = $1 AND viec = 'THEM' AND trang_thai <> 'BO' AND nguoi = $2 AND luc >= $3")
        .bind(f.kind)
        .bind(toi.id)
        .bind(han_sua::tu_luc())
        .fetch_all(pool)
        .await?;
    Ok(ma.iter().map(|m| ngay_hien(m)).collect())
}

/// Số người dùng gõ → dạng máy. "3.379" hiểu là 3379 như lúc đọc Sheet.
fn so_go(v: &str) -> Option<String> {
    match doc_so(Some(&Value::String(v.to_string()))) {
        O::Trong => Some(String::new()),
        O::So(x) | O::Doan(x) if x >= 0.0 => Some(x.to_string()),
        _ => None,
    }
}

type DongApp = (NaiveDate, String, Vec<Option<f64>>, Uuid);

/// Kiểm và đưa vào hàng chờ. `Ok(true)` = có ngày mới cần ghi ngay.
pub async fn luu(pool: &PgPool, f: &'static FileNangLuong, nguoi: Uuid, ten_nguoi: &str, n: &NhapNgay) -> Result<(MutationResult, bool), sqlx::Error> {
    let hong = |m: String| Ok((MutationResult::failure(m), false));
    let Some(source) = nguon_nhap(pool, f).await? else {
        return hong(format!("Chưa rõ ghi vào file {} nào: cần một nguồn đang bật ở Cài đặt › Cài đặt dữ liệu, nhiều file thì chọn file Nhận dòng mới.", f.ten));
    };
    let Some(ngay) = n.ngay.parse::<NaiveDate>().ok().filter(|d| d.year() >= 2000) else { return hong("Ngày không hợp lệ.".into()) };
    if ngay > today_vn() {
        return hong("Ngày này chưa tới.".into());
    }
    // Ngày mới: Sự kiện, Số line sảnh tự lấy từ Lịch tiệc, không nhận gõ tay
    let tu_lich = super::kiem::cai_dat(pool).await?.tu_ngay;
    let cac_o: Vec<_> = f.o_nhap().into_iter().filter(|o| o.bat_buoc || ngay < tu_lich).collect();
    // Nhiều file đang bật: ngày đã có thì sửa ở đúng file có ngày đó
    let nguon = hang_cho::nguon_bat(pool, f.kind).await?;
    let co: Option<DongApp> = sqlx::query_as("SELECT ngay, su_kien, so, source_id FROM nang_luong_ngay WHERE source_id = ANY($1) AND loai = $2 AND ngay = $3 ORDER BY ghi_luc DESC, source_id LIMIT 1")
        .bind(nguon.iter().map(|s| s.id).collect::<Vec<_>>())
        .bind(f.kind)
        .bind(ngay)
        .fetch_optional(&routing::pool_or(NHOM, pool))
        .await?;
    let source = co.as_ref().map_or(source, |d| d.3);
    // Ô không có cột trong file thì không có chỗ ghi
    let ghep = nguon.iter().find(|s| s.id == source).map(|s| s.ghep_cot.0.clone()).unwrap_or_default();
    let (cac_o, khong_cot): (Vec<_>, Vec<_>) = cac_o.into_iter().partition(|o| ghep.is_empty() || ghep.get(o.sheet).is_some_and(|v| la_cot(v)));
    if let Some(o) = khong_cot.iter().find(|o| n.o.get(&o.khoa).is_some_and(|v| !clean(v).is_empty())) {
        return hong(format!("File không có cột {}, app không ghi được ô này.", o.ten));
    }
    if !cac_o.iter().any(|o| o.bat_buoc) {
        return hong("File không có cột chỉ số nào, app không nhập được trang này.".into());
    }
    let mut nhap = Nhap::new();
    for o in &cac_o {
        let go = n.o.get(&o.khoa).map(|v| clean(v)).unwrap_or_default();
        let v = if o.so.is_some() { so_go(&go) } else { Some(go) };
        let Some(v) = v else { return hong(format!("{} phải là số, không âm.", o.ten)) };
        if o.so.is_some() && v.parse::<f64>().is_ok_and(|x| x > SO_TOI_DA) {
            return hong(format!("{} quá lớn, kiểm tra lại số vừa nhập.", o.ten));
        }
        if v.chars().count() > 500 {
            return hong(format!("{} dài quá 500 ký tự.", o.ten));
        }
        if o.bat_buoc && v.is_empty() {
            return hong(format!("Nhập {}.", o.ten));
        }
        nhap.insert(o.khoa.clone(), v);
    }
    let ma = ngay.to_string();
    let hien_ngay = ngay_hien(&ma);
    let viec = |v: &str, khoa: &str, cu: String, moi: String, du_lieu: Option<Value>| Viec {
        id: Uuid::nil(),
        source_id: Some(source),
        kind: f.kind.into(),
        viec: v.into(),
        ma: ma.clone(),
        khoa: khoa.into(),
        cu,
        moi,
        tren_sheet: String::new(),
        du_lieu,
        so_ban: None,
        trang_thai: if v == "THEM" { "CHO_GHI" } else { "CHO_DUYET" }.into(),
    };
    let ds = match (n.sua, co) {
        (false, Some(_)) => return hong(format!("Ngày {hien_ngay} đã có số liệu. Bấm Sửa ở dòng đó.")),
        (true, None) => return hong("Ngày này không còn số liệu trong app. Hãy tải lại trang.".into()),
        (false, None) => vec![viec("THEM", "", String::new(), mo_ta(f, &nhap), Some(json!({ "o": nhap, "nguoi": ten_nguoi })))],
        (true, Some((_, su_kien, so, _))) => {
            let mut ds = Vec::new();
            for o in &cac_o {
                let cu = match o.so {
                    Some(k) => so.get(k).copied().flatten().map(|x| x.to_string()).unwrap_or_default(),
                    None => su_kien.clone(),
                };
                let moi = nhap.remove(&o.khoa).unwrap_or_default();
                if cu != moi {
                    ds.push(viec("SUA", &o.khoa, cu, moi, None));
                }
            }
            ds
        }
    };
    if n.sua {
        // Đổi về đúng số đang có trên Sheet: thôi không sửa nữa
        let con: Vec<String> = ds.iter().map(|v| v.khoa.clone()).collect();
        let bo = sqlx::query(
            "UPDATE sheet_cho_ghi SET trang_thai = 'BO', nguoi_duyet = $4, xong_luc = now() \
             WHERE kind = $1 AND ma = $2 AND viec = 'SUA' AND khoa <> ALL($3) AND trang_thai IN ('CHO_DUYET', 'XUNG_DOT')",
        )
        .bind(f.kind)
        .bind(&ma)
        .bind(&con)
        .bind(nguoi)
        .execute(pool)
        .await?
        .rows_affected();
        if ds.is_empty() {
            let m = if bo > 0 { "Đã bỏ phần sửa đang chờ duyệt." } else { "Không có gì thay đổi." };
            return Ok((MutationResult { ok: true, message: m.into(), code: String::new() }, false));
        }
    }
    // Hai người lưu cùng lúc: người sau phải thấy dòng của người trước
    static LUOT: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());
    let _luot = LUOT.lock().await;
    if !n.sua {
        // Thêm lại ngày đang chờ ghi sẽ đè số người trước vừa nhập
        let cho: Option<(String, String)> = sqlx::query_as(
            "SELECT c.moi, coalesce(u.full_name, '') FROM sheet_cho_ghi c LEFT JOIN users u ON u.id = c.nguoi \
             WHERE c.kind = $1 AND c.ma = $2 AND c.viec = 'THEM' AND c.trang_thai IN ('CHO_GHI', 'CHO_DUYET', 'XUNG_DOT')",
        )
        .bind(f.kind)
        .bind(&ma)
        .fetch_optional(pool)
        .await?;
        if let Some((moi, ai)) = cho {
            return hong(format!("Ngày {hien_ngay} đã có số đang chờ ghi lên Sheet ({ai} nhập: {moi}). Đợi ghi xong rồi bấm Sửa; dòng báo lỗi hoặc xung đột thì bấm Bỏ rồi nhập lại."));
        }
    }
    // Một ngày nhiều chỉ số: được hết hoặc không gì
    let mut tx = pool.begin().await?;
    for v in &ds {
        let moi = ViecMoi {
            source_id: v.source_id,
            kind: f.kind,
            viec: &v.viec,
            ma: &v.ma,
            khoa: &v.khoa,
            cu: &v.cu,
            moi: &v.moi,
            du_lieu: v.du_lieu.clone(),
            trang_thai: &v.trang_thai,
            nguoi,
        };
        hang_cho::them(&mut tx, moi).await?;
    }
    tx.commit().await?;
    if let Err(e) = nhat_ky(pool, nguoi, if n.sua { "Sửa số liệu Năng Lượng, chờ duyệt" } else { "Nhập số liệu Năng Lượng" }, &ds).await {
        tracing::error!("nang_luong: ghi nhật ký: {e}");
    }
    let message = if n.sua { format!("Đã gửi phần sửa ngày {hien_ngay}, chờ duyệt.") } else { format!("Đã lưu {hien_ngay} · {}. Đang ghi lên Sheet.", ds[0].moi) };
    Ok((MutationResult { ok: true, message, code: String::new() }, !n.sua))
}

pub async fn bam_luu(n: NhapNgay) -> Result<MutationResult, ServerFnError> {
    let f = file(&n.loai)?;
    let toi = require_user().await?;
    if !duoc_nhap(&toi, f).await? {
        return Ok(MutationResult::failure("Bạn không có quyền nhập số liệu trang này."));
    }
    let pool = crate::server::db::pool();
    if n.sua && !toi.role.can_edit() && !ngay_cua_minh(pool, f, &toi).await.map_err(loi_he_thong)?.contains(&ngay_hien(&n.ngay)) {
        return Ok(MutationResult::failure("Bạn chỉ sửa được ngày do mình nhập, tới 24h ngày hôm sau."));
    }
    let (r, ghi) = luu(pool, f, toi.id, &toi.full_name, &n).await.map_err(loi_he_thong)?;
    if ghi {
        ghi_nen(pool, f.kind);
    }
    Ok(r)
}

/// Số của ngày gần nhất trước `ngay`, để người nhập so chỉ số.
pub async fn ngay_truoc(loai: String, ngay: String) -> Result<Option<NgayTruoc>, ServerFnError> {
    let f = file(&loai)?;
    let Ok(ngay) = ngay.parse::<NaiveDate>() else { return Ok(None) };
    if !duoc_nhap(&require_user().await?, f).await? {
        return Ok(None);
    }
    let pool = crate::server::db::pool();
    let bat: Vec<Uuid> = hang_cho::nguon_bat(pool, f.kind).await.map_err(loi_he_thong)?.iter().map(|s| s.id).collect();
    let d: Option<(NaiveDate, Vec<Option<f64>>)> =
        sqlx::query_as("SELECT ngay, so FROM nang_luong_ngay WHERE source_id = ANY($1) AND loai = $2 AND ngay < $3 ORDER BY ngay DESC, ghi_luc DESC LIMIT 1")
            .bind(&bat)
            .bind(f.kind)
            .bind(ngay)
            .fetch_optional(&routing::pool_or(NHOM, pool))
            .await
            .map_err(loi_he_thong)?;
    Ok(d.map(|(ngay, so)| NgayTruoc { ngay: ngay.format("%d/%m/%Y").to_string(), so }))
}

pub async fn bo(id: String) -> Result<MutationResult, ServerFnError> {
    let toi = require_user().await?;
    let Ok(id) = id.parse::<Uuid>() else { return Ok(MutationResult::failure("Dòng không hợp lệ.")) };
    let mut duoc = Vec::new();
    for f in &FILES {
        if duoc_nhap(&toi, f).await? {
            duoc.push(f.kind.to_string());
        }
    }
    // Không xen với lượt đang ghi dòng này
    let _khoa = crate::server::ghi_sheet::khoa().await;
    let n = sqlx::query("UPDATE sheet_cho_ghi SET trang_thai = 'BO', nguoi_duyet = $3, xong_luc = now() WHERE id = $1 AND kind = ANY($2) AND viec = 'THEM' AND trang_thai IN ('CHO_GHI', 'XUNG_DOT') AND ($4 OR (nguoi = $3 AND luc >= $5))")
        .bind(id)
        .bind(duoc)
        .bind(toi.id)
        .bind(toi.role.can_edit())
        .bind(han_sua::tu_luc())
        .execute(crate::server::db::pool())
        .await
        .map_err(loi_he_thong)?
        .rows_affected();
    Ok(if n > 0 { MutationResult { ok: true, message: "Đã bỏ số liệu chưa ghi.".into(), code: String::new() } } else { MutationResult::failure("Dòng này đã được ghi lên Sheet hoặc đã bỏ.") })
}
