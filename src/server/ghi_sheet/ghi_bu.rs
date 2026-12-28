//! Thiết bị, lần bảo trì có trong app mà không có trên Google Sheet (6a, 28/12/2026): liệt kê để Admin chọn dòng ghi bù.
//! Đọc Sheet thật lúc mở danh sách; file nào đọc không được thì báo lỗi, không đoán.

use std::collections::HashSet;

use sqlx::types::Uuid;
use sqlx::PgPool;

use super::{hang_cho, BAO_TRI, THIET_BI};
use crate::api::equipment::MutationResult;
use crate::api::ghi_sheet::{ChuaLen, ChuaLenData, GHI_BU_TOI_DA};
use crate::server::databases::{lookup, routing};
use crate::server::import::text::khoa_id;
use crate::server::ma_thiet_bi::BangMa;
use crate::server::sheet_sync::{db, parse};

const HIEN: usize = 1000;

/// Khóa (ID thiết bị hoặc dấu vân tay) của các dòng trong một bảng vừa đọc.
pub fn khoa_cua(rows: &[Vec<String>], header: i32, kind: &str, ma: &BangMa) -> Result<HashSet<String>, String> {
    Ok(if kind == THIET_BI {
        let p = parse::parse_equipment(rows, header, ma)?;
        p.rows.iter().map(|r| khoa_id(&r.code)).chain(p.trung).collect()
    } else {
        parse::parse_maintenance(rows, header, ma)?.rows.into_iter().map(|r| r.fingerprint).collect()
    })
}

/// Mọi khóa đang có trên các file đang bật.
async fn tren_sheet(pool: &PgPool, kind: &str) -> Result<Result<HashSet<String>, String>, sqlx::Error> {
    let (nguon, ma) = tokio::try_join!(hang_cho::nguon_bat(pool, kind), BangMa::doc(pool))?;
    let mut ra = HashSet::new();
    for src in nguon {
        match db::fetch(&src).await.map_err(|e| e.to_string()).and_then(|rows| khoa_cua(&rows, src.header_row, kind, &ma)) {
            Ok(v) => ra.extend(v),
            Err(m) => return Ok(Err(format!("Chưa so được với Google Sheet «{}»: {m}", src.label))),
        }
    }
    Ok(Ok(ra))
}

pub async fn danh_sach(pool: &PgPool, kind: &str) -> Result<ChuaLenData, sqlx::Error> {
    let loi = |m: &str| Ok(ChuaLenData { loi: m.to_string(), ..Default::default() });
    if hang_cho::nguon_bat(pool, kind).await?.is_empty() {
        return loi("Chưa có nguồn Google Sheet nào đang bật.");
    }
    match tren_sheet(pool, kind).await? {
        Ok(t) => so_voi(pool, kind, &t).await,
        Err(m) => loi(&m),
    }
}

/// Dòng trong app mà `tren` (các khóa trên Sheet) không có.
pub async fn so_voi(pool: &PgPool, kind: &str, tren: &HashSet<String>) -> Result<ChuaLenData, sqlx::Error> {
    // Đang chờ ghi hoặc chờ duyệt xóa thì không phải dòng bị bỏ sót
    let cho: Vec<(String, String)> = sqlx::query_as("SELECT ma, khoa FROM sheet_cho_ghi WHERE kind = $1 AND viec IN ('THEM', 'XOA') AND trang_thai IN ('CHO_GHI', 'CHO_DUYET', 'XUNG_DOT')").bind(kind).fetch_all(pool).await?;
    let ds: Vec<ChuaLen> = if kind == THIET_BI {
        let cho: HashSet<String> = cho.iter().map(|c| khoa_id(&c.0)).collect();
        let kho = routing::pool_or(lookup::THIET_BI, pool);
        let tb = sqlx::query_as::<_, (String, String, String)>("SELECT code, name, to_char(created_at AT TIME ZONE 'Asia/Ho_Chi_Minh', 'DD/MM/YYYY') FROM equipment WHERE deleted_at IS NULL ORDER BY code").fetch_all(&kho);
        let thay = sqlx::query_scalar::<_, String>("SELECT ma FROM thiet_bi_tren_sheet").fetch_all(pool);
        let tu_sheet = sqlx::query_scalar::<_, String>("SELECT after_data->>'code' FROM maintenance_history WHERE entity_type = 'equipment' AND action = 'CREATE' AND summary LIKE 'Đồng bộ Google Sheet:%' AND after_data ? 'code'").fetch_all(pool);
        // Đang nghi là đã đổi ID trên Sheet: ghi bù thì Sheet có hai dòng cho một thiết bị
        let nghi = sqlx::query_scalar::<_, String>("SELECT unnest(ung_vien) FROM thiet_bi_nghi_doi WHERE trang_thai = 'CHO'").fetch_all(pool);
        let (tb, thay, tu_sheet, nghi, ma) = tokio::try_join!(tb, thay, tu_sheet, nghi, BangMa::doc(pool))?;
        let cho: HashSet<String> = cho.into_iter().chain(nghi.iter().map(|m| khoa_id(m))).collect();
        let tung: HashSet<String> = thay.iter().chain(&tu_sheet).map(|m| khoa_id(&ma.nay(m))).collect();
        tb.into_iter()
            .filter(|t| !tren.contains(&khoa_id(&t.0)) && !cho.contains(&khoa_id(&t.0)))
            .map(|(m, ten, ngay)| ChuaLen { tung_co: tung.contains(&khoa_id(&m)), khoa: m.clone(), ma: m, noi_dung: ten, ngay })
            .collect()
    } else {
        let cho: HashSet<String> = cho.into_iter().map(|c| c.1).collect();
        // Dòng lấy từ Sheet mà nay không còn trên Sheet: người dùng đã xóa trên Sheet, không ghi lại
        sqlx::query_as::<_, (String, String, String, Option<String>, Option<String>)>(
            "SELECT fingerprint, equipment_code, to_char(performed_on, 'DD/MM/YYYY'), form, content FROM maintenance_log_entries WHERE origin <> 'sheet' ORDER BY performed_on DESC, equipment_code",
        )
        .fetch_all(&routing::pool_or(lookup::BAO_TRI, pool))
        .await?
        .into_iter()
        .filter(|d| !tren.contains(&d.0) && !cho.contains(&d.0))
        .map(|(khoa, ma, ngay, form, nd)| ChuaLen { khoa, ma, ngay, tung_co: false, noi_dung: [form, nd].into_iter().flatten().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(" · ") })
        .collect()
    };
    Ok(ChuaLenData { tong: ds.len(), ds: ds.into_iter().take(HIEN).collect(), loi: String::new() })
}

/// Đưa các dòng Admin chọn vào hàng chờ ghi. Lúc ghi vẫn đọc lại Sheet: dòng đã có thì không ghi thêm.
pub async fn ghi(pool: &PgPool, admin: Uuid, kind: &str, khoa: &[String]) -> Result<MutationResult, sqlx::Error> {
    if khoa.is_empty() || khoa.len() > GHI_BU_TOI_DA {
        return Ok(MutationResult::failure(format!("Chọn từ 1 đến {GHI_BU_TOI_DA} dòng mỗi lượt.")));
    }
    let nguon: Option<Uuid> = sqlx::query_scalar("SELECT nguon_nhan_dong($1)").bind(kind).fetch_one(pool).await?;
    let Some(nguon) = nguon else { return Ok(MutationResult::failure(super::CHUA_CHON_FILE)) };
    // Chỉ nhận khóa có thật trong app
    let co: Vec<(String, String)> = if kind == THIET_BI {
        sqlx::query_as("SELECT code, '' FROM equipment WHERE deleted_at IS NULL AND code = ANY($1)").bind(khoa).fetch_all(&routing::pool_or(lookup::THIET_BI, pool)).await?
    } else {
        sqlx::query_as("SELECT equipment_code, fingerprint FROM maintenance_log_entries WHERE origin <> 'sheet' AND fingerprint = ANY($1)").bind(khoa).fetch_all(&routing::pool_or(lookup::BAO_TRI, pool)).await?
    };
    let (ma, dau): (Vec<String>, Vec<String>) = co.into_iter().unzip();
    let mut tx = pool.begin().await?;
    let n = sqlx::query(
        "INSERT INTO sheet_cho_ghi (source_id, kind, viec, ma, khoa, trang_thai, nguoi) SELECT $1, $2, 'THEM', *, 'CHO_GHI', $5 FROM UNNEST($3::text[], $4::text[]) \
         ON CONFLICT (kind, viec, upper(ma), khoa) WHERE trang_thai IN ('CHO_GHI', 'CHO_DUYET', 'XUNG_DOT') DO NOTHING",
    )
    .bind(nguon)
    .bind(kind)
    .bind(&ma)
    .bind(&dau)
    .bind(admin)
    .execute(&mut *tx)
    .await?
    .rows_affected();
    if n == 0 {
        return Ok(MutationResult::failure("Các dòng đã chọn không còn hoặc đang chờ ghi rồi."));
    }
    let ke: Vec<&str> = ma.iter().take(5).map(String::as_str).collect();
    let loai = if kind == BAO_TRI { "lần bảo trì" } else { "thiết bị" };
    sqlx::query("INSERT INTO maintenance_history (user_id, entity_type, entity_id, action, summary) VALUES ($1, 'sheet_source', $2, 'UPDATE', $3)")
        .bind(admin)
        .bind(nguon)
        .bind(format!("Ghi bù {n} {loai} lên Google Sheet: {}{}", ke.join(", "), if ma.len() > 5 { "…" } else { "" }))
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    super::ghi_nen(pool, kind);
    Ok(MutationResult { ok: true, message: format!("Đang ghi {n} dòng lên Google Sheet."), code: String::new() })
}
