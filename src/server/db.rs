use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use sqlx::postgres::{PgConnection, PgPool, PgPoolOptions};
use sqlx::Connection;

static POOL: OnceLock<PgPool> = OnceLock::new();
/// Migration versions the database has but this build does not (set once at startup).
static UNKNOWN_MIGRATIONS: OnceLock<Vec<i64>> = OnceLock::new();

/// Kết nối riêng của việc chạy nền: bộ lập lịch, tác vụ gửi file. Tách hẳn để việc nền không chiếm kết nối của các trang.
static NEN: OnceLock<PgPool> = OnceLock::new();
/// 10: Trang chủ chạy nhiều câu cùng lúc (6 thẻ, mỗi thẻ 1-4 câu); 5 kết nối thì các câu phải xếp hàng (L043)
const TRANG: u32 = 10;
/// Hai vòng nền, mỗi vòng giữ một kết nối cho khóa chống chạy trùng, còn lại để làm việc và cất file vừa gửi.
const VIEC_NEN: u32 = 5;
const PING_TOI_DA: Duration = Duration::from_secs(3);
const HOI_LAI: Duration = Duration::from_secs(5);

/// Kết nối rỗi từ ngần này giây trở lên thì ping kiểm tra trước khi giao (xem `connect`).
const PING_IF_IDLE_SECS: u64 = 15;

/// Tạo "pool" kết nối tới PostgreSQL (Neon).
/// Pool giữ sẵn vài kết nối để dùng lại, nhanh hơn mở kết nối mới cho mỗi yêu cầu.
pub async fn connect() -> Result<PgPool, sqlx::Error> {
    let url = std::env::var("DATABASE_URL")
        .map_err(|_| sqlx::Error::Configuration("Thiếu biến môi trường DATABASE_URL".into()))?;

    tracing::info!("Pool database: idle_timeout={IDLE_TIMEOUT_SECS}s, min_connections=0, max_lifetime=1800s");

    let pool = tuy_chon(TRANG).connect(&url).await?;
    // Mở khi cần, không làm chậm lúc khởi động
    let _ = NEN.set(tuy_chon(VIEC_NEN).connect_lazy(&url)?);
    Ok(pool)
}

/// Cách giữ kết nối dùng chung cho database chính và mọi database phụ.
pub fn tuy_chon(toi_da: u32) -> PgPoolOptions {
    PgPoolOptions::new()
        .max_connections(toi_da)
        // Neon (gói miễn phí) tắt compute sau ~5 phút rỗi và cắt kết nối: pool tự đóng kết nối rỗi trước thời hạn đó
        .idle_timeout(Duration::from_secs(IDLE_TIMEOUT_SECS))
        // Không giữ sẵn kết nối nào để Neon được ngủ; yêu cầu đầu sau khi rỗi sẽ phải mở lại kết nối
        .min_connections(0)
        // Trước đây MỌI lần lấy kết nối đều ping trước (thêm một vòng đi-về tới Neon cho mỗi truy vấn, nên mỗi trang
        // chậm gấp đôi khi database ở xa). Nay chỉ ping khi kết nối đã rỗi lâu (từ PING_IF_IDLE_SECS giây): kết nối vừa
        // dùng xong thì chắc chắn còn sống, kết nối rỗi lâu mới có thể bị Neon/proxy cắt.
        .test_before_acquire(false)
        .before_acquire(|conn, meta| {
            Box::pin(async move {
                if meta.idle_for >= Duration::from_secs(PING_IF_IDLE_SECS) || vua_dut(meta.idle_for) {
                    con_song(conn).await?;
                }
                Ok(true)
            })
        })
        // sqlx tự ping lúc trả kết nối nhưng không giới hạn giờ: kết nối chết giữ chỗ trong pool tới khi hệ điều hành bỏ cuộc.
        // Chỉ kiểm thêm trong lúc mạng vừa có chuyện, bình thường không tốn thêm vòng đi về nào
        .after_release(|conn, _| {
            // Kết nối giữ lại vùng đệm bằng lượt dữ liệu lớn nhất từng chuyển: không nhả thì mỗi lần đưa file lớn vào là bộ nhớ cộng dồn
            sqlx::Connection::shrink_buffers(conn);
            Box::pin(async move {
                if vua_dut(Duration::ZERO) {
                    con_song(conn).await?;
                }
                Ok(true)
            })
        })
        .max_lifetime(Duration::from_secs(1800))
        // Neon tự tạm nghỉ khi lâu không dùng; lần kết nối đầu có thể mất vài giây để "đánh thức"
        .acquire_timeout(Duration::from_secs(20))
}

/// Lần gần nhất thấy một kết nối chết. Đường truyền đứt thường làm chết mọi kết nối cùng lúc, nên các kết nối dùng lần cuối
/// trước lúc đó đều phải kiểm lại, và trong một phút sau đó kiểm cả lúc trả về.
static LUC_DUT: Mutex<Option<Instant>> = Mutex::new(None);

fn ghi_dut() {
    if let Ok(mut l) = LUC_DUT.lock() {
        *l = Some(Instant::now());
    }
}

fn vua_dut(roi: Duration) -> bool {
    LUC_DUT.lock().ok().and_then(|l| *l).is_some_and(|l| l.elapsed() < roi.max(Duration::from_secs(60)))
}

/// Ping có giới hạn giờ. `Err` = sqlx bỏ hẳn kết nối này và mở cái mới.
async fn con_song(conn: &mut PgConnection) -> Result<(), sqlx::Error> {
    let r = tokio::time::timeout(PING_TOI_DA, conn.ping()).await.unwrap_or(Err(sqlx::Error::PoolTimedOut));
    if r.is_err() {
        ghi_dut();
    }
    r
}

/// Câu hỏi ngắn mà trang nào cũng chạy (phiên, quyền): quá `HOI_LAI` giây hoặc lỗi thì hỏi lại một lần bằng kết nối khác, thay vì treo cả
/// trang theo một kết nối chết. Chỉ dùng cho câu đọc.
pub async fn hoi_lai<T, F: std::future::Future<Output = Result<T, sqlx::Error>>>(hoi: impl Fn() -> F) -> Result<T, sqlx::Error> {
    if let Ok(Ok(v)) = tokio::time::timeout(HOI_LAI, hoi()).await {
        return Ok(v);
    }
    ghi_dut();
    hoi().await
}

/// Seconds before the pool closes an idle connection (< the ~300 s Neon suspend threshold).
const IDLE_TIMEOUT_SECS: u64 = 240;

/// Runs pending migrations. Returns the versions the database has applied but this build lacks
/// (ascending; empty = in sync). Checksum mismatch and dirty migrations still return an error.
pub async fn run_migrations(pool: &PgPool) -> Result<Vec<i64>, sqlx::migrate::MigrateError> {
    let mut migrator = sqlx::migrate!("../../migrations");
    // DB may be ahead of this build (newer code already migrated a shared DB): keep running, caller warns.
    migrator.set_ignore_missing(true);
    migrator.run(pool).await?;
    // Phần 2: bản sao tra cứu thiết bị (VIEW) trên database chính khi 4 nhóm Bảo trì, MAINTENANCE REQUIRED còn ở đây
    crate::server::databases::lookup::ensure_on_fresh_main(pool).await.map_err(sqlx::migrate::MigrateError::Execute)?;
    let applied: Vec<i64> =
        sqlx::query_scalar("SELECT version FROM _sqlx_migrations WHERE success ORDER BY version")
            .fetch_all(pool)
            .await?;
    Ok(applied.into_iter().filter(|v| !migrator.version_exists(*v)).collect())
}

/// Remember the versions found by `run_migrations` so the settings page can warn ADMIN.
pub fn set_unknown_migrations(versions: Vec<i64>) {
    let _ = UNKNOWN_MIGRATIONS.set(versions);
}

/// Versions the database has but this build lacks (empty before startup finished).
pub fn unknown_migrations() -> &'static [i64] {
    UNKNOWN_MIGRATIONS.get().map(|v| v.as_slice()).unwrap_or(&[])
}

/// Lưu pool để các hàm phía server (server function, middleware) dùng chung. Gọi một lần lúc khởi động.
pub fn init_pool(pool: PgPool) {
    let _ = POOL.set(pool);
}

pub fn pool() -> &'static PgPool {
    POOL.get()
        .expect("Database chưa được khởi tạo (thiếu init_pool)")
}

/// Kết nối của việc chạy nền (và lúc cất nội dung file vừa gửi). Trong test chưa gọi `connect` thì dùng chung.
pub fn pool_nen() -> &'static PgPool {
    NEN.get().unwrap_or_else(|| pool())
}
