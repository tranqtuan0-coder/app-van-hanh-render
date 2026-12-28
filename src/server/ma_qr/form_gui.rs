//! Người quét mở và gửi form tự tạo; ảnh gửi kèm; bảng dữ liệu đã gửi. Form "Không cần đăng nhập" thì người ngoài cũng gửi được,
//! nên mọi giá trị đều kiểm lại ở đây và có giới hạn số lần gửi.

use std::collections::{BTreeMap, HashMap};
use std::sync::{LazyLock, Mutex};
use std::time::{Duration, Instant};

use axum::body::Bytes;
use axum::extract::{Path, Query};
use axum::http::{header, HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::Json as TraJson;
use chrono::NaiveDate;
use serde::Deserialize;
use serde_json::json;
use sqlx::types::{Json, Uuid};
use sqlx::{PgPool, Postgres, QueryBuilder};

use super::bat_tat::CAU_TAT;
use super::form::dong;
use super::form_doc::{cac_o, CanDoc};
use crate::server::auth::users::AuthUser;
use crate::server::auth::{http as auth_http, session};
use crate::server::chuyen_doi::nguon::ma_moi;
use crate::server::db::pool;
use crate::server::export::http::{self as export, text_error};
use crate::server::export::{audit::DATASET_TOOL, data::MAX_ROWS};
use crate::server::quet_qr;
use crate::tool::kieu_form::*;
use crate::tool::kieu_qr::{NguonQr, MOI_TRANG};

pub const KHONG_DANG_NHAP: &str = "Không đăng nhập";
/// Mỗi địa chỉ mạng gửi được chừng này lần trong 10 phút khi không đăng nhập.
const LAN_MOI_IP: u32 = 30;
const KHOANG_IP: Duration = Duration::from_secs(600);
/// Mỗi form nhận chừng này lần gửi không đăng nhập trong 24 giờ.
const LAN_MOI_FORM: i64 = 500;
const ANH_NANG: usize = 2 * 1024 * 1024;

/// Nguồn mã và cột mã của mẫu, kèm số bản của mẫu.
type Goc = (NguonQr, String, i32);

struct Tim {
    form: Uuid,
    ban: i32,
    ten_form: String,
    nguoi: Option<Uuid>,
    ch: CauHinhForm,
    ma: String,
    ten: String,
    /// Mọi ID của thiết bị, viết hoa
    moi_ma: Vec<String>,
    goc: Goc,
}

type HangTim = (Uuid, i32, String, Option<Uuid>, Json<CauHinhForm>, Json<crate::tool::kieu_qr::CauHinh>, i32, bool);

/// Form gắn với mẫu, mã còn trong danh sách, người mở được phép. `Err((câu báo, cần đăng nhập))`.
async fn tim(pool: &PgPool, me: Option<&AuthUser>, mau: &str, ma: &str, form: &str) -> Result<Result<Tim, (String, bool)>, sqlx::Error> {
    let loi = |s: &str, dn: bool| Ok(Err((s.to_string(), dn)));
    let r = sqlx::query_as::<_, HangTim>(
        "SELECT f.id, f.ban, f.ten, f.nguoi_id, f.cau_hinh, m.cau_hinh, m.ban, m.tat FROM qr_form f JOIN qr_mau m ON m.id = f.mau_id WHERE f.id::text = $1 AND m.ma_ngan = $2 AND NOT f.da_xoa AND NOT m.da_xoa",
    )
    .bind(form)
    .bind(mau)
    .fetch_optional(pool);
    let (r, (dong, mut moi_ma)) = tokio::try_join!(r, quet_qr::tim_ma(pool, mau, ma))?;
    let gan = r.as_ref().and_then(|r| r.5.form_tt.iter().find(|g| g.id == r.0.to_string()).map(|g| g.dang_nhap));
    // Chưa đăng nhập: form không mở cho người ngoài và form không tồn tại trả lời như nhau
    if me.is_none() && gan != Some(Some(false)) {
        return loi("Cần đăng nhập để mở form này.", true);
    }
    let (Some((form, ban, ten_form, nguoi, ch, cm, ban_mau, tat)), Some(_)) = (r, gan) else { return loi("Form này không còn dùng cho mã vừa quét.", false) };
    if tat {
        return loi(CAU_TAT, false);
    }
    let Some((ma, ten, tat)) = dong else { return loi("Mã này không còn trong danh sách của mẫu.", false) };
    if tat {
        return loi(CAU_TAT, false);
    }
    // ID đang dùng đứng trước, để ô Hiện dữ liệu lấy đúng dòng mới
    let nay = ma.to_uppercase();
    moi_ma.retain(|m| *m != nay);
    moi_ma.insert(0, nay);
    let goc = (cm.0.nguon, cm.0.cot_ma, ban_mau);
    Ok(Ok(Tim { form, ban, ten_form, nguoi, ch: ch.0, ma, ten, moi_ma, goc }))
}

/// Mở form. Không chờ đọc nguồn: Google Sheet hay bảng lớn mất vài giây, ô nào chưa có sẵn thì `cho`, trang gọi `du_lieu` sau.
pub async fn mo(pool: &PgPool, me: Option<&AuthUser>, mau: &str, ma: &str, form: &str) -> Result<MoForm, sqlx::Error> {
    let t = match tim(pool, me, mau, ma, form).await? {
        Ok(t) => t,
        Err((loi, can_dang_nhap)) => return Ok(MoForm { loi, can_dang_nhap, ..Default::default() }),
    };
    let o = lay_o(pool, &t, false).await;
    Ok(MoForm { form: t.form.to_string(), ten_form: t.ten_form, ma: t.ma, ten: t.ten, o, lan: ma_moi().to_string(), ..Default::default() })
}

/// Các ô Hiện dữ liệu, Bảng lịch sử của form, đọc nguồn nếu chưa có sẵn.
pub async fn du_lieu(pool: &PgPool, me: Option<&AuthUser>, mau: &str, ma: &str, form: &str) -> Result<Vec<OMo>, sqlx::Error> {
    let Ok(t) = tim(pool, me, mau, ma, form).await? else { return Ok(Vec::new()) };
    let mut o = lay_o(pool, &t, true).await;
    o.retain(|o| !o.o.loai.la_nhap());
    Ok(o)
}

async fn lay_o(pool: &PgPool, t: &Tim, doc: bool) -> Vec<OMo> {
    let c = CanDoc { form: t.form, ban: t.ban, ban_mau: t.goc.2, nguoi: t.nguoi, goc: (&t.goc.0, &t.goc.1), doc };
    let mut o = cac_o(pool, &c, &t.ch, &t.moi_ma).await;
    // Tên cột, nguồn là cài đặt nội bộ: không gửi ra ngoài thứ trang quét không dùng
    for x in &mut o {
        (x.o.nguon, x.o.cot, x.o.cot_ngay) = Default::default();
    }
    o
}

static LUOT_IP: LazyLock<Mutex<HashMap<String, (Instant, u32)>>> = LazyLock::new(Default::default);

fn qua_luot(ip: &str) -> bool {
    if ip == "unknown" {
        return false;
    }
    let mut b = LUOT_IP.lock().unwrap_or_else(|e| e.into_inner());
    b.retain(|_, (l, _)| l.elapsed() < KHOANG_IP);
    let d = b.entry(ip.to_string()).or_insert((Instant::now(), 0));
    d.1 += 1;
    d.1 > LAN_MOI_IP
}

pub struct Gui<'a> {
    pub mau: &'a str,
    pub ma: &'a str,
    pub form: &'a str,
    pub lan: &'a str,
    pub gia_tri: &'a BTreeMap<String, String>,
    pub ip: &'a str,
}

pub async fn gui(pool: &PgPool, me: Option<&AuthUser>, g: &Gui<'_>) -> Result<KetGui, sqlx::Error> {
    let loi = |m: &str| Ok(KetGui { message: m.into(), ..Default::default() });
    let Ok(lan) = Uuid::parse_str(g.lan) else { return loi("Yêu cầu không hợp lệ. Hãy quét lại mã.") };
    let t = match tim(pool, me, g.mau, g.ma, g.form).await? {
        Ok(t) => t,
        Err((m, _)) => return loi(&m),
    };
    let gt = match kiem_gui(&t.ch.o, g.gia_tri) {
        Ok(gt) if gt.is_empty() => return loi("Chưa điền ô nào."),
        Ok(gt) => gt,
        Err(loi_o) => return Ok(KetGui { message: "Còn ô chưa đúng.".into(), loi_o, ..Default::default() }),
    };
    // Bấm Gửi hai lần, hoặc gửi lại sau khi mất mạng: lần trước đã ghi thì báo đã gửi
    let da = "SELECT to_char(luc AT TIME ZONE 'Asia/Ho_Chi_Minh', 'HH24:MI') FROM qr_form_gui WHERE id = $1 AND form_id = $2 AND nguoi_id IS NOT DISTINCT FROM $3";
    let id = me.map(|m| m.id);
    if let Some(luc) = sqlx::query_scalar(da).bind(lan).bind(t.form).bind(id).fetch_optional(pool).await? {
        return Ok(KetGui { ok: true, luc, ..Default::default() });
    }
    if me.is_none() {
        if qua_luot(g.ip) {
            return loi("Gửi quá nhiều lần. Thử lại sau 10 phút, hoặc đăng nhập để gửi.");
        }
        let n: i64 = sqlx::query_scalar("SELECT count(*) FROM qr_form_gui WHERE form_id = $1 AND nguoi_id IS NULL AND luc > now() - interval '24 hours'").bind(t.form).fetch_one(pool).await?;
        if n >= LAN_MOI_FORM {
            tracing::warn!("form mã QR {}: đủ {LAN_MOI_FORM} lần gửi không đăng nhập trong 24 giờ", t.form);
            return loi("Form này đã nhận đủ số lần gửi trong ngày. Hãy đăng nhập để gửi.");
        }
    }
    let luc: Option<String> = sqlx::query_scalar("INSERT INTO qr_form_gui (id, form_id, ban, ma, ten, gia_tri, nguoi_id, nguoi, ghi) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9) ON CONFLICT (id) DO NOTHING RETURNING to_char(luc AT TIME ZONE 'Asia/Ho_Chi_Minh', 'HH24:MI')")
        .bind(lan)
        .bind(t.form)
        .bind(t.ban)
        .bind(&t.ma)
        .bind(&t.ten)
        .bind(Json(&gt))
        .bind(id)
        .bind(me.map_or(KHONG_DANG_NHAP, |m| m.username.as_str()))
        .bind(if t.ch.luu.noi == Noi::App { "" } else { "cho" })
        .fetch_optional(pool)
        .await?;
    // Hai yêu cầu của cùng một lần gửi tới cùng lúc
    let luc = match luc {
        Some(l) => Some(l),
        None => sqlx::query_scalar(da).bind(lan).bind(t.form).bind(id).fetch_optional(pool).await?,
    };
    match luc {
        Some(luc) => Ok(KetGui { ok: true, luc, cho_ghi: t.ch.luu.noi != Noi::App, ..Default::default() }),
        None => loi("Chưa gửi được. Hãy quét lại mã."),
    }
}

async fn nguoi(headers: &HeaderMap) -> Option<AuthUser> {
    let t = auth_http::session_token(headers)?;
    session::lookup(pool(), &t).await.ok().flatten().filter(|u| !u.must_change_password)
}

fn tra(status: StatusCode, message: &str) -> Response {
    (status, TraJson(json!({ "ok": status == StatusCode::OK, "message": message }))).into_response()
}

#[derive(Deserialize)]
pub struct AnhQuery {
    gui: String,
    o: String,
    stt: i32,
}

/// Lưu một ảnh của lần gửi vừa xong. Chỉ nhận đủ số ảnh đã khai lúc gửi, trong 1 giờ, từ đúng người gửi.
pub async fn luu_anh(pool: &PgPool, me: Option<Uuid>, gui: Uuid, o: &str, stt: i32, d: &[u8]) -> Result<bool, sqlx::Error> {
    let so: Option<Option<String>> = sqlx::query_scalar(
        "SELECT g.gia_tri->>$2 FROM qr_form_gui g JOIN qr_form_ban b ON b.form_id = g.form_id AND b.ban = g.ban \
         WHERE g.id = $1 AND g.luc > now() - interval '1 hour' AND g.nguoi_id IS NOT DISTINCT FROM $3 \
           AND EXISTS (SELECT 1 FROM jsonb_array_elements(b.cau_hinh->'o') o WHERE o->>'ma' = $2 AND o->>'loai' = 'anh')",
    )
    .bind(gui)
    .bind(o)
    .bind(me)
    .fetch_optional(pool)
    .await?;
    let so: i32 = so.flatten().and_then(|s| s.parse().ok()).unwrap_or(0);
    if stt < 0 || stt >= so.min(ANH_TOI_DA as i32) {
        return Ok(false);
    }
    sqlx::query("INSERT INTO qr_form_anh (gui_id, o, stt, du_lieu) VALUES ($1, $2, $3, $4) ON CONFLICT (gui_id, o, stt) DO NOTHING").bind(gui).bind(o).bind(stt).bind(d).execute(pool).await?;
    Ok(true)
}

/// `POST /quet/anh?gui=&o=&stt=`: thân là ảnh JPEG đã nén ở trình duyệt. Không cần đăng nhập, vì form có thể mở cho người ngoài.
pub async fn anh_len(Query(q): Query<AnhQuery>, headers: HeaderMap, than: Bytes) -> Response {
    let Ok(gui) = Uuid::parse_str(&q.gui) else { return tra(StatusCode::BAD_REQUEST, "Yêu cầu không hợp lệ.") };
    if than.len() > ANH_NANG {
        return tra(StatusCode::PAYLOAD_TOO_LARGE, "Ảnh quá lớn.");
    }
    if !than.starts_with(&[0xFF, 0xD8, 0xFF]) {
        return tra(StatusCode::UNSUPPORTED_MEDIA_TYPE, "Ảnh không đúng định dạng.");
    }
    let me = nguoi(&headers).await.map(|m| m.id);
    match luu_anh(pool(), me, gui, &q.o, q.stt, &than).await {
        Ok(true) => tra(StatusCode::OK, "Đã lưu ảnh."),
        Ok(false) => tra(StatusCode::NOT_FOUND, "Không nhận được ảnh này nữa."),
        Err(e) => {
            tracing::error!("form mã QR, lưu ảnh: {e}");
            tra(StatusCode::INTERNAL_SERVER_ERROR, "Không lưu được ảnh, vui lòng thử lại.")
        }
    }
}

/// `GET /tool/ma-qr/anh-form/{id}`. Quyền `tool.qr` do lớp `guard` kiểm.
pub async fn anh_xem(Path(id): Path<String>, headers: HeaderMap) -> Response {
    if nguoi(&headers).await.is_none() {
        return text_error(StatusCode::UNAUTHORIZED, "Bạn cần đăng nhập.");
    }
    let Ok(id) = Uuid::parse_str(&id) else { return text_error(StatusCode::NOT_FOUND, "Không tìm thấy ảnh.") };
    match sqlx::query_scalar::<_, Vec<u8>>("SELECT du_lieu FROM qr_form_anh WHERE id = $1").bind(id).fetch_optional(pool()).await {
        Ok(Some(d)) => ([(header::CONTENT_TYPE, "image/jpeg")], d).into_response(),
        Ok(None) => text_error(StatusCode::NOT_FOUND, "Không tìm thấy ảnh."),
        Err(e) => {
            tracing::error!("form mã QR, xem ảnh: {e}");
            text_error(StatusCode::INTERNAL_SERVER_ERROR, "Không đọc được dữ liệu. Thử lại sau.")
        }
    }
}

fn loc(q: &mut QueryBuilder<Postgres>, form: Uuid, l: &LocGui) {
    q.push(" WHERE g.form_id = ").push_bind(form);
    for (v, dau) in [(&l.tu, ">="), (&l.den, "<=")] {
        if let Ok(n) = NaiveDate::parse_from_str(v, "%Y-%m-%d") {
            q.push(format!(" AND (g.luc AT TIME ZONE 'Asia/Ho_Chi_Minh')::date {dau} ")).push_bind(n);
        }
    }
    for tu in l.tim.split_whitespace().take(8) {
        q.push(" AND strpos(lower(g.ma || ' ' || g.ten || ' ' || g.nguoi), lower(").push_bind(tu.to_string()).push(")) > 0");
    }
}

/// Dữ liệu đã gửi. Cột theo bản hiện tại, thêm các ô đã bỏ nếu còn dữ liệu.
pub async fn da_gui(pool: &PgPool, l: &LocGui, moi_trang: i64) -> Result<Option<TrangGui>, sqlx::Error> {
    let Ok(id) = Uuid::parse_str(&l.form) else { return Ok(None) };
    let Some((form, mau)) = dong(pool, id).await? else { return Ok(None) };
    let ban: Vec<Json<CauHinhForm>> = sqlx::query_scalar("SELECT cau_hinh FROM qr_form_ban WHERE form_id = $1 ORDER BY ban DESC").bind(id).fetch_all(pool).await?;
    let con: Vec<String> = sqlx::query_scalar("SELECT DISTINCT jsonb_object_keys(gia_tri) FROM qr_form_gui WHERE form_id = $1").bind(id).fetch_all(pool).await?;
    let mut o: Vec<(O, bool)> = Vec::new();
    for (i, b) in ban.into_iter().enumerate() {
        for x in b.0.o.into_iter().filter(|x| x.loai.la_nhap()) {
            if !o.iter().any(|(y, _)| y.ma == x.ma) && (i == 0 || con.contains(&x.ma)) {
                o.push((x, i == 0));
            }
        }
    }
    let mut q = QueryBuilder::new("SELECT count(*) FROM qr_form_gui g");
    loc(&mut q, id, l);
    let tong: i64 = q.build_query_scalar().fetch_one(pool).await?;
    let mut q = QueryBuilder::new("SELECT g.id, to_char(g.luc AT TIME ZONE 'Asia/Ho_Chi_Minh', 'DD/MM/YYYY HH24:MI'), g.nguoi, g.ma, g.ten, g.gia_tri FROM qr_form_gui g");
    loc(&mut q, id, l);
    q.push(" ORDER BY g.luc DESC, g.id LIMIT ").push_bind(moi_trang).push(" OFFSET ").push_bind((l.trang.max(1) - 1).saturating_mul(moi_trang));
    let r: Vec<(Uuid, String, String, String, String, Json<BTreeMap<String, String>>)> = q.build_query_as().fetch_all(pool).await?;
    let cac: Vec<Uuid> = r.iter().map(|r| r.0).collect();
    let anh: Vec<(Uuid, String, Uuid)> = sqlx::query_as("SELECT gui_id, o, id FROM qr_form_anh WHERE gui_id = ANY($1) ORDER BY stt").bind(&cac).fetch_all(pool).await?;
    let mut theo: HashMap<(Uuid, String), Vec<String>> = HashMap::new();
    for (g, o, a) in anh {
        theo.entry((g, o)).or_default().push(a.to_string());
    }
    let dong = r
        .into_iter()
        .map(|(g, luc, nguoi, ma, ten, gt)| {
            let mut anh = Vec::new();
            let gia_tri = o.iter().enumerate().map(|(i, (x, _))| {
                let v = gt.get(&x.ma).map(String::as_str).unwrap_or_default();
                if x.loai == LoaiO::Anh && !v.is_empty() {
                    let co = theo.remove(&(g, x.ma.clone())).unwrap_or_default();
                    // Đóng trang khi ảnh chưa gửi xong: nói rõ nhận được mấy ảnh
                    let chu = if co.len().to_string() == v { hien_gia_tri(x.loai, v) } else { format!("nhận {}/{v} ảnh", co.len()) };
                    anh.push((i, co));
                    return chu;
                }
                hien_gia_tri(x.loai, v)
            });
            let gia_tri = gia_tri.collect();
            DongGui { luc, nguoi, ma, ten, gia_tri, anh }
        })
        .collect();
    let cot = o.into_iter().map(|(x, nay)| if nay { x.ten } else { format!("{} (ô đã bỏ)", x.ten) }).collect();
    Ok(Some(TrangGui { form, mau, cot, dong, tong }))
}

/// Trang bảng dữ liệu đã gửi.
pub async fn trang(pool: &PgPool, l: &LocGui) -> Result<Option<TrangGui>, sqlx::Error> {
    da_gui(pool, l, MOI_TRANG as i64).await
}

#[derive(Deserialize)]
pub struct XuatQuery {
    form: String,
    #[serde(default)]
    tim: String,
    #[serde(default)]
    tu: String,
    #[serde(default)]
    den: String,
    format: String,
}

/// `GET /tool/ma-qr/du-lieu/xuat`: Excel hoặc CSV theo bộ lọc. Quyền `tool.qr` do lớp `guard` kiểm.
pub async fn xuat(Query(q): Query<XuatQuery>, headers: HeaderMap) -> Response {
    let Some(me) = nguoi(&headers).await else { return text_error(StatusCode::UNAUTHORIZED, "Bạn cần đăng nhập để tải dữ liệu.") };
    let xlsx = match q.format.as_str() {
        "xlsx" => true,
        "csv" => false,
        _ => return text_error(StatusCode::BAD_REQUEST, "Định dạng không hợp lệ (chọn csv hoặc xlsx)."),
    };
    let l = LocGui { form: q.form, tim: q.tim.clone(), tu: q.tu, den: q.den, trang: 1 };
    let t = match da_gui(pool(), &l, MAX_ROWS as i64 + 1).await {
        Ok(Some(t)) => t,
        Ok(None) => return text_error(StatusCode::NOT_FOUND, "Không tìm thấy form này."),
        Err(e) => return export::error_response(e.into()),
    };
    if t.dong.len() > MAX_ROWS as usize {
        return export::error_response(crate::server::export::data::ExportError::TooMany);
    }
    let dau = ["Thời gian gửi", "Người gửi", "Mã", "Tên"].map(String::from).into_iter().chain(t.cot).collect();
    let dong = t.dong.into_iter().map(|d| [d.luc, d.nguoi, d.ma, d.ten].into_iter().chain(d.gia_tri).collect()).collect();
    let bang = crate::server::chuyen_doi::xuat::bang("Dữ liệu", dau, dong);
    let log = crate::api::export::ExportParams { search: format!("Form QR {} {}", t.form.ten, q.tim).trim().to_string(), ..Default::default() };
    export::send(pool(), me.id, &me.username, DATASET_TOOL, "du-lieu-form-qr", bang, xlsx, &log).await
}
