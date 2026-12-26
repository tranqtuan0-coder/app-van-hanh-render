//! Mã QR của một thiết bị, để hiện ở trang Chi tiết. Chỉ đọc, không ghi lịch sử in / tải.

use sqlx::types::Uuid;
use sqlx::PgPool;

use crate::server::ma_thiet_bi::BangMa;
use super::anh;
use super::trang::Tem;
use super::ve::{noi_dung, Ma};
use crate::tool::kieu_qr::QrThietBi;

/// Mẫu đang dùng, mới sửa gần nhất có mã này; chỉ còn mã đang tắt thì trả mã đó. Mã không tạo hoặc không đọc lại được thì coi như chưa có.
pub async fn cua(pool: &PgPool, code: &str, dia_chi: &str) -> Result<Option<QrThietBi>, sqlx::Error> {
    let r: Option<(Uuid, String, String, String, String, bool)> = sqlx::query_as(
        "SELECT q.id, q.ten, q.ma_ngan, m.ma, m.ten, q.tat OR EXISTS (SELECT 1 FROM qr_tat t WHERE t.mau_id = m.mau_id AND t.ma = m.ma) FROM qr_ma m JOIN qr_mau q ON q.id = m.mau_id AND NOT q.da_xoa WHERE upper(m.ma) = ANY($1) ORDER BY 6, q.luc DESC, q.id LIMIT 1",
    )
    .bind(BangMa::doc(pool).await?.moi_ma(code))
    .fetch_optional(pool)
    .await?;
    let Some((id, mau, ngan, ma, ten, tat)) = r else { return Ok(None) };
    let svg = Ma::tao(noi_dung(dia_chi, &ngan, &ma)).and_then(|qr| {
        let t = Tem { ma: ma.clone(), ten, qr };
        anh::doc_lai(&t).map(|_| anh::svg(&t))
    });
    Ok(svg.ok().map(|svg| QrThietBi { mau_id: id.to_string(), mau, ma, svg, tat }))
}
