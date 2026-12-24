//! Nguồn mã từ file Excel, CSV: đọc file, giữ thành một bảng tự tạo trong app rồi dùng như mọi bảng khác.

use axum::body::Bytes;
use axum::extract::Query;
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use serde::Deserialize;
use sqlx::types::{Json, Uuid};
use sqlx::PgPool;

use crate::server::auth::users::AuthUser;
use crate::server::chuyen_doi::nguon::{self, CotBang, Doc, COT_TOI_DA, DONG_TOI_DA};
use crate::server::chuyen_doi::tinh::Nguon;
use crate::server::chuyen_doi::xuat::{nguoi, tra, Meta, MB_TOI_DA};
use crate::server::db::pool;
use crate::server::export::http as export;
use crate::tool::kieu::KetQua;

const COT_DANH_SO: &str = "Mã app cấp";

#[derive(Deserialize)]
struct TepMeta {
    file_name: String,
    #[serde(default)]
    tab: String,
    /// "1" = file không có cột mã, app thêm một cột mã đánh số
    #[serde(default)]
    danh_so: String,
}

/// `POST /tool/ma-qr/tep?meta={file_name,tab,danh_so}`, thân là file. Trả `key` = mã bảng vừa tạo.
pub async fn tep(Query(q): Query<Meta>, headers: HeaderMap, than: Bytes) -> Response {
    let Some(me) = nguoi(&headers).await else { return export::text_error(StatusCode::UNAUTHORIZED, "Bạn cần đăng nhập.") };
    if !me.role.can_edit() || !crate::api::auth::feature_allowed(&me, "tool.qr_sua").await.unwrap_or(false) {
        return export::text_error(StatusCode::FORBIDDEN, "Bạn không có quyền tạo mẫu QR.");
    }
    let Ok(m) = serde_json::from_str::<TepMeta>(&q.meta) else { return export::text_error(StatusCode::BAD_REQUEST, "Yêu cầu không hợp lệ.") };
    if than.len() > MB_TOI_DA * 1024 * 1024 {
        return tra(KetQua::loi(format!("File lớn hơn {MB_TOI_DA} MB.")));
    }
    let ten: String = m.file_name.chars().take(200).collect();
    let doc = match ten.rsplit('.').next().unwrap_or_default().to_lowercase().as_str() {
        "xlsx" | "xlsm" | "xls" | "ods" => nguon::doc_excel(ten, than.to_vec(), m.tab).await,
        "csv" | "txt" => doc_csv(&than).and_then(|l| nguon::tu_luoi(ten.rsplit_once('.').map_or(ten.as_str(), |x| x.0), l)).map(Doc::Xong),
        _ => Err("Chỉ nhận file Excel (.xlsx, .xls, .ods) hoặc CSV.".into()),
    };
    let k = match doc {
        Ok(Doc::ChonTab(tab)) => return tra(KetQua { tab, message: "File có nhiều tab. Chọn một tab.".into(), ..Default::default() }),
        Ok(Doc::Xong(n)) => tao_bang(pool(), &me, &n, m.danh_so == "1").await.unwrap_or_else(|e| KetQua::loi(nguon::loi_db(e))),
        Err(e) => KetQua::loi(e),
    };
    axum::Json(serde_json::json!({ "ok": k.ok, "message": k.message, "key": k.ok.then_some(k.ma) })).into_response()
}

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

/// CSV: dấu phẩy, chấm phẩy hoặc tab (chọn dấu có nhiều nhất ở dòng đầu); ô có thể nằm trong ngoặc kép.
fn doc_csv(d: &[u8]) -> Result<Vec<Vec<String>>, String> {
    let s = std::str::from_utf8(d.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(d)).map_err(|_| "File CSV không phải chữ UTF-8. Mở bằng Excel, lưu lại dạng .xlsx hoặc “CSV UTF-8”.".to_string())?;
    let dau = s.lines().find(|l| !l.trim().is_empty()).unwrap_or_default();
    let cach = [',', ';', '\t'].into_iter().rev().max_by_key(|c| dau.matches(*c).count()).unwrap_or(',');
    let (mut ra, mut dong, mut o, mut trong_ngoac) = (Vec::new(), Vec::new(), String::new(), false);
    let mut ky = s.chars().peekable();
    while let Some(c) = ky.next() {
        match c {
            '"' if trong_ngoac && ky.peek() == Some(&'"') => {
                ky.next();
                o.push('"');
            }
            '"' if trong_ngoac => trong_ngoac = false,
            '"' if o.is_empty() => trong_ngoac = true,
            c if c == cach && !trong_ngoac => dong.push(std::mem::take(&mut o)),
            '\r' if !trong_ngoac => {}
            '\n' if !trong_ngoac => {
                dong.push(std::mem::take(&mut o));
                ra.push(std::mem::take(&mut dong));
                if ra.len() > DONG_TOI_DA + 1 {
                    return Err(format!("File quá lớn. Tối đa {DONG_TOI_DA} dòng, {COT_TOI_DA} cột."));
                }
            }
            c => o.push(c),
        }
    }
    if !o.is_empty() || !dong.is_empty() {
        dong.push(o);
        ra.push(dong);
    }
    Ok(ra)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn csv_ngoac_kep_va_cac_dau_cach() {
        let d = |s: &str| doc_csv(s.as_bytes()).unwrap();
        assert_eq!(d("\u{feff}ID,Tên\r\nA1,\"Bơm, số \"\"1\"\"\"\r\nA2,\"hai\ndòng\""), [["ID", "Tên"], ["A1", "Bơm, số \"1\""], ["A2", "hai\ndòng"]]);
        assert_eq!(d("ID;Giá\nA1;1,5\n"), [["ID", "Giá"], ["A1", "1,5"]]);
        assert_eq!(d("ID\tTên\nA1\tx"), [["ID", "Tên"], ["A1", "x"]]);
        assert!(doc_csv(&[b'I', 0xD0, b'\n']).is_err());
    }

    #[test]
    fn cot_nao_cung_co_ten_rieng() {
        let r = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        let n = Nguon { luoi: vec![r(&["Tên", "", "Tên"]), r(&["a", "b", "c"])], ..Default::default() };
        assert_eq!(ten_cot(&n), ["Tên", "Cột B", "Tên (2)"]);
    }
}
