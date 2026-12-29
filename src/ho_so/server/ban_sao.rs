//! Bản trong database của tab Danh mục hồ sơ và tab Hướng dẫn vận hành.
//! Người dùng 29/12/2026: "Google sheet là chỉ mở khi đồng bộ thôi": các trang chỉ đọc bảng `ho_so_ban_sao` (nhóm `ho_so`).
//! Google Sheet được mở khi lưu cài đặt, bấm Đồng bộ app, tới chu kỳ, và trước lẫn sau khi app ghi một dòng.

use sqlx::types::chrono::{DateTime, Utc};
use sqlx::types::Json;
use sqlx::PgPool;

use super::google::{GErr, Google, Grid};
use super::service::sa_email;
use super::store::{self, Settings};
use crate::ho_so::api::DongBo;
use crate::ho_so::logic::CHO_CHON;
use crate::server::databases::routing;

const NHOM: &str = "ho_so";
pub const CHUA_CO: &str = "Chưa đồng bộ từ Google Sheet lần nào. App đang đồng bộ, tải lại trang sau ít phút.";

fn he_thong(e: sqlx::Error) -> String {
    tracing::error!("ho_so: bản sao Google Sheet: {e}");
    "Lỗi hệ thống, vui lòng thử lại.".into()
}

/// Các tab đang khai báo: (id file, tab, tên nguồn).
fn nguon(s: &Settings) -> Vec<(&str, &str, &'static str)> {
    let mut v = Vec::new();
    if s.has_sheet() {
        v.push((s.danh_muc.sheet_id.as_str(), s.danh_muc.tab.as_str(), "Danh mục hồ sơ"));
    }
    if s.hd_co() {
        v.push((s.hd_sheet(), s.huong_dan.tab.as_str(), "Hướng dẫn vận hành"));
    }
    v
}

/// Mở Google Sheet đọc một tab.
pub async fn doc_google(g: &Google, sheet_id: &str, tab: &str) -> Result<Grid, String> {
    g.grid(sheet_id, tab).await.map_err(|e| match e {
        GErr::BadRange => format!("Trong file không có tab \"{tab}\". {CHO_CHON} tab."),
        e => e.message(sa_email().as_deref()),
    })
}

/// Chỉ đọc database. Chưa có bản nào thì gọi bộ lập lịch đồng bộ, không mở Google ở đây.
pub async fn lay(chinh: &PgPool, sheet_id: &str, tab: &str) -> Result<Grid, String> {
    let r: Option<(Option<Json<Grid>>, String)> =
        sqlx::query_as("SELECT luoi, loi FROM ho_so_ban_sao WHERE sheet_id = $1 AND tab = $2").bind(sheet_id).bind(tab).fetch_optional(&routing::pool_or(NHOM, chinh)).await.map_err(he_thong)?;
    match r {
        Some((Some(l), _)) => Ok(l.0),
        Some((None, loi)) if !loi.is_empty() => Err(loi),
        _ => {
            crate::server::sync_schedule::wake();
            Err(CHUA_CO.into())
        }
    }
}

/// Mở Google Sheet, ghi vào database. Không đọc được thì giữ bản đang có và ghi lại lý do.
pub async fn dong_bo_tab(chinh: &PgPool, g: &Result<Google, String>, sheet_id: &str, tab: &str) -> Result<(), String> {
    // Nhóm đang chuyển sang database khác thì chưa đọc Google
    let w = routing::writer_with(NHOM, chinh)?;
    let luc: DateTime<Utc> = Utc::now();
    let kq = match g {
        Ok(g) => tokio::time::timeout(std::time::Duration::from_secs(120), doc_google(g, sheet_id, tab)).await.unwrap_or_else(|_| Err("Google trả lời quá lâu.".into())),
        Err(m) => Err(m.clone()),
    };
    match &kq {
        // Lần đọc bắt đầu trước không đè lên lần đọc bắt đầu sau
        Ok(l) => sqlx::query(
            "INSERT INTO ho_so_ban_sao AS x (sheet_id, tab, luoi, luc) VALUES ($1, $2, $3, $4) \
             ON CONFLICT (sheet_id, tab) DO UPDATE SET luoi = excluded.luoi, luc = excluded.luc, thu_luc = now(), loi = '' WHERE x.luc IS NULL OR x.luc <= excluded.luc",
        )
        .bind(sheet_id)
        .bind(tab)
        .bind(Json(l))
        .bind(luc),
        Err(m) => {
            tracing::warn!("ho_so: chưa đồng bộ được Google Sheet: {m}");
            sqlx::query("INSERT INTO ho_so_ban_sao (sheet_id, tab, loi) VALUES ($1, $2, $3) ON CONFLICT (sheet_id, tab) DO UPDATE SET thu_luc = now(), loi = excluded.loi").bind(sheet_id).bind(tab).bind(m)
        }
    }
    .execute(&w.pool)
    .await
    .map_err(he_thong)?;
    kq.map(|_| ())
}

/// Đồng bộ mọi tab đang khai báo, bỏ bản của tab không còn khai báo. Lỗi của từng tab nằm ở `trang_thai`.
pub async fn dong_bo(chinh: &PgPool, g: &Result<Google, String>, s: &Settings) -> Result<(), String> {
    let ds = nguon(s);
    let mut kq = Ok(());
    for (id, tab, _) in &ds {
        kq = kq.and(dong_bo_tab(chinh, g, id, tab).await);
    }
    let (id, tab): (Vec<&str>, Vec<&str>) = ds.iter().map(|d| (d.0, d.1)).unzip();
    let w = routing::writer_with(NHOM, chinh)?;
    sqlx::query("DELETE FROM ho_so_ban_sao WHERE (sheet_id, tab) NOT IN (SELECT * FROM unnest($1::text[], $2::text[]))").bind(id).bind(tab).execute(&w.pool).await.map_err(he_thong)?;
    kq
}

/// "Kiểm tra dữ liệu": mở Google Sheet, so từng tab đang khai báo với database, không đổi dữ liệu. `None`: không có gì mới.
pub async fn kiem_tra(chinh: &PgPool, g: &Result<Google, String>, s: &Settings) -> Result<Option<String>, String> {
    let g = g.as_ref().map_err(Clone::clone)?;
    let mut khac = Vec::new();
    for (id, tab, ten) in nguon(s) {
        let moi = tokio::time::timeout(std::time::Duration::from_secs(120), doc_google(g, id, tab)).await.unwrap_or_else(|_| Err("Google trả lời quá lâu.".into())).map_err(|m| format!("{ten}: {m}"))?;
        let cu = sqlx::query_scalar::<_, Option<Json<Grid>>>("SELECT luoi FROM ho_so_ban_sao WHERE sheet_id = $1 AND tab = $2").bind(id).bind(tab).fetch_optional(&routing::pool_or(NHOM, chinh)).await.map_err(he_thong)?.flatten();
        let dong = crate::server::ban_sao::so_dong(cu.as_ref().map(|c| &c.0.rows[..]), &moi.rows);
        // Danh sách chọn của cột đổi thì cũng phải đồng bộ
        match dong.or_else(|| cu.is_some_and(|c| c.0 != moi).then(|| "danh sách chọn đã đổi".into())) {
            Some(c) => khac.push(format!("{ten}: {c}")),
            None => {
                let w = routing::writer_with(NHOM, chinh)?;
                sqlx::query("UPDATE ho_so_ban_sao SET loi = '' WHERE sheet_id = $1 AND tab = $2 AND loi <> ''").bind(id).bind(tab).execute(&w.pool).await.map_err(he_thong)?;
            }
        }
    }
    Ok((!khac.is_empty()).then(|| khac.join("; ")))
}

type Dong = (String, String, Option<String>, i32, String, f64);

async fn cac_ban(chinh: &PgPool) -> Result<Vec<Dong>, sqlx::Error> {
    sqlx::query_as(
        "SELECT sheet_id, tab, to_char(luc AT TIME ZONE 'Asia/Ho_Chi_Minh', 'DD/MM/YYYY HH24:MI'), coalesce(jsonb_array_length(luoi->'rows'), 0), loi, extract(epoch FROM now() - thu_luc)::float8 FROM ho_so_ban_sao",
    )
    .fetch_all(&routing::pool_or(NHOM, chinh))
    .await
}

/// Lần đồng bộ gần nhất của từng nguồn, cho Cài đặt dữ liệu.
pub async fn trang_thai(chinh: &PgPool, s: &Settings) -> Result<Vec<DongBo>, sqlx::Error> {
    let ban = cac_ban(chinh).await?;
    Ok(nguon(s)
        .into_iter()
        .map(|(id, tab, ten)| {
            let b = ban.iter().find(|b| b.0 == id && b.1 == tab);
            DongBo { ten: ten.into(), luc: b.and_then(|b| b.2.clone()).unwrap_or_default(), so_dong: b.map_or(0, |b| b.3), loi: b.map(|b| b.4.clone()).unwrap_or_default() }
        })
        .collect())
}

/// Số giây tới lần đồng bộ kế tiếp; tab chưa có bản nào thì 0.
async fn con_lai(chinh: &PgPool, s: &Settings) -> Option<f64> {
    let ds = nguon(s);
    if ds.is_empty() {
        return None;
    }
    let ban = cac_ban(chinh).await.map_err(he_thong).ok()?;
    ds.iter()
        .filter_map(|(id, tab, _)| match ban.iter().find(|b| b.0 == *id && b.1 == *tab) {
            Some(b) => s.chu_ky.map(|c| (f64::from(c) * 60.0 - b.5).max(0.0)),
            None => Some(0.0),
        })
        .reduce(f64::min)
}

pub async fn secs_until_next(chinh: &PgPool) -> Option<f64> {
    con_lai(chinh, &store::load(chinh).await.ok()?).await
}

/// Bộ lập lịch: đồng bộ khi tới chu kỳ hoặc có tab chưa đồng bộ lần nào.
pub async fn tick(chinh: &PgPool) {
    let Ok(s) = store::load(chinh).await else { return };
    if con_lai(chinh, &s).await.is_some_and(|c| c <= 0.0) {
        let _ = dong_bo(chinh, &ket_noi().await, &s).await;
    }
}

pub async fn ket_noi() -> Result<Google, String> {
    Google::connect().await.map_err(|e| e.message(sa_email().as_deref()))
}

#[cfg(test)]
mod tests {
    //! PostgreSQL thật + Google giả. TỰ XÓA và tạo lại schema `public`; bỏ qua khi không có TEST_DATABASE_URL.
    use super::*;
    use crate::ho_so::server::service::{load_kho, load_table, tests::{settings, setup}};
    use crate::server::databases::group_migrations::run_bundled_on;

    async fn moi(bien: &str) -> Option<PgPool> {
        let url = std::env::var(bien).ok()?;
        let p = sqlx::postgres::PgPoolOptions::new().max_connections(4).connect(&url).await.unwrap();
        sqlx::raw_sql("DROP SCHEMA public CASCADE; CREATE SCHEMA public;").execute(&p).await.unwrap();
        crate::server::db::run_migrations(&p).await.unwrap();
        run_bundled_on(&p, NHOM).await.unwrap();
        Some(p)
    }
    async fn dem(p: &PgPool) -> i64 {
        sqlx::query_scalar("SELECT count(*) FROM ho_so_ban_sao").fetch_one(p).await.unwrap()
    }

    #[tokio::test]
    async fn trang_doc_database_google_chi_mo_khi_dong_bo() {
        let Some(p) = moi("TEST_DATABASE_URL").await else { return eprintln!("Bỏ qua: chưa đặt TEST_DATABASE_URL") };
        let u: sqlx::types::Uuid = sqlx::query_scalar("INSERT INTO users (username, full_name, password_hash, role) VALUES ('nguoi_luu', 'Người lưu', 'x', 'EDITOR') RETURNING id").fetch_one(&p).await.unwrap();
        assert_eq!(secs_until_next(&p).await, None, "chưa khai báo Sheet");
        let (g, f) = setup("ROOT_BANSAO01").await;
        let s = Settings { chu_ky: Some(15), ..settings("ROOT_BANSAO01") };
        store::save(&p, u, &s).await.unwrap();
        assert_eq!(store::load(&p).await.unwrap(), s);

        // Chưa đồng bộ: trang báo, bộ lập lịch phải làm ngay
        assert_eq!(load_kho(&p, &s).await.err().unwrap(), CHUA_CO);
        assert_eq!(secs_until_next(&p).await, Some(0.0));

        let g = Ok(g);
        // Kiểm tra dữ liệu: báo có mới, chưa ghi gì; đồng bộ xong thì không còn gì mới
        assert!(kiem_tra(&p, &g, &s).await.unwrap().unwrap().starts_with("Danh mục hồ sơ: chưa có trong app"));
        assert_eq!(dem(&p).await, 0);
        dong_bo(&p, &g, &s).await.unwrap();
        assert_eq!(kiem_tra(&p, &g, &s).await.unwrap(), None);
        sqlx::query("UPDATE ho_so_ban_sao SET luoi = luoi #- '{rows,-1}', loi = 'Lỗi cũ'").execute(&p).await.unwrap();
        assert_eq!(kiem_tra(&p, &g, &s).await.unwrap().unwrap(), "Danh mục hồ sơ: 1 dòng mới hoặc đã sửa");
        dong_bo(&p, &g, &s).await.unwrap();
        sqlx::query("UPDATE ho_so_ban_sao SET loi = 'Lỗi cũ'").execute(&p).await.unwrap();
        assert_eq!(kiem_tra(&p, &g, &s).await.unwrap(), None);
        assert_eq!(trang_thai(&p, &s).await.unwrap()[0].loi, "", "đọc được và không khác thì lỗi cũ hết đúng");
        let google = load_table(g.as_ref().unwrap(), &s).await.unwrap();
        let kho = load_kho(&p, &s).await.unwrap();
        assert_eq!((&kho.grid, &kho.table.rows), (&google.grid, &google.table.rows), "đọc lại đúng từng ô, link file, danh sách chọn");
        assert!((800.0..=900.0).contains(&secs_until_next(&p).await.unwrap()));
        let tt = trang_thai(&p, &s).await.unwrap();
        assert!(tt.len() == 1 && tt[0].so_dong > 0 && tt[0].luc.len() == 16 && tt[0].loi.is_empty(), "{tt:?}");

        // Mất Google: vẫn còn dữ liệu, có lý do
        assert_eq!(dong_bo(&p, &Err("Không kết nối được Google.".into()), &s).await.unwrap_err(), "Không kết nối được Google.");
        assert_eq!(load_kho(&p, &s).await.unwrap().table.rows, google.table.rows);
        assert_eq!(trang_thai(&p, &s).await.unwrap()[0].loi, "Không kết nối được Google.");

        // Một lần đọc bắt đầu sau đã ghi rồi thì lần đọc cũ không đè
        sqlx::query("UPDATE ho_so_ban_sao SET luc = now() + interval '1 hour', luoi = jsonb_set(luoi, '{gid}', '77')").execute(&p).await.unwrap();
        dong_bo(&p, &g, &s).await.unwrap();
        assert_eq!(load_kho(&p, &s).await.unwrap().grid.gid, 77);

        // Tắt tự đồng bộ thì không hẹn nữa; đổi tab thì bỏ bản cũ
        store::save(&p, u, &Settings { chu_ky: None, ..s.clone() }).await.unwrap();
        assert_eq!(secs_until_next(&p).await, None);
        f.lock().unwrap().strict_tabs = true;
        let mut khac = s.clone();
        khac.danh_muc.tab = "Tab khác".into();
        assert!(dong_bo(&p, &g, &khac).await.unwrap_err().contains("không có tab"));
        assert!(load_kho(&p, &khac).await.err().unwrap().contains("không có tab"));
        assert_eq!(dem(&p).await, 1);
    }

    /// Người dùng 29/12/2026: "Nguồn database có nhiều nguồn. Chọn đúng nguồn cho từng loại."
    #[tokio::test]
    async fn ban_sao_o_database_cua_nhom_ho_so() {
        let (Some(p), Some(dich)) = (moi("TEST_DATABASE_URL").await, moi("TEST_TARGET_DATABASE_URL").await) else { return eprintln!("Bỏ qua: chưa đặt TEST_TARGET_DATABASE_URL") };
        let (g, _f) = setup("ROOT_BANSAO02").await;
        let s = settings("ROOT_BANSAO02");
        // Database chính không còn bảng này: đọc, ghi nhầm chỗ là lỗi ngay
        sqlx::raw_sql("DROP TABLE ho_so_ban_sao").execute(&p).await.unwrap();
        sqlx::query("WITH d AS (INSERT INTO data_databases (name, url, host, db_name, provider) VALUES ('Đích', $1, 'x', 'x', 'x') RETURNING id) INSERT INTO data_group_locations (code, database_id) SELECT $2, id FROM d")
            .bind(std::env::var("TEST_TARGET_DATABASE_URL").unwrap()).bind(NHOM).execute(&p).await.unwrap();
        routing::load(&p).await.unwrap();
        let kq = dong_bo(&p, &Ok(g), &s).await;
        let doc = load_kho(&p, &s).await.is_ok();
        routing::set(NHOM, None);
        assert_eq!((kq, doc, dem(&dich).await), (Ok(()), true, 1));
    }
}
