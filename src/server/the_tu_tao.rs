//! Thẻ tự tạo trong database: cấu hình thẻ, dòng dữ liệu, ảnh và file. Quyền do nơi gọi kiểm.
//! Xóa là xóa thật, không có bước ẩn: nơi gọi phải hỏi xác nhận trước.
//!
//! Cấu hình (`the_tu_tao`) và nhật ký luôn ở database chính. Dòng, ảnh, file của mỗi thẻ nằm ở hai bảng riêng `tt<số>_dong`,
//! `tt<số>_tep`, là một nhóm dữ liệu chuyển được sang database khác như nhóm của thẻ có sẵn (Cài đặt dữ liệu › Kết nối › D).

use std::collections::{HashMap, HashSet};

use chrono::{DateTime, NaiveDate, Utc};
use serde_json::Value;
use sqlx::types::{Json, Uuid};
use sqlx::{PgConnection, PgPool, Postgres, Transaction};

use super::databases::group_migrations::GroupMigration;
use super::databases::{routing, transfer};
use super::sheet_sources::{self, SheetSourceRow, SourceError};
use super::sync_lock::{self, SyncTarget};
use crate::api::sheet_sources::SheetSourceInput;
use crate::the_tu_tao::{khoa, Dong, KieuNoi, Noi, TheTuTao, TEP_TOI_DA};

/// Hai bảng của một thẻ (`{K}` = khóa thẻ). Sửa cấu trúc: thêm bản số 2 ở `cap_nhat`, không sửa câu này.
/// `nguoi_id` không có khóa ngoại vì tài khoản ở database chính; `nguon` = nguồn Google Sheet của dòng, NULL = nhập trong app.
const BANG: &str = "CREATE TABLE IF NOT EXISTS {K}_dong (
    id         BIGINT      GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    du_lieu    JSONB       NOT NULL,
    ngay       DATE        NOT NULL,
    nguoi_id   UUID,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    ban        INT         NOT NULL DEFAULT 1,
    len_sheet  TIMESTAMPTZ,
    nguon      UUID
);
CREATE INDEX IF NOT EXISTS {K}_dong_ngay_idx ON {K}_dong (ngay DESC, id DESC);
CREATE TABLE IF NOT EXISTS {K}_tep (
    id         UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    dong_id    BIGINT      NOT NULL REFERENCES {K}_dong (id) ON DELETE CASCADE,
    o          TEXT        NOT NULL,
    ten        TEXT        NOT NULL,
    kieu       TEXT        NOT NULL,
    du_lieu    BYTEA       NOT NULL CHECK (octet_length(du_lieu) BETWEEN 1 AND 10485760),
    nguoi_id   UUID,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX IF NOT EXISTS {K}_tep_dong_idx ON {K}_tep (dong_id);";

/// Các bản cấu trúc bảng của một thẻ, chạy như `migrations_nhom/` trên database đang giữ thẻ.
pub fn cap_nhat(khoa: &str) -> Vec<GroupMigration> {
    vec![GroupMigration::new(1, "tao_bang", &BANG.replace("{K}", khoa))]
}

/// Câu lệnh trên bảng của một thẻ: `{D}` = bảng dòng, `{T}` = bảng ảnh, file.
fn cl(so: i32, cau: &str) -> String {
    let k = khoa(so);
    cau.replace("{D}", &format!("{k}_dong")).replace("{T}", &format!("{k}_tep"))
}

/// Database đang giữ dữ liệu của thẻ, để đọc.
pub fn noi_doc(p: &PgPool, so: i32) -> PgPool {
    routing::pool_or(&khoa(so), p)
}

/// Một lần ghi: giao dịch ở database chính (cấu hình, nhật ký) và ở database giữ dữ liệu của thẻ, nếu khác.
struct Ghi {
    chinh: Transaction<'static, Postgres>,
    rieng: Option<Transaction<'static, Postgres>>,
    _w: routing::Writer,
}

impl Ghi {
    async fn mo(p: &PgPool, so: i32) -> Result<Self, Loi> {
        let w = routing::writer_with(&khoa(so), p).map_err(Loi::Bao)?;
        let rieng = if w.on_main { None } else { Some(w.pool.begin().await?) };
        Ok(Ghi { chinh: p.begin().await?, rieng, _w: w })
    }

    /// Nơi có hai bảng của thẻ.
    fn d(&mut self) -> &mut PgConnection {
        match &mut self.rieng {
            Some(t) => &mut *t,
            None => &mut self.chinh,
        }
    }

    /// Giao dịch ở database có hai bảng của thẻ (để giữ khóa đồng bộ).
    fn giao_dich(&mut self) -> &mut Transaction<'static, Postgres> {
        self.rieng.as_mut().unwrap_or(&mut self.chinh)
    }

    /// Dữ liệu trước, nhật ký sau.
    async fn xong(self) -> Result<(), sqlx::Error> {
        if let Some(t) = self.rieng {
            t.commit().await?;
        }
        self.chinh.commit().await
    }
}

#[derive(Debug)]
pub enum Loi {
    /// Câu báo cho người dùng
    Bao(String),
    Db(sqlx::Error),
}

impl From<sqlx::Error> for Loi {
    fn from(e: sqlx::Error) -> Self {
        Loi::Db(e)
    }
}

fn bao<T>(cau: &str) -> Result<T, Loi> {
    Err(Loi::Bao(cau.into()))
}

const DA_DOI: &str = "Có người vừa sửa mục này. Hãy tải lại trang rồi sửa tiếp.";
const CUA_SHEET: &str = "Dòng này lấy từ Google Sheet. Sửa trên Sheet rồi bấm Đồng bộ.";
const KHONG_CON: &str = "Mục này không còn. Hãy tải lại trang.";

#[derive(Clone, Debug, PartialEq)]
pub struct The {
    pub so: i32,
    pub ban: i32,
    pub the: TheTuTao,
}

/// Bỏ dấu vết của thẻ ở Cài đặt giao diện: tên, màu, thứ tự đã đặt riêng.
async fn don_giao_dien(tx: &mut Transaction<'_, Postgres>, khoa: &str, ca_the: bool) -> Result<(), sqlx::Error> {
    let g: Option<Json<Value>> = sqlx::query_scalar("SELECT cau_hinh FROM giao_dien FOR UPDATE").fetch_optional(&mut **tx).await?;
    let Some(Json(v)) = g else { return Ok(()) };
    let cu: crate::giao_dien::GiaoDien = serde_json::from_value(v).unwrap_or_default();
    let mut moi = cu.clone();
    moi.ten.retain(|k, _| k != khoa && !(k.starts_with(&format!("/the/{khoa}/")) || *k == format!("/the/{khoa}")));
    if ca_the {
        moi.mau_the.remove(khoa);
        moi.thu_tu.retain(|k| k != khoa);
    }
    if moi != cu {
        sqlx::query("UPDATE giao_dien SET cau_hinh = $1").bind(serde_json::to_value(&moi).unwrap_or_default()).execute(&mut **tx).await?;
    }
    Ok(())
}

#[derive(Clone, Debug, PartialEq)]
pub struct DongLuu {
    pub id: i64,
    pub ban: i32,
    pub ngay: NaiveDate,
    pub nguoi: String,
    pub nguoi_id: Option<Uuid>,
    /// Lúc nhập
    pub luc: DateTime<Utc>,
    /// Đã kèm mã ảnh, file ở các ô tương ứng
    pub d: Dong,
    /// Mã file → tên file
    pub tep: HashMap<String, String>,
    /// Lấy từ một nguồn Google Sheet: sửa trên Sheet, không sửa trong app
    pub tu_sheet: bool,
}

async fn ghi_nhat_ky(tx: &mut Transaction<'_, Postgres>, ai: Uuid, loai: &str, viec: &str, cau: String, truoc: Option<Value>, sau: Option<Value>) -> Result<(), sqlx::Error> {
    sqlx::query("INSERT INTO maintenance_history (user_id, entity_type, action, summary, before_data, after_data) VALUES ($1, $2, $3, $4, $5, $6)")
        .bind(ai)
        .bind(loai)
        .bind(viec)
        .bind(cau)
        .bind(truoc)
        .bind(sau)
        .execute(&mut **tx)
        .await?;
    Ok(())
}

/// Mọi thẻ, theo thứ tự tạo.
pub async fn ds(p: &PgPool) -> Result<Vec<The>, sqlx::Error> {
    let r: Vec<(i32, i32, Json<TheTuTao>)> = sqlx::query_as("SELECT so, ban, cau_hinh FROM the_tu_tao ORDER BY so").fetch_all(p).await?;
    Ok(r.into_iter().map(|(so, ban, Json(the))| The { so, ban, the }).collect())
}

/// Tên thẻ không được trùng thẻ khác. Khóa để hai Admin cùng tạo không ra hai thẻ trùng tên.
async fn kiem_ten(tx: &mut Transaction<'_, Postgres>, ten: &str, tru: i32) -> Result<(), Loi> {
    sqlx::query("SELECT pg_advisory_xact_lock(hashtextextended('the_tu_tao', 0))").execute(&mut **tx).await?;
    let trung: bool = sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM the_tu_tao WHERE so <> $2 AND lower(cau_hinh->>'ten') = lower($1))").bind(ten).bind(tru).fetch_one(&mut **tx).await?;
    let minh = khoa(tru);
    let co_san = crate::components::nav::card_keys().into_iter().any(|k| k != minh && crate::components::nav::card_name(k).to_lowercase() == ten.to_lowercase());
    if trung || co_san {
        return Err(Loi::Bao(format!("Đã có thẻ tên \"{ten}\".")));
    }
    Ok(())
}

/// Tạo thẻ, trả về số của thẻ.
pub async fn them(p: &PgPool, ai: Uuid, the: TheTuTao) -> Result<i32, Loi> {
    let the = the.sach().map_err(Loi::Bao)?;
    let mut tx = p.begin().await?;
    kiem_ten(&mut tx, &the.ten, 0).await?;
    let so: i32 = sqlx::query_scalar("INSERT INTO the_tu_tao (cau_hinh, nguoi_id) VALUES ($1, $2) RETURNING so").bind(Json(&the)).bind(ai).fetch_one(&mut *tx).await?;
    for m in cap_nhat(&khoa(so)) {
        // Từng câu một: `raw_sql` nhiều câu không dùng được trong hàm server (lỗi biên dịch về thời gian sống)
        for cau in m.sql.split(";\n") {
            sqlx::query(cau).execute(&mut *tx).await?;
        }
        sqlx::query("INSERT INTO _nhom_migrations (nhom, version, ten, checksum) VALUES ($1, $2, $3, $4)").bind(khoa(so)).bind(m.version).bind(&m.name).bind(&m.checksum).execute(&mut *tx).await?;
    }
    // Khóa Google như Dữ liệu chung: màn Thêm thẻ vừa đọc file bằng khóa đó
    sqlx::query("INSERT INTO app_google_keys (app, key_id) SELECT $1, key_id FROM app_google_keys WHERE app = 'common_data' AND key_id IS NOT NULL").bind(khoa(so)).execute(&mut *tx).await?;
    nguon_tu_noi(&mut tx, ai, so, &the, None).await?;
    ghi_nhat_ky(&mut tx, ai, "the_tu_tao", "CREATE", format!("Thêm thẻ {}", the.ten), None, serde_json::to_value(&the).ok()).await?;
    tx.commit().await?;
    Ok(so)
}

/// Mã ô đang có dữ liệu (chữ, ảnh hoặc file) của một thẻ.
const O_CO_DU_LIEU: &str = "SELECT k FROM {D}, jsonb_object_keys(du_lieu) k UNION SELECT o FROM {T}";

/// Sửa cấu hình. Ô đã có dữ liệu không được đổi kiểu: chữ cũ đọc theo kiểu mới sẽ sai. Bỏ một ô đang có dữ liệu thì
/// xóa luôn dữ liệu của ô đó, chỉ khi người dùng đã xác nhận (`dong_y_xoa`).
pub async fn sua(p: &PgPool, ai: Uuid, so: i32, ban: i32, the: TheTuTao, dong_y_xoa: bool) -> Result<(), Loi> {
    let the = the.sach().map_err(Loi::Bao)?;
    let mut g = Ghi::mo(p, so).await?;
    kiem_ten(&mut g.chinh, &the.ten, so).await?;
    // FOR UPDATE: đợi người đang nhập dòng (giữ FOR SHARE) xong rồi mới xét ô nào có dữ liệu
    let cu: Option<(i32, Json<TheTuTao>)> = sqlx::query_as("SELECT ban, cau_hinh FROM the_tu_tao WHERE so = $1 FOR UPDATE").bind(so).fetch_optional(&mut *g.chinh).await?;
    let Some((ban_cu, Json(cu))) = cu else { return bao(KHONG_CON) };
    if ban_cu != ban {
        return bao(DA_DOI);
    }
    if cu == the {
        return Ok(());
    }
    let co: Vec<String> = sqlx::query_scalar(&cl(so, O_CO_DU_LIEU)).fetch_all(g.d()).await?;
    if let Some(c) = cu.o.iter().find(|c| co.contains(&c.ma) && the.o(&c.ma).is_some_and(|o| o.loai != c.loai)) {
        return Err(Loi::Bao(format!("Ô \"{}\" đã có dữ liệu, không đổi kiểu được. Hãy thêm ô mới.", c.ten)));
    }
    let bo: Vec<String> = co.into_iter().filter(|m| the.o(m).is_none()).collect();
    if !bo.is_empty() {
        let ten = bo.iter().map(|m| cu.ten_o(m)).collect::<Vec<_>>().join(", ");
        if !dong_y_xoa {
            return Err(Loi::Bao(format!("Bỏ ô đang có dữ liệu: {ten}. Cần xác nhận xóa dữ liệu của ô.")));
        }
        sqlx::query(&cl(so, "DELETE FROM {T} WHERE o = ANY($1)")).bind(&bo).execute(g.d()).await?;
        sqlx::query(&cl(so, "UPDATE {D} SET du_lieu = du_lieu - $1::text[], ban = ban + 1 WHERE du_lieu ?| $1::text[]")).bind(&bo).execute(g.d()).await?;
        ghi_nhat_ky(&mut g.chinh, ai, "the_tu_tao", "DELETE", format!("Thẻ {}: xóa ô và dữ liệu: {ten}", the.ten), None, None).await?;
    }
    nguon_tu_noi(&mut g.chinh, ai, so, &the, Some(&cu.noi)).await?;
    // Đổi sang Sheet khác thì mọi dòng tính là chưa ghi lên Sheet đó
    if (&cu.noi.link, &cu.noi.tab) != (&the.noi.link, &the.noi.tab) {
        sqlx::query(&cl(so, "UPDATE {D} SET len_sheet = NULL WHERE len_sheet IS NOT NULL AND nguon IS NULL")).execute(g.d()).await?;
        sqlx::query("UPDATE the_tu_tao SET sheet_luc = NULL, sheet_thu = NULL, sheet_tu = NULL, sheet_loi = '' WHERE so = $1").bind(so).execute(&mut *g.chinh).await?;
    }
    sqlx::query("UPDATE the_tu_tao SET cau_hinh = $2, ban = ban + 1 WHERE so = $1").bind(so).bind(Json(&the)).execute(&mut *g.chinh).await?;
    if cu.ten != the.ten || cu.goi != the.goi {
        don_giao_dien(&mut g.chinh, &khoa(so), false).await?;
    }
    ghi_nhat_ky(&mut g.chinh, ai, "the_tu_tao", "UPDATE", format!("Sửa thẻ {}", the.ten), serde_json::to_value(&cu).ok(), serde_json::to_value(&the).ok()).await?;
    g.xong().await?;
    Ok(())
}

/// Mã các ô đang có dữ liệu, để màn sửa thẻ biết bỏ ô nào thì phải hỏi.
pub async fn o_co_du_lieu(p: &PgPool, so: i32) -> Result<Vec<String>, sqlx::Error> {
    sqlx::query_scalar(&cl(so, O_CO_DU_LIEU)).fetch_all(&noi_doc(p, so)).await
}

/// (số dòng, số ảnh và file) của thẻ, để hộp xác nhận xóa ghi rõ.
pub async fn dem(p: &PgPool, so: i32) -> Result<(i64, i64), sqlx::Error> {
    sqlx::query_as(&cl(so, "SELECT (SELECT count(*) FROM {D}), (SELECT count(*) FROM {T})")).fetch_one(&noi_doc(p, so)).await
}

async fn bo_bang(c: &mut PgConnection, so: i32) -> Result<(), sqlx::Error> {
    sqlx::query(&cl(so, "DROP TABLE IF EXISTS {T}, {D}")).execute(&mut *c).await?;
    sqlx::query("DELETE FROM _nhom_migrations WHERE nhom = $1").bind(khoa(so)).execute(c).await?;
    Ok(())
}

/// Xóa thật thẻ cùng mọi dòng, ảnh, file, nguồn Google Sheet của thẻ; cả bản cũ còn giữ sau khi chuyển database.
pub async fn xoa(p: &PgPool, ai: Uuid, so: i32) -> Result<(), Loi> {
    let khoa = khoa(so);
    if routing::is_moving(&khoa) {
        return Err(Loi::Bao(routing::READ_ONLY.into()));
    }
    // Đợi người đang nhập xong, rồi không cho ghi nữa
    let _khoa_ghi = routing::lock_writes(&khoa).await;
    let mut tx = p.begin().await?;
    let the: Option<Json<TheTuTao>> = sqlx::query_scalar("SELECT cau_hinh FROM the_tu_tao WHERE so = $1 FOR UPDATE").bind(so).fetch_optional(&mut *tx).await?;
    let Some(Json(the)) = the else { return bao(KHONG_CON) };
    let (dong, tep) = dem(p, so).await?;
    let vi_tri = transfer::location(p, &khoa).await.map_err(Loi::Bao)?;
    let mut noi_khac = Vec::new();
    for id in [vi_tri.database_id, vi_tri.old_database_id.filter(|_| vi_tri.old_kept)].into_iter().flatten() {
        noi_khac.push(transfer::endpoint(p, Some(id)).await.map_err(Loi::Bao)?.pool.begin().await?);
    }
    bo_bang(&mut tx, so).await?;
    for t in noi_khac.iter_mut() {
        bo_bang(t, so).await?;
    }
    sqlx::query("DELETE FROM the_tu_tao WHERE so = $1").bind(so).execute(&mut *tx).await?;
    don_giao_dien(&mut tx, &khoa, true).await?;
    for cau in [
        "DELETE FROM sheet_sources WHERE kind = $1",
        "DELETE FROM data_group_locations WHERE code = $1",
        "DELETE FROM data_groups WHERE code = $1",
        "DELETE FROM app_google_keys WHERE app = $1",
        "DELETE FROM app_settings WHERE app_key = $1",
        "DELETE FROM feature_settings WHERE split_part(feature_key, '.', 1) = $1",
        "DELETE FROM feature_user_overrides WHERE split_part(feature_key, '.', 1) = $1",
    ] {
        sqlx::query(cau).bind(&khoa).execute(&mut *tx).await?;
    }
    ghi_nhat_ky(&mut tx, ai, "the_tu_tao", "DELETE", format!("Xóa thẻ {}: {dong} dòng, {tep} ảnh và file", the.ten), None, None).await?;
    // Database chính trước: nếu database phụ mất kết nối đúng lúc này thì chỉ còn bảng thừa ở đó, thẻ không ở trạng thái dở dang
    tx.commit().await?;
    for t in noi_khac {
        if let Err(e) = t.commit().await {
            tracing::error!("Xóa thẻ {khoa}: chưa xóa được bảng ở database phụ: {e}");
        }
    }
    routing::set(&khoa, None);
    Ok(())
}

/// Đọc thẻ trong giao dịch, giữ khóa đọc để không bị sửa cấu hình giữa chừng.
async fn doc_the(tx: &mut Transaction<'_, Postgres>, so: i32) -> Result<TheTuTao, Loi> {
    match sqlx::query_scalar::<_, Json<TheTuTao>>("SELECT cau_hinh FROM the_tu_tao WHERE so = $1 FOR SHARE").bind(so).fetch_optional(&mut **tx).await? {
        Some(Json(t)) => Ok(t),
        None => bao("Thẻ này không còn. Hãy tải lại trang."),
    }
}

fn ngay_cua(the: &TheTuTao, d: &Dong, nay: NaiveDate) -> NaiveDate {
    the.o_ngay().and_then(|o| d.get(&o.ma)).and_then(|v| v.parse().ok()).unwrap_or(nay)
}

/// Bỏ ảnh, file khỏi dữ liệu người dùng gửi (lưu ở bảng riêng), rồi kiểm như thường. Ô ảnh bắt buộc do màn nhập nhắc:
/// ảnh gửi sau khi đã lưu dòng nên lúc này chưa có.
fn kiem_dong(the: &TheTuTao, vao: &Dong) -> Result<Dong, Loi> {
    let mut t = the.clone();
    t.o.retain(|o| !o.loai.la_tep());
    t.doc_dong(vao).map_err(Loi::Bao)
}

/// `nay` = ngày hôm nay theo giờ của app.
pub async fn them_dong(p: &PgPool, ai: Uuid, so: i32, vao: &Dong, nay: NaiveDate) -> Result<i64, Loi> {
    let mut g = Ghi::mo(p, so).await?;
    let the = doc_the(&mut g.chinh, so).await?;
    let d = kiem_dong(&the, vao)?;
    let id: i64 = sqlx::query_scalar(&cl(so, "INSERT INTO {D} (du_lieu, ngay, nguoi_id) VALUES ($1, $2, $3) RETURNING id")).bind(Json(&d)).bind(ngay_cua(&the, &d, nay)).bind(ai).fetch_one(g.d()).await?;
    ghi_nhat_ky(&mut g.chinh, ai, "the_tu_tao_dong", "CREATE", format!("{}: nhập {} số {id}", the.ten, the.goi), None, serde_json::to_value(&d).ok()).await?;
    g.xong().await?;
    Ok(id)
}

/// Đưa nhiều dòng vào một lần (từ Excel, Google Sheet). Dòng giống hệt dòng đã có thì bỏ qua để đưa lại cùng file không
/// ra hai lần. `da_len`: dòng lấy từ chính Sheet mà thẻ ghi ra, không ghi ngược lên lần nữa. Trả về (số dòng thêm, số dòng đã có).
pub async fn them_nhieu(p: &PgPool, ai: Uuid, so: i32, vao: Vec<Dong>, nay: NaiveDate, tu: &str, da_len: bool) -> Result<(usize, usize), Loi> {
    let mut g = Ghi::mo(p, so).await?;
    // Khóa ghi trên thẻ: hai người đưa cùng một file cùng lúc không ra hai bản
    let the: Option<Json<TheTuTao>> = sqlx::query_scalar("SELECT cau_hinh FROM the_tu_tao WHERE so = $1 FOR UPDATE").bind(so).fetch_optional(&mut *g.chinh).await?;
    let Some(Json(the)) = the else { return bao("Thẻ này không còn. Hãy tải lại trang.") };
    let co: Vec<Json<Dong>> = sqlx::query_scalar(&cl(so, "SELECT du_lieu FROM {D}")).fetch_all(g.d()).await?;
    // Trong một file, hai hàng giống nhau vẫn là hai dòng: đếm số lần chứ không chỉ xem có hay không
    let mut da: HashMap<Dong, usize> = HashMap::new();
    for Json(d) in co {
        *da.entry(d).or_default() += 1;
    }
    let (mut moi, mut trung) = (Vec::new(), 0);
    for d in vao {
        match da.get_mut(&d) {
            Some(n) if *n > 0 => {
                *n -= 1;
                trung += 1;
            }
            _ => moi.push(d),
        }
    }
    chen_nhieu(g.d(), Some(ai), so, &the, &moi, nay, da_len, None).await?;
    if !moi.is_empty() {
        ghi_nhat_ky(&mut g.chinh, ai, "the_tu_tao_dong", "CREATE", format!("{}: đưa {} dòng từ {tu}", the.ten, moi.len()), None, None).await?;
    }
    g.xong().await?;
    Ok((moi.len(), trung))
}

#[allow(clippy::too_many_arguments)]
async fn chen_nhieu(c: &mut PgConnection, ai: Option<Uuid>, so: i32, the: &TheTuTao, moi: &[Dong], nay: NaiveDate, da_len: bool, nguon: Option<Uuid>) -> Result<(), sqlx::Error> {
    for (k, khuc) in moi.chunks(1000).enumerate() {
        crate::server::tien_do::bao("Đang ghi dòng mới", k * 1000, moi.len());
        let (d, ngay): (Vec<Json<&Dong>>, Vec<NaiveDate>) = khuc.iter().map(|d| (Json(d), ngay_cua(the, d, nay))).unzip();
        sqlx::query(&cl(so, "INSERT INTO {D} (du_lieu, ngay, nguoi_id, len_sheet, nguon) SELECT d, n, $3, CASE WHEN $4 THEN now() END, $5 FROM unnest($1::jsonb[], $2::date[]) WITH ORDINALITY t(d, n, i) ORDER BY i"))
            .bind(d)
            .bind(ngay)
            .bind(ai)
            .bind(da_len)
            .bind(nguon)
            .execute(&mut *c)
            .await?;
    }
    Ok(())
}

/// Đặt (sửa) nguồn Google Sheet theo ô "Nơi lưu" của thẻ chọn "Đọc từ Google Sheet". Nguồn nằm ở Cài đặt dữ liệu như nguồn của
/// thẻ có sẵn; `cu` = nơi lưu trước khi sửa.
async fn nguon_tu_noi(tx: &mut Transaction<'_, Postgres>, ai: Uuid, so: i32, the: &TheTuTao, cu: Option<&Noi>) -> Result<(), Loi> {
    let n = &the.noi;
    let cu = cu.filter(|c| c.kieu == KieuNoi::DocSheet);
    if n.kieu != KieuNoi::DocSheet || cu.is_some_and(|c| (&c.link, &c.tab, c.phut) == (&n.link, &n.tab, n.phut)) {
        return Ok(());
    }
    let loi = |e| match e {
        SourceError::Invalid(c) => Loi::Bao(format!("Nguồn Google Sheet của thẻ: {c}.")),
        SourceError::Db(e) => Loi::Db(e),
    };
    let mut id: Option<Uuid> = None;
    let cac: Vec<(String, String)> = cu.into_iter().chain([n]).map(|n| (n.link.clone(), vung(&n.tab))).collect();
    for (link, tab) in cac {
        id = sqlx::query_scalar("SELECT id FROM sheet_sources WHERE kind = $1 AND sheet_id = $2 AND sheet_range = $3").bind(khoa(so)).bind(link).bind(tab).fetch_optional(&mut **tx).await?;
        if id.is_some() {
            break;
        }
    }
    let (kind, vung_doc) = (khoa(so), vung(&n.tab));
    let id = match id {
        Some(id) => {
            let (label, header_row): (String, i32) = sqlx::query_as("SELECT label, header_row FROM sheet_sources WHERE id = $1").bind(id).fetch_one(&mut **tx).await?;
            sheet_sources::update_in(tx, ai, id, &SheetSourceInput { kind, label, sheet_input: n.link.clone(), sheet_range: vung_doc, header_row, ghep_cot: String::new() }).await.map_err(loi)?;
            id
        }
        None => {
            let ngan = |s: &str, n: usize| s.chars().take(n).collect::<String>();
            let label = format!("{} ({kind})", ngan(&format!("{} · {}", ngan(&the.ten, 24), n.tab), 45));
            let trung: bool = sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM sheet_sources WHERE label = $1)").bind(&label).fetch_one(&mut **tx).await?;
            let label = if trung { format!("{} {}", ngan(&label, 50), chrono::Utc::now().format("%H%M%S")) } else { label };
            sheet_sources::create_in(tx, ai, &SheetSourceInput { kind, label, sheet_input: n.link.clone(), sheet_range: vung_doc, header_row: 1, ghep_cot: String::new() }).await.map_err(loi)?
        }
    };
    sqlx::query("UPDATE sheet_sources SET sync_interval_minutes = $2 WHERE id = $1").bind(id).bind(n.phut.clamp(5, 10080)).execute(&mut **tx).await?;
    Ok(())
}

/// Vùng đọc cả một tab.
pub fn vung(tab: &str) -> String {
    format!("'{}'", tab.replace('\'', "''"))
}

/// So một nguồn Google Sheet với dòng của nguồn đó trong app.
#[derive(Debug, Default)]
pub struct KetQuaNguon {
    /// Dòng sẽ thêm (đã thêm), dòng không còn trong Sheet
    pub moi: Vec<Dong>,
    pub bo: Vec<Dong>,
    pub giu: usize,
    /// Khác rỗng = mất nhiều dòng, cần người xác nhận; lượt này chưa ghi gì nếu chưa xác nhận
    pub can_xac_nhan: String,
    pub da_ghi: bool,
}

/// Từ số dòng này trở lên mà mất hơn một nửa thì phải có người xác nhận (tránh nhầm file, nhầm tab).
const XOA_NHIEU_TU: usize = 20;

/// Cho dòng của nguồn trong app giống hệt nguồn: thêm dòng mới, xóa dòng không còn, giữ nguyên dòng cũ (không đổi số dòng).
/// Dòng nhập trong app và dòng của nguồn khác không đụng tới. `Ok(None)` = lượt khác đang đồng bộ thẻ này.
#[allow(clippy::too_many_arguments)]
pub async fn dong_bo_nguon(p: &PgPool, ai: Uuid, so: i32, src: &SheetSourceRow, vao: Vec<Dong>, nay: NaiveDate, ghi: bool, xac_nhan: bool) -> Result<Option<KetQuaNguon>, Loi> {
    let mut g = Ghi::mo(p, so).await?;
    if !sync_lock::try_xact(g.giao_dich(), SyncTarget::The(so)).await? {
        return Ok(None);
    }
    let the = doc_the(&mut g.chinh, so).await?;
    // Dòng của nguồn này, và dòng chưa thuộc nguồn nào (đưa vào từ chính file này trước đó, nguồn cũ đã xóa): giống hệt thì
    // nhận về nguồn này, không ra hai lần. Dòng có ảnh, file thì để yên.
    let co: Vec<(i64, Json<Dong>, bool)> =
        sqlx::query_as(&cl(so, "SELECT id, du_lieu, nguon IS NOT NULL FROM {D} d WHERE nguon = $1 OR (nguon IS NULL AND NOT EXISTS (SELECT 1 FROM {T} WHERE dong_id = d.id)) ORDER BY nguon IS NULL DESC, id DESC")).bind(src.id).fetch_all(g.d()).await?;
    let tong = co.iter().filter(|c| c.2).count();
    let mut da: HashMap<Dong, Vec<(i64, bool)>> = HashMap::new();
    for (id, Json(d), cua_nguon) in co {
        da.entry(d).or_default().push((id, cua_nguon));
    }
    let (mut kq, mut nhan) = (KetQuaNguon::default(), Vec::new());
    for d in vao {
        match da.get_mut(&d).and_then(Vec::pop) {
            Some((id, cua_nguon)) => {
                kq.giu += 1;
                if !cua_nguon {
                    nhan.push(id);
                }
            }
            None => kq.moi.push(d),
        }
    }
    let mut bo = Vec::new();
    for (d, ds) in da {
        for (id, _) in ds.into_iter().filter(|x| x.1) {
            bo.push((id, d.clone()));
        }
    }
    bo.sort_by_key(|b| b.0);
    let (bo, noi_dung): (Vec<i64>, Vec<Dong>) = bo.into_iter().unzip();
    kq.bo = noi_dung;
    if tong >= XOA_NHIEU_TU && bo.len() * 2 > tong {
        kq.can_xac_nhan = format!("Thay đổi lớn: sẽ xóa {}/{tong} dòng đang có (hơn 50 %).", bo.len());
    }
    if !ghi || (!kq.can_xac_nhan.is_empty() && !xac_nhan) {
        return Ok(Some(kq));
    }
    if !nhan.is_empty() {
        sqlx::query(&cl(so, "UPDATE {D} SET nguon = $1, len_sheet = coalesce(len_sheet, now()) WHERE id = ANY($2)")).bind(src.id).bind(&nhan).execute(g.d()).await?;
    }
    if !bo.is_empty() {
        sqlx::query(&cl(so, "DELETE FROM {D} WHERE id = ANY($1)")).bind(&bo).execute(g.d()).await?;
    }
    chen_nhieu(g.d(), None, so, &the, &kq.moi, nay, true, Some(src.id)).await?;
    if !kq.moi.is_empty() || !bo.is_empty() {
        sqlx::query("INSERT INTO maintenance_history (user_id, entity_type, entity_id, action, summary) VALUES ($1, 'sheet_source', $2, 'IMPORT', $3)")
            .bind(ai)
            .bind(src.id)
            .bind(format!("Đồng bộ {} từ \"{}\": thêm {}, xóa {}, không đổi {}", the.ten, src.label, kq.moi.len(), bo.len(), kq.giu))
            .execute(&mut *g.chinh)
            .await?;
    }
    g.xong().await?;
    kq.da_ghi = true;
    Ok(Some(kq))
}

/// Sắp xóa một nguồn: dòng đã đọc về ở lại trong thẻ, sửa được như dòng nhập trong app.
pub async fn nguon_go(p: &PgPool, so: i32, nguon: Uuid) -> Result<(), Loi> {
    let w = routing::writer_with(&khoa(so), p).map_err(Loi::Bao)?;
    sqlx::query(&cl(so, "UPDATE {D} SET nguon = NULL WHERE nguon = $1")).bind(nguon).execute(&w.pool).await?;
    Ok(())
}

/// Dòng, ảnh còn ở bảng chung của các bản app trước chuyển sang bảng riêng của từng thẻ. Mỗi thẻ một giao dịch, đủ số dòng, số
/// ảnh mới xóa ở bảng cũ. Chạy lúc khởi động và ở mỗi lượt lập lịch: bản app cũ còn chạy trong lúc deploy vẫn ghi vào bảng chung.
pub async fn chuyen_bang_cu(p: &PgPool) -> Result<(), sqlx::Error> {
    let cac: Vec<i32> = sqlx::query_scalar("SELECT DISTINCT the_so FROM the_tu_tao_dong ORDER BY 1").fetch_all(p).await?;
    for so in cac {
        match chuyen_mot(p, so).await {
            Ok(Some((dong, tep))) => tracing::info!("Thẻ {}: đã chuyển {dong} dòng, {tep} ảnh và file sang bảng riêng.", khoa(so)),
            Ok(None) => tracing::warn!("Thẻ {}: còn dòng ở bảng chung, chưa chuyển được (nhóm dữ liệu ở database khác hoặc số dòng không khớp).", khoa(so)),
            Err(e) => tracing::error!("Thẻ {}: chuyển dòng sang bảng riêng lỗi, dữ liệu vẫn ở bảng chung: {e}", khoa(so)),
        }
    }
    Ok(())
}

async fn chuyen_mot(p: &PgPool, so: i32) -> Result<Option<(u64, u64)>, sqlx::Error> {
    let Ok(w) = routing::writer_with(&khoa(so), p) else { return Ok(None) };
    if !w.on_main {
        return Ok(None);
    }
    let mut tx = p.begin().await?;
    // Khóa thẻ: không ai thêm dòng vào bảng cũ trong lúc chuyển
    let the: Option<Json<TheTuTao>> = sqlx::query_scalar("SELECT cau_hinh FROM the_tu_tao WHERE so = $1 FOR UPDATE").bind(so).fetch_optional(&mut *tx).await?;
    let Some(Json(the)) = the else { return Ok(None) };
    // Dòng của thẻ đọc Sheet là của nguồn vừa lập từ ô "Nơi lưu" (migration 0077)
    let nguon: Option<Uuid> = if the.noi.kieu == KieuNoi::DocSheet {
        sqlx::query_scalar("SELECT id FROM sheet_sources WHERE kind = $1 AND sheet_id = $2 AND sheet_range = $3").bind(khoa(so)).bind(&the.noi.link).bind(vung(&the.noi.tab)).fetch_optional(&mut *tx).await?
    } else {
        None
    };
    let dong = sqlx::query(&cl(so, "INSERT INTO {D} (id, du_lieu, ngay, nguoi_id, created_at, ban, len_sheet, nguon) OVERRIDING SYSTEM VALUE SELECT id, du_lieu, ngay, nguoi_id, created_at, ban, len_sheet, CASE WHEN nguoi_id IS NULL THEN $2::uuid END FROM the_tu_tao_dong WHERE the_so = $1"))
        .bind(so)
        .bind(nguon)
        .execute(&mut *tx)
        .await?
        .rows_affected();
    let tep = sqlx::query(&cl(so, "INSERT INTO {T} (id, dong_id, o, ten, kieu, du_lieu, nguoi_id, created_at) SELECT t.id, t.dong_id, t.o, t.ten, t.kieu, t.du_lieu, t.nguoi_id, t.created_at FROM the_tu_tao_tep t JOIN the_tu_tao_dong d ON d.id = t.dong_id WHERE d.the_so = $1"))
        .bind(so)
        .execute(&mut *tx)
        .await?
        .rows_affected();
    let tep_cu = sqlx::query("DELETE FROM the_tu_tao_tep t USING the_tu_tao_dong d WHERE d.id = t.dong_id AND d.the_so = $1").bind(so).execute(&mut *tx).await?.rows_affected();
    let dong_cu = sqlx::query("DELETE FROM the_tu_tao_dong WHERE the_so = $1").bind(so).execute(&mut *tx).await?.rows_affected();
    if (dong, tep) != (dong_cu, tep_cu) {
        return Ok(None);
    }
    // Chừa 1.000 số: bản app cũ có thêm dòng trong lúc deploy thì lần chuyển sau không trùng số
    sqlx::query(&cl(so, "SELECT setval(pg_get_serial_sequence('{D}', 'id'), (SELECT max(id) FROM {D}) + 1000)")).execute(&mut *tx).await?;
    tx.commit().await?;
    Ok(Some((dong, tep)))
}

/// Ghi lại lần đọc, ghi Google Sheet gần nhất. `loi` rỗng = tốt.
pub async fn ghi_sheet_xong(p: &PgPool, so: i32, loi: &str) -> Result<(), sqlx::Error> {
    sqlx::query("UPDATE the_tu_tao SET sheet_thu = now(), sheet_luc = CASE WHEN $2 = '' THEN now() ELSE sheet_luc END, sheet_loi = $2 WHERE so = $1").bind(so).bind(loi).execute(p).await?;
    Ok(())
}

/// (lúc ghi Sheet gần nhất dạng "14:05 26/12/2026", câu lỗi, số dòng chưa ghi lên Sheet).
pub async fn tinh_trang_sheet(p: &PgPool, so: i32) -> Result<(String, String, i64), sqlx::Error> {
    let r: Option<(Option<String>, String)> = sqlx::query_as("SELECT to_char(sheet_luc AT TIME ZONE 'Asia/Ho_Chi_Minh', 'HH24:MI DD/MM/YYYY'), sheet_loi FROM the_tu_tao WHERE so = $1").bind(so).fetch_optional(p).await?;
    let Some((luc, loi)) = r else { return Ok(Default::default()) };
    let cho = sqlx::query_scalar(&cl(so, "SELECT count(*) FROM {D} WHERE len_sheet IS NULL")).fetch_one(&noi_doc(p, so)).await?;
    Ok((luc.unwrap_or_default(), loi, cho))
}

/// Dòng chưa ghi lên Sheet, cũ trước.
pub async fn cho_len_sheet(p: &PgPool, so: i32, toi_da: i64) -> Result<Vec<(i64, Dong)>, sqlx::Error> {
    let r: Vec<(i64, Json<Dong>)> = sqlx::query_as(&cl(so, "SELECT id, du_lieu FROM {D} WHERE len_sheet IS NULL ORDER BY id LIMIT $1")).bind(toi_da).fetch_all(&noi_doc(p, so)).await?;
    Ok(r.into_iter().map(|(i, Json(d))| (i, d)).collect())
}

/// Lỗi khi nhóm dữ liệu của thẻ đang chuyển database: lượt sau tìm lại trên Sheet rồi mới ghi nên không ghi hai lần.
pub async fn da_len_sheet(p: &PgPool, so: i32, id: &[i64]) -> Result<(), Loi> {
    let w = routing::writer_with(&khoa(so), p).map_err(Loi::Bao)?;
    sqlx::query(&cl(so, "UPDATE {D} SET len_sheet = now() WHERE id = ANY($1)")).bind(id).execute(&w.pool).await?;
    Ok(())
}

/// Đánh dấu sắp gửi (`Some(dòng cuối của Sheet)`) hoặc đã rõ kết quả (`None`).
pub async fn dat_dang_gui(p: &PgPool, so: i32, tu: Option<i32>) -> Result<(), sqlx::Error> {
    sqlx::query("UPDATE the_tu_tao SET sheet_tu = $2 WHERE so = $1").bind(so).bind(tu).execute(p).await?;
    Ok(())
}

pub async fn dang_gui(p: &PgPool, so: i32) -> Result<Option<i32>, sqlx::Error> {
    sqlx::query_scalar("SELECT sheet_tu FROM the_tu_tao WHERE so = $1").bind(so).fetch_optional(p).await.map(Option::flatten)
}

/// (số thẻ, còn bao nhiêu giây tới lượt ghi Google Sheet) của thẻ còn dòng chưa ghi; ghi lỗi thì 5 phút sau thử lại.
pub async fn toi_han_sheet(p: &PgPool) -> Result<Vec<(i32, f64)>, sqlx::Error> {
    let cac: Vec<(i32, f64)> = sqlx::query_as(
        "SELECT so, coalesce(extract(epoch FROM sheet_thu + make_interval(mins => CASE WHEN sheet_loi <> '' THEN 5 ELSE 0 END) - now()), 0)::float8 \
         FROM the_tu_tao WHERE cau_hinh->'noi'->>'kieu' = 'ghi_sheet'",
    )
    .fetch_all(p)
    .await?;
    let mut ra = Vec::new();
    for (so, cho) in cac {
        match sqlx::query_scalar::<_, bool>(&cl(so, "SELECT EXISTS (SELECT 1 FROM {D} WHERE len_sheet IS NULL)")).fetch_one(&noi_doc(p, so)).await {
            Ok(true) => ra.push((so, cho)),
            Ok(false) => {}
            Err(e) => tracing::warn!("Thẻ {}: chưa xem được dòng chờ ghi lên Sheet: {e}", khoa(so)),
        }
    }
    Ok(ra)
}

async fn dong_de_sua(c: &mut PgConnection, so: i32, id: i64, ban: i32) -> Result<(Dong, NaiveDate), Loi> {
    let r: Option<(i32, Json<Dong>, NaiveDate, bool)> = sqlx::query_as(&cl(so, "SELECT ban, du_lieu, ngay, nguon IS NOT NULL FROM {D} WHERE id = $1 FOR UPDATE")).bind(id).fetch_optional(c).await?;
    match r {
        None => bao(KHONG_CON),
        Some((_, _, _, true)) => bao(CUA_SHEET),
        Some((b, ..)) if b != ban => bao(DA_DOI),
        Some((_, Json(d), ngay, _)) => Ok((d, ngay)),
    }
}

pub async fn sua_dong(p: &PgPool, ai: Uuid, so: i32, id: i64, ban: i32, vao: &Dong) -> Result<(), Loi> {
    let mut g = Ghi::mo(p, so).await?;
    let the = doc_the(&mut g.chinh, so).await?;
    let (cu, ngay) = dong_de_sua(g.d(), so, id, ban).await?;
    let d = kiem_dong(&the, vao)?;
    if d == cu {
        return Ok(());
    }
    sqlx::query(&cl(so, "UPDATE {D} SET du_lieu = $2, ngay = $3, ban = ban + 1 WHERE id = $1")).bind(id).bind(Json(&d)).bind(ngay_cua(&the, &d, ngay)).execute(g.d()).await?;
    ghi_nhat_ky(&mut g.chinh, ai, "the_tu_tao_dong", "UPDATE", format!("{}: sửa {} số {id}", the.ten, the.goi), serde_json::to_value(&cu).ok(), serde_json::to_value(&d).ok()).await?;
    g.xong().await?;
    Ok(())
}

/// Xóa thật một dòng cùng ảnh, file của dòng.
pub async fn xoa_dong(p: &PgPool, ai: Uuid, so: i32, id: i64, ban: i32) -> Result<(), Loi> {
    let mut g = Ghi::mo(p, so).await?;
    let the = doc_the(&mut g.chinh, so).await?;
    let (cu, _) = dong_de_sua(g.d(), so, id, ban).await?;
    sqlx::query(&cl(so, "DELETE FROM {D} WHERE id = $1")).bind(id).execute(g.d()).await?;
    ghi_nhat_ky(&mut g.chinh, ai, "the_tu_tao_dong", "DELETE", format!("{}: xóa {} số {id}", the.ten, the.goi), serde_json::to_value(&cu).ok(), None).await?;
    g.xong().await?;
    Ok(())
}

/// Một thẻ.
pub async fn mot(p: &PgPool, so: i32) -> Result<Option<The>, sqlx::Error> {
    let r: Option<(i32, Json<TheTuTao>)> = sqlx::query_as("SELECT ban, cau_hinh FROM the_tu_tao WHERE so = $1").bind(so).fetch_optional(p).await?;
    Ok(r.map(|(ban, Json(the))| The { so, ban, the }))
}

/// Người nhập một dòng. `None` = không có dòng này; `Some(None)` = tài khoản đã xóa.
pub async fn chu_dong(p: &PgPool, so: i32, id: i64) -> Result<Option<(Option<Uuid>, DateTime<Utc>)>, sqlx::Error> {
    sqlx::query_as(&cl(so, "SELECT nguoi_id, created_at FROM {D} WHERE id = $1")).bind(id).fetch_optional(&noi_doc(p, so)).await
}

/// Dòng đang giữ một file.
pub async fn dong_cua_tep(p: &PgPool, so: i32, tep: Uuid) -> Result<Option<i64>, sqlx::Error> {
    sqlx::query_scalar(&cl(so, "SELECT dong_id FROM {T} WHERE id = $1")).bind(tep).fetch_optional(&noi_doc(p, so)).await
}

/// Các dòng có ngày trong [`tu`, `den`), mới nhất trước. `None` = không chặn đầu đó.
pub async fn ds_dong(p: &PgPool, so: i32, tu: Option<NaiveDate>, den: Option<NaiveDate>) -> Result<Vec<DongLuu>, sqlx::Error> {
    let mut ds = ds_dong_khong_ten(p, so, tu, den).await?;
    // Tên người ở database chính
    let ai: HashSet<Uuid> = ds.iter().filter_map(|d| d.nguoi_id).collect();
    if !ai.is_empty() {
        let ten: HashMap<Uuid, String> = sqlx::query_as("SELECT id, full_name FROM users WHERE id = ANY($1)").bind(ai.into_iter().collect::<Vec<_>>()).fetch_all(p).await?.into_iter().collect();
        ds.iter_mut().for_each(|d| d.nguoi = d.nguoi_id.and_then(|i| ten.get(&i).cloned()).unwrap_or_default());
    }
    Ok(ds)
}

/// Để trống tên người: chỉ cần số để tính thì bớt được một câu.
pub async fn ds_dong_khong_ten(p: &PgPool, so: i32, tu: Option<NaiveDate>, den: Option<NaiveDate>) -> Result<Vec<DongLuu>, sqlx::Error> {
    type R = (i64, i32, NaiveDate, Option<Uuid>, DateTime<Utc>, Json<Dong>, Json<HashMap<String, String>>, Json<HashMap<String, String>>, bool);
    let r: Vec<R> = sqlx::query_as(&cl(
        so,
        "SELECT d.id, d.ban, d.ngay, d.nguoi_id, d.created_at, d.du_lieu, \
                coalesce((SELECT jsonb_object_agg(o, ds) FROM (SELECT o, string_agg(id::text, ',' ORDER BY created_at, id) ds FROM {T} WHERE dong_id = d.id GROUP BY o) t), '{}'), \
                coalesce((SELECT jsonb_object_agg(id::text, ten) FROM {T} WHERE dong_id = d.id), '{}'), d.nguon IS NOT NULL \
         FROM {D} d WHERE ($1::date IS NULL OR d.ngay >= $1) AND ($2::date IS NULL OR d.ngay < $2) \
         ORDER BY d.ngay DESC, d.id DESC",
    ))
    .bind(tu)
    .bind(den)
    .fetch_all(&noi_doc(p, so))
    .await?;
    Ok(r.into_iter()
        .map(|(id, ban, ngay, nguoi_id, luc, Json(mut d), Json(o_tep), Json(tep), tu_sheet)| {
            d.extend(o_tep);
            DongLuu { id, ban, ngay, nguoi: String::new(), nguoi_id, luc, d, tep, tu_sheet }
        })
        .collect())
}

/// Năm của dòng sớm nhất.
pub async fn nam_dau(p: &PgPool, so: i32) -> Result<Option<i32>, sqlx::Error> {
    sqlx::query_scalar(&cl(so, "SELECT EXTRACT(YEAR FROM min(ngay))::int FROM {D}")).fetch_one(&noi_doc(p, so)).await
}

/// Một ảnh hoặc file gửi lên.
pub struct TepMoi<'a> {
    pub ten: &'a str,
    pub kieu: &'a str,
    /// Mã lần gửi: gửi lại sau khi mất mạng thì không lưu hai lần. Rỗng = không có
    pub lan: &'a str,
    pub nd: &'a [u8],
}

pub async fn them_tep(p: &PgPool, ai: Uuid, so: i32, dong: i64, o: &str, t: TepMoi<'_>) -> Result<Uuid, Loi> {
    let TepMoi { ten, kieu, lan, nd } = t;
    let mut g = Ghi::mo(p, so).await?;
    let the = doc_the(&mut g.chinh, so).await?;
    let Some(muc) = the.o(o).filter(|o| o.loai.la_tep()) else { return bao("Thẻ không có ô ảnh, file này. Hãy tải lại trang.") };
    // Khóa dòng: hai ảnh gửi cùng lúc vẫn đếm đúng
    match sqlx::query_scalar::<_, bool>(&cl(so, "SELECT nguon IS NOT NULL FROM {D} WHERE id = $1 FOR UPDATE")).bind(dong).fetch_optional(g.d()).await? {
        None => return bao(KHONG_CON),
        Some(true) => return bao(CUA_SHEET),
        Some(false) => {}
    }
    let id: Uuid = sqlx::query_scalar("SELECT CASE WHEN $1 = '' THEN gen_random_uuid() ELSE md5($1 || '/' || $2)::uuid END").bind(lan).bind(dong.to_string()).fetch_one(g.d()).await?;
    if sqlx::query_scalar::<_, bool>(&cl(so, "SELECT EXISTS (SELECT 1 FROM {T} WHERE id = $1 AND dong_id = $2)")).bind(id).bind(dong).fetch_one(g.d()).await? {
        return Ok(id);
    }
    let da: i64 = sqlx::query_scalar(&cl(so, "SELECT count(*) FROM {T} WHERE dong_id = $1 AND o = $2")).bind(dong).bind(o).fetch_one(g.d()).await?;
    if da as usize >= TEP_TOI_DA {
        return Err(Loi::Bao(format!("Ô \"{}\" đã đủ {TEP_TOI_DA} ảnh, file.", muc.ten)));
    }
    sqlx::query(&cl(so, "INSERT INTO {T} (dong_id, o, ten, kieu, du_lieu, nguoi_id, id) VALUES ($1, $2, $3, $4, $5, $6, $7)")).bind(dong).bind(o).bind(ten).bind(kieu).bind(nd).bind(ai).bind(id).execute(g.d()).await?;
    ghi_nhat_ky(&mut g.chinh, ai, "the_tu_tao_dong", "UPDATE", format!("{}: thêm {ten} vào {} số {dong}", the.ten, the.goi), None, None).await?;
    g.xong().await?;
    Ok(id)
}

pub async fn xoa_tep(p: &PgPool, ai: Uuid, so: i32, id: Uuid) -> Result<(), Loi> {
    let mut g = Ghi::mo(p, so).await?;
    let the = doc_the(&mut g.chinh, so).await?;
    let r: Option<(String, i64)> = sqlx::query_as(&cl(so, "DELETE FROM {T} WHERE id = $1 RETURNING ten, dong_id"))
        .bind(id)
        .fetch_optional(g.d())
        .await?;
    let Some((ten, dong)) = r else { return bao(KHONG_CON) };
    ghi_nhat_ky(&mut g.chinh, ai, "the_tu_tao_dong", "UPDATE", format!("{}: xóa {ten} khỏi {} số {dong}", the.ten, the.goi), None, None).await?;
    g.xong().await?;
    Ok(())
}

/// (tên, kiểu, nội dung). Phải đúng thẻ `so`: quyền được kiểm theo thẻ.
pub async fn tep(p: &PgPool, so: i32, id: Uuid) -> Result<Option<(String, String, Vec<u8>)>, sqlx::Error> {
    sqlx::query_as(&cl(so, "SELECT ten, kieu, du_lieu FROM {T} WHERE id = $1"))
        .bind(id)
        .fetch_optional(&noi_doc(p, so))
        .await
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tep_thu<'a>(ten: &'a str, lan: &'a str) -> TepMoi<'a> {
        TepMoi { ten, kieu: "image/jpeg", lan, nd: b"x" }
    }
    use crate::the_tu_tao::{mau, LoaiO};

    fn cau<T: std::fmt::Debug>(r: Result<T, Loi>) -> String {
        match r {
            Err(Loi::Bao(c)) => c,
            k => panic!("phải báo cho người dùng: {k:?}"),
        }
    }

    /// Cần TEST_DATABASE_URL (XÓA SẠCH schema public: chỉ database thử, chạy `--test-threads=1`).
    #[tokio::test]
    async fn the_dong_va_tep() {
        let Ok(url) = std::env::var("TEST_DATABASE_URL") else {
            eprintln!("Bỏ qua: chưa đặt TEST_DATABASE_URL");
            return;
        };
        let p = PgPool::connect(&url).await.unwrap();
        sqlx::raw_sql("DROP SCHEMA public CASCADE; CREATE SCHEMA public;").execute(&p).await.unwrap();
        crate::server::db::run_migrations(&p).await.unwrap();
        let a: Uuid = sqlx::query_scalar("INSERT INTO users (username, full_name, password_hash, role) VALUES ('admin_a', 'Người A', 'x', 'ADMIN') RETURNING id").fetch_one(&p).await.unwrap();
        let nay: NaiveDate = "2026-12-25".parse().unwrap();

        // Thẻ
        let the = (mau::MAU[0].tao)();
        let so = them(&p, a, the.clone()).await.unwrap();
        assert!(cau(them(&p, a, the.clone()).await).contains("Đã có thẻ"));
        assert!(cau(them(&p, a, TheTuTao { ten: crate::components::nav::card_name("hoso").to_string(), ..the.clone() }).await).contains("Đã có thẻ"), "trùng thẻ có sẵn");
        assert_eq!(ds(&p).await.unwrap(), [The { so, ban: 1, the: the.clone() }]);

        // Dòng
        let ma = |ten: &str| the.o.iter().find(|o| o.ten == ten).unwrap().ma.clone();
        let vao: Dong = [("Ngày", "24/12/2026"), ("Người làm", "Người A"), ("Công việc", "Thay đèn"), ("Tình trạng", "Xong")].map(|(t, v)| (ma(t), v.to_string())).into();
        let id = them_dong(&p, a, so, &vao, nay).await.unwrap();
        assert!(cau(them_dong(&p, a, so, &Dong::new(), nay).await).contains("Chưa nhập"));
        assert!(cau(them_dong(&p, a, so + 9, &vao, nay).await).contains("không còn"));
        let d = ds_dong(&p, so, None, None).await.unwrap();
        assert_eq!((d.len(), d[0].ngay.to_string(), d[0].nguoi.as_str(), d[0].ban), (1, "2026-12-24".into(), "Người A", 1));
        let thang = |t: &str, d: &str| (Some(t.parse().unwrap()), Some(d.parse().unwrap()));
        let (t, dn) = thang("2026-12-01", "2027-01-01");
        assert_eq!(ds_dong(&p, so, t, dn).await.unwrap().len(), 1);
        let (t, dn) = thang("2026-11-01", "2026-12-01");
        assert!(ds_dong(&p, so, t, dn).await.unwrap().is_empty());

        // Hai người cùng sửa: người sau được báo
        let mut moi = vao.clone();
        moi.insert(ma("Tình trạng"), "Chưa xong".into());
        sua_dong(&p, a, so, id, 1, &moi).await.unwrap();
        assert!(cau(sua_dong(&p, a, so, id, 1, &vao).await).contains("vừa sửa"));

        // Ảnh: đúng ô, tối đa, đúng thẻ
        let anh = ma("Ảnh");
        assert!(cau(them_tep(&p, a, so, id, &ma("Công việc"), tep_thu("a.jpg", "")).await).contains("không có ô"));
        let mut tep_id = Vec::new();
        for i in 0..TEP_TOI_DA {
            tep_id.push(them_tep(&p, a, so, id, &anh, tep_thu(&format!("{i}.jpg"), &format!("lan{i}"))).await.unwrap());
        }
        assert!(cau(them_tep(&p, a, so, id, &anh, tep_thu("du.jpg", "")).await).contains("đã đủ"));
        assert_eq!(ds_dong(&p, so, None, None).await.unwrap()[0].d[&anh].split(',').count(), TEP_TOI_DA);
        assert_eq!(tep(&p, so, tep_id[0]).await.unwrap().unwrap().0, "0.jpg");
        let khac = them(&p, a, TheTuTao { ten: "Thẻ khác".into(), ..the.clone() }).await.unwrap();
        assert!(tep(&p, khac, tep_id[0]).await.unwrap().is_none(), "không xem ảnh của thẻ khác được");
        assert!(cau(xoa_tep(&p, a, khac, tep_id[0]).await).contains("không còn"));
        xoa_tep(&p, a, so, tep_id[0]).await.unwrap();
        assert!(tep(&p, so, tep_id[0]).await.unwrap().is_none());

        // Sửa thẻ: không đổi kiểu ô đã có dữ liệu; bỏ ô thì phải xác nhận rồi xóa thật dữ liệu của ô
        let viec = ma("Công việc");
        let mut doi = the.clone();
        doi.o.iter_mut().find(|o| o.ma == viec).unwrap().loai = LoaiO::So;
        assert!(cau(sua(&p, a, so, 1, doi, true).await).contains("không đổi kiểu"));
        let mut bo = the.clone();
        bo.bo_o(&viec);
        bo.bo_o(&anh);
        assert!(o_co_du_lieu(&p, so).await.unwrap().contains(&viec));
        assert!(cau(sua(&p, a, so, 1, bo.clone(), false).await).contains("Công việc"));
        assert_eq!(dem(&p, so).await.unwrap(), (1, TEP_TOI_DA as i64 - 1), "chưa xác nhận thì chưa xóa gì");
        sua(&p, a, so, 1, bo.clone(), true).await.unwrap();
        assert!(cau(sua(&p, a, so, 1, the.clone(), true).await).contains("vừa sửa"));
        assert_eq!(dem(&p, so).await.unwrap(), (1, 0));
        let d = ds_dong(&p, so, None, None).await.unwrap();
        assert!(!d[0].d.contains_key(&viec) && !d[0].d.contains_key(&anh) && d[0].d.contains_key(&ma("Tình trạng")));

        // Xóa dòng, xóa thẻ: mất thật cả ảnh, không đụng thẻ khác
        let k1 = them_dong(&p, a, khac, &vao, nay).await.unwrap();
        them_dong(&p, a, khac, &vao, nay).await.unwrap();
        them_tep(&p, a, khac, k1, &anh, tep_thu("k.jpg", "")).await.unwrap();
        assert!(cau(xoa_dong(&p, a, so, k1 + 900, 1).await).contains("không còn"));
        xoa_dong(&p, a, khac, k1, 1).await.unwrap();
        assert_eq!(dem(&p, khac).await.unwrap(), (1, 0));
        xoa(&p, a, so).await.unwrap();
        assert!(cau(xoa(&p, a, so).await).contains("không còn"));
        assert!(cau(them_dong(&p, a, so, &vao, nay).await).contains("không còn"));
        let con_bang: bool = sqlx::query_scalar("SELECT to_regclass($1) IS NOT NULL").bind(format!("{}_dong", khoa(so))).fetch_one(&p).await.unwrap();
        assert_eq!((con_bang, dem(&p, khac).await.unwrap()), (false, (1, 0)));
        assert!(them(&p, a, the.clone()).await.unwrap() > khac, "số của thẻ đã xóa không dùng lại");
        let xoa_ls: String = sqlx::query_scalar("SELECT summary FROM maintenance_history WHERE summary LIKE 'Xóa thẻ%'").fetch_one(&p).await.unwrap();
        assert!(xoa_ls.contains("1 dòng, 0 ảnh"));
        let nk: Vec<String> = sqlx::query_scalar("SELECT action FROM maintenance_history WHERE entity_type = 'the_tu_tao_dong' ORDER BY action").fetch_all(&p).await.unwrap();
        assert_eq!((nk.iter().filter(|x| *x == "CREATE").count(), nk.iter().filter(|x| *x == "DELETE").count()), (3, 1));
    }
}
