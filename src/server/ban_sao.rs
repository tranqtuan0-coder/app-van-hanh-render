//! Bản trong database của từng tab Google Sheet mà form QR và báo cáo dùng.
//! Người dùng 29/12/2026: "Google sheet là chỉ mở khi đồng bộ thôi". Người đang thao tác chỉ đọc bảng `ban_sao_sheet`;
//! Bảng thuộc nhóm Bảng dùng chung nên nằm ở database Admin đặt cho nhóm đó; mẫu QR, form, báo cáo ở database chính.
//! Google Sheet được mở khi thêm nguồn, khi bấm Đồng bộ và khi bộ lập lịch tới hạn.

use serde_json::Value;
use sqlx::types::Json;
use sqlx::PgPool;

use super::databases::routing::{self, Writer};
use super::du_lieu_chung::{doc_sheet::{cau_loi, ten_tab}, NHOM};
use super::sheets::{self, GoogleApp};
use crate::api::ban_sao::BanSaoDong;

/// Khóa Google của mọi chỗ dán link (Dữ liệu chung, Tool hỗ trợ, Báo cáo).
const KHOA: GoogleApp = GoogleApp::CommonData;
const O_TOI_DA: usize = 400_000;
type Luoi = Vec<Vec<String>>;

#[derive(Debug, Clone, Default)]
pub struct BanSao {
    pub ten_file: String,
    pub ten_tab: String,
    pub luoi: Luoi,
    pub that: Option<Vec<Vec<Value>>>,
    /// Giờ Việt Nam của lần đồng bộ được gần nhất
    pub luc: String,
}

fn he_thong(e: sqlx::Error) -> String {
    tracing::error!("bản sao Google Sheet: {e}");
    "Lỗi hệ thống, vui lòng thử lại sau.".into()
}

fn kho(chinh: &PgPool) -> PgPool {
    routing::pool_or(NHOM, chinh)
}

fn ghi(chinh: &PgPool) -> Result<Writer, String> {
    routing::writer_with(NHOM, chinh)
}

/// Mở Google Sheet đọc một tab. `tab` rỗng thì file phải chỉ có một tab.
pub async fn doc_google(id: &str, tab: &str, can_that: bool) -> Result<BanSao, String> {
    let cau = |e, t: &str| cau_loi(&e, id, t);
    let tabs = sheets::tabs(KHOA, id).await.map_err(|e| cau(e, tab))?;
    let tab = match (tabs.iter().find(|t| t.0 == tab), &tabs[..]) {
        (Some(t), _) => &t.0,
        (None, [mot]) if tab.is_empty() => &mot.0,
        _ if tab.is_empty() => return Err("Chưa chọn tab.".into()),
        _ => return Err(format!("Không còn tab “{tab}” trong file.")),
    };
    let vung = ten_tab(tab);
    let that = async {
        match can_that {
            true => sheets::fetch_cells(KHOA, id, &vung).await.map(Some),
            false => Ok(None),
        }
    };
    let (luoi, ten, that) = tokio::try_join!(sheets::fetch_values(KHOA, id, &vung), sheets::ten_file(KHOA, id), that).map_err(|e| cau(e, tab))?;
    Ok(BanSao { ten_file: ten.chars().take(80).collect(), ten_tab: tab.clone(), luoi, that, luc: String::new() })
}

/// Chỉ đọc database. `None`: tab này chưa đồng bộ được lần nào.
pub async fn lay(pool: &PgPool, id: &str, tab: &str, can_that: bool) -> Result<Option<BanSao>, String> {
    type Dong = (String, String, Json<Luoi>, Option<Json<Vec<Vec<Value>>>>, String);
    let r: Option<Dong> = sqlx::query_as(
        "SELECT ten_file, ten_tab, luoi, CASE WHEN $3 THEN that END, to_char(luc AT TIME ZONE 'Asia/Ho_Chi_Minh', 'DD/MM/YYYY HH24:MI') \
         FROM ban_sao_sheet WHERE sheet_id = $1 AND tab = $2 AND luc IS NOT NULL AND (NOT $3 OR that IS NOT NULL)",
    )
    .bind(id)
    .bind(tab)
    .bind(can_that)
    .fetch_optional(&kho(pool))
    .await
    .map_err(he_thong)?;
    Ok(r.map(|(ten_file, ten_tab, luoi, that, luc)| BanSao { ten_file, ten_tab, luoi: luoi.0, that: that.map(|t| t.0), luc }))
}

/// Mở Google Sheet, ghi vào database. Không đọc được thì giữ bản đang có và ghi lại lý do.
pub async fn dong_bo(pool: &PgPool, id: &str, tab: &str, can_that: bool) -> Result<(), String> {
    let cu: Option<bool> = sqlx::query_scalar("SELECT can_that FROM ban_sao_sheet WHERE sheet_id = $1 AND tab = $2").bind(id).bind(tab).fetch_optional(&kho(pool)).await.map_err(he_thong)?;
    let kq = doc_google(id, tab, can_that || cu == Some(true)).await.and_then(|b| match b.luoi.iter().map(Vec::len).sum::<usize>() {
        n if n > O_TOI_DA => Err(format!("Bảng quá lớn. Tối đa {O_TOI_DA} ô.")),
        _ => Ok(b),
    });
    luu(pool, id, tab, &kq).await?;
    kq.map(|_| ())
}

/// Lần đọc hỏng của tab chưa có trong database (gõ nhầm link) thì không giữ gì.
pub async fn luu(pool: &PgPool, id: &str, tab: &str, kq: &Result<BanSao, String>) -> Result<(), String> {
    let w = ghi(pool)?;
    match kq {
        Ok(b) => sqlx::query(
            "INSERT INTO ban_sao_sheet AS x (sheet_id, tab, ten_file, ten_tab, luoi, that, can_that, luc, thu_luc) VALUES ($1, $2, $3, $4, $5, $6, $6 IS NOT NULL, now(), now()) \
             ON CONFLICT (sheet_id, tab) DO UPDATE SET ten_file = excluded.ten_file, ten_tab = excluded.ten_tab, luoi = excluded.luoi, \
             that = coalesce(excluded.that, x.that), can_that = x.can_that OR excluded.can_that, luc = now(), thu_luc = now(), loi = ''",
        )
        .bind(id)
        .bind(tab)
        .bind(&b.ten_file)
        .bind(&b.ten_tab)
        .bind(Json(&b.luoi))
        .bind(b.that.as_ref().map(Json)),
        Err(m) => sqlx::query("UPDATE ban_sao_sheet SET thu_luc = now(), loi = $3 WHERE sheet_id = $1 AND tab = $2").bind(id).bind(tab).bind(m),
    }
    .execute(&w.pool)
    .await
    .map(|_| ())
    .map_err(he_thong)
}

/// So từng dòng của bản trong database với bản vừa đọc từ Sheet. `None`: không có gì mới.
pub fn so_dong<T: serde::Serialize>(cu: Option<&[T]>, moi: &[T]) -> Option<String> {
    let Some(cu) = cu else { return Some(format!("chưa có trong app, Sheet có {} dòng", moi.len())) };
    let gon = |ds: &[T]| ds.iter().filter_map(|d| serde_json::to_string(d).ok()).collect::<Vec<_>>();
    let (cu, moi) = (gon(cu), gon(moi));
    if cu == moi {
        return None;
    }
    let mut con = std::collections::HashMap::<&str, usize>::new();
    for d in &cu {
        *con.entry(d).or_default() += 1;
    }
    let mut them = 0;
    for d in &moi {
        match con.get_mut(d.as_str()) {
            Some(n) if *n > 0 => *n -= 1,
            _ => them += 1,
        }
    }
    let cau = [(them, "dòng mới hoặc đã sửa"), (con.values().sum(), "dòng cũ không còn")].into_iter().filter(|c| c.0 > 0).map(|c| format!("{} {}", c.0, c.1)).collect::<Vec<_>>();
    Some(if cau.is_empty() { "thứ tự dòng đã đổi".into() } else { cau.join(", ") })
}

/// "Kiểm tra dữ liệu": mở Google Sheet, so với database, không đổi dữ liệu. `None`: không có gì mới.
pub async fn kiem_tra(pool: &PgPool, id: &str, tab: &str) -> Result<Option<String>, String> {
    let moi = doc_google(id, tab, false).await?;
    let cu = lay(pool, id, tab, false).await?;
    let khac = so_dong(cu.as_ref().map(|c| &c.luoi[..]), &moi.luoi);
    if khac.is_none() {
        // Đọc được và không khác: lỗi của lần đồng bộ trước không còn đúng
        let w = ghi(pool)?;
        sqlx::query("UPDATE ban_sao_sheet SET loi = '' WHERE sheet_id = $1 AND tab = $2 AND loi <> ''").bind(id).bind(tab).execute(&w.pool).await.map_err(he_thong)?;
    }
    Ok(khac)
}

/// Bản trong database. Nguồn có từ trước khi có bảng này thì đồng bộ một lần đầu.
pub async fn hoac_dong_bo(pool: &PgPool, id: &str, tab: &str, can_that: bool) -> Result<BanSao, String> {
    if let Some(b) = lay(pool, id, tab, can_that).await? {
        return Ok(b);
    }
    dong_bo(pool, id, tab, can_that).await?;
    lay(pool, id, tab, can_that).await?.ok_or_else(|| "Bảng này chưa đồng bộ được.".into())
}

/// Các mẫu QR, form, báo cáo đang dùng những file này: (id file, tên nơi dùng).
async fn dung_o(chinh: &PgPool, id: &[String]) -> Result<Vec<(String, String)>, sqlx::Error> {
    sqlx::query_as(
        "SELECT i, d.ten FROM unnest($1::text[]) i, LATERAL ( \
           SELECT 1 AS k, 'Mã QR: ' || q.ten AS ten FROM qr_mau q WHERE NOT q.da_xoa AND strpos(q.cau_hinh::text, i) > 0 \
           UNION ALL SELECT 2, 'Form: ' || f.ten FROM qr_form f WHERE NOT f.da_xoa AND strpos(f.cau_hinh->>'nguon', i) > 0 \
           UNION ALL SELECT 3, 'Báo cáo: ' || coalesce(nullif(c.noi_dung->>'ten', ''), 'chưa đặt tên') FROM bao_cao c WHERE strpos(c.noi_dung::text, i) > 0 \
           UNION ALL SELECT 4, 'Mẫu báo cáo: ' || m.ten FROM bao_cao_mau m WHERE strpos(m.noi_dung::text, i) > 0) d ORDER BY d.k, d.ten",
    )
    .bind(id)
    .fetch_all(chinh)
    .await
}

pub async fn ds(pool: &PgPool) -> Result<Vec<BanSaoDong>, sqlx::Error> {
    type Dong = (String, String, String, i32, Option<String>, String, Option<i32>);
    let r: Vec<Dong> = sqlx::query_as(
        "SELECT sheet_id, tab, concat_ws(' › ', nullif(ten_file, ''), nullif(ten_tab, '')), greatest(jsonb_array_length(luoi) - 1, 0), \
         to_char(luc AT TIME ZONE 'Asia/Ho_Chi_Minh', 'DD/MM/YYYY HH24:MI'), loi, chu_ky FROM ban_sao_sheet ORDER BY 3, 1, 2",
    )
    .fetch_all(&kho(pool))
    .await?;
    let dung = dung_o(pool, &cac_id(r.iter().map(|d| &d.0))).await?;
    Ok(r.into_iter()
        .map(|(sheet_id, tab, ten, so_dong, luc, loi, chu_ky)| {
            let dung_o = dung.iter().filter(|d| d.0 == sheet_id).map(|d| d.1.clone()).collect();
            BanSaoDong { sheet_id, tab, ten, so_dong, luc: luc.unwrap_or_default(), loi, chu_ky, dung_o }
        })
        .collect())
}

fn cac_id<'a>(id: impl Iterator<Item = &'a String>) -> Vec<String> {
    id.collect::<std::collections::BTreeSet<_>>().into_iter().cloned().collect()
}

pub async fn dat_chu_ky(pool: &PgPool, id: &str, tab: &str, phut: Option<i32>) -> Result<(), String> {
    let w = ghi(pool)?;
    sqlx::query("UPDATE ban_sao_sheet SET chu_ky = $3 WHERE sheet_id = $1 AND tab = $2").bind(id).bind(tab).bind(phut).execute(&w.pool).await.map(|_| ()).map_err(he_thong)
}

/// Bộ lập lịch: bỏ bản không còn mẫu, form, báo cáo nào dùng (đọc lại được từ Sheet), đồng bộ bản tới hạn.
pub async fn tick(pool: &PgPool) {
    let den: Vec<(String, String)> = match sqlx::query_as("SELECT sheet_id, tab FROM ban_sao_sheet WHERE chu_ky IS NOT NULL AND thu_luc + make_interval(mins => chu_ky) <= now() ORDER BY thu_luc").fetch_all(&kho(pool)).await {
        Ok(d) => d,
        Err(e) => return tracing::warn!("đồng bộ Google Sheet của mã QR, báo cáo: {e}"),
    };
    if den.is_empty() {
        return;
    }
    let bo = bo_thua(pool).await.unwrap_or_else(|e| {
        tracing::warn!("đồng bộ Google Sheet của mã QR, báo cáo: {e}");
        Vec::new()
    });
    for (id, tab) in den.into_iter().filter(|d| !bo.contains(&d.0)) {
        let lam = tokio::time::timeout(std::time::Duration::from_secs(120), dong_bo(pool, &id, &tab, false)).await;
        let loi = match lam {
            Ok(Ok(())) => continue,
            Ok(Err(m)) => m,
            Err(_) => "Quá thời gian chờ.".to_string(),
        };
        tracing::warn!("đồng bộ Google Sheet của mã QR, báo cáo: {loi}");
        if let Err(e) = luu(pool, &id, &tab, &Err(loi)).await {
            tracing::warn!("đồng bộ Google Sheet của mã QR, báo cáo: {e}");
        }
    }
}

/// Bỏ bản không còn nơi dùng, trả id các file đã bỏ. Giữ một ngày, vì nguồn vừa kiểm tra có thể chưa bấm lưu.
pub async fn bo_thua(pool: &PgPool) -> Result<Vec<String>, String> {
    let id: Vec<String> = sqlx::query_scalar("SELECT DISTINCT sheet_id FROM ban_sao_sheet WHERE dau_luc < now() - interval '1 day'").fetch_all(&kho(pool)).await.map_err(he_thong)?;
    let con = dung_o(pool, &id).await.map_err(he_thong)?;
    let bo: Vec<String> = id.into_iter().filter(|i| !con.iter().any(|c| c.0 == *i)).collect();
    if !bo.is_empty() {
        let w = ghi(pool)?;
        sqlx::query("DELETE FROM ban_sao_sheet WHERE sheet_id = ANY($1)").bind(&bo).execute(&w.pool).await.map_err(he_thong)?;
    }
    Ok(bo)
}

pub async fn secs_until_next(pool: &PgPool) -> Option<f64> {
    sqlx::query_scalar("SELECT EXTRACT(EPOCH FROM min(thu_luc + make_interval(mins => chu_ky)) - now())::float8 FROM ban_sao_sheet WHERE chu_ky IS NOT NULL").fetch_one(&kho(pool)).await.ok().flatten()
}

#[cfg(test)]
mod tests {
    use super::so_dong;

    #[test]
    fn so_dong_moi_da_sua_khong_con() {
        let cu = ["a", "b", "b"];
        assert_eq!(so_dong(Some(&cu), &["a", "b", "b"]), None);
        assert_eq!(so_dong(Some(&cu), &["a", "b", "c", "d"]).unwrap(), "2 dòng mới hoặc đã sửa, 1 dòng cũ không còn");
        assert_eq!(so_dong(Some(&cu), &["a", "b", "b", "b"]).unwrap(), "1 dòng mới hoặc đã sửa");
        assert_eq!(so_dong(Some(&cu), &["a"]).unwrap(), "2 dòng cũ không còn");
        assert_eq!(so_dong(Some(&cu), &["b", "a", "b"]).unwrap(), "thứ tự dòng đã đổi");
        assert_eq!(so_dong(None, &["a"]).unwrap(), "chưa có trong app, Sheet có 1 dòng");
    }
}
