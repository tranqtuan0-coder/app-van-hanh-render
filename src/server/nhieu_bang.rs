//! Đọc nhiều file, nhiều tab: Google Sheet (link) và Excel, CSV (giữ tạm trong database, tự xóa sau 6 giờ).
//! Nơi dùng chỉ cần nói một tab có dùng được không (`nhan`); phần đọc, chọn tab ở đây và `components/nhieu_bang.rs`.

use axum::body::Bytes;
use axum::extract::Query;
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use serde::Deserialize;
use sqlx::types::{Json, Uuid};
use sqlx::PgPool;

use super::doc_bang::{self, dong_tieu_de};
use super::sheets::{self, GoogleApp};
use crate::server::drive::{doc_link, Drive, Tin};
use crate::api::nhieu_bang::{TabXem, TepXem, DAU_TAM, DUOI_BANG, TEP_TOI_DA};

pub const MB_TOI_DA: usize = 10;
const COT_TOI_DA: usize = 100;
/// Số ô (dòng × cột) của một tab, và của cả file. Đo 30/12/2026: 1 triệu ô dùng 138 MB, 4 triệu ô dùng 435 MB bộ nhớ.
const O_TOI_DA: usize = 1_000_000;
/// Số file giữ tạm của một người.
const GIU_TOI_DA: i64 = 30;
/// Số dòng đầu đọc để nhận tiêu đề cột.
const DAU: usize = 15;

pub type Luoi = Vec<Vec<String>>;

fn he_thong(e: sqlx::Error) -> String {
    tracing::error!("đọc nhiều bảng: {e}");
    "Lỗi hệ thống, vui lòng thử lại.".into()
}

fn vung(tab: &str) -> String {
    format!("'{}'", tab.replace('\'', "''"))
}

fn cau(e: &sheets::SheetError, app: GoogleApp, id: &str, tab: &str) -> String {
    sheets::user_message(e, id, &vung(tab), sheets::service_account_email(app).as_deref())
}

/// Tách các link người dùng dán (cách nhau bằng dấu trắng hoặc xuống dòng), bỏ link lặp lại.
fn cac_link(s: &str) -> Vec<(String, Result<String, String>)> {
    let mut ra: Vec<(String, Result<String, String>)> = Vec::new();
    for l in s.split_whitespace() {
        let id = if l.starts_with(DAU_TAM) { Ok(l.to_string()) } else { sheets::parse_sheet_input(l) };
        if !ra.iter().any(|x| x.1 == id && id.is_ok()) {
            ra.push((l.to_string(), id));
        }
    }
    ra
}

/// Link thư mục hoặc link file trên Drive (không phải link Google Sheet).
fn la_drive(link: &str) -> bool {
    link.contains("drive.google.com/") && (link.contains("/folders/") || link.contains("/file/") || link.contains("id="))
}

type TepDoc = (String, Result<String, String>);

/// Một link Drive: thư mục thì ra các file bảng bên trong, file thì ra chính nó. Excel, CSV được tải về giữ tạm. (tên, mã đọc được).
async fn mo_drive(pool: &PgPool, nguoi: Uuid, link: &str, con_cho: usize) -> Result<Vec<TepDoc>, String> {
    let id = doc_link(link)?;
    let d = Drive::noi().await?;
    let t = d.tin(&id).await?;
    let (ds, con) = if t.la_thu_muc() {
        let (ds, con) = d.bang_trong(&id).await?;
        if ds.is_empty() {
            return Err(format!("Thư mục \"{}\" không có file Google Sheet, Excel hoặc CSV nào nằm ngay bên trong.", t.ten));
        }
        (ds, con)
    } else if t.la_bang() {
        (vec![(id, t.clone())], false)
    } else {
        return Err("File này không phải Google Sheet, Excel hoặc CSV.".into());
    };
    let tong = ds.len();
    let mut ra = Vec::new();
    for (id, f) in ds.into_iter().take(con_cho) {
        let ma = if f.la_sheet() { Ok(id) } else { tai_ve(pool, nguoi, &d, &id, &f).await };
        ra.push((f.ten, ma));
    }
    if tong > con_cho || con {
        ra.push((format!("Thư mục {}", t.ten), Err(format!("Mỗi lượt đọc tối đa {TEP_TOI_DA} file nên còn file chưa hiện. Dán link của từng file còn thiếu."))));
    }
    Ok(ra)
}

async fn tai_ve(pool: &PgPool, nguoi: Uuid, d: &Drive, id: &str, f: &Tin) -> Result<String, String> {
    if f.dai > (MB_TOI_DA * 1024 * 1024) as u64 {
        return Err(crate::components::gui_tep::qua_lon(MB_TOI_DA));
    }
    let _g = MOT.acquire().await;
    let nd = d.tai(id, MB_TOI_DA).await?;
    let ten = f.ten.clone();
    let tab = tokio::task::spawn_blocking(move || tach_file(&ten, nd)).await.unwrap_or_else(|_| Err("Không đọc được file này.".into()))?;
    giu(pool, nguoi, f.ten.rsplit_once('.').map_or(f.ten.as_str(), |x| x.0), &tab).await.map_err(he_thong)
}

/// Mỗi lúc chỉ mở một file để không chiếm bộ nhớ.
static MOT: tokio::sync::Semaphore = tokio::sync::Semaphore::const_new(1);

/// Nhận một tab bất kỳ: có tiêu đề và có dòng dữ liệu là lấy được.
pub fn nhan_chung(tab: &str, dau: &[Vec<String>]) -> TabXem {
    let co_chu = |r: &Vec<String>| r.iter().any(|c| !c.trim().is_empty());
    let hang = dong_tieu_de(dau);
    let cot: Vec<String> = dau.get(hang).map(|r| r.iter().map(|c| c.split_whitespace().collect::<Vec<_>>().join(" ")).filter(|c| !c.is_empty()).collect()).unwrap_or_default();
    if cot.is_empty() || !dau.iter().skip(hang + 1).any(co_chu) {
        return TabXem::khong_lay(tab, "Tab này chưa có dữ liệu.");
    }
    TabXem { ten: tab.into(), kieu: ke_cot(&cot), hang: hang + 1, cot, ..Default::default() }
}

/// "5 cột: Mã, Tên, …"
pub fn ke_cot(cot: &[String]) -> String {
    let dau = cot.iter().take(6).map(String::as_str).collect::<Vec<_>>().join(", ");
    format!("{} cột: {dau}{}", cot.len(), if cot.len() > 6 { "…" } else { "" })
}

/// Đứng ở ô đầu của một tab không lấy được: phần sau là lý do cho người dùng. Tab đó hỏng thì các tab khác vẫn chọn được.
const LY_DO: &str = "\u{1}ly-do:";

fn khong_doc(ly_do: &str) -> Luoi {
    vec![vec![format!("{LY_DO}{ly_do}")]]
}

fn ly_do(l: &[Vec<String>]) -> Option<&str> {
    l.first()?.first()?.strip_prefix(LY_DO)
}

fn nhan_hoac_ly_do(file: &str, tab: &str, l: &[Vec<String>], nhan: &impl Fn(&str, &str, &[Vec<String>]) -> TabXem) -> TabXem {
    ly_do(l).map_or_else(|| nhan(file, tab, l), |m| TabXem::khong_lay(tab, m))
}

/// Người dùng 30/12/2026: "dữ liệu dòng sẽ tăng lên nếu cột giảm". Mức tính theo số ô (dòng × cột), không theo riêng số dòng:
/// 25 cột thì 40.000 dòng, 10 cột thì 100.000 dòng. Nơi khác cần mức này thì gọi hàm này, không đặt mức riêng.
pub fn qua_muc((dong, cot): (usize, usize)) -> Option<String> {
    let so = |n: usize| crate::components::format::fmt_int(n as i64);
    if cot > COT_TOI_DA {
        Some(format!("Tab này có {} cột, quá mức {COT_TOI_DA} cột.", so(cot)))
    } else if dong * cot > O_TOI_DA {
        Some(format!("Tab này có {} dòng, {cot} cột. Với {cot} cột, app lấy được tối đa {} dòng.", so(dong), so(O_TOI_DA / cot)))
    } else {
        None
    }
}

/// Số dòng và số cột của một lưới đã đọc.
pub fn co(luoi: &[Vec<String>]) -> (usize, usize) {
    (luoi.len(), luoi.iter().map(Vec::len).max().unwrap_or(0))
}

/// Tab biểu đồ không có ô (0 dòng): hỏi Google vùng ô của nó thì cả lượt đọc bị từ chối, nên không hỏi.
fn vung_dau(tabs: &[(String, usize)]) -> Vec<String> {
    tabs.iter().filter(|t| t.1 > 0).map(|t| format!("{}!A1:AZ{DAU}", vung(&t.0))).collect()
}

fn rap(tabs: &[(String, usize)], dau: Vec<Luoi>) -> Vec<(String, Luoi)> {
    let mut dau = dau.into_iter();
    tabs.iter().map(|(t, dong)| (t.clone(), if *dong > 0 { dau.next().unwrap_or_default() } else { khong_doc("Tab này chỉ có biểu đồ hoặc ảnh, không có bảng.") })).collect()
}

async fn mot_sheet(app: GoogleApp, id: &str) -> Result<(String, Vec<(String, Luoi)>), sheets::SheetError> {
    let (ten, tabs) = tokio::try_join!(sheets::ten_file(app, id), sheets::tabs(app, id))?;
    let dau = sheets::fetch_many(app, id, &vung_dau(&tabs)).await?;
    Ok((ten.chars().take(80).collect(), rap(&tabs, dau)))
}

/// Link Google Sheet nhưng file là Excel nằm trên Drive: tải về đọc như file Excel. Trả mã đọc được.
async fn excel_tren_drive(pool: &PgPool, app: GoogleApp, nguoi: Uuid, id: &str) -> Result<String, String> {
    let d = Drive::noi_bang(app).await?;
    let t = d.tin(id).await?;
    tai_ve(pool, nguoi, &d, id, &t).await
}

async fn mot_tam(pool: &PgPool, nguoi: Uuid, ma: &str) -> Result<(String, Vec<(String, Luoi)>), String> {
    let id = Uuid::parse_str(ma.trim_start_matches(DAU_TAM)).ok();
    let ten: Option<String> = sqlx::query_scalar("SELECT ten FROM bang_tam WHERE id = $1 AND nguoi_id = $2").bind(id).bind(nguoi).fetch_optional(pool).await.map_err(he_thong)?;
    let Some(ten) = ten else { return Err("File này đã hết hạn giữ tạm. Chọn lại file.".into()) };
    let r: Vec<(String, Json<Luoi>)> = sqlx::query_as("SELECT ten, jsonb_path_query_array(luoi, format('$[0 to %s]', $2::int)::jsonpath) FROM bang_tam_tab WHERE tep_id = $1 ORDER BY stt")
        .bind(id)
        .bind(DAU as i32 - 1)
        .fetch_all(pool)
        .await
        .map_err(he_thong)?;
    Ok((ten, r.into_iter().map(|(t, l)| (t, l.0)).collect()))
}

/// Các tab của mọi file. `nhan(ID file, tên tab, các dòng đầu)`. File nào không đọc được thì chỉ file đó báo lỗi.
pub async fn xem(pool: &PgPool, app: GoogleApp, nguoi: Uuid, links: &str, nhan: impl Fn(&str, &str, &[Vec<String>]) -> TabXem) -> Vec<TepXem> {
    let mut ra = Vec::new();
    let mut ds: Vec<TepDoc> = Vec::new();
    for (goc, id) in cac_link(links) {
        if !la_drive(&goc) {
            ds.push((goc, id));
            continue;
        }
        match mo_drive(pool, nguoi, &goc, TEP_TOI_DA.saturating_sub(ds.len())).await {
            Ok(moi) => ds.extend(moi),
            Err(e) => ds.push((goc, Err(e))),
        }
    }
    let mut thay = std::collections::HashSet::new();
    ds.retain(|(_, id)| id.as_ref().map_or(true, |id| thay.insert(id.clone())));
    let mut dem = 0;
    for (goc, id) in ds {
        dem += id.is_ok() as usize;
        let hong = |link: String, loi: String| TepXem { ten: link.chars().take(60).collect(), link, loi, ..Default::default() };
        if dem > TEP_TOI_DA && id.is_ok() {
            ra.push(hong(goc, format!("Tối đa {TEP_TOI_DA} file một lượt.")));
            continue;
        }
        let mut id = match id {
            Ok(id) => id,
            Err(e) => {
                ra.push(hong(goc, e));
                continue;
            }
        };
        let doc = if id.starts_with(DAU_TAM) {
            mot_tam(pool, nguoi, &id).await
        } else {
            match mot_sheet(app, &id).await {
                Err(sheets::SheetError::NotGoogleSheet) => match excel_tren_drive(pool, app, nguoi, &id).await {
                    Ok(ma) => {
                        id = ma;
                        mot_tam(pool, nguoi, &id).await
                    }
                    Err(e) => Err(format!("File Excel trên Drive, app chưa tải được: {e}")),
                },
                r => r.map_err(|e| cau(&e, app, &id, "")),
            }
        };
        ra.push(match doc {
            Ok((ten, tab)) => TepXem { tab: tab.iter().map(|(t, l)| nhan_hoac_ly_do(&id, t, l, &nhan)).collect(), ten, link: id, loi: String::new() },
            Err(e) => hong(id, e),
        });
    }
    ra
}

/// Kết nối riêng cho lượt chuyển cả bảng, dùng xong thì đóng. Kết nối giữ vùng đệm bằng lượt lớn nhất từng chuyển:
/// trả về dùng chung thì mỗi lần đưa file lớn vào là bộ nhớ cộng dồn (read.md L078).
pub async fn ket_noi_rieng(pool: &PgPool) -> Result<sqlx::pool::PoolConnection<sqlx::Postgres>, sqlx::Error> {
    let mut c = pool.acquire().await?;
    c.close_on_drop();
    Ok(c)
}

/// Nội dung đủ của một tab: (tên file, lưới chữ).
pub async fn doc(pool: &PgPool, app: GoogleApp, nguoi: Uuid, link: &str, tab: &str) -> Result<(String, Luoi), String> {
    if link.starts_with(DAU_TAM) {
        let id = Uuid::parse_str(link.trim_start_matches(DAU_TAM)).ok();
        let r: Option<(String, Json<Luoi>)> = sqlx::query_as("SELECT b.ten, t.luoi FROM bang_tam b JOIN bang_tam_tab t ON t.tep_id = b.id WHERE b.id = $1 AND b.nguoi_id = $2 AND t.ten = $3")
            .bind(id)
            .bind(nguoi)
            .bind(tab)
            .fetch_optional(&mut *ket_noi_rieng(pool).await.map_err(he_thong)?)
            .await
            .map_err(he_thong)?;
        let (ten, l) = r.map(|(t, l)| (t, l.0)).ok_or("File này đã hết hạn giữ tạm. Chọn lại file.")?;
        return match ly_do(&l) {
            Some(m) => Err(m.to_string()),
            None => Ok((ten, l)),
        };
    }
    let id = sheets::parse_sheet_input(link)?;
    let v = vung(tab);
    let (luoi, ten) = tokio::try_join!(sheets::fetch_values(app, &id, &v), sheets::ten_file(app, &id)).map_err(|e| cau(&e, app, &id, tab))?;
    Ok((ten.chars().take(80).collect(), luoi))
}

/// Giữ tạm một file, trả mã `tam:<id>`.
pub async fn giu(pool: &PgPool, nguoi: Uuid, ten: &str, tab: &[(String, Luoi)]) -> Result<String, sqlx::Error> {
    let mut c = ket_noi_rieng(pool).await?;
    let mut tx = sqlx::Connection::begin(&mut *c).await?;
    sqlx::query("DELETE FROM bang_tam WHERE luc < now() - interval '6 hours' OR id IN (SELECT id FROM bang_tam WHERE nguoi_id = $1 ORDER BY luc DESC OFFSET $2)")
        .bind(nguoi)
        .bind(GIU_TOI_DA - 1)
        .execute(&mut *tx)
        .await?;
    let id: Uuid = sqlx::query_scalar("INSERT INTO bang_tam (nguoi_id, ten) VALUES ($1, $2) RETURNING id").bind(nguoi).bind(ten).fetch_one(&mut *tx).await?;
    for (i, (t, l)) in tab.iter().enumerate() {
        sqlx::query("INSERT INTO bang_tam_tab (tep_id, stt, ten, luoi) VALUES ($1, $2, $3, $4)").bind(id).bind(i as i32).bind(t).bind(Json(l)).execute(&mut *tx).await?;
    }
    tx.commit().await?;
    Ok(format!("{DAU_TAM}{id}"))
}

/// Mọi tab của file Excel, CSV. Tab trống vẫn trả về để người dùng thấy đủ.
pub fn tach_file(ten: &str, nd: Vec<u8>) -> Result<Vec<(String, Luoi)>, String> {
    let duoi = ten.rsplit('.').next().unwrap_or_default().to_lowercase();
    let tab = if !DUOI_BANG.contains(&duoi.as_str()) {
        return Err("Chỉ nhận file Excel (.xlsx, .xlsm, .xls, .ods) hoặc CSV.".into());
    } else if ["csv", "txt"].contains(&duoi.as_str()) {
        let l = doc_bang::doc_csv(&nd, O_TOI_DA)?;
        vec![("CSV".to_string(), qua_muc(co(&l)).map_or(l, |m| khong_doc(&m)))]
    } else {
        let b = doc_bang::doc_theo_o(nd, COT_TOI_DA, O_TOI_DA)?;
        b.trang.into_iter().map(|t| (t.ten, qua_muc(t.dai).map_or(t.dong, |m| khong_doc(&m)))).collect()
    };
    // Cả file cũng theo mức đó: tab nào làm vượt thì khóa tab đó, các tab trước vẫn lấy được
    let mut tong = 0;
    Ok(tab
        .into_iter()
        .map(|(ten, l)| {
            let (d, c) = co(&l);
            if tong + d * c > O_TOI_DA {
                return (ten, khong_doc("Cộng với các tab trước thì file quá lớn. Tách tab này sang file riêng."));
            }
            tong += d * c;
            (ten, l)
        })
        .collect())
}

#[derive(Deserialize)]
pub struct Meta {
    meta: String,
}

#[derive(Deserialize)]
struct TepMeta {
    file_name: String,
}

/// `POST /bang/tep?meta={file_name}`, thân là file. Trả `key` = mã `tam:<id>`; chỉ người gửi đọc lại được.
pub async fn tep(Query(q): Query<Meta>, headers: HeaderMap, than: Bytes) -> Response {
    let tu_choi = |ma: StatusCode, c: &'static str| (ma, c).into_response();
    let pool = super::db::pool();
    let me = match super::auth::http::session_token(&headers) {
        Some(t) => super::auth::session::lookup(pool, &t).await.ok().flatten().filter(|u| !u.must_change_password && !u.xem_thu),
        None => None,
    };
    let Some(me) = me else { return tu_choi(StatusCode::UNAUTHORIZED, "Bạn cần đăng nhập.") };
    let Ok(m) = serde_json::from_str::<TepMeta>(&q.meta) else { return tu_choi(StatusCode::BAD_REQUEST, "Yêu cầu không hợp lệ.") };
    let ten: String = m.file_name.chars().take(200).collect();
    let kq = if than.len() > MB_TOI_DA * 1024 * 1024 {
        Err(crate::components::gui_tep::qua_lon(MB_TOI_DA))
    } else {
        let _g = MOT.acquire().await;
        let t = ten.clone();
        let nd = than.to_vec();
        drop(than);
        match tokio::task::spawn_blocking(move || tach_file(&t, nd)).await.unwrap_or_else(|_| Err("Không đọc được file này.".into())) {
            Ok(tab) => giu(pool, me.id, ten.rsplit_once('.').map_or(ten.as_str(), |x| x.0), &tab).await.map_err(he_thong),
            Err(e) => Err(e),
        }
    };
    let (ok, message, key) = match kq {
        Ok(k) => (true, String::new(), Some(k)),
        Err(e) => (false, e, None),
    };
    axum::Json(serde_json::json!({ "ok": ok, "message": message, "key": key })).into_response()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn luoi(d: &[&[&str]]) -> Luoi {
        d.iter().map(|r| r.iter().map(|c| c.to_string()).collect()).collect()
    }

    #[test]
    fn tach_link_bo_trung() {
        let a = "1AbCdEfGhIjKlMnOpQrStUvWxYz0123456789";
        let l = cac_link(&format!("https://docs.google.com/spreadsheets/d/{a}/edit#gid=0\n {a}  tam:x\n\nsai"));
        assert_eq!(l.len(), 3);
        assert_eq!((l[0].1.as_deref(), l[1].1.as_deref()), (Ok(a), Ok("tam:x")));
        assert!(l[2].1.is_err());
    }

    #[test]
    fn nhan_link_drive() {
        for l in ["https://drive.google.com/drive/folders/1AbCdEfGhIjKlMnOp?usp=sharing", "https://drive.google.com/drive/u/0/folders/1AbCdEfGhIjKlMnOp", "https://drive.google.com/file/d/1AbCdEfGhIjKlMnOp/view", "https://drive.google.com/open?id=1AbCdEfGhIjKlMnOp"] {
            assert!(la_drive(l), "{l}");
            assert_eq!(doc_link(l).as_deref(), Ok("1AbCdEfGhIjKlMnOp"), "{l}");
        }
        assert!(!la_drive("https://docs.google.com/spreadsheets/d/1AbCdEfGhIjKlMnOp/edit"));
    }

    #[test]
    fn nhan_tab_bat_ky() {
        let t = nhan_chung("A", &luoi(&[&["BÁO CÁO", "", ""], &["Mã", "Tên  hàng", "SL"], &["1", "Bơm", "2"]]));
        assert_eq!((t.hang, t.cot.join("|"), t.loi.as_str()), (2, "Mã|Tên hàng|SL".into(), ""));
        assert!(!nhan_chung("A", &luoi(&[&["Mã", "Tên"]])).loi.is_empty(), "chỉ có tiêu đề");
        assert!(!nhan_chung("A", &[]).loi.is_empty());
    }

    #[test]
    fn tach_file_csv_va_duoi_la() {
        let t = tach_file("a.CSV", "Mã;Tên\n1;Bơm".as_bytes().to_vec()).unwrap();
        assert_eq!(t, [("CSV".to_string(), luoi(&[&["Mã", "Tên"], &["1", "Bơm"]]))]);
        assert!(tach_file("a.pdf", vec![1]).is_err());
        assert!(tach_file("a.xlsx", vec![1]).is_err());
    }

    /// Người dùng 30/12/2026: "không đọc được file gửi. Không chọn được tab bên trong. Không hiện lý do". Một tab quá lớn thì chỉ tab đó không lấy được.
    #[test]
    fn tab_qua_lon_khong_lam_hong_ca_file() {
        let mut wb = rust_xlsxwriter::Workbook::new();
        let t = wb.add_worksheet();
        t.set_name("Tổng hợp").unwrap();
        t.write(0, 0, "Mã").unwrap();
        t.write(1, COT_TOI_DA as u16 + 5, "x").unwrap();
        let t = wb.add_worksheet();
        t.set_name("Danh mục").unwrap();
        for (c, v) in ["Mã", "Tên"].into_iter().enumerate() {
            t.write(0, c as u16, v).unwrap();
            t.write(1, c as u16, "A1").unwrap();
        }
        let f = tach_file("kho.xlsx", wb.save_to_buffer().unwrap()).unwrap();
        let x: Vec<_> = f.iter().map(|(t, l)| nhan_hoac_ly_do("", t, l, &|_, t, l| nhan_chung(t, l))).collect();
        assert_eq!(x[0].loi, "Tab này có 106 cột, quá mức 100 cột.");
        assert_eq!((x[1].ten.as_str(), x[1].loi.as_str()), ("Danh mục", ""));
    }

    /// Người dùng 30/12/2026: "100000 dòng và 10 cột thì lại khác … dữ liệu dòng sẽ tăng lên nếu cột giảm. Bỏ giới hạn 20000 bằng 40000".
    #[test]
    fn dong_tang_khi_cot_giam() {
        for duoc in [(40_000, 25), (100_000, 10), (200_000, 5), (10_000, 100), (0, 0)] {
            assert_eq!(qua_muc(duoc), None, "{duoc:?}");
        }
        assert_eq!(qua_muc((100_000, 20)).unwrap(), "Tab này có 100.000 dòng, 20 cột. Với 20 cột, app lấy được tối đa 50.000 dòng.");
        assert_eq!(qua_muc((3, 101)).unwrap(), "Tab này có 101 cột, quá mức 100 cột.");
        let mut csv = "Mã,Tên\n".to_string();
        (0..40_000).for_each(|i| csv.push_str(&format!("A{i},Tên {i}\n")));
        assert_eq!(tach_file("a.csv", csv.into_bytes()).unwrap()[0].1.len(), 40_001);
    }

    /// Ô có công thức trả về rỗng ở xa bên phải: không tính là dữ liệu, tab vẫn đọc được.
    #[test]
    fn cong_thuc_rong_khong_tinh_la_qua_lon() {
        let mut wb = rust_xlsxwriter::Workbook::new();
        let t = wb.add_worksheet();
        for (c, v) in ["Mã", "Tên"].into_iter().enumerate() {
            t.write(0, c as u16, v).unwrap();
            t.write(1, c as u16, "A1").unwrap();
        }
        t.write_formula(1, COT_TOI_DA as u16 + 40, rust_xlsxwriter::Formula::new(r#"=IF(A2="","x","")"#).set_result(" ")).unwrap();
        let f = tach_file("kho.xlsx", wb.save_to_buffer().unwrap()).unwrap();
        assert_eq!(f[0].1, luoi(&[&["Mã", "Tên"], &["A1", "A1"]]));
    }

    /// Tab chỉ có biểu đồ: Google từ chối vùng đọc của nó, các tab khác vẫn phải đọc được.
    #[test]
    fn tab_bieu_do_co_ly_do_rieng() {
        let tabs = [("Biểu đồ".to_string(), 0), ("Kho".to_string(), 50)];
        assert_eq!(vung_dau(&tabs), ["'Kho'!A1:AZ15"]);
        let x = rap(&tabs, vec![luoi(&[&["Mã", "Tên"], &["1", "Bơm"]])]);
        let x: Vec<_> = x.iter().map(|(t, l)| nhan_hoac_ly_do("", t, l, &|_, t, l| nhan_chung(t, l))).collect();
        assert_eq!(x.iter().map(|t| (t.ten.as_str(), t.loi.as_str())).collect::<Vec<_>>(), [("Biểu đồ", "Tab này chỉ có biểu đồ hoặc ảnh, không có bảng."), ("Kho", "")]);
    }

    /// File giữ tạm: chỉ người gửi đọc được, đủ dòng, quá 6 giờ thì tự xóa khi có người gửi file mới.
    #[tokio::test]
    async fn giu_tam_trong_database() {
        let Ok(url) = std::env::var("TEST_DATABASE_URL") else { return };
        let p = sqlx::postgres::PgPoolOptions::new().max_connections(2).connect(&url).await.unwrap();
        sqlx::raw_sql("DROP SCHEMA public CASCADE; CREATE SCHEMA public;").execute(&p).await.unwrap();
        crate::server::db::run_migrations(&p).await.unwrap();
        let mut nguoi = Vec::new();
        for ten in ["nguoi_a", "nguoi_b"] {
            nguoi.push(sqlx::query_scalar::<_, Uuid>("INSERT INTO users (username, full_name, password_hash, role) VALUES ($1, $1, 'x', 'ADMIN') RETURNING id").bind(ten).fetch_one(&p).await.unwrap());
        }
        let app = GoogleApp::CommonData;
        let mut bang = luoi(&[&["Mã", "Tên"]]);
        bang.extend((1..=50).map(|i| vec![i.to_string(), format!("Món {i}")]));
        let ma = giu(&p, nguoi[0], "Kho", &[("T1".into(), bang.clone()), ("Trống".into(), vec![])]).await.unwrap();
        let ma2 = giu(&p, nguoi[0], "Kho 2", &[("T1".into(), luoi(&[&["Mã", "Tên"], &["9", "Van"]]))]).await.unwrap();

        let x = xem(&p, app, nguoi[0], &format!("{ma}\n{ma2} {ma}"), |_, t, l| { assert!(l.len() <= DAU); nhan_chung(t, l) }).await;
        assert_eq!(x.iter().map(|f| (f.ten.as_str(), f.tab.len())).collect::<Vec<_>>(), [("Kho", 2), ("Kho 2", 1)]);
        assert!(x[0].la_file() && x[0].tab[0].loi.is_empty() && !x[0].tab[1].loi.is_empty());
        assert_eq!(doc(&p, app, nguoi[0], &ma, "T1").await.unwrap(), ("Kho".to_string(), bang));

        assert!(doc(&p, app, nguoi[1], &ma, "T1").await.is_err(), "người khác không đọc được");
        assert!(!xem(&p, app, nguoi[1], &ma, |_, t, l| nhan_chung(t, l)).await[0].loi.is_empty());

        sqlx::query("UPDATE bang_tam SET luc = now() - interval '7 hours' WHERE ten = 'Kho'").execute(&p).await.unwrap();
        giu(&p, nguoi[1], "Khác", &[]).await.unwrap();
        assert!(doc(&p, app, nguoi[0], &ma, "T1").await.is_err());
        assert!(doc(&p, app, nguoi[0], &ma2, "T1").await.is_ok());
    }
}
