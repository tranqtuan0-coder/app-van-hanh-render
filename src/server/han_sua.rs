//! Người theo dõi chỉ sửa được dòng do chính mình nhập, từ lúc nhập tới hết ngày hôm sau (giờ Việt Nam). Người quản trị trở lên không bị
//! giới hạn này. Quyền thêm, sửa bật tắt ở Cài đặt giao diện; đây là phần thu hẹp thêm theo từng dòng.

use chrono::{DateTime, Days, NaiveTime, TimeZone, Utc};
use sqlx::types::Uuid;
use sqlx::PgPool;

use crate::server::auth::users::AuthUser;
use crate::server::auto_plan::today_vn;

pub const HET_HAN: &str = "Bạn chỉ sửa được dòng do mình nhập, tới 24h ngày hôm sau.";

fn dau_ngay_truoc(hom_nay: chrono::NaiveDate) -> DateTime<Utc> {
    let vn = chrono::FixedOffset::east_opt(7 * 3600).expect("UTC+7 hợp lệ");
    let dau = (hom_nay - Days::new(1)).and_time(NaiveTime::MIN);
    vn.from_local_datetime(&dau).single().expect("múi giờ cố định").with_timezone(&Utc)
}

/// Dòng nhập từ lúc này trở đi thì còn hạn: 0h ngày hôm qua.
pub fn tu_luc() -> DateTime<Utc> {
    dau_ngay_truoc(today_vn())
}

/// `chu`: người nhập dòng; `luc`: lúc nhập.
pub fn duoc_sua(u: &AuthUser, chu: Option<Uuid>, luc: DateTime<Utc>) -> bool {
    u.role.can_edit() || (chu == Some(u.id) && luc >= tu_luc())
}

/// Như `duoc_sua`, cho bảng không có cột người nhập: đọc lần tạo ở nhật ký thay đổi.
pub async fn duoc_sua_theo_nhat_ky(pool: &PgPool, u: &AuthUser, loai: &str, id: Uuid) -> Result<bool, sqlx::Error> {
    if u.role.can_edit() {
        return Ok(true);
    }
    cua_minh_theo_nhat_ky(pool, u, loai, id).await
}

/// Chính người này tạo và còn hạn, không kể vai trò.
pub async fn cua_minh_theo_nhat_ky(pool: &PgPool, u: &AuthUser, loai: &str, id: Uuid) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM maintenance_history WHERE entity_type = $1 AND entity_id = $2 AND action = 'CREATE' AND user_id = $3 AND created_at >= $4)")
        .bind(loai)
        .bind(id)
        .bind(u.id)
        .bind(tu_luc())
        .fetch_one(pool)
        .await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn het_han_luc_24h_hom_sau() {
        let ngay = |s: &str| s.parse::<chrono::NaiveDate>().unwrap();
        // Nhập 23:59 ngày 25 (giờ Việt Nam)
        let nhap: DateTime<Utc> = "2026-12-25T16:59:00Z".parse().unwrap();
        assert!(nhap >= dau_ngay_truoc(ngay("2026-12-25")));
        assert!(nhap >= dau_ngay_truoc(ngay("2026-12-26")), "cả ngày hôm sau còn sửa được");
        assert!(nhap < dau_ngay_truoc(ngay("2026-12-27")), "qua 24h hôm sau là hết");
    }
}
