//! Báo cáo, mẫu đã lưu, bảng màu ở database chính.

use std::collections::HashMap;

use chrono::{DateTime, FixedOffset, Utc};
use sqlx::types::{Json, Uuid};
use sqlx::PgPool;

use crate::bao_cao::api::{BangMauLuu, MauLuu, TomTat};
use crate::bao_cao::kieu::{BangMau, Hien, KetQua, NoiDung, Slide};

/// Số của từng slide, theo `Slide::id`.
pub type So = HashMap<u32, KetQua>;

pub struct Luu {
    pub noi: NoiDung,
    pub so: So,
    pub ban: i32,
    pub so_luc: DateTime<Utc>,
}

pub fn gio(t: DateTime<Utc>) -> String {
    let vn = FixedOffset::east_opt(7 * 3600).expect("múi giờ +7");
    t.with_timezone(&vn).format("%d/%m/%Y %H:%M").to_string()
}

pub async fn ds(p: &PgPool) -> Result<Vec<TomTat>, sqlx::Error> {
    type R = (Uuid, Json<NoiDung>, Option<String>, DateTime<Utc>, DateTime<Utc>);
    let r: Vec<R> = sqlx::query_as("SELECT b.id, b.noi_dung, u.full_name, b.sua_luc, b.so_luc FROM bao_cao b LEFT JOIN users u ON u.id = b.tao_boi ORDER BY b.sua_luc DESC LIMIT 500").fetch_all(p).await?;
    Ok(r.into_iter()
        .map(|(id, Json(mut n), nguoi, sua, so)| {
            let so_slide = n.slide.len();
            n.slide.retain(|s| s.hien == Hien::Bia);
            n.slide.truncate(1);
            if n.slide.is_empty() {
                n.slide.push(Slide { hien: Hien::Bia, tieu_de: n.ten.clone(), phu: n.ky.ten(), ..Default::default() });
            }
            TomTat { id: id.to_string(), ten: n.ten.clone(), ky: n.ky, so_voi: n.so_voi, so_slide, nguoi: nguoi.unwrap_or_default(), luc: gio(sua), so_luc: gio(so), bia: n }
        })
        .collect())
}

/// Danh sách báo cáo cho bot Zalo (người gọi tự xét quyền `baocao.xem`).
pub async fn bang_ds(p: &PgPool) -> Result<crate::server::export::Table, sqlx::Error> {
    Ok(crate::server::export::Table {
        sheet_name: String::new(),
        preamble: vec![],
        headers: ["Tên báo cáo", "Kỳ", "Số slide", "Người tạo", "Sửa lúc", "Số liệu lúc"].map(String::from).to_vec(),
        rows: ds(p).await?.into_iter().map(|b| vec![b.ten, b.ky.ten(), b.so_slide.to_string(), b.nguoi, b.luc, b.so_luc]).collect(),
        widths: vec![],
        centered_from: None,
        number_cols: vec![2],
    })
}

pub async fn mot(p: &PgPool, id: Uuid) -> Result<Option<Luu>, sqlx::Error> {
    let r: Option<(Json<NoiDung>, Json<So>, i32, DateTime<Utc>)> = sqlx::query_as("SELECT noi_dung, du_lieu, ban, so_luc FROM bao_cao WHERE id = $1").bind(id).fetch_optional(p).await?;
    Ok(r.map(|(Json(noi), Json(so), ban, so_luc)| Luu { noi, so, ban, so_luc }))
}

async fn nhat_ky(tx: &mut sqlx::PgConnection, ai: Uuid, viec: &str, cau: String) -> Result<(), sqlx::Error> {
    sqlx::query("INSERT INTO maintenance_history (user_id, entity_type, action, summary) VALUES ($1, 'bao_cao', $2, $3)").bind(ai).bind(viec).bind(cau).execute(tx).await?;
    Ok(())
}

/// Thêm báo cáo và ghi nhật ký trong một câu lệnh (một lượt hỏi database).
pub async fn them(p: &PgPool, ai: Uuid, n: &NoiDung, so: &So) -> Result<Uuid, sqlx::Error> {
    sqlx::query_scalar(
        "WITH b AS (INSERT INTO bao_cao (noi_dung, du_lieu, tao_boi) VALUES ($1, $2, $3) RETURNING id),
              h AS (INSERT INTO maintenance_history (user_id, entity_type, action, summary) SELECT $3, 'bao_cao', 'CREATE', $4 FROM b)
         SELECT id FROM b",
    )
    .bind(Json(n))
    .bind(Json(so))
    .bind(ai)
    .bind(format!("Tạo báo cáo \"{}\"", n.ten.trim()))
    .fetch_one(p)
    .await
}

/// `None` = người khác vừa sửa hoặc xóa; có thì trả lúc lấy số. `tinh_lai` = có số vừa tính lại.
pub async fn sua(p: &PgPool, ai: Uuid, id: Uuid, ban: i32, n: &NoiDung, so: &So, tinh_lai: bool) -> Result<Option<DateTime<Utc>>, sqlx::Error> {
    sqlx::query_scalar(
        "WITH b AS (UPDATE bao_cao SET noi_dung = $3, du_lieu = $4, ban = ban + 1, sua_luc = now(), so_luc = CASE WHEN $5 THEN now() ELSE so_luc END WHERE id = $1 AND ban = $2 RETURNING so_luc),
              h AS (INSERT INTO maintenance_history (user_id, entity_type, action, summary) SELECT $6, 'bao_cao', 'UPDATE', $7 FROM b)
         SELECT so_luc FROM b",
    )
    .bind(id)
    .bind(ban)
    .bind(Json(n))
    .bind(Json(so))
    .bind(tinh_lai)
    .bind(ai)
    .bind(format!("Sửa báo cáo \"{}\"", n.ten.trim()))
    .fetch_optional(p)
    .await
}

pub async fn xoa(p: &PgPool, ai: Uuid, id: &[Uuid]) -> Result<usize, sqlx::Error> {
    let mut tx = p.begin().await?;
    let ten: Vec<String> = sqlx::query_scalar("DELETE FROM bao_cao WHERE id = ANY($1) RETURNING noi_dung->>'ten'").bind(id).fetch_all(&mut *tx).await?;
    for t in &ten {
        nhat_ky(&mut tx, ai, "DELETE", format!("Xóa báo cáo \"{t}\"")).await?;
    }
    tx.commit().await?;
    Ok(ten.len())
}

pub async fn mau(p: &PgPool) -> Result<Vec<MauLuu>, sqlx::Error> {
    let r: Vec<(Uuid, String, Json<NoiDung>)> = sqlx::query_as("SELECT id, ten, noi_dung FROM bao_cao_mau ORDER BY luc DESC LIMIT 100").fetch_all(p).await?;
    Ok(r.into_iter().map(|(id, ten, Json(noi))| MauLuu { id: id.to_string(), ten, noi }).collect())
}

pub async fn luu_mau(p: &PgPool, ai: Uuid, ten: &str, n: &NoiDung) -> Result<(), sqlx::Error> {
    sqlx::query("INSERT INTO bao_cao_mau (ten, noi_dung, tao_boi) VALUES ($1, $2, $3)").bind(ten).bind(Json(n)).bind(ai).execute(p).await.map(|_| ())
}

pub async fn xoa_mau(p: &PgPool, id: Uuid) -> Result<(), sqlx::Error> {
    sqlx::query("DELETE FROM bao_cao_mau WHERE id = $1").bind(id).execute(p).await.map(|_| ())
}

pub async fn bang_mau(p: &PgPool) -> Result<Vec<BangMauLuu>, sqlx::Error> {
    let r: Vec<(Uuid, String, Json<BangMau>)> = sqlx::query_as("SELECT id, ten, mau FROM bao_cao_bang_mau ORDER BY luc LIMIT 60").fetch_all(p).await?;
    Ok(r.into_iter().map(|(id, ten, Json(mau))| BangMauLuu { id: id.to_string(), ten, mau }).collect())
}

pub async fn luu_bang_mau(p: &PgPool, ai: Uuid, ten: &str, m: &BangMau) -> Result<(), sqlx::Error> {
    sqlx::query("INSERT INTO bao_cao_bang_mau (ten, mau, tao_boi) VALUES ($1, $2, $3)").bind(ten).bind(Json(m)).bind(ai).execute(p).await.map(|_| ())
}

pub async fn xoa_bang_mau(p: &PgPool, id: Uuid) -> Result<(), sqlx::Error> {
    sqlx::query("DELETE FROM bao_cao_bang_mau WHERE id = $1").bind(id).execute(p).await.map(|_| ())
}

type Luoi = Vec<Vec<String>>;

/// Giữ một tab của file cùng báo cáo. Tab cũ không báo cáo, mẫu nào dùng nữa thì dọn (chừa một ngày cho báo cáo đang soạn).
pub async fn giu_tep(p: &PgPool, ai: Uuid, ten: &str, tab: &str, luoi: &Luoi) -> Result<Uuid, sqlx::Error> {
    let mut tx = p.begin().await?;
    sqlx::query(
        "DELETE FROM bao_cao_tep t WHERE luc < now() - interval '1 day'
         AND NOT EXISTS (SELECT 1 FROM bao_cao b WHERE b.noi_dung->'ket_hop'->'ngoai' @> jsonb_build_array(jsonb_build_object('link', 'tep:' || t.id)))
         AND NOT EXISTS (SELECT 1 FROM bao_cao_mau m WHERE m.noi_dung->'ket_hop'->'ngoai' @> jsonb_build_array(jsonb_build_object('link', 'tep:' || t.id)))",
    )
    .execute(&mut *tx)
    .await?;
    let id = sqlx::query_scalar("INSERT INTO bao_cao_tep (ten, tab, luoi, tao_boi) VALUES ($1, $2, $3, $4) RETURNING id").bind(ten).bind(tab).bind(Json(luoi)).bind(ai).fetch_one(&mut *tx).await?;
    tx.commit().await?;
    Ok(id)
}

pub async fn tep(p: &PgPool, id: Uuid) -> Result<Option<Luoi>, sqlx::Error> {
    let r: Option<Json<Luoi>> = sqlx::query_scalar("SELECT luoi FROM bao_cao_tep WHERE id = $1").bind(id).fetch_optional(p).await?;
    Ok(r.map(|l| l.0))
}
