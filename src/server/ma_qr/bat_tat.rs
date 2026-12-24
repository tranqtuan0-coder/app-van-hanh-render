//! Tắt mã QR và bật dùng lại: từng mã hoặc cả mẫu. Tem đã in giữ nguyên, bật lại là quét được ngay.

use sqlx::types::Uuid;
use sqlx::PgPool;

use crate::server::auth::users::AuthUser;
use crate::tool::kieu::KetQua;

pub use crate::server::quet_qr::CAU_TAT;
/// Số mã nhiều nhất của một lần bấm.
const TOI_DA: usize = 20_000;

/// `ma` rỗng = cả mẫu. Chỉ nhận mã đang có trong danh sách của mẫu.
pub async fn dat(pool: &PgPool, me: &AuthUser, mau: &str, ma: &[String], tat: bool) -> Result<KetQua, sqlx::Error> {
    let khong_co = || Ok(KetQua::loi("Không tìm thấy mẫu này."));
    let Ok(id) = Uuid::parse_str(mau) else { return khong_co() };
    if ma.len() > TOI_DA {
        return Ok(KetQua::loi("Chọn quá nhiều mã."));
    }
    let mut tx = pool.begin().await?;
    let Some(dang_tat) = sqlx::query_scalar::<_, bool>("SELECT tat FROM qr_mau WHERE id = $1 AND NOT da_xoa FOR UPDATE").bind(id).fetch_optional(&mut *tx).await? else { return khong_co() };
    let doi: Vec<String> = if ma.is_empty() {
        if dang_tat == tat {
            return Ok(KetQua::loi(if tat { "Mẫu này đang tắt sẵn." } else { "Mẫu này đang dùng sẵn." }));
        }
        sqlx::query("UPDATE qr_mau SET tat = $2 WHERE id = $1").bind(id).bind(tat).execute(&mut *tx).await?;
        Vec::new()
    } else {
        let sql = if tat {
            "INSERT INTO qr_tat (mau_id, ma, nguoi) SELECT mau_id, ma, $3 FROM qr_ma WHERE mau_id = $1 AND ma = ANY($2) ON CONFLICT DO NOTHING RETURNING ma"
        } else {
            "DELETE FROM qr_tat WHERE mau_id = $1 AND ma = ANY($2) AND $3 <> '' RETURNING ma"
        };
        let r: Vec<String> = sqlx::query_scalar(sql).bind(id).bind(ma).bind(&me.username).fetch_all(&mut *tx).await?;
        if r.is_empty() {
            return Ok(KetQua::loi(if tat { "Các mã này đang tắt sẵn." } else { "Các mã này đang dùng sẵn." }));
        }
        r
    };
    sqlx::query("INSERT INTO qr_tat_ls (mau_id, ma, tat, nguoi) VALUES ($1, $2, $3, $4)").bind(id).bind(&doi).bind(tat).bind(&me.username).execute(&mut *tx).await?;
    tx.commit().await?;
    let viec = if tat { "Đã tắt" } else { "Đã bật lại" };
    Ok(KetQua::xong(
        match &doi[..] {
            [] => format!("{viec} cả mẫu."),
            [m] => format!("{viec} mã {m}."),
            d => format!("{viec} {} mã.", d.len()),
        },
        "",
    ))
}
