//! Shared advisory-lock space for every sync job (manual preview/commit and the background scheduler),
//! so two runs touching the same data never overlap (TASK-110 QA-1-15, RV-1-02).
//! Transaction-scoped locks: released automatically on commit/rollback, never leak a pooled connection.
//! Target numbers are fixed forever (other tasks reuse them): 1 equipment, 2 maintenance_log, 3 repair_log,
//! 4 reserved for the Sửa chữa app sync (sua_chua), 5 banquet (TASK-148, one lock for all Banquet sources),
//! 6 Năng Lượng (one lock for its four kinds), 7 Dữ liệu chung, 8 Vật tư, `THE_TU_TAO` + n custom card n.

use sqlx::{Postgres, Transaction};

/// First key of the two-int advisory lock (arbitrary, fixed).
pub const CLASS: i32 = 7_310_222;

pub const BUSY_MSG: &str =
    "Đang có một lượt đồng bộ khác cho loại dữ liệu này (tự động hoặc người khác vừa bấm). Vui lòng thử lại sau ít phút.";

const THE_TU_TAO: i32 = 1_000_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SyncTarget {
    Equipment,
    MaintenanceLog,
    RepairLog,
    Banquet,
    NangLuong,
    DuLieuChung,
    VatTu,
    /// Thẻ tự tạo số n: mỗi thẻ một khóa
    The(i32),
}

impl SyncTarget {
    pub fn number(self) -> i32 {
        match self {
            SyncTarget::Equipment => 1,
            SyncTarget::MaintenanceLog => 2,
            SyncTarget::RepairLog => 3,
            SyncTarget::Banquet => 5,
            SyncTarget::NangLuong => 6,
            SyncTarget::DuLieuChung => 7,
            SyncTarget::VatTu => 8,
            SyncTarget::The(n) => THE_TU_TAO + n,
        }
    }
}

/// Try (never wait) to take the lock inside `tx`. `Ok(false)` = someone else is syncing the same target.
pub async fn try_xact(tx: &mut Transaction<'_, Postgres>, target: SyncTarget) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar("SELECT pg_try_advisory_xact_lock($1, $2)")
        .bind(CLASS)
        .bind(target.number())
        .fetch_one(&mut **tx)
        .await
}
