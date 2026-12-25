//! Thẻ tự tạo trong database: cấu hình thẻ, dòng dữ liệu, ảnh và file. Quyền do nơi gọi kiểm.
//! Xóa là xóa thật, không có bước ẩn: nơi gọi phải hỏi xác nhận trước.

use std::collections::HashMap;

use chrono::NaiveDate;
use serde_json::Value;
use sqlx::types::{Json, Uuid};
use sqlx::{PgPool, Postgres, Transaction};

use crate::the_tu_tao::{Dong, TheTuTao, TEP_TOI_DA};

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
const KHONG_CON: &str = "Mục này không còn. Hãy tải lại trang.";

#[derive(Clone, Debug, PartialEq)]
pub struct The {
    pub so: i32,
    pub ban: i32,
    pub the: TheTuTao,
}

#[derive(Clone, Debug, PartialEq)]
pub struct DongLuu {
    pub id: i64,
    pub ban: i32,
    pub ngay: NaiveDate,
    pub nguoi: String,
    /// Đã kèm mã ảnh, file ở các ô tương ứng
    pub d: Dong,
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
    let co_san = crate::components::nav::CARD_KEYS.iter().any(|k| crate::components::nav::card_name(k).to_lowercase() == ten.to_lowercase());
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
    ghi_nhat_ky(&mut tx, ai, "the_tu_tao", "CREATE", format!("Thêm thẻ {}", the.ten), None, serde_json::to_value(&the).ok()).await?;
    tx.commit().await?;
    Ok(so)
}

/// Mã ô đang có dữ liệu (chữ, ảnh hoặc file) của một thẻ.
const O_CO_DU_LIEU: &str = "SELECT k FROM the_tu_tao_dong, jsonb_object_keys(du_lieu) k WHERE the_so = $1 UNION SELECT t.o FROM the_tu_tao_tep t JOIN the_tu_tao_dong d ON d.id = t.dong_id WHERE d.the_so = $1";

/// Sửa cấu hình. Ô đã có dữ liệu không được đổi kiểu: chữ cũ đọc theo kiểu mới sẽ sai. Bỏ một ô đang có dữ liệu thì
/// xóa luôn dữ liệu của ô đó, chỉ khi người dùng đã xác nhận (`dong_y_xoa`).
pub async fn sua(p: &PgPool, ai: Uuid, so: i32, ban: i32, the: TheTuTao, dong_y_xoa: bool) -> Result<(), Loi> {
    let the = the.sach().map_err(Loi::Bao)?;
    let mut tx = p.begin().await?;
    kiem_ten(&mut tx, &the.ten, so).await?;
    // FOR UPDATE: đợi người đang nhập dòng (giữ FOR SHARE) xong rồi mới xét ô nào có dữ liệu
    let cu: Option<(i32, Json<TheTuTao>)> = sqlx::query_as("SELECT ban, cau_hinh FROM the_tu_tao WHERE so = $1 FOR UPDATE").bind(so).fetch_optional(&mut *tx).await?;
    let Some((ban_cu, Json(cu))) = cu else { return bao(KHONG_CON) };
    if ban_cu != ban {
        return bao(DA_DOI);
    }
    if cu == the {
        return Ok(());
    }
    let co: Vec<String> = sqlx::query_scalar(O_CO_DU_LIEU).bind(so).fetch_all(&mut *tx).await?;
    if let Some(c) = cu.o.iter().find(|c| co.contains(&c.ma) && the.o(&c.ma).is_some_and(|o| o.loai != c.loai)) {
        return Err(Loi::Bao(format!("Ô \"{}\" đã có dữ liệu, không đổi kiểu được. Hãy thêm ô mới.", c.ten)));
    }
    let bo: Vec<String> = co.into_iter().filter(|m| the.o(m).is_none()).collect();
    if !bo.is_empty() {
        let ten = bo.iter().map(|m| cu.ten_o(m)).collect::<Vec<_>>().join(", ");
        if !dong_y_xoa {
            return Err(Loi::Bao(format!("Bỏ ô đang có dữ liệu: {ten}. Cần xác nhận xóa dữ liệu của ô.")));
        }
        sqlx::query("DELETE FROM the_tu_tao_tep t USING the_tu_tao_dong d WHERE d.id = t.dong_id AND d.the_so = $1 AND t.o = ANY($2)").bind(so).bind(&bo).execute(&mut *tx).await?;
        sqlx::query("UPDATE the_tu_tao_dong SET du_lieu = du_lieu - $2::text[], ban = ban + 1 WHERE the_so = $1 AND du_lieu ?| $2::text[]").bind(so).bind(&bo).execute(&mut *tx).await?;
        ghi_nhat_ky(&mut tx, ai, "the_tu_tao", "DELETE", format!("Thẻ {}: xóa ô và dữ liệu: {ten}", the.ten), None, None).await?;
    }
    sqlx::query("UPDATE the_tu_tao SET cau_hinh = $2, ban = ban + 1 WHERE so = $1").bind(so).bind(Json(&the)).execute(&mut *tx).await?;
    ghi_nhat_ky(&mut tx, ai, "the_tu_tao", "UPDATE", format!("Sửa thẻ {}", the.ten), serde_json::to_value(&cu).ok(), serde_json::to_value(&the).ok()).await?;
    tx.commit().await?;
    Ok(())
}

/// Mã các ô đang có dữ liệu, để màn sửa thẻ biết bỏ ô nào thì phải hỏi.
pub async fn o_co_du_lieu(p: &PgPool, so: i32) -> Result<Vec<String>, sqlx::Error> {
    sqlx::query_scalar(O_CO_DU_LIEU).bind(so).fetch_all(p).await
}

/// (số dòng, số ảnh và file) của thẻ, để hộp xác nhận xóa ghi rõ.
pub async fn dem(p: &PgPool, so: i32) -> Result<(i64, i64), sqlx::Error> {
    sqlx::query_as("SELECT (SELECT count(*) FROM the_tu_tao_dong WHERE the_so = $1), (SELECT count(*) FROM the_tu_tao_tep t JOIN the_tu_tao_dong d ON d.id = t.dong_id WHERE d.the_so = $1)").bind(so).fetch_one(p).await
}

/// Xóa thật thẻ cùng mọi dòng, ảnh, file của thẻ.
pub async fn xoa(p: &PgPool, ai: Uuid, so: i32) -> Result<(), Loi> {
    let mut tx = p.begin().await?;
    let the: Option<Json<TheTuTao>> = sqlx::query_scalar("SELECT cau_hinh FROM the_tu_tao WHERE so = $1 FOR UPDATE").bind(so).fetch_optional(&mut *tx).await?;
    let Some(Json(the)) = the else { return bao(KHONG_CON) };
    let tep = sqlx::query("DELETE FROM the_tu_tao_tep t USING the_tu_tao_dong d WHERE d.id = t.dong_id AND d.the_so = $1").bind(so).execute(&mut *tx).await?.rows_affected();
    let dong = sqlx::query("DELETE FROM the_tu_tao_dong WHERE the_so = $1").bind(so).execute(&mut *tx).await?.rows_affected();
    sqlx::query("DELETE FROM the_tu_tao WHERE so = $1").bind(so).execute(&mut *tx).await?;
    ghi_nhat_ky(&mut tx, ai, "the_tu_tao", "DELETE", format!("Xóa thẻ {}: {dong} dòng, {tep} ảnh và file", the.ten), None, None).await?;
    tx.commit().await?;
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
    let mut tx = p.begin().await?;
    let the = doc_the(&mut tx, so).await?;
    let d = kiem_dong(&the, vao)?;
    let id: i64 = sqlx::query_scalar("INSERT INTO the_tu_tao_dong (the_so, du_lieu, ngay, nguoi_id) VALUES ($1, $2, $3, $4) RETURNING id").bind(so).bind(Json(&d)).bind(ngay_cua(&the, &d, nay)).bind(ai).fetch_one(&mut *tx).await?;
    ghi_nhat_ky(&mut tx, ai, "the_tu_tao_dong", "CREATE", format!("{}: nhập {} số {id}", the.ten, the.goi), None, serde_json::to_value(&d).ok()).await?;
    tx.commit().await?;
    Ok(id)
}

async fn dong_de_sua(tx: &mut Transaction<'_, Postgres>, so: i32, id: i64, ban: i32) -> Result<(Dong, NaiveDate), Loi> {
    let r: Option<(i32, Json<Dong>, NaiveDate)> = sqlx::query_as("SELECT ban, du_lieu, ngay FROM the_tu_tao_dong WHERE id = $1 AND the_so = $2 FOR UPDATE").bind(id).bind(so).fetch_optional(&mut **tx).await?;
    match r {
        None => bao(KHONG_CON),
        Some((b, _, _)) if b != ban => bao(DA_DOI),
        Some((_, Json(d), ngay)) => Ok((d, ngay)),
    }
}

pub async fn sua_dong(p: &PgPool, ai: Uuid, so: i32, id: i64, ban: i32, vao: &Dong) -> Result<(), Loi> {
    let mut tx = p.begin().await?;
    let the = doc_the(&mut tx, so).await?;
    let (cu, ngay) = dong_de_sua(&mut tx, so, id, ban).await?;
    let d = kiem_dong(&the, vao)?;
    if d == cu {
        return Ok(());
    }
    sqlx::query("UPDATE the_tu_tao_dong SET du_lieu = $2, ngay = $3, ban = ban + 1 WHERE id = $1").bind(id).bind(Json(&d)).bind(ngay_cua(&the, &d, ngay)).execute(&mut *tx).await?;
    ghi_nhat_ky(&mut tx, ai, "the_tu_tao_dong", "UPDATE", format!("{}: sửa {} số {id}", the.ten, the.goi), serde_json::to_value(&cu).ok(), serde_json::to_value(&d).ok()).await?;
    tx.commit().await?;
    Ok(())
}

/// Xóa thật một dòng cùng ảnh, file của dòng.
pub async fn xoa_dong(p: &PgPool, ai: Uuid, so: i32, id: i64, ban: i32) -> Result<(), Loi> {
    let mut tx = p.begin().await?;
    let the = doc_the(&mut tx, so).await?;
    let (cu, _) = dong_de_sua(&mut tx, so, id, ban).await?;
    sqlx::query("DELETE FROM the_tu_tao_dong WHERE id = $1").bind(id).execute(&mut *tx).await?;
    ghi_nhat_ky(&mut tx, ai, "the_tu_tao_dong", "DELETE", format!("{}: xóa {} số {id}", the.ten, the.goi), serde_json::to_value(&cu).ok(), None).await?;
    tx.commit().await?;
    Ok(())
}

/// Các dòng có ngày trong [`tu`, `den`), mới nhất trước. `None` = không chặn đầu đó.
pub async fn ds_dong(p: &PgPool, so: i32, tu: Option<NaiveDate>, den: Option<NaiveDate>) -> Result<Vec<DongLuu>, sqlx::Error> {
    type R = (i64, i32, NaiveDate, Option<String>, Json<Dong>, Json<HashMap<String, String>>);
    let r: Vec<R> = sqlx::query_as(
        "SELECT d.id, d.ban, d.ngay, u.full_name, d.du_lieu, \
                coalesce((SELECT jsonb_object_agg(o, ds) FROM (SELECT o, string_agg(id::text, ',' ORDER BY created_at, id) ds FROM the_tu_tao_tep WHERE dong_id = d.id GROUP BY o) t), '{}') \
         FROM the_tu_tao_dong d LEFT JOIN users u ON u.id = d.nguoi_id \
         WHERE d.the_so = $1 AND ($2::date IS NULL OR d.ngay >= $2) AND ($3::date IS NULL OR d.ngay < $3) \
         ORDER BY d.ngay DESC, d.id DESC",
    )
    .bind(so)
    .bind(tu)
    .bind(den)
    .fetch_all(p)
    .await?;
    Ok(r.into_iter()
        .map(|(id, ban, ngay, nguoi, Json(mut d), Json(tep))| {
            d.extend(tep);
            DongLuu { id, ban, ngay, nguoi: nguoi.unwrap_or_default(), d }
        })
        .collect())
}

pub async fn them_tep(p: &PgPool, ai: Uuid, so: i32, dong: i64, o: &str, ten: &str, kieu: &str, nd: &[u8]) -> Result<Uuid, Loi> {
    let mut tx = p.begin().await?;
    let the = doc_the(&mut tx, so).await?;
    let Some(muc) = the.o(o).filter(|o| o.loai.la_tep()) else { return bao("Thẻ không có ô ảnh, file này. Hãy tải lại trang.") };
    // Khóa dòng: hai ảnh gửi cùng lúc vẫn đếm đúng
    let con: Option<i64> = sqlx::query_scalar("SELECT id FROM the_tu_tao_dong WHERE id = $1 AND the_so = $2 FOR UPDATE").bind(dong).bind(so).fetch_optional(&mut *tx).await?;
    if con.is_none() {
        return bao(KHONG_CON);
    }
    let da: i64 = sqlx::query_scalar("SELECT count(*) FROM the_tu_tao_tep WHERE dong_id = $1 AND o = $2").bind(dong).bind(o).fetch_one(&mut *tx).await?;
    if da as usize >= TEP_TOI_DA {
        return Err(Loi::Bao(format!("Ô \"{}\" đã đủ {TEP_TOI_DA} ảnh, file.", muc.ten)));
    }
    let id = sqlx::query_scalar("INSERT INTO the_tu_tao_tep (dong_id, o, ten, kieu, du_lieu, nguoi_id) VALUES ($1, $2, $3, $4, $5, $6) RETURNING id").bind(dong).bind(o).bind(ten).bind(kieu).bind(nd).bind(ai).fetch_one(&mut *tx).await?;
    ghi_nhat_ky(&mut tx, ai, "the_tu_tao_dong", "UPDATE", format!("{}: thêm {ten} vào {} số {dong}", the.ten, the.goi), None, None).await?;
    tx.commit().await?;
    Ok(id)
}

pub async fn xoa_tep(p: &PgPool, ai: Uuid, so: i32, id: Uuid) -> Result<(), Loi> {
    let mut tx = p.begin().await?;
    let the = doc_the(&mut tx, so).await?;
    let r: Option<(String, i64)> = sqlx::query_as("DELETE FROM the_tu_tao_tep t USING the_tu_tao_dong d WHERE t.id = $1 AND d.id = t.dong_id AND d.the_so = $2 RETURNING t.ten, d.id")
        .bind(id)
        .bind(so)
        .fetch_optional(&mut *tx)
        .await?;
    let Some((ten, dong)) = r else { return bao(KHONG_CON) };
    ghi_nhat_ky(&mut tx, ai, "the_tu_tao_dong", "UPDATE", format!("{}: xóa {ten} khỏi {} số {dong}", the.ten, the.goi), None, None).await?;
    tx.commit().await?;
    Ok(())
}

/// (tên, kiểu, nội dung). Phải đúng thẻ `so`: quyền được kiểm theo thẻ.
pub async fn tep(p: &PgPool, so: i32, id: Uuid) -> Result<Option<(String, String, Vec<u8>)>, sqlx::Error> {
    sqlx::query_as("SELECT t.ten, t.kieu, t.du_lieu FROM the_tu_tao_tep t JOIN the_tu_tao_dong d ON d.id = t.dong_id WHERE t.id = $1 AND d.the_so = $2")
        .bind(id)
        .bind(so)
        .fetch_optional(p)
        .await
}

#[cfg(test)]
mod tests {
    use super::*;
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
        assert!(cau(them_tep(&p, a, so, id, &ma("Công việc"), "a.jpg", "image/jpeg", b"x").await).contains("không có ô"));
        let mut tep_id = Vec::new();
        for i in 0..TEP_TOI_DA {
            tep_id.push(them_tep(&p, a, so, id, &anh, &format!("{i}.jpg"), "image/jpeg", b"x").await.unwrap());
        }
        assert!(cau(them_tep(&p, a, so, id, &anh, "du.jpg", "image/jpeg", b"x").await).contains("đã đủ"));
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
        them_tep(&p, a, khac, k1, &anh, "k.jpg", "image/jpeg", b"x").await.unwrap();
        assert!(cau(xoa_dong(&p, a, so, k1, 1).await).contains("không còn"), "không xóa được dòng của thẻ khác");
        xoa_dong(&p, a, khac, k1, 1).await.unwrap();
        assert_eq!(dem(&p, khac).await.unwrap(), (1, 0));
        xoa(&p, a, so).await.unwrap();
        assert!(cau(xoa(&p, a, so).await).contains("không còn"));
        assert!(cau(them_dong(&p, a, so, &vao, nay).await).contains("không còn"));
        assert_eq!((dem(&p, so).await.unwrap(), dem(&p, khac).await.unwrap()), ((0, 0), (1, 0)));
        assert!(them(&p, a, the.clone()).await.unwrap() > khac, "số của thẻ đã xóa không dùng lại");
        let xoa_ls: String = sqlx::query_scalar("SELECT summary FROM maintenance_history WHERE summary LIKE 'Xóa thẻ%'").fetch_one(&p).await.unwrap();
        assert!(xoa_ls.contains("1 dòng, 0 ảnh"));
        let nk: Vec<String> = sqlx::query_scalar("SELECT action FROM maintenance_history WHERE entity_type = 'the_tu_tao_dong' ORDER BY action").fetch_all(&p).await.unwrap();
        assert_eq!((nk.iter().filter(|x| *x == "CREATE").count(), nk.iter().filter(|x| *x == "DELETE").count()), (3, 1));
    }
}
