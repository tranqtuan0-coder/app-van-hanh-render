//! Ghi dữ liệu đã gửi của form ra Google Sheet hoặc bảng tự tạo (người dùng chốt 1b và 2, 24/12/2026).
//! Chỉ thêm dòng ở cuối; không thêm cột, không tạo trang tính, không sửa dòng cũ. Bản trong app luôn giữ, nên ghi lỗi
//! thì dòng vẫn còn: tự thử lại, thưa dần tới 1 giờ một lần, và có nút Thử lại.
//!
//! Google trả lỗi hoặc mất mạng giữa chừng thì chưa chắc đã ghi hay chưa. Trước khi gửi, dòng được đánh dấu `thu`;
//! lần sau tìm dòng đó trên Sheet trước, có rồi thì không ghi thêm lần nữa.

use std::collections::BTreeMap;
use std::time::Duration;

use chrono::NaiveDateTime;
use serde_json::{json, Value};
use sqlx::types::{Json, Uuid};
use sqlx::PgPool;

use crate::server::chuyen_doi::chu::so;
use crate::server::chuyen_doi::cot::dong_tieu_de;
use crate::server::chuyen_doi::ghi::{cau_loi, mo_sheet};
use crate::server::chuyen_doi::nguon::{ma_moi, CotBang, DONG_TOI_DA, KHOA};
use crate::server::du_lieu_chung::doc_sheet;
use crate::server::ghi_sheet::google::{Bang, NoiDung};
use crate::server::ghi_sheet::logic::{cach_dien, lenh_chep_cong_thuc, lenh_o, lenh_them_dong, lenh_xoa_dong, CachDien, O as OSheet};
use crate::server::sheet_sync::parse::parse_date;
use crate::server::sheets;
use crate::server::sync_schedule;
use crate::tool::kieu::KetQua;
use crate::tool::kieu_form::*;
use crate::tool::kieu_qr::{CotNguon, KiemNguon, NguonQr};

/// Số dòng mỗi lượt gửi Google.
const MOI_LUOT: i64 = 200;
/// Chờ Google tối đa cho một lượt; phải ngắn hơn `GIU`.
const CHO: Duration = Duration::from_secs(90);
const GIU: &str = "3 minutes";
const DAU: usize = 20;

/// Một lần gửi sẽ thành một dòng: cột → nội dung.
struct Dong {
    id: Uuid,
    /// Đã gửi đi một lần nhưng chưa biết kết quả
    thu: bool,
    o: BTreeMap<String, OSheet>,
}

fn chu(o: &OSheet) -> String {
    match o {
        OSheet::Chu(s) => s.clone(),
        OSheet::So(n) => n.to_string().replace('.', ","),
        OSheet::Ngay(d) => d.format("%d/%m/%Y").to_string(),
        OSheet::Luc(t) => t.format("%d/%m/%Y %H:%M:%S").to_string(),
    }
}

fn gon(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Hàng tiêu đề: dòng đầu tiên có đủ các cột đã ghép; không có thì dòng nhiều chữ nhất trong các dòng đầu.
fn hang_tieu_de(chu: &[Vec<String>], can: &[&str]) -> usize {
    let du = |r: &&Vec<String>| !can.is_empty() && can.iter().all(|c| r.iter().any(|x| gon(x) == *c));
    chu.iter().take(DAU).position(|r| du(&r)).unwrap_or_else(|| dong_tieu_de(&chu[..chu.len().min(DAU)].to_vec()))
}

/// Các cột đang có của nơi lưu, để ghép và để kiểm. Trang tính chỉ có hàng tiêu đề vẫn nhận.
pub async fn doc_noi(pool: &PgPool, noi: Noi, n: &NguonQr, can: &[&str]) -> Result<KiemNguon, sqlx::Error> {
    let loi = |m: String| Ok(KiemNguon { message: m, ..Default::default() });
    let cot = |c: Vec<String>| c.into_iter().filter(|c| !c.is_empty()).map(|ten| CotNguon { ten, ..Default::default() }).collect::<Vec<_>>();
    match noi {
        Noi::App => loi("Chưa chọn nơi lưu.".into()),
        Noi::Bang => {
            let id = n.bang.strip_prefix("bang:").and_then(|s| Uuid::parse_str(s).ok());
            let r: Option<(String, Json<Vec<CotBang>>, bool, i64)> = sqlx::query_as("SELECT ten, cot, cho_ghi, (SELECT count(*) FROM cd_bang_dong d WHERE d.bang_id = b.id) FROM cd_bang b WHERE id = $1").bind(id).fetch_optional(pool).await?;
            match r {
                None => loi("Chưa chọn bảng.".into()),
                Some((ten, _, false, _)) => loi(format!("Admin chưa cho phép ghi vào bảng “{ten}”.")),
                Some((ten, c, true, so)) => Ok(KiemNguon { ok: true, ten, so_dong: so as usize, cot: cot(c.0.into_iter().map(|c| gon(&c.ten)).collect()), ..Default::default() }),
            }
        }
        Noi::Sheet => {
            let (dc, ten) = match tim_tab(n).await {
                Ok(Ok(x)) => x,
                Ok(Err(tab)) => return Ok(KiemNguon { tab, ..Default::default() }),
                Err(e) => return loi(e),
            };
            let nd = match mo_sheet(&dc).await {
                Ok(b) => b.doc().await.map_err(|e| cau_loi(&e, dc["sheet"].as_str().unwrap_or_default(), dc["tab"].as_str().unwrap_or_default())),
                Err(e) => Err(e),
            };
            let nd = match nd {
                Ok(nd) => nd,
                Err(e) => return loi(e),
            };
            let td = hang_tieu_de(&nd.chu, can);
            let c = cot(nd.chu.get(td).map(|r| r.iter().map(|c| gon(c)).collect()).unwrap_or_default());
            if c.is_empty() {
                return loi("Trang tính này chưa có hàng tiêu đề. Ghi tên các cột ở dòng 1 rồi kiểm tra lại.".into());
            }
            Ok(KiemNguon { ok: true, ten, so_dong: nd.chu.len().saturating_sub(td + 1), cot: c, ..Default::default() })
        }
    }
}

/// (địa chỉ, tên "file › trang tính"), hoặc các trang tính để chọn.
async fn tim_tab(n: &NguonQr) -> Result<Result<(Value, String), Vec<String>>, String> {
    let id = sheets::parse_sheet_input(&n.link)?;
    let cau = |e| doc_sheet::cau_loi(&e, &id, &n.tab);
    let tabs = sheets::tabs(KHOA, &id).await.map_err(cau)?;
    let tab = match (tabs.iter().find(|t| t.0 == n.tab), &tabs[..]) {
        (Some(t), _) => t.0.clone(),
        (None, [mot]) if n.tab.is_empty() => mot.0.clone(),
        (None, _) if !n.tab.is_empty() => return Err(format!("Không còn trang tính “{}” trong file.", n.tab)),
        _ => return Ok(Err(tabs.into_iter().map(|t| t.0).collect())),
    };
    let file: String = sheets::ten_file(KHOA, &id).await.map_err(cau)?.chars().take(80).collect();
    Ok(Ok((json!({ "sheet": id, "tab": tab }), format!("{file} › {tab}"))))
}

/// Kiểm nơi lưu ngoài app trước khi lưu form: đọc được, đủ cột, ghi được. Điền luôn tên và trang tính.
pub async fn kiem(pool: &PgPool, ch: &mut CauHinhForm) -> Result<Result<String, String>, sqlx::Error> {
    let can: Vec<String> = ch.luu.ghep.values().flatten().cloned().collect();
    let can: Vec<&str> = can.iter().map(String::as_str).collect();
    if !TAN_SUAT.iter().any(|t| t.0 == ch.luu.phut) {
        return Ok(Err("Chưa chọn tần suất ghi.".into()));
    }
    let k = doc_noi(pool, ch.luu.noi, &ch.luu.nguon, &can).await?;
    if !k.tab.is_empty() {
        return Ok(Err("Chưa chọn trang tính.".into()));
    }
    if !k.ok {
        return Ok(Err(k.message));
    }
    let cot: Vec<String> = k.cot.into_iter().map(|c| c.ten).collect();
    let loi = ch.loi_ghep(&cot);
    if !loi.is_empty() {
        return Ok(Err(loi.join(" ")));
    }
    ch.luu.nguon.ten = k.ten.clone();
    if ch.luu.noi == Noi::Bang {
        return Ok(Ok(format!("{}, đủ cột, được phép ghi", k.ten)));
    }
    let (dc, _) = match tim_tab(&ch.luu.nguon).await {
        Ok(Ok(x)) => x,
        Ok(Err(_)) => return Ok(Err("Chưa chọn trang tính.".into())),
        Err(e) => return Ok(Err(e)),
    };
    ch.luu.nguon.tab = dc["tab"].as_str().unwrap_or_default().into();
    let thu = async { ghi_thu(&mo_sheet(&dc).await?, &dc, &can).await };
    Ok(thu.await.map(|()| format!("{}, đủ cột. Ghi thử: thêm 1 dòng trống rồi xóa", k.ten)))
}

/// Thử quyền ghi: thêm một dòng trống ở cuối rồi xóa đúng dòng đó, trong cùng một lô.
async fn ghi_thu(b: &impl Bang, dc: &Value, can: &[&str]) -> Result<(), String> {
    let cau = |e| cau_loi(&e, dc["sheet"].as_str().unwrap_or_default(), dc["tab"].as_str().unwrap_or_default());
    let nd = b.doc().await.map_err(cau)?;
    vi_tri(&nd, can)?;
    let (gid, so_dong) = b.tab().await.map_err(cau)?.ok_or("Trang tính này không còn trong file.")?;
    b.gui(vec![lenh_them_dong(gid, so_dong, so_dong, false), lenh_xoa_dong(gid, so_dong)]).await.map_err(cau)
}

struct ViTri {
    /// Dòng trống đầu tiên sau nội dung
    cuoi: usize,
    /// Cột đã ghép → vị trí
    cot: BTreeMap<String, usize>,
    /// Cột người dùng để công thức từng dòng: chép công thức xuống
    chep: Vec<usize>,
    tieu_de: usize,
}

fn vi_tri(nd: &NoiDung, can: &[&str]) -> Result<ViTri, String> {
    let td = hang_tieu_de(&nd.chu, can);
    let dau: Vec<String> = nd.chu.get(td).map(|r| r.iter().map(|c| gon(c)).collect()).unwrap_or_default();
    let mut cot = BTreeMap::new();
    for c in can {
        let i: Vec<usize> = (0..dau.len()).filter(|i| dau[*i] == *c).collect();
        match i[..] {
            [i] => cot.insert(c.to_string(), i),
            [] => return Err(format!("Trang tính không còn cột “{c}”. Sửa lại tên cột trên Sheet, hoặc sửa phần Nơi lưu của form.")),
            _ => return Err(format!("Trang tính có {} cột cùng tên “{c}”.", i.len())),
        };
    }
    let rong = nd.chu.iter().map(Vec::len).max().unwrap_or(0);
    let ct = |tu: usize, den: usize, c: usize| (tu..den).map(|d| nd.cong_thuc.get(d).and_then(|r| r.get(c)).map_or("", |s| s.trim())).collect::<Vec<_>>();
    // Cột công thức tự tràn và ô tick trống (FALSE) kéo sẵn xuống dưới không tính là dòng đã có nội dung
    let tran: Vec<bool> = (0..rong).map(|c| cach_dien(&ct(td, nd.chu.len(), c)) == CachDien::BoTrong).collect();
    let co = |r: &Vec<String>| r.iter().enumerate().any(|(c, v)| !tran[c] && !v.trim().is_empty() && v.trim() != "FALSE");
    let cuoi = nd.chu.iter().rposition(co).map_or(td + 1, |i| (i + 1).max(td + 1));
    let mut chep = Vec::new();
    for c in 0..rong {
        let ten = cot.iter().find(|x| *x.1 == c).map(|x| x.0);
        match (if tran[c] { CachDien::BoTrong } else { cach_dien(&ct(td, cuoi, c)) }, ten) {
            (CachDien::GiaTri, _) | (CachDien::BoTrong, None) => {}
            (CachDien::ChepCongThuc, None) if cuoi > td + 1 => chep.push(c),
            (_, None) => {}
            (_, Some(t)) => return Err(format!("Cột “{t}” đang có công thức, app không ghi đè. Ghép ô vào cột khác.")),
        }
    }
    Ok(ViTri { cuoi, cot, chep, tieu_de: td })
}

/// Nội dung đang hiện trên Sheet có phải là thứ app đã ghi không (Sheet hiện số, ngày theo định dạng của ô).
fn giong(nay: &str, goc: Option<f64>, o: &OSheet) -> bool {
    let nay = nay.trim();
    match o {
        OSheet::Chu(s) => nay == s.trim(),
        OSheet::So(n) => goc.is_some_and(|g| (g - n).abs() < 1e-9) || so(nay).is_some() && so(nay) == so(&chu(o)),
        OSheet::Ngay(d) => parse_date(nay) == Some(*d),
        OSheet::Luc(t) => goc.is_some_and(|g| (g - crate::server::ghi_sheet::logic::so_ngay(t)).abs() < 5e-6) || nay == chu(o),
    }
}

/// Các dòng `thu` đã nằm trên Sheet từ lần gửi trước. Dòng có ghi thời gian gửi thì tìm cả trang, không thì chỉ tìm
/// từ `tu` trở xuống. Mỗi dòng trên Sheet chỉ nhận một lần gửi.
fn da_co(nd: &NoiDung, v: &ViTri, dong: &[Dong], tu: usize) -> Vec<Uuid> {
    let mut dung = vec![false; nd.chu.len()];
    let mut ra = Vec::new();
    for d in dong.iter().filter(|d| d.thu) {
        let co_luc = d.o.values().any(|o| matches!(o, OSheet::Luc(_)));
        let dau = if co_luc { v.tieu_de + 1 } else { tu.max(v.tieu_de + 1) };
        let khop = |i: &usize| {
            !dung[*i]
                && d.o.iter().all(|(c, o)| {
                    let j = v.cot[c];
                    giong(nd.chu[*i].get(j).map_or("", String::as_str), nd.so.get(*i).and_then(|r| r.get(j)).copied().flatten(), o)
                })
        };
        if let Some(i) = (dau..nd.chu.len()).find(khop) {
            dung[i] = true;
            ra.push(d.id);
        }
    }
    ra
}

fn lenh(gid: i64, so_dong: usize, v: &ViTri, dong: &[&Dong]) -> Vec<Value> {
    let mut ra = Vec::new();
    for (k, d) in dong.iter().enumerate() {
        let i = v.cuoi + k;
        ra.push(lenh_them_dong(gid, i, so_dong + k, i > v.tieu_de + 1));
        ra.extend(v.chep.iter().map(|c| lenh_chep_cong_thuc(gid, v.cuoi - 1, i, *c)));
        ra.extend(d.o.iter().map(|(c, o)| lenh_o(gid, i, v.cot[c], o)));
    }
    ra
}

async fn dat(pool: &PgPool, id: &[Uuid], ghi: &str) -> Result<(), sqlx::Error> {
    sqlx::query("UPDATE qr_form_gui SET ghi = $2 WHERE id = ANY($1)").bind(id).bind(ghi).execute(pool).await.map(|_| ())
}

enum Hong {
    Cau(String),
    Db(sqlx::Error),
}

impl From<sqlx::Error> for Hong {
    fn from(e: sqlx::Error) -> Self {
        Hong::Db(e)
    }
}

impl From<String> for Hong {
    fn from(e: String) -> Self {
        Hong::Cau(e)
    }
}

/// Thêm các dòng vào cuối trang tính trong MỘT lô: Google làm hết hoặc không làm gì.
async fn ra_sheet(pool: &PgPool, form: Uuid, b: &impl Bang, dc: &Value, dong: &[Dong], can: &[&str]) -> Result<(), Hong> {
    let cau = |e| cau_loi(&e, dc["sheet"].as_str().unwrap_or_default(), dc["tab"].as_str().unwrap_or_default());
    let nd = b.doc().await.map_err(cau)?;
    let v = vi_tri(&nd, can)?;
    let truoc: i32 = sqlx::query_scalar("SELECT dong_truoc FROM qr_form_ghi WHERE form_id = $1").bind(form).fetch_one(pool).await?;
    let co = da_co(&nd, &v, dong, truoc.max(0) as usize);
    dat(pool, &co, "xong").await?;
    let con: Vec<&Dong> = dong.iter().filter(|d| !co.contains(&d.id)).collect();
    if con.is_empty() {
        return Ok(());
    }
    let (gid, so_dong) = b.tab().await.map_err(cau)?.ok_or_else(|| "Trang tính này không còn trong file.".to_string())?;
    let id: Vec<Uuid> = con.iter().map(|d| d.id).collect();
    let mut tx = pool.begin().await?;
    sqlx::query("UPDATE qr_form_ghi SET dong_truoc = $2 WHERE form_id = $1").bind(form).bind(v.cuoi as i32).execute(&mut *tx).await?;
    sqlx::query("UPDATE qr_form_gui SET ghi = 'thu' WHERE id = ANY($1)").bind(&id).execute(&mut *tx).await?;
    tx.commit().await?;
    b.gui(lenh(gid, so_dong, &v, &con)).await.map_err(cau)?;
    dat(pool, &id, "xong").await?;
    Ok(())
}

/// Bảng tự tạo: thêm dòng và đánh dấu đã ghi trong cùng một giao dịch.
async fn ra_bang(pool: &PgPool, ma: &str, dong: &[Dong], can: &[&str]) -> Result<(), Hong> {
    let id = ma.strip_prefix("bang:").and_then(|s| Uuid::parse_str(s).ok());
    let mut tx = pool.begin().await?;
    let r: Option<(Json<Vec<CotBang>>, bool)> = sqlx::query_as("SELECT cot, cho_ghi FROM cd_bang WHERE id = $1 FOR UPDATE").bind(id).fetch_optional(&mut *tx).await?;
    let Some((cot, cho_ghi)) = r else { return Err("Bảng này không còn trong app.".to_string().into()) };
    if !cho_ghi {
        return Err("Admin đã tắt “Cho phép ghi” của bảng này.".to_string().into());
    }
    let cot: Vec<String> = cot.0.iter().map(|c| gon(&c.ten)).collect();
    if let Some(c) = can.iter().find(|c| cot.iter().filter(|x| x == *c).count() != 1) {
        return Err(format!("Bảng không còn cột “{c}”.").into());
    }
    let (so, lon): (i64, i32) = sqlx::query_as("SELECT count(*), coalesce(max(stt), 0) FROM cd_bang_dong WHERE bang_id = $1").bind(id).fetch_one(&mut *tx).await?;
    // Trừ hàng tiêu đề: bảng quá số này thì các tool không đọc được nữa
    if so as usize + dong.len() > DONG_TOI_DA - 1 {
        return Err(format!("Bảng đã gần đủ {DONG_TOI_DA} dòng, không thêm được nữa. Chọn bảng khác ở phần Nơi lưu của form.").into());
    }
    let o: Vec<Json<Vec<String>>> = dong.iter().map(|d| Json(cot.iter().map(|c| d.o.get(c).map(chu).unwrap_or_default()).collect())).collect();
    sqlx::query("INSERT INTO cd_bang_dong (bang_id, stt, o) SELECT $1, $2 + n::int, o FROM unnest($3::jsonb[]) WITH ORDINALITY x(o, n)").bind(id).bind(lon).bind(o).execute(&mut *tx).await?;
    sqlx::query("UPDATE qr_form_gui SET ghi = 'xong' WHERE id = ANY($1)").bind(dong.iter().map(|d| d.id).collect::<Vec<_>>()).execute(&mut *tx).await?;
    tx.commit().await?;
    Ok(())
}

type HangGui = (Uuid, bool, NaiveDateTime, String, String, String, Json<BTreeMap<String, String>>);

/// Các dòng đang giữ, lâu nhất trước, đã đổi sang cột của nơi lưu theo cách ghép hiện tại.
async fn cac_dong(pool: &PgPool, form: Uuid, ch: &CauHinhForm) -> Result<Vec<Dong>, sqlx::Error> {
    let r: Vec<HangGui> = sqlx::query_as(
        "SELECT id, ghi = 'thu', date_trunc('second', luc AT TIME ZONE 'Asia/Ho_Chi_Minh'), nguoi, ma, ten, gia_tri FROM qr_form_gui WHERE form_id = $1 AND ghi IN ('cho', 'thu') ORDER BY luc, id LIMIT $2",
    )
    .bind(form)
    .bind(MOI_LUOT)
    .fetch_all(pool)
    .await?;
    let doi = |(id, thu, luc, nguoi, ma, ten, gt): HangGui| {
        let lay = |k: &str| match k {
            "luc" => Some(OSheet::Luc(luc)),
            "nguoi" => Some(OSheet::Chu(nguoi.clone())),
            "ma" => Some(OSheet::Chu(ma.clone())),
            "ten" => Some(OSheet::Chu(ten.clone())),
            k => {
                let o = ch.o.iter().find(|o| o.ma == k)?;
                let v = gt.get(k).filter(|v| !v.is_empty())?;
                Some(match o.loai {
                    LoaiO::So => doc_so(v).map_or_else(|| OSheet::Chu(v.clone()), OSheet::So),
                    LoaiO::Ngay => parse_date(&hien_gia_tri(o.loai, v)).map_or_else(|| OSheet::Chu(v.clone()), OSheet::Ngay),
                    l => OSheet::Chu(hien_gia_tri(l, v)),
                })
            }
        };
        let o = ch.luu.ghep.iter().filter_map(|(k, c)| Some((c.clone()?, lay(k)?))).filter(|x| !matches!(&x.1, OSheet::Chu(s) if s.is_empty())).collect();
        Dong { id, thu, o }
    };
    Ok(r.into_iter().map(doi).collect())
}

async fn mot_luot(pool: &PgPool, form: Uuid) -> Result<usize, Hong> {
    let Json(ch): Json<CauHinhForm> = sqlx::query_scalar("SELECT cau_hinh FROM qr_form WHERE id = $1").bind(form).fetch_one(pool).await?;
    // Đã đổi về "Trong app": bản trong app là đủ
    if ch.luu.noi == Noi::App {
        sqlx::query("UPDATE qr_form_gui SET ghi = '' WHERE form_id = $1 AND ghi IN ('cho', 'thu')").bind(form).execute(pool).await?;
        return Ok(0);
    }
    let dong = cac_dong(pool, form, &ch).await?;
    if dong.is_empty() {
        return Ok(0);
    }
    let muc: Vec<String> = ch.cac_muc_ghi().into_iter().map(|m| m.0).collect();
    let can: Vec<&str> = ch.luu.ghep.iter().filter(|g| muc.contains(g.0)).filter_map(|g| g.1.as_deref()).collect();
    if ch.luu.noi == Noi::Bang {
        ra_bang(pool, &ch.luu.nguon.bang, &dong, &can).await?;
    } else {
        let id = sheets::parse_sheet_input(&ch.luu.nguon.link)?;
        let dc = json!({ "sheet": id, "tab": ch.luu.nguon.tab });
        let viec = async { ra_sheet(pool, form, &mo_sheet(&dc).await?, &dc, &dong, &can).await };
        tokio::time::timeout(CHO, viec).await.unwrap_or_else(|_| Err("Google không trả lời. App sẽ tự thử lại.".to_string().into()))?;
    }
    Ok(dong.len())
}

/// Ghi hết các dòng đang giữ của một form. `None` = lượt khác đang ghi form này.
async fn ghi(pool: &PgPool, form: Uuid) -> Result<Option<Result<usize, String>>, sqlx::Error> {
    let sql = format!(
        "INSERT INTO qr_form_ghi (form_id, giu_toi) VALUES ($1, now() + interval '{GIU}') ON CONFLICT (form_id) DO UPDATE SET giu_toi = excluded.giu_toi WHERE coalesce(qr_form_ghi.giu_toi, '-infinity') < now()"
    );
    if sqlx::query(&sql).bind(form).execute(pool).await?.rows_affected() == 0 {
        return Ok(None);
    }
    let mut tong = 0;
    let kq = loop {
        match mot_luot(pool, form).await {
            Ok(n) => {
                tong += n;
                if n < MOI_LUOT as usize {
                    break Ok(tong);
                }
                sqlx::query(&format!("UPDATE qr_form_ghi SET giu_toi = now() + interval '{GIU}' WHERE form_id = $1")).bind(form).execute(pool).await?;
            }
            Err(Hong::Cau(m)) => break Err(m),
            Err(Hong::Db(e)) => {
                tracing::error!("form mã QR {form}, ghi ra nơi lưu: {e}");
                break Err("Lỗi database của app.".into());
            }
        }
    };
    match &kq {
        Ok(_) => sqlx::query("UPDATE qr_form_ghi SET giu_toi = NULL, loi = '', ma_loi = '', loi_luc = NULL, so_lan = 0, xong_luc = CASE WHEN $2 THEN now() ELSE xong_luc END WHERE form_id = $1").bind(form).bind(tong > 0).execute(pool).await?,
        Err(m) => {
            let ma: String = format!("QR-{}", &ma_moi().simple().to_string()[..8]).to_uppercase();
            tracing::error!("form mã QR {form}, chưa ghi được ra nơi lưu [{ma}]: {m}");
            sqlx::query("UPDATE qr_form_ghi SET giu_toi = NULL, loi = $2, ma_loi = $3, loi_luc = now(), so_lan = so_lan + 1 WHERE form_id = $1").bind(form).bind(m).bind(ma).execute(pool).await?
        }
    };
    Ok(Some(kq))
}

/// Còn bao nhiêu giây tới lượt ghi: dòng giữ lâu nhất cộng tần suất; đang lỗi thì chờ 1, 2, 4… tới 60 phút.
const TOI_HAN: &str = "SELECT g.form_id, extract(epoch FROM greatest( \
        min(g.luc) + make_interval(mins => CASE WHEN f.cau_hinh->'luu'->>'noi' = 'sheet' THEN coalesce((f.cau_hinh->'luu'->>'phut')::int, 0) ELSE 0 END), \
        x.loi_luc + make_interval(mins => least(power(2, least(x.so_lan - 1, 6))::int, 60)), x.giu_toi) - now())::float8 AS con \
    FROM qr_form_gui g JOIN qr_form f ON f.id = g.form_id LEFT JOIN qr_form_ghi x ON x.form_id = g.form_id \
    WHERE g.ghi IN ('cho', 'thu') GROUP BY g.form_id, f.cau_hinh, x.loi_luc, x.so_lan, x.giu_toi";

/// Bộ lập lịch gọi mỗi lượt: ghi các form đã tới hạn.
pub async fn tick(pool: &PgPool) {
    let r: Result<Vec<(Uuid, f64)>, _> = sqlx::query_as(TOI_HAN).fetch_all(pool).await;
    match r {
        Ok(ds) => {
            for (form, _) in ds.into_iter().filter(|d| d.1 <= 0.5) {
                if let Err(e) = ghi(pool, form).await {
                    tracing::error!("form mã QR {form}, ghi ra nơi lưu: {e}");
                }
            }
        }
        Err(e) => tracing::error!("form mã QR, đọc dòng chờ ghi: {e}"),
    }
}

pub async fn secs_until_next(pool: &PgPool) -> Option<f64> {
    let r: Vec<(Uuid, f64)> = sqlx::query_as(TOI_HAN).fetch_all(pool).await.unwrap_or_default();
    r.into_iter().map(|d| d.1).reduce(f64::min)
}

/// Sau một lần gửi: "Mọi lúc" thì ghi ngay, tần suất khác để bộ lập lịch. Người gửi không phải chờ.
pub fn sau_khi_gui(pool: &PgPool) {
    let pool = pool.clone();
    tokio::spawn(async move {
        tick(&pool).await;
        // Lỗi hoặc chưa tới hạn: để bộ lập lịch tính lại giờ chạy
        sync_schedule::wake();
    });
}

/// Nút Thử lại: ghi ngay, không đợi tới giờ.
pub async fn thu_lai(pool: &PgPool, id: &str) -> Result<KetQua, sqlx::Error> {
    let co: Option<Uuid> = sqlx::query_scalar("SELECT id FROM qr_form WHERE id::text = $1").bind(id).fetch_optional(pool).await?;
    let Some(form) = co else { return Ok(KetQua::loi("Không tìm thấy form này.")) };
    Ok(match ghi(pool, form).await? {
        None => KetQua::loi("Form này đang được ghi. Đợi một chút rồi tải lại trang."),
        Some(Ok(0)) => KetQua::xong("Không còn dòng nào chờ ghi.", ""),
        Some(Ok(n)) => KetQua::xong(format!("Đã ghi {n} dòng."), ""),
        Some(Err(m)) => KetQua::loi(m),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::server::sheets::SheetError;
    use std::sync::Mutex;

    pub struct Gia {
        pub chu: Mutex<Vec<Vec<String>>>,
        pub ct: Vec<Vec<String>>,
        /// Google làm xong nhưng câu trả lời bị mất
        pub mat_tra_loi: bool,
    }
    impl Bang for Gia {
        async fn doc(&self) -> Result<NoiDung, SheetError> {
            Ok(NoiDung { chu: self.chu.lock().unwrap().clone(), cong_thuc: self.ct.clone(), so: vec![] })
        }
        async fn tab(&self) -> Result<Option<(i64, usize)>, SheetError> {
            Ok(Some((1, self.chu.lock().unwrap().len())))
        }
        async fn gui(&self, lenh: Vec<Value>) -> Result<(), SheetError> {
            let mut c = self.chu.lock().unwrap();
            let rong = c[0].len();
            for l in lenh {
                if let Some(u) = l.get("updateCells") {
                    let (d, k) = (u["start"]["rowIndex"].as_u64().unwrap() as usize, u["start"]["columnIndex"].as_u64().unwrap() as usize);
                    let v = &u["rows"][0]["values"][0]["userEnteredValue"];
                    c[d][k] = v["stringValue"].as_str().map(String::from).unwrap_or_else(|| {
                        let n = v["numberValue"].as_f64().unwrap();
                        if n > 40_000.0 { "24/12/2026 08:30:05".into() } else { n.to_string().replace('.', ",") }
                    });
                } else if l.get("appendDimension").is_some() {
                    c.push(vec![String::new(); rong]);
                } else if let Some(i) = l.get("insertDimension") {
                    c.insert(i["range"]["startIndex"].as_u64().unwrap() as usize, vec![String::new(); rong]);
                } else if let Some(x) = l.get("deleteDimension") {
                    c.remove(x["range"]["startIndex"].as_u64().unwrap() as usize);
                }
            }
            if self.mat_tra_loi { Err(SheetError::Network) } else { Ok(()) }
        }
    }

    fn r(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }
    fn gia(chu: Vec<Vec<String>>, ct: Vec<Vec<String>>) -> Gia {
        Gia { chu: Mutex::new(chu), ct, mat_tra_loi: false }
    }
    fn dong(thu: bool, do_c: f64) -> Dong {
        let luc = chrono::NaiveDate::from_ymd_opt(2026, 12, 24).unwrap().and_hms_opt(8, 30, 5).unwrap();
        Dong { id: ma_moi(), thu, o: [("Lúc".to_string(), OSheet::Luc(luc)), ("Độ".to_string(), OSheet::So(do_c))].into() }
    }

    async fn chay(b: &Gia, ds: &[Dong]) -> Vec<Uuid> {
        let nd = b.doc().await.unwrap();
        let v = vi_tri(&nd, &["Lúc", "Độ"]).unwrap();
        let co = da_co(&nd, &v, ds, 0);
        let con: Vec<&Dong> = ds.iter().filter(|d| !co.contains(&d.id)).collect();
        let (gid, n) = b.tab().await.unwrap().unwrap();
        let _ = b.gui(lenh(gid, n, &v, &con)).await;
        co
    }

    #[tokio::test]
    async fn chi_co_hang_tieu_de_roi_them_dan() {
        let b = gia(vec![r(&["Độ", "", "Lúc"])], vec![]);
        chay(&b, &[dong(false, 4.5), dong(false, 5.0)]).await;
        chay(&b, &[dong(false, 6.0)]).await;
        let t = "24/12/2026 08:30:05";
        assert_eq!(*b.chu.lock().unwrap(), [r(&["Độ", "", "Lúc"]), r(&["4,5", "", t]), r(&["5", "", t]), r(&["6", "", t])]);
    }

    #[tokio::test]
    async fn mat_tra_loi_thi_khong_ghi_hai_lan() {
        let b = Gia { mat_tra_loi: true, ..gia(vec![r(&["Lúc", "Độ"])], vec![]) };
        // Hai người gửi giống hệt nhau cùng giây vẫn là hai dòng
        let mut ds = [dong(false, 4.5), dong(false, 4.5)];
        chay(&b, &ds).await;
        ds.iter_mut().for_each(|d| d.thu = true);
        assert_eq!(chay(&b, &ds).await.len(), 2);
        assert_eq!(b.chu.lock().unwrap().len(), 3);
    }

    #[tokio::test]
    async fn dong_keo_san_va_cot_cong_thuc() {
        // Ô tick kéo sẵn, cột công thức tự tràn: dòng mới nằm ngay dưới dòng có nội dung thật
        let b = gia(
            vec![r(&["Lúc", "Độ", "Duyệt", "Thứ"]), r(&["x", "1", "TRUE", "T2"]), r(&["", "", "FALSE", "T3"]), r(&["", "", "FALSE", ""])],
            vec![r(&["", "", "", ""]), r(&["", "", "", "=ARRAYFORMULA(A2:A)"])],
        );
        chay(&b, &[dong(false, 7.0)]).await;
        assert_eq!(b.chu.lock().unwrap()[2][1], "7");
        let nd = b.doc().await.unwrap();
        assert!(vi_tri(&nd, &["Thứ"]).err().unwrap().contains("đang có công thức"));
        assert!(vi_tri(&nd, &["Lạ"]).err().unwrap().contains("không còn cột"));
    }

    #[tokio::test]
    async fn ghi_thu_khong_de_lai_gi() {
        let b = gia(vec![r(&["Lúc", "Độ"])], vec![]);
        ghi_thu(&b, &json!({}), &["Lúc"]).await.unwrap();
        assert_eq!(b.chu.lock().unwrap().len(), 1);
    }
}
