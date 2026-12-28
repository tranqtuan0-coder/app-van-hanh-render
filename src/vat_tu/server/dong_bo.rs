//! Đồng bộ nguồn Google Sheet của Vật tư (Cài đặt dữ liệu › Vật tư). Mỗi nguồn một tab, app tự nhận là Danh mục, Kiểm kê hay
//! Nhập, Xuất theo tiêu đề cột (`nhap_sheet::kieu_bang`). App chỉ đọc Sheet của nguồn.
//!
//! - Vật tư: mã chưa có thì thêm; mã đã có thì chỉ điền ô còn trống, không đè số liệu đã sửa trong app, không xóa.
//! - Lượt nhập, xuất, kiểm kê: giống hệt Sheet. Lượt nhập trong app và lượt của nguồn khác không đụng tới.

use std::collections::{BTreeMap, HashMap, HashSet};

use chrono::NaiveDate;
use leptos::prelude::ServerFnError;
use sqlx::types::Uuid;
use sqlx::PgPool;

use super::nhap_sheet::{self as nhap, Bang, Luot, Muc};
use super::NHOM;
use crate::server::auto_plan::today_vn;
use crate::server::databases::routing;
use crate::server::nguon_chung::{self, can_xac_nhan, doc_chu, luu, luu_y};
use crate::server::sheet_sources::SheetSourceRow;
use crate::server::sheet_sync::db::SyncError;
use crate::server::sheets::{column_letter, range_tab};
use crate::server::sync_lock::{self, SyncTarget};
use crate::api::sheet_sources::{HeaderReport, VAT_TU};
use crate::api::sheet_sync::{SyncColumn, SyncLine, SyncPreview, MAX_LIST};
use crate::vat_tu::logic::{gon, viet_so};

/// Từ số lượt này trở lên mà mất hơn một nửa thì phải có người xác nhận.
const XOA_NHIEU_TU: usize = 20;

fn ten_viec(v: &str) -> &'static str {
    match v {
        "KIEM" => "Kiểm kê",
        "NHAP" => "Nhập",
        _ => "Xuất",
    }
}

/// Khóa của từng lượt trong nguồn. `khac` = khóa nguồn khác đang giữ: hai tab cùng ghi một lượt nhập, xuất y hệt là hai lượt
/// nên lấy số thứ tự kế tiếp; kiểm kê y hệt thì là một lần đếm.
fn dat_khoa(ds: &[Luot], khac: &HashSet<String>) -> Vec<String> {
    let mut dem = HashMap::new();
    ds.iter()
        .map(|l| loop {
            let k = nhap::khoa_nhap(l, &mut dem);
            if l.viec == "KIEM" || !khac.contains(&k) {
                break k;
            }
        })
        .collect()
}

/// Mã có hai tên nhưng tên nào trên Sheet cũng đã có ở lượt đưa vào trước đó: là món Admin từng xác nhận, hoặc vật tư đổi tên trong app.
fn cung_mon(b: &Bang, khoa: &[String], da_co: &HashSet<String>) -> HashSet<String> {
    let mut ten: HashMap<String, (HashSet<String>, HashSet<String>)> = HashMap::new();
    for (l, k) in b.luot.iter().zip(khoa).filter(|x| !x.0.muc.ten.is_empty()) {
        let t = ten.entry(l.muc.ma.to_uppercase()).or_default();
        if da_co.contains(k) { &mut t.0 } else { &mut t.1 }.insert(gon(&l.muc.ten));
    }
    ten.into_iter().filter(|(_, (cu, moi))| !cu.is_empty() && moi.is_subset(cu)).map(|x| x.0).collect()
}

fn dong_luot(l: &Luot) -> SyncLine {
    SyncLine { code: l.muc.ma.clone(), text: format!("{} {} · {} · {} · {}", ten_viec(l.viec), viet_so(l.so), l.muc.ten, l.kho, l.luc.format("%d/%m/%Y")) }
}

/// So bảng của nguồn với app; `ghi` = lưu luôn, trong một giao dịch.
pub async fn chay_bang(pool: &PgPool, nguon: Uuid, mut b: Bang, ghi: bool, xac_nhan: bool) -> Result<SyncPreview, SyncError> {
    let mut tx = pool.begin().await?;
    if !sync_lock::try_xact(&mut tx, SyncTarget::VatTu).await? {
        return Err(SyncError::Busy);
    }
    // Cùng khóa với màn đưa vào một lần và thêm vật tư
    sqlx::query("SELECT pg_advisory_xact_lock(hashtextextended('vat_tu_ma', 0))").execute(&mut *tx).await?;
    let ten_co: HashMap<String, String> = sqlx::query_as::<_, (String, String)>("SELECT upper(ma), ten FROM vat_tu").fetch_all(&mut *tx).await?.into_iter().collect();
    nhap::quy_ma(&mut b, ten_co.keys());
    let cu: Vec<(Uuid, String, Option<Uuid>)> = sqlx::query_as("SELECT id, khoa_nhap, nguon FROM vat_tu_phieu WHERE khoa_nhap IS NOT NULL").fetch_all(&mut *tx).await?;
    let cua_khac: HashSet<String> = cu.iter().filter(|c| c.2.is_some_and(|n| n != nguon)).map(|c| c.1.clone()).collect();
    let da_co: HashSet<String> = cu.iter().map(|c| c.1.clone()).collect();

    // Khóa tính trước khi bỏ lượt chưa rõ: lượt đã vào app mà nay chưa rõ thì để nguyên, không coi là đã mất trên Sheet
    b.luot.sort_by_key(|l| (l.luc, l.viec == "KIEM"));
    let khoa = dat_khoa(&b.luot, &cua_khac);
    let tren_sheet: HashSet<String> = khoa.iter().cloned().collect();
    let theo_dong: HashMap<(usize, &'static str), String> = b.luot.iter().zip(&khoa).map(|(l, k)| ((l.dong, l.viec), k.clone())).collect();
    let cung = cung_mon(&b, &khoa, &da_co);
    let tong_dong = b.luot.len() + b.muc.len() + b.bo.len();
    let hai_ten = nhap::doi_chieu(&mut b, &ten_co, &cung);

    let mut thay = HashSet::new();
    let moi: Vec<(String, &Luot)> =
        b.luot.iter().map(|l| (theo_dong[&(l.dong, l.viec)].clone(), l)).filter(|(k, _)| !da_co.contains(k) && thay.insert(k.clone())).collect();
    let nhan: Vec<Uuid> = cu.iter().filter(|c| c.2.is_none() && tren_sheet.contains(&c.1)).map(|c| c.0).collect();
    let cua_minh: Vec<&(Uuid, String, Option<Uuid>)> = cu.iter().filter(|c| c.2 == Some(nguon)).collect();
    let mat: Vec<Uuid> = cua_minh.iter().filter(|c| !tren_sheet.contains(&c.1)).map(|c| c.0).collect();

    let mut muc: BTreeMap<String, Muc> = BTreeMap::new();
    for m in &b.muc {
        let co = muc.entry(m.ma.to_uppercase()).or_insert_with(|| m.clone());
        if gon(&co.ten) == gon(&m.ten) {
            for (a, b) in [(&mut co.quy_cach, &m.quy_cach), (&mut co.nhom, &m.nhom), (&mut co.dvt, &m.dvt), (&mut co.ghi_chu, &m.ghi_chu)] {
                if a.is_empty() {
                    a.clone_from(b);
                }
            }
        }
    }
    let (co_roi, them): (Vec<_>, Vec<_>) = muc.into_iter().partition(|(ma, _)| ten_co.contains_key(ma));
    let (co_roi, them): (Vec<Muc>, Vec<Muc>) = (co_roi.into_iter().map(|x| x.1).collect(), them.into_iter().map(|x| x.1).collect());

    // Lưu, rồi hủy nếu chỉ xem trước: hai lần cùng một đường tính nên số xem trước khớp số lưu
    let cot = |ds: &[Muc], f: fn(&Muc) -> &String| ds.iter().map(|m| f(m).clone()).collect::<Vec<String>>();
    let dien = sqlx::query(
        "UPDATE vat_tu v SET quy_cach = CASE WHEN v.quy_cach = '' THEN x.q ELSE v.quy_cach END, nhom = CASE WHEN v.nhom = '' THEN x.n ELSE v.nhom END, \
                dvt = CASE WHEN v.dvt = '' THEN x.d ELSE v.dvt END, ghi_chu = CASE WHEN v.ghi_chu = '' THEN x.g ELSE v.ghi_chu END, ban = v.ban + 1 \
         FROM unnest($1::text[], $2::text[], $3::text[], $4::text[], $5::text[]) x(ma, q, n, d, g) \
         WHERE upper(v.ma) = upper(x.ma) AND ((v.quy_cach = '' AND x.q <> '') OR (v.nhom = '' AND x.n <> '') OR (v.dvt = '' AND x.d <> '') OR (v.ghi_chu = '' AND x.g <> ''))",
    )
    .bind(cot(&co_roi, |m| &m.ma))
    .bind(cot(&co_roi, |m| &m.quy_cach))
    .bind(cot(&co_roi, |m| &m.nhom))
    .bind(cot(&co_roi, |m| &m.dvt))
    .bind(cot(&co_roi, |m| &m.ghi_chu))
    .execute(&mut *tx)
    .await?
    .rows_affected() as usize;
    let ten_mat: Vec<String> = sqlx::query_scalar(
        "SELECT v.ma || ' · ' || CASE f.viec WHEN 'KIEM' THEN 'Kiểm kê ' WHEN 'NHAP' THEN 'Nhập ' ELSE 'Xuất ' END || f.so_luong::float8 || ' · ' || k.ten || ' · ' || to_char(f.luc AT TIME ZONE 'Asia/Ho_Chi_Minh', 'DD/MM/YYYY') \
         FROM vat_tu_phieu f JOIN vat_tu v ON v.id = f.vat_tu_id JOIN vat_tu_kho k ON k.id = f.kho_id WHERE f.id = ANY($1) ORDER BY f.luc, f.stt LIMIT $2",
    )
    .bind(&mat)
    .bind(MAX_LIST as i64)
    .fetch_all(&mut *tx)
    .await?;

    let mut issues: Vec<_> = b.bo.iter().map(|(_, dong, ly_do)| luu_y(*dong, format!("{ly_do}. Dòng này chưa đưa vào."))).collect();
    issues.extend(hai_ten.iter().filter(|h| !cung.contains(&h.ma)).map(|h| luu_y(0, format!("Mã {} có hai tên: {}. Sửa cho khớp trên Sheet hoặc trong app.", h.ma, h.ten.join(" / ")))));
    let cat = issues.len() > MAX_LIST;
    issues.truncate(MAX_LIST);
    let mut p = SyncPreview {
        ok: true,
        kind: VAT_TU.into(),
        total_rows: tong_dong,
        new_rows: them.len() + moi.len(),
        updated_rows: dien,
        unchanged_rows: (b.luot.len() - moi.len()) + (co_roi.len() - dien.min(co_roi.len())),
        error_rows: b.bo.len(),
        new_items: them.iter().map(|m| SyncLine { code: m.ma.clone(), text: format!("Vật tư mới · {}", m.ten) }).chain(moi.iter().map(|(_, l)| dong_luot(l))).take(MAX_LIST).collect(),
        not_in_sheet_total: mat.len(),
        not_in_sheet: ten_mat,
        issues,
        issues_truncated: cat,
        ..Default::default()
    };
    if cua_minh.len() >= XOA_NHIEU_TU && mat.len() * 2 > cua_minh.len() {
        p.confirm_reason = format!("Thay đổi lớn: sẽ xóa {}/{} lượt đang có (hơn 50 %).", mat.len(), cua_minh.len());
    }
    // Hoàn tác hẳn rồi mới trả lời: bỏ mặc thì khóa đồng bộ nhả chậm, lượt bấm ngay sau đó gặp "đang bận"
    if !ghi {
        tx.rollback().await?;
        return Ok(p);
    }
    if !p.confirm_reason.is_empty() && !xac_nhan {
        can_xac_nhan(&mut p);
        tx.rollback().await?;
        return Ok(p);
    }
    sqlx::query("DELETE FROM vat_tu_phieu WHERE id = ANY($1)").bind(&mat).execute(&mut *tx).await?;
    sqlx::query("UPDATE vat_tu_phieu SET nguon = $1 WHERE id = ANY($2)").bind(nguon).bind(&nhan).execute(&mut *tx).await?;
    nhap::them_muc(&mut tx, &them).await?;
    nhap::them_luot(&mut tx, &moi, Some(nguon)).await?;
    tx.commit().await?;
    p.committed = true;
    p.message = format!("Đã đồng bộ Vật tư: thêm {} vật tư, {} lượt; điền thêm {dien} vật tư; xóa {} lượt không còn trên Sheet", them.len(), moi.len(), mat.len());
    Ok(p)
}

/// Các cột đã nhận ra ở hàng tiêu đề.
fn cot_doc(tab: &str, luoi: &[Vec<String>]) -> (Vec<SyncColumn>, Option<HeaderReport>) {
    let Ok((hang, c, _)) = nhap::kieu_bang(tab, luoi) else { return Default::default() };
    let cot: Vec<SyncColumn> =
        c.ds().into_iter().map(|(ten, i)| SyncColumn { expected: ten.into(), letter: column_letter(i), header: luoi[hang].get(i).cloned().unwrap_or_default() }).collect();
    let r = HeaderReport { expected: cot.len(), matched: cot.len(), read: cot.iter().map(|c| (c.letter.clone(), c.header.clone())).collect(), ..Default::default() };
    (cot, Some(r))
}

#[allow(clippy::too_many_arguments)]
async fn chay_trong(pool: &PgPool, src: &SheetSourceRow, tab: &str, luoi: &[Vec<String>], cot: Vec<SyncColumn>, hom_nay: NaiveDate, commit: bool, xac_nhan: bool) -> Result<SyncPreview, SyncError> {
    let b = nhap::phan_tich(tab, nhap::loai_cua(tab, luoi), luoi, hom_nay).map_err(SyncError::Blocked)?;
    let mut p = chay_bang(pool, src.id, b, commit, xac_nhan).await?;
    (p.label, p.columns) = (src.label.clone(), cot);
    Ok(p)
}

/// Đọc Sheet của nguồn rồi xem trước (`commit = false`) hoặc đồng bộ thật. `chinh` = database chính (nơi có nguồn, nhật ký).
pub async fn chay_nguon(chinh: &PgPool, actor: Uuid, src: &SheetSourceRow, commit: bool, xac_nhan: bool, tu_dong: bool) -> Result<SyncPreview, SyncError> {
    let luoi = doc_chu(chinh, src, commit, tu_dong).await?;
    chay_luoi(chinh, actor, src, &luoi, commit, xac_nhan, tu_dong).await
}

pub async fn chay_luoi(chinh: &PgPool, actor: Uuid, src: &SheetSourceRow, luoi: &[Vec<String>], commit: bool, xac_nhan: bool, tu_dong: bool) -> Result<SyncPreview, SyncError> {
    let tab = range_tab(&src.sheet_range).unwrap_or_else(|| src.sheet_range.trim_matches('\'').to_string());
    let (cot, bao_cao) = cot_doc(&tab, luoi);
    let kq = async {
        if !commit {
            return chay_trong(&routing::pool_or(NHOM, chinh), src, &tab, luoi, cot, today_vn(), false, xac_nhan).await;
        }
        let w = routing::writer_with(NHOM, chinh).map_err(SyncError::Blocked)?;
        chay_trong(&w.pool, src, &tab, luoi, cot, today_vn(), true, xac_nhan).await
    }
    .await;
    if let Some(p) = kq.as_ref().ok().filter(|p| p.committed && p.new_rows + p.updated_rows + p.not_in_sheet_total > 0) {
        let r = sqlx::query("INSERT INTO maintenance_history (user_id, entity_type, entity_id, action, summary) VALUES ($1, 'sheet_source', $2, 'IMPORT', $3)")
            .bind(actor)
            .bind(src.id)
            .bind(format!("{} (nguồn \"{}\")", p.message, src.label))
            .execute(chinh)
            .await;
        if let Err(e) = r {
            tracing::error!("Vật tư: không ghi được nhật ký đồng bộ: {e}");
        }
    }
    luu(chinh, src, &kq, bao_cao, commit, tu_dong).await;
    kq
}

pub async fn bam_tay(source_id: &str, commit: bool, xac_nhan: bool) -> Result<SyncPreview, ServerFnError> {
    nguon_chung::bam_tay(source_id, commit, |k| k == VAT_TU, |me, src| async move { chay_nguon(crate::server::db::pool(), me, &src, commit, xac_nhan, false).await }).await
}
