//! Ảnh phiếu nằm trong ô của Google Sheet: chọn ô cần đặt ảnh, nhớ ô đã đặt, giờ chạy kế tiếp. Việc đặt ảnh vào file nằm ở
//! `src/server/anh_trong_o.rs` (khối ứng dụng), dùng code của tool Chèn ảnh vào ô.

use chrono::Utc;
use sqlx::types::Uuid;
use sqlx::PgPool;

use super::google::Google;
use super::sync::{drive_link, SyncError};
use super::{repo, store};
use crate::sua_chua::sheet_map::{self, Field};

/// Số ô mỗi lượt. Ảnh cũ nhiều thì các lượt sau làm tiếp, ảnh mới làm trước.
const O_MOI_LUOT: usize = 60;
/// Mỗi lượt ghi lại cả file nên không chạy dày.
const CACH_LUOT: f64 = 15.0 * 60.0;
const CACH_LOI: f64 = 60.0 * 60.0;

#[derive(Debug, Clone, PartialEq)]
pub struct OAnh {
    /// Vị trí ô, đếm từ 0
    pub o: (u32, u32),
    /// Chữ đang có trong ô (link của app hoặc trống)
    pub chu: String,
    /// (cột, chữ) của ô khác cùng dòng, để đối chiếu đúng dòng
    pub doi_chieu: Vec<(u32, String)>,
    /// Ô đang có ảnh do app đặt
    pub thay: bool,
    pub anh: Vec<Uuid>,
    /// ID file ảnh trên Drive
    pub tep: Vec<String>,
}

#[derive(Debug, Default)]
pub struct ViecAnh {
    pub tab: String,
    pub o: Vec<OAnh>,
    /// Còn ô để lượt sau
    pub con: bool,
    /// Sheet lúc đọc, để so lại sau khi ghi
    pub truoc: Vec<Vec<String>>,
}

/// Ô đầu tiên đọc ra khác giữa hai lần đọc Sheet, trừ các ô vừa đặt ảnh.
pub fn khac_nhau(truoc: &[Vec<String>], sau: &[Vec<String>], tru: &[(u32, u32)]) -> Option<String> {
    let o = |b: &[Vec<String>], d: usize, c: usize| b.get(d).and_then(|r| r.get(c)).map(|s| s.split_whitespace().collect::<Vec<_>>().join(" ")).unwrap_or_default();
    (0..truoc.len().max(sau.len())).find_map(|d| {
        let rong = truoc.get(d).map_or(0, Vec::len).max(sau.get(d).map_or(0, Vec::len));
        (0..rong).find(|c| !tru.contains(&(d as u32, *c as u32)) && o(truoc, d, *c) != o(sau, d, *c)).map(|c| format!("{}{}", sheet_map::col_letter(c), d + 1))
    })
}

/// Đọc Sheet, chọn các ô có ảnh chưa đặt, ảnh mới trước. Ô có chữ khác link của app thì đánh dấu để ghi link như cũ.
pub async fn lay(main: &PgPool, g: &Google, s: &store::Settings) -> Result<ViecAnh, SyncError> {
    let loi = super::sync::db_err;
    let tab = g.resolve_tab(&s.sheet_id, &s.tab_name).await?.title;
    let rows = g.read(&s.sheet_id, &tab).await?;
    let (cols, add) = sheet_map::plan_headers(rows.first().map_or(&[][..], |r| r));
    if let Some(m) = sheet_map::missing_message(&add) {
        return Err(SyncError::Msg(m));
    }
    let data = repo::data(main);
    let dong = super::sync::match_sheet(&data, rows.get(1..).unwrap_or_default(), &cols).await.map_err(loi)?.rows;
    type R = (String, String, Vec<Uuid>, Vec<String>, bool);
    // Còn ảnh đang chờ lên Drive thì đợi đủ rồi đặt một lần
    let cho: Vec<R> = sqlx::query_as(
        "SELECT r.code, p.stage, array_agg(p.id ORDER BY p.created_at, p.id), array_agg(p.drive_file_id ORDER BY p.created_at, p.id), \
                bool_or(COALESCE(p.trong_o = 'XONG', false)) \
         FROM facility_repair_photos p JOIN facility_repairs r ON r.id = p.repair_id WHERE p.stage IN ('REQUEST', 'RESULT') \
         GROUP BY r.id, r.code, p.stage HAVING bool_or(p.trong_o IS NULL) AND bool_and(p.drive_file_id IS NOT NULL) ORDER BY max(p.created_at) DESC, r.code, p.stage",
    )
    .fetch_all(&data)
    .await
    .map_err(loi)?;
    let o = |d: usize, c: usize| rows.get(d).and_then(|r| r.get(c)).cloned().unwrap_or_default();
    let (mut ra, mut co_chu) = (ViecAnh { tab, ..Default::default() }, Vec::new());
    for (code, stage, anh, tep, thay) in cho {
        let truong = if stage == "REQUEST" { Field::RequestPhotos } else { Field::ResultPhotos };
        let (Some(d), Some(c)) = (dong.get(&code).map(|r| r - 1), cols.index.get(&truong).copied()) else { continue };
        let chu = o(d, c);
        let link: Vec<String> = tep.iter().map(|t| drive_link(t)).collect();
        if chu.lines().any(|l| !l.trim().is_empty() && !link.iter().any(|x| x == l.trim())) {
            co_chu.extend(anh);
            continue;
        }
        if ra.o.len() == O_MOI_LUOT {
            ra.con = true;
            break;
        }
        let doi_chieu = [Field::Requester, Field::TargetLocation, Field::Description].iter().filter_map(|f| cols.index.get(f)).map(|c| (*c as u32, o(d, *c))).filter(|x| !x.1.trim().is_empty()).collect();
        ra.o.push(OAnh { o: (d as u32, c as u32), chu, doi_chieu, thay, anh, tep });
    }
    ra.truoc = rows;
    danh_dau(main, &co_chu, "CO_CHU", None).await.map_err(loi)?;
    Ok(ra)
}

/// Nhớ các ảnh đã xử lý. `CO_CHU`: phiếu được ghi lại để link có trên Sheet. `lan`: lần chèn trong Lịch sử.
pub async fn danh_dau(main: &PgPool, anh: &[Uuid], kq: &str, lan: Option<Uuid>) -> Result<(), sqlx::Error> {
    if anh.is_empty() {
        return Ok(());
    }
    let data = repo::data(main);
    sqlx::query("UPDATE facility_repair_photos SET trong_o = $2, trong_o_lan = $3 WHERE id = ANY($1)").bind(anh).bind(kq).bind(lan).execute(&data).await?;
    if kq == "CO_CHU" {
        sqlx::query("UPDATE facility_repairs SET sheet_dirty = true WHERE id IN (SELECT repair_id FROM facility_repair_photos WHERE id = ANY($1))").bind(anh).execute(&data).await?;
    }
    Ok(())
}

/// Phiếu có ảnh chưa đặt cần xem lại ô ảnh ở lượt đồng bộ tới (đổi giữa ghi link và chờ đặt ảnh).
async fn ghi_lai(main: &PgPool) -> Result<(), sqlx::Error> {
    sqlx::query("UPDATE facility_repairs SET sheet_dirty = true WHERE id IN (SELECT repair_id FROM facility_repair_photos WHERE trong_o IS NULL AND stage IN ('REQUEST', 'RESULT'))").execute(&repo::data(main)).await?;
    Ok(())
}

/// Admin bật / tắt (`bat`), hoặc bấm chạy ngay.
pub async fn dat(main: &PgPool, ai: Uuid, bat: Option<bool>, ngay: bool) -> Result<(), sqlx::Error> {
    sqlx::query("UPDATE facility_repair_settings SET anh_trong_o = COALESCE($1, anh_trong_o), anh_ngay = $2, anh_ok = CASE WHEN $1 THEN NULL ELSE anh_ok END, updated_by = $3, updated_at = now() WHERE id")
        .bind(bat)
        .bind(ngay)
        .bind(ai)
        .execute(main)
        .await?;
    if bat == Some(false) {
        ghi_lai(main).await?;
    }
    Ok(())
}

pub async fn ghi_ket_qua(main: &PgPool, ok: bool, tin: &str) -> Result<(), sqlx::Error> {
    let tin: String = tin.chars().take(400).collect();
    sqlx::query("UPDATE facility_repair_settings SET anh_luc = now(), anh_ok = $1, anh_tin = $2, anh_ngay = false WHERE id").bind(ok).bind(tin).execute(main).await?;
    if !ok {
        ghi_lai(main).await?;
    }
    Ok(())
}

/// Ghi xong mà Sheet đọc ra khác: tắt để Admin xem.
pub async fn tat(main: &PgPool) -> Result<(), sqlx::Error> {
    sqlx::query("UPDATE facility_repair_settings SET anh_trong_o = false WHERE id").execute(main).await?;
    ghi_lai(main).await
}

/// Admin đã trả Sheet về như trước các lần chèn `lan`: ảnh của những lần đó không còn trong ô. Tắt mục này, ghi link lại.
pub async fn da_tra_lai(main: &PgPool, lan: &[Uuid]) -> Result<bool, sqlx::Error> {
    if lan.is_empty() {
        return Ok(false);
    }
    let n = sqlx::query("UPDATE facility_repair_photos SET trong_o = NULL, trong_o_lan = NULL WHERE trong_o_lan = ANY($1)").bind(lan).execute(&repo::data(main)).await?.rows_affected();
    if n > 0 {
        ghi_ket_qua(main, true, "Đã Trả lại như cũ nên app tắt mục này, ảnh ghi bằng link.").await?;
        tat(main).await?;
    }
    Ok(n > 0)
}

/// Giây tới lượt đặt ảnh kế tiếp. `None`: đang tắt hoặc không có ảnh chờ.
pub async fn cho_toi_luot(main: &PgPool, s: &store::Settings) -> Option<f64> {
    if !s.anh_trong_o || !s.sheet_configured() {
        return None;
    }
    let co: bool = sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM facility_repair_photos WHERE trong_o IS NULL AND drive_file_id IS NOT NULL AND stage IN ('REQUEST', 'RESULT'))").fetch_one(&repo::data(main)).await.unwrap_or(false);
    if !co {
        return None;
    }
    let cach = if s.anh_ok == Some(false) { CACH_LOI } else { CACH_LUOT };
    Some(match (s.anh_ngay || s.anh_ok.is_none(), s.anh_luc) {
        (false, Some(t)) => (cach - (Utc::now() - t).num_seconds() as f64).max(0.0),
        _ => 0.0,
    })
}

/// Chữ của ô ảnh khi ghi dòng: `anh` = (ID file trên Drive, trạng thái). Ô đang có ảnh thì trả về trống để không ghi link đè lên.
pub fn link_can_ghi(s: &store::Settings, anh: &[(String, Option<String>)]) -> String {
    let chua = anh.iter().any(|a| a.1.is_none());
    let co_anh = anh.iter().any(|a| matches!(a.1.as_deref(), Some("XONG" | "CO_ANH")));
    let trong = if co_anh { s.anh_trong_o || !chua } else { s.anh_trong_o && chua && s.anh_ok != Some(false) };
    if trong {
        return String::new();
    }
    anh.iter().map(|a| drive_link(&a.0)).collect::<Vec<_>>().join("\n")
}
