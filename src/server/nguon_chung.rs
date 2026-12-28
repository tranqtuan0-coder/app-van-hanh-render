//! Phần giống nhau khi đồng bộ một nguồn Google Sheet của thẻ mới (thẻ tự tạo, Vật tư): đọc Sheet, lưu "Chi tiết lỗi", nút bấm tay.

use std::future::Future;

use leptos::prelude::ServerFnError;
use sqlx::types::Uuid;
use sqlx::PgPool;

use super::import::report::IssueCode;
use super::sheet_sources::{self, SheetSourceRow};
use super::sheet_sync::db::SyncError;
use super::sheets::{self, GoogleApp, SheetError};
use super::source_issues::{self, RunKind, RunReport};
use crate::api::import::IssueDto;
use crate::api::sheet_sources::HeaderReport;
use crate::api::sheet_sync::SyncPreview;

/// Đọc cả vùng của nguồn. Không đọc được thì ghi vào "Chi tiết lỗi" rồi trả về câu báo.
pub async fn doc_chu(pool: &PgPool, src: &SheetSourceRow, commit: bool, tu_dong: bool) -> Result<Vec<Vec<String>>, SyncError> {
    let app = GoogleApp::from_source_kind(&src.kind);
    let kq = match sheets::fetch_values(app, &src.sheet_id, &src.sheet_range).await.and_then(|r| super::ghep_cot::ap_nguon(r, src)) {
        Ok(r) if r.iter().flatten().all(|c| c.trim().is_empty()) => Err(SheetError::Empty),
        r => r,
    };
    match kq {
        Ok(r) => {
            source_issues::ensure_gid(pool, src, false).await;
            Ok(r)
        }
        Err(e) => {
            let m = sheets::user_message(&e, &src.sheet_id, &src.sheet_range, sheets::service_account_email(app).as_deref());
            source_issues::record_unreadable(pool, src, tu_dong, commit, &m).await;
            Err(SyncError::Blocked(m))
        }
    }
}

/// Lưu kết quả một lượt vào "Chi tiết lỗi" của nguồn.
pub async fn luu(pool: &PgPool, src: &SheetSourceRow, kq: &Result<SyncPreview, SyncError>, cot: Option<HeaderReport>, commit: bool, tu_dong: bool) {
    let (bao_cao, ok) = match kq {
        Ok(p) => (RunReport::from_preview(p, cot), p.ok),
        Err(SyncError::Blocked(m)) => {
            let ma = if cot.as_ref().is_some_and(|c| !c.missing_required.is_empty()) { IssueCode::MissingColumn } else { IssueCode::Other };
            (RunReport::refusal(m, ma, cot), false)
        }
        Err(_) => return,
    };
    source_issues::save_quiet(pool, src.id, &src.kind, RunKind::Sync, tu_dong, commit.then_some(ok), &bao_cao).await;
}

pub fn luu_y(dong: usize, message: String) -> IssueDto {
    IssueDto { line: dong, severity: "WARNING".into(), message, code: IssueCode::Other.as_str().into(), ..Default::default() }
}

/// Mất nhiều dòng mà chưa ai xác nhận: lượt này không ghi gì.
pub fn can_xac_nhan(p: &mut SyncPreview) {
    p.ok = false;
    p.message = format!("{} Cần người xác nhận: mở Cài đặt → Cài đặt dữ liệu → Đồng bộ app, xem trước, tick xác nhận rồi bấm Đồng bộ app. Chưa ghi gì.", p.confirm_reason);
}

fn he_thong(e: sqlx::Error) -> ServerFnError {
    tracing::error!("đồng bộ nguồn: {e}");
    ServerFnError::new("Lỗi hệ thống, vui lòng thử lại sau.")
}

/// Nút "Kiểm tra dữ liệu" / "Đồng bộ app" (chỉ Admin). `dung`: loại nguồn này có phải của nơi gọi không; `chay`: (Admin, nguồn).
pub async fn bam_tay<F>(source_id: &str, commit: bool, dung: impl Fn(&str) -> bool, chay: impl FnOnce(Uuid, SheetSourceRow) -> F) -> Result<SyncPreview, ServerFnError>
where
    F: Future<Output = Result<SyncPreview, SyncError>>,
{
    let Ok(me) = crate::api::auth::require_admin().await else {
        return Ok(SyncPreview::blocked("Chỉ quản trị viên được thực hiện thao tác này"));
    };
    let Ok(id) = Uuid::parse_str(source_id.trim()) else {
        return Ok(SyncPreview::blocked("Mã nguồn không hợp lệ"));
    };
    let pool = super::db::pool();
    let Some(src) = sheet_sources::get(pool, id).await.map_err(he_thong)?.filter(|s| dung(&s.kind)) else {
        return Ok(SyncPreview::blocked("Không tìm thấy nguồn"));
    };
    if !src.is_active {
        return Ok(SyncPreview::blocked("Nguồn đang tắt. Hãy bật nguồn trước khi đồng bộ."));
    }
    let kq = chay(me.id, src).await;
    if commit {
        let ghi = match &kq {
            Ok(p) if p.ok => Some((true, p.summary_line())),
            Ok(p) => Some((false, p.message.clone())),
            Err(SyncError::Blocked(m)) => Some((false, m.clone())),
            Err(_) => None,
        };
        if let Some((ok, cau)) = ghi {
            super::sync_schedule::record(pool, id, ok, &cau, false).await;
        }
    }
    match kq {
        Ok(p) => Ok(p),
        Err(SyncError::Db(e)) => Err(he_thong(e)),
        Err(e) => Ok(SyncPreview::blocked(e.to_string())),
    }
}

/// Sắp xóa một nguồn của Vật tư: lượt đã đọc về ở lại như lượt đưa vào một lần.
pub async fn go_vat_tu(nguon: Uuid) -> Result<Result<(), String>, ServerFnError> {
    let w = match super::databases::routing::writer("vat_tu") {
        Ok(w) => w,
        Err(m) => return Ok(Err(m)),
    };
    sqlx::query("UPDATE vat_tu_phieu SET nguon = NULL WHERE nguon = $1").bind(nguon).execute(&w.pool).await.map_err(he_thong)?;
    Ok(Ok(()))
}
