//! Lịch sử bảo trì (bảng `maintenance_log_entries`): xem danh sách, thêm tay, xóa. Dòng thêm tay tự ghi lên Sheet;
//! xóa dòng có trên Sheet thì chờ Admin duyệt mới xóa trên Sheet (`ghi_sheet`).
//! Dòng từ Google Sheet do đồng bộ ghi (`sheet_sync`); ba nguồn dùng chung dấu vân tay (ngày, ID, hình thức, nội dung)
//! nên cùng một lần bảo trì nhập từ nhiều nguồn chỉ được lưu một lần.


use chrono::NaiveDate;
use sqlx::types::Uuid;
use sqlx::{PgPool, Postgres, QueryBuilder};

use crate::server::databases::{lookup, routing};
use crate::api::history::{
    HistoryFilter, HistoryItem, HistoryRows, HistoryStats, ORIGINS, ORIGIN_SHEET,
};
use crate::api::plan::HistoryFacets;
use crate::components::ui::DeviceChoice;
use crate::server::auth::users::AuthUser;
use crate::server::auto_plan as plan;
use crate::server::han_sua;
use crate::server::ghi_sheet::{self, hang_cho::{self, LanBaoTriDaSua, LanBaoTriDaXoa, NoiLan}};
use crate::server::import::text::{clean, clean_opt};
use crate::server::ma_thiet_bi::{ma_nay, BangMa};
use crate::server::sheet_sync::parse::{
    fingerprint, parse_date,
};

#[derive(Debug)]
pub enum HistoryError {
    /// Lý do người dùng cần biết (tiếng Việt).
    Invalid(String),
    Db(sqlx::Error),
}

impl From<sqlx::Error> for HistoryError {
    fn from(e: sqlx::Error) -> Self {
        HistoryError::Db(e)
    }
}

fn invalid<T>(message: impl Into<String>) -> Result<T, HistoryError> {
    Err(HistoryError::Invalid(message.into()))
}

fn dmy(d: NaiveDate) -> String {
    d.format("%d/%m/%Y").to_string()
}

// ---------------------------------------------------------------------------
// Danh sách
// ---------------------------------------------------------------------------

/// Phần 2 (D2 a): thiết bị qua bản sao tra cứu ở cùng database với Lịch sử bảo trì.
const FROM_SQL: &str = " FROM maintenance_log_entries l \
    LEFT JOIN equipment_lookup e ON upper(e.code) = upper(l.equipment_code) AND e.deleted_at IS NULL";

/// Database của nhóm Lịch sử bảo trì (chính hoặc phụ).
fn data(main: &PgPool) -> PgPool {
    routing::pool_or(lookup::BAO_TRI, main)
}

/// Quyền ghi của nhóm (đang chuyển thì từ chối, chỉ xem).
fn writer(main: &PgPool) -> Result<routing::Writer, HistoryError> {
    routing::writer_with(lookup::BAO_TRI, main).map_err(HistoryError::Invalid)
}

/// E2 (a): nhật ký thay đổi ở database chính, ghi ngay sau khi lưu.
async fn audit(main: &PgPool, actor: Uuid, entity: Uuid, action: &str, summary: &str) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO maintenance_history (user_id, entity_type, entity_id, action, summary) \
         VALUES ($1, 'maintenance_log', $2, $3, $4)",
    )
    .bind(actor)
    .bind(entity)
    .bind(action)
    .bind(summary)
    .execute(main)
    .await?;
    Ok(())
}

pub(crate) fn period(year: i32, month: i32) -> Option<(NaiveDate, NaiveDate)> {
    if month == 0 {
        return plan::year_bounds(year);
    }
    let first = NaiveDate::from_ymd_opt(year, month as u32, 1)?;
    let next = if month == 12 { NaiveDate::from_ymd_opt(year + 1, 1, 1)? } else { NaiveDate::from_ymd_opt(year, month as u32 + 1, 1)? };
    Some((first, next.pred_opt()?))
}

fn push_where(qb: &mut QueryBuilder<'_, Postgres>, from: NaiveDate, to: NaiveDate, f: &HistoryFilter) {
    qb.push(" WHERE l.performed_on BETWEEN ").push_bind(from).push(" AND ").push_bind(to);
    let group = clean(&f.group);
    if !group.is_empty() {
        qb.push(" AND COALESCE(e.group_name, l.sheet_group, '') = ").push_bind(group);
    }
    let type_label = clean(&f.type_label);
    if !type_label.is_empty() {
        qb.push(" AND COALESCE(e.type_label, l.sheet_type, '') = ").push_bind(type_label);
    }
    if ORIGINS.contains(&f.origin.as_str()) {
        qb.push(" AND l.origin = ").push_bind(f.origin.clone());
    }
    let search = clean(&f.search);
    if !search.is_empty() {
        let pattern = format!("%{}%", crate::api::equipment::escape_like(&search));
        qb.push(" AND (l.equipment_code ILIKE ").push_bind(pattern.clone());
        qb.push(" OR COALESCE(e.name, l.sheet_name, '') ILIKE ").push_bind(pattern.clone());
        qb.push(" OR COALESCE(l.content, '') ILIKE ").push_bind(pattern.clone());
        qb.push(" OR COALESCE(l.performed_by, '') ILIKE ").push_bind(pattern);
        qb.push(")");
    }
}

pub async fn list(main: &PgPool, year: i32, f: &HistoryFilter, today: NaiveDate) -> Result<HistoryRows, sqlx::Error> {
    let pool = &data(main);
    let Some((from, to)) = period(year, f.month) else {
        return Ok(HistoryRows { year, today: today.to_string(), items: vec![], total: 0, page: 1, page_size: f.page_size, stats: HistoryStats::default() });
    };

    let page_size = f.page_size.clamp(10, 100);
    // Tìm bằng ID cũ của thiết bị đã đổi ID thì ra lịch sử của thiết bị đó
    let theo_ma_moi = ma_nay(main, &f.search).await?.map(|nay| HistoryFilter { search: nay, ..f.clone() });
    let f = theo_ma_moi.as_ref().unwrap_or(f);

    // Thống kê và trang dòng là hai truy vấn độc lập: chạy ĐỒNG THỜI (một vòng đi-về tới database thay vì nối tiếp).
    // "Dòng gần nhất của thiết bị" được tính ngay trong truy vấn dòng (truy vấn con theo chỉ mục), không cần lượt thứ ba.
    type Row = (
        String,
        NaiveDate,
        String,
        Option<String>,
        Option<String>,
        Option<String>,
        Option<String>,
        Option<String>,
        Option<String>,
        Option<String>,
        Option<String>,
        String,
        bool,
        Option<i32>,
        bool,
    );
    let fetch_rows = |page: i64| {
        let mut qb = QueryBuilder::<Postgres>::new(
            "SELECT l.id::text, l.performed_on, l.equipment_code, COALESCE(e.name, l.sheet_name), \
                    COALESCE(e.group_name, l.sheet_group), COALESCE(e.type_label, l.sheet_type), l.form, l.content, l.performed_by, l.helper, l.note, l.origin, (e.id IS NOT NULL), \
                    e.frequency_months, \
                    COALESCE((SELECT l2.id FROM maintenance_log_entries l2 \
                               WHERE upper(l2.equipment_code) = upper(l.equipment_code) AND l2.performed_on <= ",
        );
        qb.push_bind(today);
        qb.push(
            " ORDER BY l2.performed_on DESC, l2.created_at DESC, l2.id LIMIT 1) = l.id, false)",
        );
        qb.push(FROM_SQL);
        push_where(&mut qb, from, to, f);
        qb.push(" ORDER BY l.performed_on DESC, l.created_at DESC, l.id LIMIT ").push_bind(page_size);
        qb.push(" OFFSET ").push_bind((page - 1) * page_size);
        async move { qb.build_query_as::<Row>().fetch_all(pool).await }
    };
    let mut stats_qb = QueryBuilder::<Postgres>::new(
        "SELECT count(*), count(DISTINCT upper(l.equipment_code)), \
                count(*) FILTER (WHERE l.origin = 'sheet'), count(*) FILTER (WHERE l.origin = 'file'), \
                count(*) FILTER (WHERE l.origin = 'manual'), \
                count(DISTINCT upper(l.equipment_code)) FILTER (WHERE e.id IS NULL)",
    );
    stats_qb.push(FROM_SQL);
    push_where(&mut stats_qb, from, to, f);
    let (s, mut rows) = tokio::try_join!(
        async { stats_qb.build_query_as::<(i64, i64, i64, i64, i64, i64)>().fetch_one(pool).await },
        fetch_rows(f.page.max(1)),
    )?;
    let stats = HistoryStats { entries: s.0, devices: s.1, sheet: s.2, file: s.3, manual: s.4, unknown_devices: s.5 };

    let total_pages = ((stats.entries + page_size - 1) / page_size).max(1);
    let page = f.page.clamp(1, total_pages);
    if page != f.page.max(1) {
        // Trang xin vượt quá số trang thật (hiếm): lấy lại đúng trang cuối
        rows = fetch_rows(page).await?;
    }

    let items = rows
        .into_iter()
        .map(|(id, date, code, name, group_name, type_label, form, content, by, helper, note, origin, known, freq, is_latest)| {
            let next = if is_latest { freq.filter(|m| *m > 0).and_then(|months| plan::next_due(date, months)) } else { None };
            HistoryItem {
                // Overdue = due date <= today (same rule as the plan pages)
                next_overdue: next.is_some_and(|d| d <= today),
                next_due: next.map(dmy).unwrap_or_default(),
                id,
                date: dmy(date),
                code,
                name: name.unwrap_or_default(),
                type_label: type_label.unwrap_or_default(),
                group_name: group_name.unwrap_or_default(),
                form: form.unwrap_or_default(),
                content: content.unwrap_or_default(),
                performed_by: by.unwrap_or_default(),
                helper: helper.unwrap_or_default(),
                note: note.unwrap_or_default(),
                origin,
                known,
                editable: false,
            }
        })
        .collect();

    Ok(HistoryRows { year, today: today.to_string(), items, total: stats.entries, page, page_size, stats })
}

/// Giá trị còn có dữ liệu của ô Loại, Nhóm, Tháng trong năm đang xem (mỗi ô theo hai ô kia).
pub async fn facets(main: &PgPool, year: i32, f: &HistoryFilter) -> Result<HistoryFacets, sqlx::Error> {
    let Some((from, to)) = period(year, 0) else { return Ok(HistoryFacets::default()) };
    let mut qb = QueryBuilder::<Postgres>::new(
        "SELECT DISTINCT extract(month FROM l.performed_on)::int, COALESCE(e.group_name, l.sheet_group, ''), COALESCE(e.type_label, l.sheet_type, '')",
    );
    qb.push(FROM_SQL).push(" WHERE l.performed_on BETWEEN ").push_bind(from).push(" AND ").push_bind(to);
    let rows: Vec<(i32, String, String)> = qb.build_query_as().fetch_all(&data(main)).await?;
    Ok(HistoryFacets::from_rows(&rows, f.month as u32, &clean(&f.group), &clean(&f.type_label)))
}

pub async fn device_options(main: &PgPool) -> Result<Vec<DeviceChoice>, sqlx::Error> {
    // B3 (b): chọn từ bản sao tra cứu ở database đang ghi (cùng nguồn với bước kiểm khi lưu)
    let rows: Vec<(String, String)> =
        sqlx::query_as("SELECT code, name FROM equipment_lookup WHERE deleted_at IS NULL ORDER BY code").fetch_all(&data(main)).await?;
    Ok(rows.into_iter().map(|(code, name)| DeviceChoice { code, name }).collect())
}

// ---------------------------------------------------------------------------
// Thêm tay / xóa
// ---------------------------------------------------------------------------

pub struct NewEntry {
    pub code: String,
    pub date: String,
    pub form: String,
    pub content: String,
    pub performed_by: String,
    pub helper: String,
    pub note: String,
}

fn limited(label: &str, value: &str, max: usize) -> Result<Option<String>, HistoryError> {
    let v = clean(value);
    if v.chars().count() > max {
        return invalid(format!("{label} quá dài (tối đa {max} ký tự)."));
    }
    Ok(clean_opt(&v))
}

/// Ô của form đã kiểm, kèm thiết bị trong danh sách và dấu vân tay.
struct DaKiem {
    ma: String,
    ten: String,
    ngay: NaiveDate,
    form: Option<String>,
    content: Option<String>,
    performed_by: Option<String>,
    helper: Option<String>,
    note: Option<String>,
    dau: String,
}

async fn kiem(main: &PgPool, pool: &PgPool, e: &NewEntry, today: NaiveDate) -> Result<DaKiem, HistoryError> {
    let code = clean(&e.code);
    if code.is_empty() {
        return invalid("Hãy chọn thiết bị (ID).");
    }
    let Some(ngay) = parse_date(&e.date) else {
        return invalid("Ngày bảo trì không đọc được. Nhập dạng dd/mm/yyyy.");
    };
    if ngay > today {
        return invalid(format!("Ngày bảo trì ({}) không được sau hôm nay ({}).", dmy(ngay), dmy(today)));
    }
    let form = limited("Hình thức", &e.form, 100)?;
    let content = limited("Nội dung bảo trì", &e.content, 1000)?;
    let performed_by = limited("Người thực hiện", &e.performed_by, 100)?;
    let helper = limited("Người hỗ trợ", &e.helper, 100)?;
    let note = limited("Ghi chú", &e.note, 500)?;

    let device: Option<(String, String)> =
        sqlx::query_as("SELECT code, name FROM equipment_lookup WHERE deleted_at IS NULL AND upper(code) = upper($1)")
            .bind(&code)
            .fetch_optional(pool)
            .await?;
    let Some((ma, ten)) = device else {
        return invalid(format!("Không tìm thấy thiết bị có ID \"{code}\" trong danh sách thiết bị."));
    };
    let dau = format!(
        "{}#1",
        fingerprint(&[
            &ngay.format("%Y-%m-%d").to_string(),
            BangMa::doc(main).await?.goc(&ma),
            form.as_deref().unwrap_or(""),
            content.as_deref().unwrap_or(""),
        ])
    );
    Ok(DaKiem { ma, ten, ngay, form, content, performed_by, helper, note, dau })
}

const TRUNG: &str = "Đã có lần bảo trì giống hệt (cùng ngày, thiết bị, hình thức và nội dung).";

pub async fn add_entry(main: &PgPool, actor: Uuid, e: NewEntry, today: NaiveDate) -> Result<String, HistoryError> {
    let w = writer(main)?;
    let pool = &w.pool;
    let k = kiem(main, pool, &e, today).await?;
    let mut tx = pool.begin().await?;
    let id: Option<Uuid> = sqlx::query_scalar(
        "INSERT INTO maintenance_log_entries \
         (equipment_code, performed_on, form, content, performed_by, helper, note, fingerprint, origin, created_by) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, 'manual', $9) \
         ON CONFLICT (fingerprint) DO NOTHING RETURNING id",
    )
    .bind(&k.ma)
    .bind(k.ngay)
    .bind(&k.form)
    .bind(&k.content)
    .bind(&k.performed_by)
    .bind(&k.helper)
    .bind(&k.note)
    .bind(&k.dau)
    .bind(actor)
    .fetch_optional(&mut *tx)
    .await?;
    let Some(id) = id else {
        return invalid(TRUNG);
    };
    let summary = format!("Thêm lịch sử bảo trì {} ({}) ngày {}", k.ma, k.ten, dmy(k.ngay));
    // Hàng chờ lưu cùng dữ liệu: thiếu hàng chờ thì lượt đồng bộ sau trả lại giá trị cũ của Sheet
    let mut luu = hang_cho::LuuCung::mo(main, tx, w.on_main).await?;
    hang_cho::them_moi(luu.cho(), actor, ghi_sheet::BAO_TRI, &k.ma, &k.dau).await?;
    luu.xong().await?;
    if let Err(e) = audit(main, actor, id, "CREATE", &summary).await {
        tracing::error!("lịch sử bảo trì: ghi nhật ký: {e:?}");
    }
    Ok(format!("Đã thêm lần bảo trì {} ngày {}.", k.ma, dmy(k.ngay)))
}

/// "12/12/2026 · A0001 · Định kỳ · Vệ sinh"
fn ta(ma: &str, ngay: NaiveDate, con_lai: &[&Option<String>]) -> String {
    [ma.to_string(), dmy(ngay)].into_iter().chain(con_lai.iter().filter_map(|o| (*o).clone())).collect::<Vec<_>>().join(" · ")
}

/// Sửa một lần bảo trì. Dòng đã có trên Sheet thì app đổi ngay, Sheet đổi sau khi Admin duyệt.
pub async fn update_entry(main: &PgPool, u: &AuthUser, id: &str, e: NewEntry, today: NaiveDate) -> Result<String, HistoryError> {
    let w = writer(main)?;
    let pool = &w.pool;
    let Ok(id) = Uuid::parse_str(id.trim()) else {
        return invalid("Mã dòng không hợp lệ.");
    };
    let k = kiem(main, pool, &e, today).await?;
    // Không xen với lượt đang ghi hoặc đọc dòng này trên Sheet
    let _khoa = ghi_sheet::khoa().await;
    let mut tx = pool.begin().await?;
    #[derive(sqlx::FromRow)]
    struct Cu {
        equipment_code: String,
        performed_on: NaiveDate,
        form: Option<String>,
        content: Option<String>,
        performed_by: Option<String>,
        helper: Option<String>,
        note: Option<String>,
        fingerprint: String,
        origin: String,
        source_id: Option<Uuid>,
        created_by: Option<Uuid>,
        created_at: chrono::DateTime<chrono::Utc>,
        ca_dong: serde_json::Value,
    }
    let cu: Option<Cu> = sqlx::query_as("SELECT l.*, to_jsonb(l) AS ca_dong FROM maintenance_log_entries l WHERE id = $1 FOR UPDATE").bind(id).fetch_optional(&mut *tx).await?;
    let Some(cu) = cu else {
        return invalid("Không tìm thấy dòng này (có thể đã bị xóa).");
    };
    if !han_sua::duoc_sua(u, cu.created_by, cu.created_at) {
        return invalid(han_sua::HET_HAN);
    }
    let cung_noi_dung = cu.equipment_code.eq_ignore_ascii_case(&k.ma) && cu.performed_on == k.ngay && cu.form == k.form && cu.content == k.content;
    if cung_noi_dung && cu.performed_by == k.performed_by && cu.helper == k.helper && cu.note == k.note {
        return invalid("Không có thay đổi nào để lưu.");
    }
    // Cùng ngày, thiết bị, hình thức, nội dung thì vẫn là dòng đó (kể cả số thứ tự của các dòng giống hệt nhau)
    let dau_moi = if cung_noi_dung { cu.fingerprint.clone() } else { k.dau.clone() };
    let mut luu = hang_cho::LuuCung::mo(main, tx, w.on_main).await?;
    let noi = hang_cho::noi_cua_lan(luu.cho(), &cu.fingerprint, cu.origin == ORIGIN_SHEET, cu.source_id).await?;
    let dau = if matches!(noi, NoiLan::TrenSheet(_)) { &cu.fingerprint } else { &dau_moi };
    let trung: bool = sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM maintenance_log_entries WHERE fingerprint = $1 AND id <> $2)").bind(&dau_moi).bind(id).fetch_one(&mut *luu.tx).await?;
    if trung {
        return invalid(TRUNG);
    }
    sqlx::query(
        "UPDATE maintenance_log_entries SET equipment_code = $2, performed_on = $3, form = $4, content = $5, performed_by = $6, helper = $7, note = $8, fingerprint = $9 WHERE id = $1",
    )
    .bind(id)
    .bind(&k.ma)
    .bind(k.ngay)
    .bind(&k.form)
    .bind(&k.content)
    .bind(&k.performed_by)
    .bind(&k.helper)
    .bind(&k.note)
    .bind(dau)
    .execute(&mut *luu.tx)
    .await?;
    let mo_ta_cu = ta(&cu.equipment_code, cu.performed_on, &[&cu.form, &cu.content, &cu.performed_by, &cu.helper, &cu.note]);
    let mo_ta_moi = ta(&k.ma, k.ngay, &[&k.form, &k.content, &k.performed_by, &k.helper, &k.note]);
    let them = match noi {
        NoiLan::ChiApp => "",
        NoiLan::ChuaGhi(viec) => {
            hang_cho::doi_dau_cho_ghi(luu.cho(), viec, &k.ma, &dau_moi).await?;
            ""
        }
        NoiLan::TrenSheet(source_id) => {
            let s = LanBaoTriDaSua { source_id, ma: &k.ma, dau: &cu.fingerprint, dau_moi: &dau_moi, mo_ta_cu: &mo_ta_cu, mo_ta_moi: &mo_ta_moi, cu: cu.ca_dong };
            hang_cho::sua_bao_tri(luu.cho(), u.id, s).await?;
            " Google Sheet chờ Admin duyệt."
        }
    };
    luu.xong().await?;
    if let Err(e) = audit(main, u.id, id, "UPDATE", &format!("Sửa lịch sử bảo trì: {mo_ta_cu} → {mo_ta_moi}")).await {
        tracing::error!("lịch sử bảo trì: ghi nhật ký: {e:?}");
    }
    Ok(format!("Đã sửa lần bảo trì {} ngày {}.{them}", k.ma, dmy(k.ngay)))
}

/// Tên người hỗ trợ đang ghi ở một dòng (`id` rỗng = dòng mới).
pub async fn nguoi_ho_tro_cu(main: &PgPool, id: &str) -> Result<Vec<String>, sqlx::Error> {
    let Ok(id) = id.parse::<Uuid>() else { return Ok(vec![]) };
    let ten: Option<Option<String>> = sqlx::query_scalar("SELECT helper FROM maintenance_log_entries WHERE id = $1").bind(id).fetch_optional(&data(main)).await?;
    Ok(ten.flatten().map(|t| t.split(", ").map(|x| x.trim().to_string()).collect()).unwrap_or_default())
}

/// Các dòng người này sửa được, trong số các dòng đang hiện.
pub async fn sua_duoc(main: &PgPool, u: &AuthUser, items: &mut [HistoryItem]) -> Result<(), sqlx::Error> {
    if u.role.can_edit() {
        items.iter_mut().for_each(|i| i.editable = true);
        return Ok(());
    }
    let ids: Vec<Uuid> = items.iter().filter_map(|i| i.id.parse().ok()).collect();
    let cua: Vec<String> = sqlx::query_scalar("SELECT id::text FROM maintenance_log_entries WHERE id = ANY($1) AND created_by = $2 AND created_at >= $3")
        .bind(&ids)
        .bind(u.id)
        .bind(han_sua::tu_luc())
        .fetch_all(&data(main))
        .await?;
    items.iter_mut().for_each(|i| i.editable = cua.contains(&i.id));
    Ok(())
}

pub async fn delete_entry(main: &PgPool, actor: Uuid, id: &str) -> Result<String, HistoryError> {
    let w = writer(main)?;
    let pool = &w.pool;
    let Ok(uuid) = Uuid::parse_str(id.trim()) else {
        return invalid("Mã dòng không hợp lệ.");
    };
    let mut tx = pool.begin().await?;
    type Row = (String, NaiveDate, String, String, Option<String>, Option<String>, Option<Uuid>, serde_json::Value);
    let row: Option<Row> = sqlx::query_as(
        "SELECT equipment_code, performed_on, origin, fingerprint, content, form, source_id, to_jsonb(l) \
         FROM maintenance_log_entries l WHERE id = $1 FOR UPDATE",
    )
    .bind(uuid)
    .fetch_optional(&mut *tx)
    .await?;
    let Some((code, date, origin, van_tay, content, form, source_id, du_lieu)) = row else {
        return invalid("Không tìm thấy dòng này (có thể đã bị xóa).");
    };
    sqlx::query("DELETE FROM maintenance_log_entries WHERE id = $1").bind(uuid).execute(&mut *tx).await?;
    let ngay = dmy(date);
    let mo_ta = match content.or(form) {
        Some(t) => format!("{ngay} ({t})"),
        None => ngay.clone(),
    };
    let xoa = LanBaoTriDaXoa { ma: code.clone(), van_tay, mo_ta, source_id, tu_sheet: origin == ORIGIN_SHEET, du_lieu };
    let mut luu = hang_cho::LuuCung::mo(main, tx, w.on_main).await?;
    let cho_duyet = hang_cho::xoa_bao_tri(luu.cho(), actor, xoa).await?;
    luu.xong().await?;
    if let Err(e) = audit(main, actor, uuid, "DELETE", &format!("Xóa lịch sử bảo trì {code} ngày {ngay}")).await {
        tracing::error!("lịch sử bảo trì: ghi nhật ký: {e:?}");
    }
    let them = if cho_duyet { " Dòng trên Google Sheet chờ Admin duyệt xóa." } else { "" };
    Ok(format!("Đã xóa lần bảo trì {code} ngày {ngay}.{them}"))
}

/// Hoạt động gần đây (nhật ký thay đổi dữ liệu): trang chủ và Tổng quan dùng chung.
/// Sự kiện tài khoản (entity_type = 'user') là thông tin quản trị nên không hiện ở đây.
pub async fn recent_activity(pool: &PgPool) -> Result<Vec<crate::api::dashboard::RecentItem>, sqlx::Error> {
    let rows: Vec<(Option<String>, String, Option<String>)> = sqlx::query_as(
        "SELECT h.summary, \
                to_char(h.created_at AT TIME ZONE 'Asia/Ho_Chi_Minh', 'DD/MM/YYYY HH24:MI'), \
                u.full_name \
         FROM maintenance_history h LEFT JOIN users u ON u.id = h.user_id \
         WHERE h.entity_type <> 'user' \
         ORDER BY h.created_at DESC LIMIT 6",
    )
    .fetch_all(pool)
    .await?;
    Ok(rows
        .into_iter()
        .map(|(summary, when, who)| crate::api::dashboard::RecentItem { summary, when, who })
        .collect())
}
