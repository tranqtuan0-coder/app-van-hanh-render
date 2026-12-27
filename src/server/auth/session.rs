use sqlx::types::Uuid;
use sqlx::PgPool;

use super::password::random_bytes;
use super::users::{user_from_row, AuthUser};

/// Người dùng đã được xác thực cho YÊU CẦU HIỆN TẠI (do middleware `require_login` hoặc `apps::guard` đặt vào
/// `request.extensions`). Server function và trang dùng lại, nhờ vậy một yêu cầu chỉ tra phiên đăng nhập MỘT lần thay vì
/// 4–7 lần (mỗi lần là một vòng đi-về tới database ở xa). Giá trị chỉ tồn tại trong yêu cầu, không lưu lại giữa các yêu cầu.
#[derive(Clone, Debug)]
pub struct RequestUser(pub AuthUser);

/// Số ngày một phiên đăng nhập có hiệu lực.
pub const SESSION_DAYS: i32 = 7;

/// Chuỗi ngẫu nhiên 64 ký tự hex (256 bit) gửi cho trình duyệt.
pub fn new_token() -> String {
    random_bytes::<32>().iter().map(|b| format!("{b:02x}")).collect()
}

/// Tạo phiên mới và trả về chuỗi gốc để đặt vào cookie.
/// Database chỉ lưu mã băm SHA-256 của chuỗi này.
pub async fn create(pool: &PgPool, user_id: Uuid) -> Result<String, sqlx::Error> {
    let token = new_token();
    sqlx::query(
        "INSERT INTO sessions (token_hash, user_id, expires_at) \
         VALUES (encode(sha256(convert_to($1, 'UTF8')), 'hex'), $2, now() + make_interval(days => $3))",
    )
    .bind(&token)
    .bind(user_id)
    .bind(SESSION_DAYS)
    .execute(pool)
    .await?;
    Ok(token)
}

/// Bộ nhớ đệm ngắn cho kết quả tra phiên: mỗi lần tra là một vòng đi-về tới database (Neon, ở xa) và mỗi trang/hàm
/// server tra một lần. Chỉ lưu phiên HỢP LỆ, tối đa `CACHE_TTL`; mọi thao tác đổi quyền, khóa tài khoản, đặt lại mật
/// khẩu, đăng xuất đều gọi `clear_cache()` nên có hiệu lực ngay trên server này (chỉ khi sửa thẳng trong database thì
/// phải chờ tối đa `CACHE_TTL`).
const CACHE_TTL: std::time::Duration = std::time::Duration::from_secs(10);
const CACHE_MAX: usize = 512;
static CACHE: std::sync::Mutex<Option<std::collections::HashMap<String, (std::time::Instant, AuthUser)>>> =
    std::sync::Mutex::new(None);

fn cached(token: &str) -> Option<AuthUser> {
    let guard = CACHE.lock().ok()?;
    let (at, user) = guard.as_ref()?.get(token)?;
    (at.elapsed() < CACHE_TTL).then(|| user.clone())
}

fn remember(token: &str, user: &AuthUser) {
    if let Ok(mut guard) = CACHE.lock() {
        let map = guard.get_or_insert_with(Default::default);
        if map.len() >= CACHE_MAX {
            map.retain(|_, (at, _)| at.elapsed() < CACHE_TTL);
            if map.len() >= CACHE_MAX {
                map.clear();
            }
        }
        map.insert(token.to_string(), (std::time::Instant::now(), user.clone()));
    }
}

/// Xóa bộ nhớ đệm phiên. Gọi sau mọi thay đổi có thể làm một phiên mất hiệu lực hoặc đổi quyền.
pub fn clear_cache() {
    if let Ok(mut guard) = CACHE.lock() {
        *guard = None;
    }
}

/// Tìm người dùng của một phiên còn hiệu lực. Tài khoản đã bị khóa thì không còn hiệu lực.
/// Phiên của Admin đang xem thử (`xem_thu_id`): trả tài khoản ĐƯỢC XEM với `xem_thu = true`, kể cả khi tài khoản đó vừa bị khóa
/// (không lặng lẽ trở lại quyền Admin giữa chừng). Mật khẩu tạm bỏ qua, vì trang đổi mật khẩu không xem thử được.
pub async fn lookup(pool: &PgPool, token: &str) -> Result<Option<AuthUser>, sqlx::Error> {
    if let Some(user) = cached(token) {
        return Ok(Some(user));
    }
    type Hang = (Uuid, String, String, String, bool, Option<Uuid>, bool, Option<Vec<String>>, bool);
    let luot = super::users::luot_hien_thi();
    let row: Option<Hang> = sqlx::query_as(
        "SELECT e.id, e.username, e.full_name, e.role, e.must_change_password AND x.id IS NULL, e.department_id, x.id IS NOT NULL, e.thu_tu_the, e.tat_mua \
         FROM sessions s JOIN users u ON u.id = s.user_id \
         LEFT JOIN users x ON x.id = s.xem_thu_id AND u.role = 'ADMIN' \
         JOIN users e ON e.id = COALESCE(x.id, u.id) \
         WHERE s.token_hash = encode(sha256(convert_to($1, 'UTF8')), 'hex') \
           AND s.expires_at > now() AND u.is_active AND u.deleted_at IS NULL",
    )
    .bind(token)
    .fetch_optional(pool)
    .await?;
    let user = row.and_then(|(id, ten, ho_ten, vai, tam, bo_phan, xem_thu, thu_tu, tat_mua)| {
        // Trang nào cũng cần ngay sau đó: đi cùng câu này thì bớt một vòng đi về
        super::users::nho_hien_thi(luot, id, (thu_tu.unwrap_or_default(), tat_mua));
        user_from_row((id, ten, ho_ten, vai, tam, bo_phan)).map(|u| AuthUser { xem_thu, ..u })
    });
    if let Some(u) = &user {
        remember(token, u);
    }
    Ok(user)
}

/// Như `lookup`, lỗi thì thử lại một lần (kết nối database vừa đứt).
pub async fn tra(pool: &PgPool, token: &str) -> Result<Option<AuthUser>, sqlx::Error> {
    crate::server::db::hoi_lai(|| lookup(pool, token)).await
}

/// Mỗi phiên hỏi database để gia hạn nhiều nhất một lần trong khoảng này.
const GIA_HAN_CACH: std::time::Duration = std::time::Duration::from_secs(3600);

/// Lần gần nhất đã xét gia hạn của từng phiên. Trả `true` khi tới lượt xét.
fn toi_luot(token: &str) -> bool {
    static LUC: std::sync::Mutex<Option<std::collections::HashMap<String, std::time::Instant>>> = std::sync::Mutex::new(None);
    let Ok(mut g) = LUC.lock() else { return false };
    let m = g.get_or_insert_with(Default::default);
    if m.get(token).is_some_and(|t| t.elapsed() < GIA_HAN_CACH) {
        return false;
    }
    if m.len() >= CACHE_MAX {
        m.retain(|_, t| t.elapsed() < GIA_HAN_CACH);
    }
    if m.len() >= CACHE_MAX {
        m.clear();
    }
    m.insert(token.to_string(), std::time::Instant::now());
    true
}

/// Phiên đang dùng thì tính lại đủ `SESSION_DAYS` ngày từ bây giờ (người dùng đồng ý 26/12/2026). Mỗi ngày ghi database nhiều
/// nhất một lần. Trả `true` khi vừa gia hạn: phải đặt lại cookie. Phiên đã hết hạn, đã xóa thì không sống lại.
pub async fn gia_han(pool: &PgPool, token: &str) -> bool {
    toi_luot(token) && keo_dai(pool, token).await.unwrap_or_else(|e| {
        tracing::warn!("gia hạn phiên: {e}");
        false
    })
}

pub(super) async fn keo_dai(pool: &PgPool, token: &str) -> Result<bool, sqlx::Error> {
    let r = sqlx::query(
        "UPDATE sessions SET expires_at = now() + make_interval(days => $2) \
         WHERE token_hash = encode(sha256(convert_to($1, 'UTF8')), 'hex') AND expires_at > now() AND expires_at < now() + make_interval(days => $2 - 1)",
    )
    .bind(token)
    .bind(SESSION_DAYS)
    .execute(pool)
    .await?;
    Ok(r.rows_affected() > 0)
}

/// Đăng xuất: xóa phiên.
pub async fn delete(pool: &PgPool, token: &str) -> Result<(), sqlx::Error> {
    sqlx::query("DELETE FROM sessions WHERE token_hash = encode(sha256(convert_to($1, 'UTF8')), 'hex')")
        .bind(token)
        .execute(pool)
        .await?;
    clear_cache();
    Ok(())
}

/// Dọn các phiên đã hết hạn. Trả về số phiên đã xóa.
pub async fn purge_expired(pool: &PgPool) -> Result<u64, sqlx::Error> {
    let n = sqlx::query("DELETE FROM sessions WHERE expires_at <= now()")
        .execute(pool)
        .await?
        .rows_affected();
    clear_cache();
    Ok(n)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn session_cache_remembers_and_clears() {
        use super::super::users::Role;
        let user = AuthUser {
            id: Uuid::nil(),
            username: "cache_test".into(),
            full_name: "Cache Test".into(),
            role: Role::Viewer,
            must_change_password: false,
            department_id: None,
            xem_thu: false,
        };
        let token = "t".repeat(64);
        assert!(cached(&token).is_none());
        remember(&token, &user);
        assert_eq!(cached(&token).map(|u| u.username), Some("cache_test".to_string()));
        assert!(cached(&"u".repeat(64)).is_none(), "token khác không được trúng bộ nhớ đệm");
        clear_cache();
        assert!(cached(&token).is_none(), "clear_cache phải xóa hết");
    }

    #[test]
    fn tokens_are_long_and_unique() {
        let (a, b) = (new_token(), new_token());
        assert_eq!(a.len(), 64);
        assert!(a.bytes().all(|c| c.is_ascii_hexdigit()));
        assert_ne!(a, b);
    }
}