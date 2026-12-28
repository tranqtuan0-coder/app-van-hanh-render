//! Hàng chờ ghi lên Sheet (bảng `sheet_cho_ghi`, database chính): thêm việc, đọc, đổi trạng thái.

use std::collections::BTreeMap;

use serde_json::Value;
use sqlx::types::Uuid;
use sqlx::{FromRow, PgConnection, PgPool, Postgres, Transaction};

use super::logic::giong;
use crate::server::sheet_sources::{self, SheetSourceRow};

#[derive(Debug, Clone, FromRow)]
pub struct Viec {
    pub id: Uuid,
    pub source_id: Option<Uuid>,
    pub kind: String,
    pub viec: String,
    pub ma: String,
    pub khoa: String,
    pub cu: String,
    pub moi: String,
    pub tren_sheet: String,
    pub du_lieu: Option<Value>,
    pub so_ban: Option<i32>,
    pub trang_thai: String,
}

const COT: &str = "id, source_id, kind, viec, ma, khoa, cu, moi, tren_sheet, du_lieu, so_ban, trang_thai";
/// Việc của một nguồn: ghi rõ nguồn đó; chưa ghi nguồn nào thì dòng mới vào file nhận dòng mới, sửa và xóa chỉ khi loại đó có đúng một file đang bật.
const CUA_NGUON: &str = "kind = $1 AND (source_id = $2 OR (source_id IS NULL AND nguon_nhan_dong($1) = $2 AND \
    (viec = 'THEM' OR (SELECT count(*) FROM sheet_sources s WHERE s.kind = $1 AND s.is_active) = 1)))";

/// Lưu dữ liệu của nhóm và hàng chờ ghi Sheet cùng một lúc (L053). Nhóm ở database chính: một giao dịch, được cả hai hoặc không gì.
/// Nhóm ở database khác: hàng chờ ghi xong mới lưu dữ liệu, rồi lưu hàng chờ ngay sau đó.
pub struct LuuCung {
    pub tx: Transaction<'static, Postgres>,
    chinh: Option<Transaction<'static, Postgres>>,
}

impl LuuCung {
    pub async fn mo(main: &PgPool, tx: Transaction<'static, Postgres>, on_main: bool) -> Result<Self, sqlx::Error> {
        Ok(LuuCung { tx, chinh: if on_main { None } else { Some(main.begin().await?) } })
    }

    /// Nơi ghi hàng chờ.
    pub fn cho(&mut self) -> &mut PgConnection {
        self.chinh.as_mut().unwrap_or(&mut self.tx)
    }

    pub async fn xong(self) -> Result<(), sqlx::Error> {
        self.tx.commit().await?;
        match self.chinh {
            Some(c) => c.commit().await,
            None => Ok(()),
        }
    }
}

/// Nguồn sẽ ghi vào khi thêm việc mới. `None` = loại này chưa khai báo nguồn nào, không có gì để ghi.
async fn nguon_cho_viec_moi(conn: &mut PgConnection, kind: &str) -> Result<Option<Option<Uuid>>, sqlx::Error> {
    let (co, nhan): (bool, Option<Uuid>) = sqlx::query_as("SELECT EXISTS (SELECT 1 FROM sheet_sources WHERE kind = $1), nguon_nhan_dong($1)").bind(kind).fetch_one(&mut *conn).await?;
    Ok(co.then_some(nhan))
}

/// Nguồn của việc sửa, xóa dòng đã có: chỉ chắc khi loại đó có đúng một file đang bật.
async fn nguon_duy_nhat(conn: &mut PgConnection, kind: &str) -> Result<Option<Option<Uuid>>, sqlx::Error> {
    let ds: Vec<(Uuid, bool)> = sqlx::query_as("SELECT id, is_active FROM sheet_sources WHERE kind = $1").bind(kind).fetch_all(&mut *conn).await?;
    let bat: Vec<Uuid> = ds.iter().filter(|d| d.1).map(|d| d.0).collect();
    Ok((!ds.is_empty()).then(|| (bat.len() == 1).then(|| bat[0])))
}

/// File mà app đã ghi lần bảo trì này vào.
async fn noi_da_ghi(conn: &mut PgConnection, van_tay: &str) -> Result<Option<Uuid>, sqlx::Error> {
    sqlx::query_scalar("SELECT source_id FROM sheet_cho_ghi WHERE kind = $1 AND viec = 'THEM' AND khoa = $2 AND trang_thai = 'DA_GHI' AND source_id IS NOT NULL ORDER BY luc DESC LIMIT 1")
        .bind(super::BAO_TRI)
        .bind(van_tay)
        .fetch_optional(conn)
        .await
}

pub struct ViecMoi<'a> {
    pub source_id: Option<Uuid>,
    pub kind: &'a str,
    pub viec: &'a str,
    pub ma: &'a str,
    pub khoa: &'a str,
    pub cu: &'a str,
    pub moi: &'a str,
    pub du_lieu: Option<Value>,
    pub trang_thai: &'a str,
    pub nguoi: Uuid,
}

pub async fn them(conn: &mut PgConnection, v: ViecMoi<'_>) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO sheet_cho_ghi (source_id, kind, viec, ma, khoa, cu, moi, du_lieu, trang_thai, nguoi) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10) \
         ON CONFLICT (kind, viec, upper(ma), khoa) WHERE trang_thai IN ('CHO_GHI', 'CHO_DUYET', 'XUNG_DOT') \
         DO UPDATE SET source_id = EXCLUDED.source_id, cu = EXCLUDED.cu, moi = EXCLUDED.moi, du_lieu = EXCLUDED.du_lieu, \
             trang_thai = EXCLUDED.trang_thai, nguoi = EXCLUDED.nguoi, da_duyet_boi = NULL, luc = now(), so_ban = NULL, loi = '', tren_sheet = ''",
    )
    .bind(v.source_id)
    .bind(v.kind)
    .bind(v.viec)
    .bind(v.ma)
    .bind(v.khoa)
    .bind(v.cu)
    .bind(v.moi)
    .bind(v.du_lieu)
    .bind(v.trang_thai)
    .bind(v.nguoi)
    .execute(&mut *conn)
    .await?;
    Ok(())
}

/// Thiết bị mới hoặc lần bảo trì mới (`khoa` = dấu vân tay; thiết bị để rỗng): tự ghi, không cần duyệt.
pub async fn them_moi(conn: &mut PgConnection, nguoi: Uuid, kind: &str, ma: &str, khoa: &str) -> Result<(), sqlx::Error> {
    let Some(source_id) = nguon_cho_viec_moi(&mut *conn, kind).await? else { return Ok(()) };
    // Thêm lại đúng dòng đang chờ xóa trên Sheet: thôi không xóa nữa
    if !khoa.is_empty() {
        sqlx::query("UPDATE sheet_cho_ghi SET trang_thai = 'BO', xong_luc = now() WHERE kind = $1 AND viec = 'XOA' AND khoa = $2 AND trang_thai IN ('CHO_DUYET', 'XUNG_DOT')")
            .bind(kind)
            .bind(khoa)
            .execute(&mut *conn)
            .await?;
    }
    them(&mut *conn, ViecMoi { source_id, kind, viec: "THEM", ma, khoa, cu: "", moi: "", du_lieu: None, trang_thai: "CHO_GHI", nguoi }).await
}

/// Một trường đã sửa: (khóa trường, giá trị trước, giá trị sau).
pub type TruongSua = (&'static str, String, String);

/// Đổi tên thiết bị: cột tên ở Sheet Lịch sử bảo trì đổi theo, cũng chờ duyệt. Sheet không có dòng của thiết bị này thì việc tự kết thúc.
async fn ten_o_bao_tri(conn: &mut PgConnection, nguoi: Uuid, ma: &str, truoc: &str, sau: &str) -> Result<(), sqlx::Error> {
    let kind = super::BAO_TRI;
    let nguon: Vec<Uuid> = sqlx::query_scalar("SELECT id FROM sheet_sources WHERE kind = $1 AND is_active ORDER BY sort_order, label").bind(kind).fetch_all(&mut *conn).await?;
    for src in nguon {
        let khoa = format!("{}{src}", super::logic::TEN);
        let cho: Option<(Uuid, String, String)> = sqlx::query_as(
            "SELECT id, cu, moi FROM sheet_cho_ghi WHERE kind = $1 AND viec = 'SUA' AND upper(ma) = upper($2) AND khoa = $3 AND trang_thai IN ('CHO_DUYET', 'XUNG_DOT')",
        )
        .bind(kind)
        .bind(ma)
        .bind(&khoa)
        .fetch_optional(&mut *conn)
        .await?;
        let cu = cho.as_ref().filter(|c| c.2 == truoc).map_or(truoc, |c| c.1.as_str());
        if cu != sau {
            them(&mut *conn, ViecMoi { source_id: Some(src), kind, viec: "SUA", ma, khoa: &khoa, cu, moi: sau, du_lieu: None, trang_thai: "CHO_DUYET", nguoi }).await?;
        } else if let Some(c) = &cho {
            sqlx::query("UPDATE sheet_cho_ghi SET trang_thai = 'BO', nguoi_duyet = $2, xong_luc = now() WHERE id = $1").bind(c.0).bind(nguoi).execute(&mut *conn).await?;
        }
    }
    Ok(())
}

/// Sửa thiết bị: mỗi trường một dòng chờ duyệt. Thiết bị chưa ghi lên Sheet thì thôi: lúc ghi lấy giá trị mới nhất.
pub async fn sua_thiet_bi(conn: &mut PgConnection, nguoi: Uuid, ma: &str, truong: &[TruongSua]) -> Result<(), sqlx::Error> {
    if let Some((_, truoc, sau)) = truong.iter().find(|t| t.0 == "name" && t.1 != t.2) {
        ten_o_bao_tri(&mut *conn, nguoi, ma, truoc, sau).await?;
    }
    let kind = super::THIET_BI;
    let Some(source_id) = nguon_duy_nhat(&mut *conn, kind).await? else { return Ok(()) };
    type Cho = (Uuid, String, String, String, String);
    let dang_cho: Vec<Cho> = sqlx::query_as(
        "SELECT id, viec, khoa, cu, moi FROM sheet_cho_ghi \
         WHERE kind = $1 AND upper(ma) = upper($2) AND trang_thai IN ('CHO_GHI', 'CHO_DUYET', 'XUNG_DOT')",
    )
    .bind(kind)
    .bind(ma)
    .fetch_all(&mut *conn)
    .await?;
    if dang_cho.iter().any(|c| c.1 == "THEM") {
        return Ok(());
    }
    for (khoa, truoc, sau) in truong {
        let truoc_do = dang_cho.iter().find(|c| c.1 == "SUA" && c.2 == *khoa);
        // Sửa tiếp trên bản đang chờ: giá trị cũ vẫn là giá trị trên Sheet lúc sửa lần đầu
        let cu = truoc_do.filter(|c| giong(khoa, &c.4, truoc)).map_or(truoc, |c| &c.3);
        if giong(khoa, cu, sau) {
            if let Some(c) = truoc_do {
                sqlx::query("UPDATE sheet_cho_ghi SET trang_thai = 'BO', nguoi_duyet = $2, xong_luc = now() WHERE id = $1").bind(c.0).bind(nguoi).execute(&mut *conn).await?;
            }
            continue;
        }
        them(&mut *conn, ViecMoi { source_id, kind, viec: "SUA", ma, khoa, cu, moi: sau, du_lieu: None, trang_thai: "CHO_DUYET", nguoi }).await?;
    }
    Ok(())
}

async fn con_nguon(conn: &mut PgConnection, id: Uuid) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM sheet_sources WHERE id = $1)").bind(id).fetch_one(conn).await
}

/// Một lần bảo trì vừa xóa trong app.
pub struct LanBaoTriDaXoa {
    pub ma: String,
    pub van_tay: String,
    /// "12/12/2026 (Kiểm tra tổng thể)"
    pub mo_ta: String,
    pub source_id: Option<Uuid>,
    pub tu_sheet: bool,
    pub du_lieu: Value,
}

/// Một lần bảo trì đang ở đâu so với Sheet.
pub enum NoiLan {
    /// Không ghi lên Sheet nào
    ChiApp,
    /// Còn chờ ghi: lúc ghi lấy nội dung mới nhất
    ChuaGhi(Uuid),
    TrenSheet(Option<Uuid>),
}

pub async fn noi_cua_lan(conn: &mut PgConnection, van_tay: &str, tu_sheet: bool, source_id: Option<Uuid>) -> Result<NoiLan, sqlx::Error> {
    let Some(nguon) = nguon_duy_nhat(&mut *conn, super::BAO_TRI).await? else { return Ok(NoiLan::ChiApp) };
    let them: Option<(Uuid, String)> = sqlx::query_as(
        "SELECT id, trang_thai FROM sheet_cho_ghi WHERE kind = $1 AND viec = 'THEM' AND khoa = $2 AND trang_thai IN ('CHO_GHI', 'DA_GHI', 'XUNG_DOT') ORDER BY luc DESC LIMIT 1",
    )
    .bind(super::BAO_TRI)
    .bind(van_tay)
    .fetch_optional(&mut *conn)
    .await?;
    Ok(match them {
        Some((id, t)) if t == "CHO_GHI" => NoiLan::ChuaGhi(id),
        None if !tu_sheet => NoiLan::ChiApp,
        _ => NoiLan::TrenSheet(match source_id {
            Some(id) if con_nguon(&mut *conn, id).await? => Some(id),
            _ => noi_da_ghi(&mut *conn, van_tay).await?.or(nguon),
        }),
    })
}

/// Lần bảo trì vừa sửa trong app, đang có trên Sheet.
pub struct LanBaoTriDaSua<'a> {
    pub source_id: Option<Uuid>,
    pub ma: &'a str,
    /// Dấu vân tay của dòng đang có trên Sheet; app giữ dấu này tới khi Sheet đổi xong
    pub dau: &'a str,
    pub dau_moi: &'a str,
    pub mo_ta_cu: &'a str,
    pub mo_ta_moi: &'a str,
    /// Cả dòng trước khi sửa, để trả lại khi Admin bỏ thay đổi
    pub cu: Value,
}

pub async fn sua_bao_tri(conn: &mut PgConnection, nguoi: Uuid, s: LanBaoTriDaSua<'_>) -> Result<(), sqlx::Error> {
    let kind = super::BAO_TRI;
    let khoa = format!("{}{}", super::logic::DONG, s.dau);
    // Sửa tiếp trên bản đang chờ: nội dung cũ vẫn là nội dung đang có trên Sheet
    let truoc: Option<(String, Option<Value>)> =
        sqlx::query_as("SELECT cu, du_lieu -> 'cu' FROM sheet_cho_ghi WHERE kind = $1 AND viec = 'SUA' AND khoa = $2 AND trang_thai IN ('CHO_DUYET', 'XUNG_DOT') LIMIT 1")
            .bind(kind)
            .bind(&khoa)
            .fetch_optional(&mut *conn)
            .await?;
    let (mo_ta_cu, cu) = match truoc {
        Some((m, Some(c))) => (m, c),
        _ => (s.mo_ta_cu.to_string(), s.cu),
    };
    // Khóa duy nhất có cả ID thiết bị: đổi thiết bị thì việc cũ phải bỏ
    bo_sua_bao_tri(&mut *conn, nguoi, s.dau).await?;
    let du_lieu = Some(serde_json::json!({ "cu": cu, "dau_moi": s.dau_moi }));
    them(&mut *conn, ViecMoi { source_id: s.source_id, kind, viec: "SUA", ma: s.ma, khoa: &khoa, cu: &mo_ta_cu, moi: s.mo_ta_moi, du_lieu, trang_thai: "CHO_DUYET", nguoi }).await
}

/// Thôi không ghi phần sửa đang chờ của một lần bảo trì. Trả về dòng trước khi sửa.
async fn bo_sua_bao_tri(conn: &mut PgConnection, nguoi: Uuid, dau: &str) -> Result<Option<Value>, sqlx::Error> {
    let ds: Vec<Option<Value>> = sqlx::query_scalar(
        "UPDATE sheet_cho_ghi SET trang_thai = 'BO', xong_luc = now(), nguoi_duyet = $3 \
         WHERE kind = $1 AND viec = 'SUA' AND khoa = $2 AND trang_thai IN ('CHO_DUYET', 'XUNG_DOT') RETURNING du_lieu -> 'cu'",
    )
    .bind(super::BAO_TRI)
    .bind(format!("{}{dau}", super::logic::DONG))
    .bind(nguoi)
    .fetch_all(&mut *conn)
    .await?;
    Ok(ds.into_iter().flatten().next())
}

/// Dòng còn chờ ghi vừa sửa: việc ghi đi theo dấu vân tay mới.
pub async fn doi_dau_cho_ghi(conn: &mut PgConnection, id: Uuid, ma: &str, dau_moi: &str) -> Result<(), sqlx::Error> {
    sqlx::query("UPDATE sheet_cho_ghi SET ma = $2, khoa = $3, loi = '' WHERE id = $1").bind(id).bind(ma).bind(dau_moi).execute(&mut *conn).await?;
    Ok(())
}

/// Xóa một lần bảo trì: dòng có trên Sheet thì chờ duyệt xóa. Trả về có dòng chờ duyệt hay không.
pub async fn xoa_bao_tri(conn: &mut PgConnection, nguoi: Uuid, mut x: LanBaoTriDaXoa) -> Result<bool, sqlx::Error> {
    let kind = super::BAO_TRI;
    // Đang có phần sửa chờ duyệt: Sheet còn nội dung trước khi sửa, so và trả lại theo nội dung đó
    if let Some(cu) = bo_sua_bao_tri(&mut *conn, nguoi, &x.van_tay).await? {
        x.du_lieu = cu;
    }
    let Some(nguon) = nguon_duy_nhat(&mut *conn, kind).await? else { return Ok(false) };
    // Dòng thêm tay chưa kịp ghi: bỏ luôn việc thêm. Đã ghi (hoặc có thể đã ghi) thì phải xóa trên Sheet.
    let bo = sqlx::query(
        "UPDATE sheet_cho_ghi SET trang_thai = 'BO', xong_luc = now(), nguoi_duyet = $3 \
         WHERE kind = $1 AND viec = 'THEM' AND khoa = $2 AND trang_thai = 'CHO_GHI'",
    )
    .bind(kind)
    .bind(&x.van_tay)
    .bind(nguoi)
    .execute(&mut *conn)
    .await?
    .rows_affected();
    let da_ghi: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM sheet_cho_ghi WHERE kind = $1 AND viec = 'THEM' AND khoa = $2 AND trang_thai IN ('DA_GHI', 'XUNG_DOT'))",
    )
    .bind(kind)
    .bind(&x.van_tay)
    .fetch_one(&mut *conn)
    .await?;
    if bo > 0 || !(x.tu_sheet || da_ghi) {
        return Ok(false);
    }
    let source_id = match x.source_id {
        Some(id) if con_nguon(&mut *conn, id).await? => Some(id),
        _ => noi_da_ghi(&mut *conn, &x.van_tay).await?.or(nguon),
    };
    them(
        &mut *conn,
        ViecMoi { source_id, kind, viec: "XOA", ma: &x.ma, khoa: &x.van_tay, cu: &x.mo_ta, moi: "", du_lieu: Some(x.du_lieu), trang_thai: "CHO_DUYET", nguoi },
    )
    .await?;
    Ok(true)
}

/// Thiết bị này còn dòng sửa chờ duyệt không.
pub async fn dang_cho_duyet(pool: &PgPool, kind: &str, ma: &str) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM sheet_cho_ghi WHERE kind = $1 AND upper(ma) = upper($2) AND trang_thai IN ('CHO_DUYET', 'XUNG_DOT'))")
        .bind(kind)
        .bind(ma)
        .fetch_one(pool)
        .await
}

pub async fn nguon_bat(pool: &PgPool, kind: &str) -> Result<Vec<SheetSourceRow>, sqlx::Error> {
    Ok(sheet_sources::list(pool).await?.into_iter().filter(|s| s.is_active && s.kind == kind).collect())
}

pub async fn con_cho(pool: &PgPool, src: &SheetSourceRow) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar(&format!("SELECT EXISTS (SELECT 1 FROM sheet_cho_ghi WHERE {CUA_NGUON} AND trang_thai IN ('CHO_GHI', 'CHO_DUYET'))"))
        .bind(&src.kind)
        .bind(src.id)
        .fetch_one(pool)
        .await
}

/// Việc sửa Admin đã đồng ý ở Tool hỗ trợ (2a, 28/12/2026), theo người đồng ý. `nguon` = `None`: việc chưa rõ nằm ở file nào.
pub async fn da_duyet(pool: &PgPool, kind: &str, nguon: Option<Uuid>) -> Result<BTreeMap<Uuid, Vec<Viec>>, sqlx::Error> {
    #[derive(FromRow)]
    struct Dong {
        #[sqlx(flatten)]
        v: Viec,
        da_duyet_boi: Uuid,
    }
    let o = if nguon.is_some() { CUA_NGUON } else { "kind = $1 AND $2::uuid IS NULL AND source_id IS NULL" };
    let ds: Vec<Dong> = sqlx::query_as(&format!("SELECT {COT}, da_duyet_boi FROM sheet_cho_ghi WHERE {o} AND trang_thai = 'CHO_DUYET' AND da_duyet_boi IS NOT NULL ORDER BY luc, id"))
        .bind(kind)
        .bind(nguon)
        .fetch_all(pool)
        .await?;
    let mut ra: BTreeMap<Uuid, Vec<Viec>> = BTreeMap::new();
    for d in ds {
        ra.entry(d.da_duyet_boi).or_default().push(d.v);
    }
    Ok(ra)
}

/// Các dòng đã ghi xong mà lúc thêm chưa rõ nguồn: ghi lại file vừa ghi vào, để sau này sửa, xóa đúng file.
pub async fn nho_nguon(pool: &PgPool, ids: &[Uuid], nguon: Uuid) -> Result<(), sqlx::Error> {
    sqlx::query("UPDATE sheet_cho_ghi SET source_id = $2 WHERE id = ANY($1) AND source_id IS NULL AND trang_thai = 'DA_GHI'").bind(ids).bind(nguon).execute(pool).await.map(|_| ())
}

/// Việc đang chờ của một nguồn: dòng mới chờ ghi và dòng chờ duyệt.
pub async fn cua_nguon(pool: &PgPool, src: &SheetSourceRow) -> Result<Vec<Viec>, sqlx::Error> {
    sqlx::query_as(&format!("SELECT {COT} FROM sheet_cho_ghi WHERE {CUA_NGUON} AND trang_thai IN ('CHO_GHI', 'CHO_DUYET') AND da_duyet_boi IS NULL ORDER BY luc, id"))
        .bind(&src.kind)
        .bind(src.id)
        .fetch_all(pool)
        .await
}

/// Các dòng Admin vừa chọn mà vẫn còn chờ duyệt / xung đột.
pub async fn theo_id(pool: &PgPool, ids: &[Uuid]) -> Result<Vec<Viec>, sqlx::Error> {
    sqlx::query_as(&format!("SELECT {COT} FROM sheet_cho_ghi WHERE id = ANY($1) AND trang_thai IN ('CHO_DUYET', 'XUNG_DOT') ORDER BY luc, id"))
        .bind(ids)
        .fetch_all(pool)
        .await
}

/// Đọc lại đúng các việc này, còn chờ ở bất kỳ trạng thái nào.
pub async fn doc_lai(pool: &PgPool, ids: &[Uuid]) -> Result<Vec<Viec>, sqlx::Error> {
    sqlx::query_as(&format!("SELECT {COT} FROM sheet_cho_ghi WHERE id = ANY($1) AND trang_thai IN ('CHO_GHI', 'CHO_DUYET', 'XUNG_DOT') ORDER BY luc, id")).bind(ids).fetch_all(pool).await
}

/// Kết thúc một việc: `DA_GHI` hoặc `BO`. Trong lúc đang ghi mà có người sửa tiếp (giá trị mới khác) thì việc vẫn chờ.
pub async fn xong(pool: &PgPool, v: &Viec, trang_thai: &str, nguoi: Uuid) -> Result<(), sqlx::Error> {
    dat_xong(pool, v, trang_thai, Some(nguoi)).await
}

/// Máy tự kết thúc việc (không có người duyệt).
pub async fn tu_xong(pool: &PgPool, v: &Viec, trang_thai: &str) -> Result<(), sqlx::Error> {
    dat_xong(pool, v, trang_thai, None).await
}

async fn dat_xong(pool: &PgPool, v: &Viec, trang_thai: &str, nguoi: Option<Uuid>) -> Result<(), sqlx::Error> {
    sqlx::query("UPDATE sheet_cho_ghi SET trang_thai = $2, loi = '', nguoi_duyet = $3, xong_luc = now() WHERE id = $1 AND moi = $4")
        .bind(v.id)
        .bind(trang_thai)
        .bind(nguoi)
        .bind(&v.moi)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn dat_loi(pool: &PgPool, id: Uuid, loi: &str) -> Result<(), sqlx::Error> {
    sqlx::query("UPDATE sheet_cho_ghi SET loi = $2 WHERE id = $1").bind(id).bind(loi).execute(pool).await?;
    Ok(())
}

pub async fn xung_dot(pool: &PgPool, id: Uuid, tren_sheet: &str, loi: &str) -> Result<(), sqlx::Error> {
    sqlx::query("UPDATE sheet_cho_ghi SET trang_thai = 'XUNG_DOT', tren_sheet = $2, loi = $3 WHERE id = $1")
        .bind(id)
        .bind(tren_sheet)
        .bind(loi)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn dat_so_ban(pool: &PgPool, id: Uuid, so_ban: usize) -> Result<(), sqlx::Error> {
    sqlx::query("UPDATE sheet_cho_ghi SET so_ban = $2 WHERE id = $1").bind(id).bind(so_ban as i32).execute(pool).await?;
    Ok(())
}

/// Không mở được Sheet: ghi lý do vào các dòng mới đang chờ của nguồn.
pub async fn ghi_loi_cho_ghi(pool: &PgPool, src: &SheetSourceRow, loi: &str) -> Result<(), sqlx::Error> {
    sqlx::query(&format!("UPDATE sheet_cho_ghi SET loi = $3 WHERE {CUA_NGUON} AND trang_thai = 'CHO_GHI'"))
        .bind(&src.kind)
        .bind(src.id)
        .bind(loi)
        .execute(pool)
        .await?;
    Ok(())
}

/// Sau khi xóa bản thứ `k` trong `n` dòng giống hệt trên Sheet: các bản sau lùi một số, việc đang chờ của chúng cũng vậy.
pub async fn lui_so_ban(pool: &PgPool, bam: &str, k: u32, n: u32) -> Result<(), sqlx::Error> {
    for (j, dau) in (k + 1..=n).flat_map(|j| ["", super::logic::DONG].map(|d| (j, d))) {
        sqlx::query("UPDATE sheet_cho_ghi SET khoa = $2 WHERE kind = 'maintenance_log' AND khoa = $1 AND trang_thai IN ('CHO_GHI', 'CHO_DUYET', 'XUNG_DOT')")
            .bind(format!("{dau}{bam}#{j}"))
            .bind(format!("{dau}{bam}#{}", j - 1))
            .execute(pool)
            .await?;
    }
    Ok(())
}
