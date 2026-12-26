//! Nguồn mã từ file Excel, CSV: các tab đã chọn giữ thành một bảng tự tạo trong app rồi dùng như mọi bảng khác.

use sqlx::types::{Json, Uuid};
use sqlx::PgPool;

use crate::server::auth::users::AuthUser;
use crate::server::chuyen_doi::nguon::CotBang;
use crate::server::chuyen_doi::tinh::Nguon;
use crate::tool::kieu::KetQua;

const COT_DANH_SO: &str = "Mã app cấp";

/// Tên cột trống thành "Cột A"; tên lặp lại thêm số thứ tự, để cột nào cũng chọn được.
fn ten_cot(n: &Nguon) -> Vec<String> {
    let mut ra: Vec<String> = Vec::new();
    for j in 0..n.rong() {
        let goc = n.ten_cot(j);
        let ten = (1..).map(|i| if i == 1 { goc.clone() } else { format!("{goc} ({i})") }).find(|t| !ra.contains(t)).unwrap_or_default();
        ra.push(ten);
    }
    ra
}

pub async fn tao_bang(pool: &PgPool, me: &AuthUser, n: &Nguon, danh_so: bool) -> Result<KetQua, sqlx::Error> {
    let mut dong: Vec<Vec<String>> = n.luoi[n.tieu_de + 1..].iter().filter(|d| d.iter().any(|c| !c.is_empty())).cloned().collect();
    if dong.is_empty() {
        return Ok(KetQua::loi("Bảng này chưa có dòng dữ liệu nào."));
    }
    let mut cot = ten_cot(n);
    if danh_so {
        cot.retain(|c| c != COT_DANH_SO);
        if cot.len() < n.rong() {
            return Ok(KetQua::loi(format!("File đã có cột “{COT_DANH_SO}”. Bỏ tick đánh số rồi chọn cột đó.")));
        }
        cot.insert(0, COT_DANH_SO.into());
        for (i, d) in dong.iter_mut().enumerate() {
            d.insert(0, format!("M{:05}", i + 1));
        }
    }
    let khai: Vec<CotBang> = cot.into_iter().map(|ten| CotBang { ten, la_so: false }).collect();
    let mut tx = pool.begin().await?;
    // Tên bảng không được trùng: đưa lại cùng file thì thêm số thứ tự
    let co: Vec<String> = sqlx::query_scalar("SELECT lower(ten) FROM cd_bang").fetch_all(&mut *tx).await?;
    let ten = (1..).map(|i| if i == 1 { n.ten.clone() } else { format!("{} ({i})", n.ten) }).find(|t| !co.contains(&t.to_lowercase())).unwrap_or_default();
    let id: Uuid = sqlx::query_scalar("INSERT INTO cd_bang (ten, cot, cho_ghi, nguoi_id) VALUES ($1, $2, false, $3) RETURNING id").bind(&ten).bind(Json(khai)).bind(me.id).fetch_one(&mut *tx).await?;
    for (k, lo) in dong.chunks(5_000).enumerate() {
        let o: Vec<Json<&Vec<String>>> = lo.iter().map(Json).collect();
        sqlx::query("INSERT INTO cd_bang_dong (bang_id, stt, o) SELECT $1, $2 + n::int, o FROM unnest($3::jsonb[]) WITH ORDINALITY x(o, n)").bind(id).bind((k * 5_000) as i32).bind(o).execute(&mut *tx).await?;
    }
    tx.commit().await?;
    Ok(KetQua::xong(format!("Đã đưa vào app: {ten}, {} dòng.", dong.len()), format!("bang:{id}")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cot_nao_cung_co_ten_rieng() {
        let r = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        let n = Nguon { luoi: vec![r(&["Tên", "", "Tên"]), r(&["a", "b", "c"])], ..Default::default() };
        assert_eq!(ten_cot(&n), ["Tên", "Cột B", "Tên (2)"]);
    }
}
