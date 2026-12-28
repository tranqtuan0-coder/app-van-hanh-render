//! Mở file, đọc trang, ghi ảnh, lịch sử, trả lại như cũ. Người dùng chốt 25/12/2026.

use std::collections::HashMap;
use std::sync::LazyLock;

use sqlx::types::Uuid;
use sqlx::{Connection, PgPool};
use tokio::sync::{Mutex, Semaphore, SemaphorePermit};

use super::drive::{doc_link, Drive, Tin};
use super::tu_dong::{Ket, OCan};
use super::xlsx::{self, Tep, TuyChon, Viec};
use crate::server::auth::users::AuthUser;
use crate::server::google_keys::GoogleApp;
use crate::server::tien_do;
use crate::tool::kieu::KetQua;
use crate::tool::kieu_chen_anh::*;

const DONG_XEM: usize = 3000;
const COT_XEM: usize = 80;
pub const LAN_MOI_TRANG: i64 = 20;

/// Mỗi lúc ghi một file: file và ảnh nằm trong bộ nhớ.
static GHI: LazyLock<Mutex<()>> = LazyLock::new(|| Mutex::new(()));

/// Tổng số MB file được nằm trong bộ nhớ cùng lúc, mọi người dùng cộng lại: file nhỏ chạy song song, file lớn xếp hàng.
/// Đo 26/12/2026: mở 4 file 38 MB cùng lúc, app lên 719 MB khi chưa có chỗ này.
const MB_CUNG_LUC: u32 = 48;
static CHO: Semaphore = Semaphore::const_new(MB_CUNG_LUC as usize);

/// Xin chỗ cho một file `dai` byte; giữ tới khi thôi dùng file.
pub(super) async fn xin_cho(dai: u64) -> SemaphorePermit<'static> {
    let mb = dai.div_ceil(1024 * 1024).clamp(1, MB_CUNG_LUC as u64) as u32;
    CHO.acquire_many(mb).await.expect("hàng chờ không đóng")
}

const HET_HAN: &str = "File đã mở quá lâu. Hãy mở lại file.";
const LOI_NOI_BO: &str = "Lỗi hệ thống, vui lòng thử lại.";

/// Chạy việc nặng ngoài luồng phục vụ web.
async fn nang<T: Send + 'static>(f: impl FnOnce() -> Result<T, String> + Send + 'static) -> Result<T, String> {
    let ma = tien_do::ma();
    tokio::task::spawn_blocking(move || tien_do::trong(ma, f)).await.unwrap_or_else(|_| Err(LOI_NOI_BO.into()))
}

async fn don(p: &PgPool) -> Result<(), sqlx::Error> {
    for s in [
        "DELETE FROM chen_anh_tep WHERE luc < now() - interval '1 day'",
        "DELETE FROM chen_anh_anh WHERE luc < now() - interval '1 day'",
    ] {
        sqlx::query(s).execute(p).await?;
    }
    sqlx::query("UPDATE chen_anh_lan SET goc = NULL, moi = NULL WHERE goc IS NOT NULL AND luc < now() - make_interval(days => $1)").bind(GIU_NGAY as i32).execute(p).await?;
    Ok(())
}

/// Nhận một file Excel, giữ lại để làm các bước sau.
pub async fn nhan(p: &PgPool, me: Uuid, ten: &str, nd: Vec<u8>, drive: Option<(String, String, bool)>) -> Result<Result<TepMo, String>, sqlx::Error> {
    don(p).await?;
    let link = drive.as_ref().map(|d| link_mo(&d.0)).unwrap_or_default();
    let (nd, trang) = match nang(move || {
        let t: Vec<String> = Tep::mo(&nd)?.cac_trang()?.into_iter().map(|t| t.ten).collect();
        Ok((nd, t))
    })
    .await
    {
        Ok(x) => x,
        Err(e) => return Ok(Err(e)),
    };
    let ten: String = ten.chars().take(200).collect();
    let la_drive = drive.is_some();
    let sheet = drive.as_ref().is_some_and(|d| d.2);
    let (drive_id, dau) = drive.map(|d| (d.0, d.1)).unzip();
    let mut c = p.acquire().await?;
    let id = sqlx::query_scalar("INSERT INTO chen_anh_tep (nguoi_id, ten, nd, drive_id, dau) VALUES ($1, $2, $3, $4, $5) RETURNING id")
        .bind(me)
        .bind(&ten)
        .bind(&nd)
        .bind(drive_id)
        .bind(dau.unwrap_or_default())
        .fetch_one(&mut *c)
        .await;
    // Kết nối giữ lại vùng nhớ bằng file vừa gửi
    c.shrink_buffers();
    let id: Uuid = id?;
    Ok(Ok(TepMo { id: id.to_string(), ten, drive: la_drive, sheet, link, trang }))
}

/// Link mở file trên Google (dùng được cho cả file Excel lẫn Google Sheet).
fn link_mo(id: &str) -> String {
    format!("https://docs.google.com/spreadsheets/d/{id}/edit")
}

/// `de_ghi = false`: chỉ lấy ảnh, link trong file; app không giữ ID nên không ghi được vào file đó.
pub async fn mo_drive(p: &PgPool, me: Uuid, link: &str, de_ghi: bool) -> Result<Result<TepMo, String>, sqlx::Error> {
    let id = match doc_link(link) {
        Ok(i) => i,
        Err(e) => return Ok(Err(e)),
    };
    // Google Sheet không cho biết trước cỡ file nên xin chỗ của file lớn nhất
    let _cho = xin_cho((MB_TOI_DA * 1024 * 1024) as u64).await;
    let doc = async {
        let (t, nd) = Drive::noi().await?.mo(&id, de_ghi).await?;
        Ok::<_, String>((t, nd))
    };
    match doc.await {
        Ok((t, nd)) if !de_ghi => nhan(p, me, &t.ten, nd, None).await,
        Ok((t, _)) if t.la_sheet() && noi_voi_app(p, &id).await? => {
            Ok(Err(format!("Google Sheet \"{}\" đang nối với app. Ghi đè có thể làm hỏng đồng bộ nên tool không ghi vào Sheet này.", t.ten)))
        }
        Ok((t, nd)) => nhan(p, me, &t.ten, nd, Some((id, t.dau.clone(), t.la_sheet()))).await,
        Err(e) => Ok(Err(e)),
    }
}

/// Google Sheet này có đang là nguồn đồng bộ của app không.
async fn noi_voi_app(p: &PgPool, id: &str) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM sheet_sources WHERE sheet_id = $1) OR EXISTS (SELECT 1 FROM ho_so_settings WHERE $1 IN (sheet_id, hd_sheet_id)) OR EXISTS (SELECT 1 FROM facility_repair_settings WHERE sheet_id = $1)")
        .bind(id)
        .fetch_one(p)
        .await
}

struct TepLuu {
    /// Chỗ trong bộ nhớ, trả lại khi bỏ file (`ghi` tự xin chỗ nên không có)
    _cho: Option<SemaphorePermit<'static>>,
    ten: String,
    nd: Vec<u8>,
    drive_id: Option<String>,
    dau: String,
}

async fn lay(p: &PgPool, me: Uuid, id: &str) -> Result<Option<TepLuu>, sqlx::Error> {
    let Some(dai) = dai_tep(p, me, id).await? else { return Ok(None) };
    let cho = xin_cho(dai).await;
    Ok(lay_da_co_cho(p, me, id).await?.map(|t| TepLuu { _cho: Some(cho), ..t }))
}

async fn dai_tep(p: &PgPool, me: Uuid, id: &str) -> Result<Option<u64>, sqlx::Error> {
    let Ok(id) = id.parse::<Uuid>() else { return Ok(None) };
    let d: Option<i32> = sqlx::query_scalar("SELECT octet_length(nd) FROM chen_anh_tep WHERE id = $1 AND nguoi_id = $2").bind(id).bind(me).fetch_optional(p).await?;
    Ok(d.map(|d| d as u64))
}

async fn lay_da_co_cho(p: &PgPool, me: Uuid, id: &str) -> Result<Option<TepLuu>, sqlx::Error> {
    let Ok(id) = id.parse::<Uuid>() else { return Ok(None) };
    let mut c = p.acquire().await?;
    let r = sqlx::query_as("SELECT ten, nd, drive_id, dau FROM chen_anh_tep WHERE id = $1 AND nguoi_id = $2").bind(id).bind(me).fetch_optional(&mut *c).await;
    c.shrink_buffers();
    let r: Option<(String, Vec<u8>, Option<String>, String)> = r?;
    Ok(r.map(|(ten, nd, drive_id, dau)| TepLuu { _cho: None, ten, nd, drive_id, dau }))
}

/// Mở lại một file đang giữ (tên, các trang).
pub async fn bang(p: &PgPool, me: Uuid, id: &str, trang: String) -> Result<Result<BangXem, String>, sqlx::Error> {
    let Some(t) = lay(p, me, id).await? else { return Ok(Err(HET_HAN.into())) };
    Ok(nang(move || doc_bang(t.nd, &trang)).await)
}

pub(super) fn doc_bang(nd: Vec<u8>, trang: &str) -> Result<BangXem, String> {
    let mut t = Tep::mo(&nd)?;
    let tr = t.trang(trang)?;
    let anh = t.anh_co(&tr)?.into_iter().map(|a| AnhTrongO { dong: a.o.0, cot: a.o.1, phan: a.phan, vat: a.vat }).collect();
    let k = t.khung(&tr, COT_XEM as u32)?;
    drop(t);
    let b = crate::server::doc_bang::mot_trang(nd, trang, DONG_XEM, COT_XEM)?;
    let mut dong = b.dong;
    for o in dong.iter_mut().flatten() {
        if o.chars().count() > 120 {
            *o = o.chars().take(120).collect();
        }
    }
    let tieu_de = dong_tieu_de(&dong);
    Ok(BangXem { dong, tieu_de, anh, gop: k.gop, dong_an: k.dong_an, cot_an: k.cot_an, cat_bot: b.cat_bot })
}

/// Các ô có link ảnh trong một trang của file đang giữ.
pub async fn cac_link(p: &PgPool, me: Uuid, id: &str, trang: String) -> Result<Result<Vec<LinkTrongO>, String>, sqlx::Error> {
    let Some(t) = lay(p, me, id).await? else { return Ok(Err(HET_HAN.into())) };
    Ok(nang(move || super::link::cac_link(&t.nd, &trang, DONG_XEM as u32, COT_XEM as u32)).await)
}

/// Dòng tiêu đề đoán được: trong 30 dòng đầu, dòng nhiều ô chữ nhất.
fn dong_tieu_de(d: &[Vec<String>]) -> usize {
    let diem = |r: &Vec<String>| r.iter().filter(|c| c.chars().any(char::is_alphabetic) && c.chars().count() <= 60).count();
    let cao = d.iter().take(30).map(diem).max().unwrap_or(0);
    // Dòng đầu tiên gần bằng dòng nhiều nhất: dưới tiêu đề là dữ liệu, cũng nhiều chữ
    d.iter().take(30).position(|r| diem(r) >= 2 && diem(r) * 10 >= cao * 7).unwrap_or(0)
}

/// Một ảnh nằm trong file Excel đang giữ.
pub async fn anh_trong_tep(p: &PgPool, me: Uuid, id: &str, phan: String) -> Result<Result<Vec<u8>, String>, sqlx::Error> {
    let Some(t) = lay(p, me, id).await? else { return Ok(Err(HET_HAN.into())) };
    Ok(nang(move || {
        if !phan.contains("media/") {
            return Err("Không có ảnh này.".into());
        }
        Tep::mo(&t.nd)?.doc(&phan)
    })
    .await)
}

pub async fn nhan_anh(p: &PgPool, me: Uuid, nd: &[u8]) -> Result<Result<String, String>, sqlx::Error> {
    if xlsx::co_jpeg(nd).is_none() {
        return Ok(Err("Ảnh không đọc được.".into()));
    }
    let n: i64 = sqlx::query_scalar("SELECT count(*) FROM chen_anh_anh WHERE nguoi_id = $1").bind(me).fetch_one(p).await?;
    if n >= 2 * ANH_TOI_DA as i64 {
        // Ảnh của những lần bỏ dở trước đó
        sqlx::query("DELETE FROM chen_anh_anh WHERE id IN (SELECT id FROM chen_anh_anh WHERE nguoi_id = $1 ORDER BY luc LIMIT $2)").bind(me).bind(ANH_TOI_DA as i64).execute(p).await?;
    }
    let id: Uuid = sqlx::query_scalar("INSERT INTO chen_anh_anh (nguoi_id, nd) VALUES ($1, $2) RETURNING id").bind(me).bind(nd).fetch_one(p).await?;
    Ok(Ok(id.to_string()))
}

pub fn mime(ten: &str) -> &'static str {
    if ten.to_lowercase().ends_with(".xlsm") {
        "application/vnd.ms-excel.sheet.macroEnabled.12"
    } else {
        "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet"
    }
}

/// Ghi ảnh vào file. File trên Drive: ghi đè, link không đổi. File trong máy: giữ file mới để tải về (`ma` = mã lần chèn).
pub async fn ghi(p: &PgPool, me: &AuthUser, y: YeuCau) -> Result<KetQua, sqlx::Error> {
    let tong = y.trang.iter().map(|t| t.anh.len()).sum::<usize>();
    let mut ten_trang = std::collections::HashSet::new();
    if y.trang.iter().any(|t| t.anh.is_empty() || !ten_trang.insert(t.trang.as_str())) {
        return Ok(KetQua::loi("Yêu cầu không hợp lệ."));
    }
    if tong == 0 || tong > ANH_TOI_DA {
        return Ok(KetQua::loi(if tong == 0 { "Chưa có ảnh nào để chèn.".to_string() } else { format!("Mỗi lượt chèn tối đa {ANH_TOI_DA} ảnh.") }));
    }
    tien_do::bao("Đang chờ lượt chèn trước xong", 0, 0);
    let _mot = GHI.lock().await;
    tien_do::bao("Đang chuẩn bị ảnh", 0, 0);
    // Một ảnh có thể vào nhiều sheet
    let mut ids: Vec<Uuid> = Vec::new();
    for a in y.trang.iter().flat_map(|t| &t.anh) {
        let Ok(i) = a.anh.parse() else { return Ok(KetQua::loi("Có ảnh đã hết hạn. Hãy chọn lại ảnh.")) };
        ids.push(i);
    }
    let so_anh = ids.len() as i32;
    ids.sort();
    ids.dedup();
    let dai: i64 = sqlx::query_scalar("SELECT coalesce(sum(octet_length(nd)), 0)::int8 FROM chen_anh_anh WHERE nguoi_id = $1 AND id = ANY($2)").bind(me.id).bind(&ids).fetch_one(p).await?;
    if dai > (MB_ANH * 1024 * 1024) as i64 {
        return Ok(KetQua::loi(format!("Tổng ảnh nặng hơn {MB_ANH} MB. Bỏ bớt ảnh, chèn làm nhiều lượt.")));
    }
    let Some(nang_file) = dai_tep(p, me.id, &y.tep).await? else { return Ok(KetQua::loi(HET_HAN)) };
    // File gốc, file mới và ảnh cùng nằm trong bộ nhớ
    let _cho = xin_cho(2 * (nang_file + dai as u64)).await;
    let Some(t) = lay_da_co_cho(p, me.id, &y.tep).await? else { return Ok(KetQua::loi(HET_HAN)) };
    let anh: HashMap<Uuid, Vec<u8>> = sqlx::query_as::<_, (Uuid, Vec<u8>)>("SELECT id, nd FROM chen_anh_anh WHERE nguoi_id = $1 AND id = ANY($2)").bind(me.id).bind(&ids).fetch_all(p).await?.into_iter().collect();
    if ids.iter().any(|i| !anh.contains_key(i)) {
        return Ok(KetQua::loi("Có ảnh đã hết hạn. Hãy chọn lại ảnh."));
    }

    let drive = match &t.drive_id {
        None => None,
        Some(id) => {
            tien_do::bao("Đang kiểm tra file trên Drive", 0, 0);
            let r = async {
                let d = Drive::noi().await?;
                let tin = d.tin(id).await?;
                if tin.dau != t.dau {
                    return Err("File trên Google Drive vừa được sửa sau khi mở. Bấm Mở file lần nữa để lấy bản mới nhất, rồi chèn lại.".to_string());
                }
                Ok((d, tin))
            };
            match r.await {
                Ok(x) => Some((id.clone(), x.0, x.1)),
                Err(e) => return Ok(KetQua::loi(e)),
            }
        }
    };

    let cac = y.trang.clone();
    let tc = TuyChon { thay: y.thay, cao: (y.cao > 0).then_some(y.cao as f64) };
    let lam = nang(move || {
        let viec = |c: &TrangChen| -> Vec<Viec> { c.anh.iter().map(|a| Viec { o: (a.dong, a.cot), jpeg: &anh[&a.anh.parse::<Uuid>().unwrap_or_default()] }).collect() };
        let mut moi = None::<Vec<u8>>;
        for c in &cac {
            tien_do::bao(&format!("Đang chèn {} ảnh vào sheet {}", c.anh.len(), c.trang), 0, 0);
            moi = Some(xlsx::chen(moi.as_deref().unwrap_or(&t.nd), &c.trang, &viec(c), tc)?);
        }
        let moi = moi.unwrap_or_default();
        // Soát trên file cuối cùng: chèn sheet sau không được làm hỏng sheet trước
        for c in &cac {
            soat(&t.nd, &moi, &c.trang, &viec(c), tc.cao.is_some(), &[])?;
        }
        Ok((t, moi, ids))
    })
    .await;
    let (t, moi, ids) = match lam {
        Ok(x) => x,
        Err(e) => return Ok(KetQua::loi(e)),
    };

    tien_do::bao("Đang giữ lại file gốc", 0, 0);
    let lan: Uuid = sqlx::query_scalar("INSERT INTO chen_anh_lan (nguoi_id, nguoi, ten, trang, so_anh, drive_id, goc, moi, xong) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9) RETURNING id")
        .bind(me.id)
        .bind(ten_nguoi(me))
        .bind(&t.ten)
        .bind(y.trang.iter().map(|t| t.trang.as_str()).collect::<Vec<_>>().join(", "))
        .bind(so_anh)
        .bind(&t.drive_id)
        .bind(&t.nd)
        .bind(t.drive_id.is_none().then_some(&moi))
        .bind(t.drive_id.is_none())
        .fetch_one(p)
        .await?;
    let mut dau = String::new();
    if let Some((id, d, tin)) = drive {
        tien_do::bao(&format!("Đang đưa file {} MB lên Drive", moi.len().div_ceil(1024 * 1024)), 0, 0);
        dau = match gui_len(p, lan, &d, &id, &tin, &t.dau, moi.clone()).await? {
            Ok(x) => x,
            Err(e) => return Ok(KetQua::loi(e)),
        };
    }
    // Chèn tiếp được ngay trên file vừa ghi
    sqlx::query("UPDATE chen_anh_tep SET nd = $2, dau = $3, luc = now() WHERE id = $1").bind(y.tep.parse::<Uuid>().ok()).bind(&moi).bind(&dau).execute(p).await?;
    let bo: Vec<Uuid> = ids.into_iter().filter(|i| !y.giu.contains(&i.to_string())).collect();
    sqlx::query("DELETE FROM chen_anh_anh WHERE id = ANY($1)").bind(&bo).execute(p).await?;
    Ok(KetQua::xong(format!("Đã chèn {so_anh} ảnh vào {}.", t.ten), lan.to_string()))
}

/// Ghi đè file trên Drive cho lần chèn `lan`; trả về dấu của file mới. `dau`: dấu của file lúc đọc.
async fn gui_len(p: &PgPool, lan: Uuid, d: &Drive, id: &str, tin: &Tin, dau: &str, moi: Vec<u8>) -> Result<Result<String, String>, sqlx::Error> {
    let dai = moi.len() as u64;
    let dau_moi = match d.ghi(id, tin, moi).await {
        Ok(x) => x,
        // Mất mạng giữa chừng: hỏi lại Google xem file đã đổi chưa
        Err(e) => match d.tin(id).await {
            Ok(n) if n.dau == dau => {
                sqlx::query("DELETE FROM chen_anh_lan WHERE id = $1").bind(lan).execute(p).await?;
                return Ok(Err(format!("Chưa ghi được, file trên Drive giữ nguyên. {e}")));
            }
            Ok(n) if n.dai == dai => n.dau,
            _ => {
                return Ok(Err(format!("Chưa biết Google đã nhận file hay chưa. Hãy mở file trên Drive để xem; file gốc còn trong Lịch sử, bấm Trả lại như cũ nếu cần. {e}")));
            }
        },
    };
    sqlx::query("UPDATE chen_anh_lan SET xong = true, dau_moi = $2 WHERE id = $1").bind(lan).bind(&dau_moi).execute(p).await?;
    Ok(Ok(dau_moi))
}

/// Các lần chèn tự động vào Google Sheet `id` không còn hiệu lực: lần được trả lại gần đây và những lần sau nó.
pub async fn lan_da_tra(p: &PgPool, id: &str) -> Result<Vec<Uuid>, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT l.id FROM chen_anh_lan l WHERE l.nguoi_id IS NULL AND l.nguoi = $1 AND l.drive_id = $2 AND EXISTS \
         (SELECT 1 FROM chen_anh_lan t WHERE t.nguoi_id IS NULL AND t.nguoi = $1 AND t.drive_id = $2 AND t.tra_lai > now() - interval '7 days' AND t.luc <= l.luc AND l.luc < t.tra_lai)",
    )
    .bind(TU_DONG)
    .bind(id)
    .fetch_all(p)
    .await
}

/// Tên người chèn của các lượt app tự chạy (`nguoi_id` trống: chỉ Admin thấy).
const TU_DONG: &str = "App tự động";
/// Google chỉ cho lấy bản Excel tối đa 10 MB: dừng trước khi Sheet lớn tới mức không đọc lại được.
const MB_TU_DONG: usize = 8;
/// File gốc của các lượt tự động giữ lại bấy nhiêu lượt gần nhất.
const GIU_TU_DONG: i64 = 3;

pub enum KetTuDong {
    /// Kết quả từng ô; lần chèn trong Lịch sử nếu đã ghi vào Sheet
    Xong(Vec<Ket>, Option<Uuid>),
    /// Có người vừa sửa Sheet: để lượt sau
    DangSua,
}

fn vua_sua(t: &Tin, yen: i64) -> bool {
    chrono::DateTime::parse_from_rfc3339(&t.sua_luc).is_ok_and(|x| (chrono::Utc::now() - x.to_utc()).num_seconds() < yen)
}

/// File có người sửa trong `yen` giây qua không: hỏi trước khi làm phần nặng.
pub async fn dang_sua(khoa: GoogleApp, id: &str, yen: i64) -> Result<bool, String> {
    Ok(vua_sua(&Drive::noi_bang(khoa).await?.tin(id).await?, yen))
}

/// App tự đặt ảnh vào ô của một Google Sheet, không có người bấm từng ô. `yen`: chỉ ghi khi Sheet không ai sửa trong bấy nhiêu giây.
pub async fn chen_tu_dong(p: &PgPool, khoa: GoogleApp, id: &str, trang: &str, can: Vec<OCan>, yen: i64) -> Result<Result<KetTuDong, String>, sqlx::Error> {
    let _mot = GHI.lock().await;
    let _cho = xin_cho((MB_TOI_DA * 1024 * 1024) as u64).await;
    let doc = async {
        let d = Drive::noi_bang(khoa).await?;
        let t = d.tin(id).await?;
        if vua_sua(&t, yen) {
            return Ok(None);
        }
        let (t, nd) = d.mo(id, true).await?;
        Ok::<_, String>(Some((d, t, nd)))
    };
    let (d, tin, goc) = match doc.await {
        Ok(Some(x)) => x,
        Ok(None) => return Ok(Ok(KetTuDong::DangSua)),
        Err(e) => return Ok(Err(e)),
    };
    let ten_trang = trang.to_string();
    let (goc, moi, ket) = match nang(move || {
        let (moi, ket) = super::tu_dong::lam(&goc, &ten_trang, &can)?;
        Ok((goc, moi, ket))
    })
    .await
    {
        Ok(x) => x,
        Err(e) => return Ok(Err(e)),
    };
    let Some(moi) = moi else { return Ok(Ok(KetTuDong::Xong(ket, None))) };
    if moi.len() > MB_TU_DONG * 1024 * 1024 {
        return Ok(Err(format!("Sheet đã nặng gần {} MB, thêm ảnh nữa thì Google không cho lấy bản Excel. Bỏ bớt ảnh cũ trong Sheet, hoặc tắt để app ghi link.", moi.len().div_ceil(1024 * 1024))));
    }
    // Có người sửa trong lúc app chuẩn bị file
    match d.tin(id).await {
        Ok(n) if n.dau == tin.dau => {}
        Ok(_) => return Ok(Ok(KetTuDong::DangSua)),
        Err(e) => return Ok(Err(e)),
    }
    let mut c = p.acquire().await?;
    let lan = sqlx::query_scalar("INSERT INTO chen_anh_lan (nguoi, ten, trang, so_anh, drive_id, goc) VALUES ($1, $2, $3, $4, $5, $6) RETURNING id")
        .bind(TU_DONG)
        .bind(&tin.ten)
        .bind(trang)
        .bind(ket.iter().filter(|k| **k == Ket::Xong).count() as i32)
        .bind(id)
        .bind(&goc)
        .fetch_one(&mut *c)
        .await;
    c.shrink_buffers();
    drop(c);
    let lan: Uuid = lan?;
    if let Err(e) = gui_len(p, lan, &d, id, &tin, &tin.dau, moi).await? {
        return Ok(Err(e));
    }
    sqlx::query("UPDATE chen_anh_lan SET goc = NULL WHERE goc IS NOT NULL AND id IN (SELECT id FROM chen_anh_lan WHERE nguoi_id IS NULL AND nguoi = $1 AND drive_id = $2 ORDER BY luc DESC, id OFFSET $3)")
        .bind(TU_DONG)
        .bind(id)
        .bind(GIU_TU_DONG)
        .execute(p)
        .await?;
    Ok(Ok(KetTuDong::Xong(ket, Some(lan))))
}

/// Đọc lại file vừa tạo và so với file gốc trước khi ghi: ảnh nào đúng ô đó, ảnh cũ ở ô khác còn đủ, giá trị và công thức mọi ô y nguyên.
pub(super) fn soat(goc: &[u8], moi: &[u8], trang: &str, viec: &[Viec], doi_cao: bool, xoa: &[xlsx::O]) -> Result<(), String> {
    let sai = |vi: String| format!("Soát lại file sau khi chèn thấy {vi} nên chưa ghi. File của bạn giữ nguyên.");
    let (mut a, mut b) = (Tep::mo(goc)?, Tep::mo(moi)?);
    let (ta, tb) = (a.trang(trang)?, b.trang(trang)?);
    // Ô gộp: ảnh nằm ở ô đầu
    let o: Vec<xlsx::O> = viec.iter().map(|v| v.o).collect();
    let dich: Vec<xlsx::O> = a.xem_o(&ta, &o)?.into_iter().map(|x| x.0).collect();
    let (cu, sau) = (a.anh_co(&ta)?, b.anh_co(&tb)?);
    for (k, (d, v)) in dich.iter().zip(viec).enumerate() {
        tien_do::bao("Đang soát lại từng ảnh", k, viec.len());
        let tai_o: Vec<_> = sau.iter().filter(|c| c.o == *d).collect();
        if tai_o.len() != 1 || b.doc(&tai_o[0].phan)? != v.jpeg {
            return Err(sai(format!("ảnh ở ô {} không đúng", xlsx::ten_o(*d))));
        }
    }
    let khac = |ds: &[xlsx::AnhCo]| {
        // Nâng chiều cao dòng thì ảnh thả nổi phủ nhiều dòng tính sang ô khác, dù khai báo của nó không đổi
        let mut v: Vec<(xlsx::O, String)> = ds.iter().filter(|c| !dich.contains(&c.o)).map(|c| (if doi_cao { (0, 0) } else { c.o }, c.phan.clone())).collect();
        v.sort();
        v
    };
    if khac(&cu) != khac(&sau) {
        return Err(sai("ảnh cũ ở ô khác bị thay đổi".into()));
    }
    tien_do::bao("Đang soát lại dữ liệu các ô", 0, 0);
    match crate::server::doc_bang::o_khac_nhau(goc, moi, trang, xoa)? {
        Some(o) => Err(sai(format!("dữ liệu ô {} bị thay đổi", xlsx::ten_o(o)))),
        None => Ok(()),
    }
}

fn ten_nguoi(me: &AuthUser) -> &str {
    if me.full_name.trim().is_empty() { &me.username } else { &me.full_name }
}

/// (tổng số lần, các lần của trang). Admin thấy mọi người, người khác thấy của mình.
pub async fn cac_lan(p: &PgPool, me: &AuthUser, trang: i64) -> Result<(i64, Vec<LanChen>), sqlx::Error> {
    let ai = (!me.role.is_admin()).then_some(me.id);
    let tong: i64 = sqlx::query_scalar("SELECT count(*) FROM chen_anh_lan WHERE $1::uuid IS NULL OR nguoi_id = $1").bind(ai).fetch_one(p).await?;
    type R = (Uuid, String, String, String, String, i32, Option<String>, bool, Option<String>, String, bool);
    let r: Vec<R> = sqlx::query_as(
        "SELECT id, to_char(luc AT TIME ZONE 'Asia/Ho_Chi_Minh', 'DD/MM/YYYY HH24:MI'), nguoi, ten, trang, so_anh, drive_id, \
                goc IS NOT NULL AND luc > now() - make_interval(days => $4), to_char(tra_lai AT TIME ZONE 'Asia/Ho_Chi_Minh', 'DD/MM/YYYY HH24:MI'), nguoi_tra, NOT xong \
         FROM chen_anh_lan l WHERE $1::uuid IS NULL OR nguoi_id = $1 ORDER BY l.luc DESC, id LIMIT $2 OFFSET $3",
    )
    .bind(ai)
    .bind(LAN_MOI_TRANG)
    .bind((trang.max(1) - 1) * LAN_MOI_TRANG)
    .bind(GIU_NGAY as i32)
    .fetch_all(p)
    .await?;
    let ds = r
        .into_iter()
        .map(|(id, luc, nguoi, ten, trang, so_anh, drive_id, con_goc, tra, ai_tra, do_dang)| LanChen {
            id: id.to_string(), luc, nguoi, ten, trang, so_anh, link: drive_id.map(|d| link_mo(&d)).unwrap_or_default(), con_goc, da_tra_lai: tra.map(|t| format!("{t}, {ai_tra}")).unwrap_or_default(), do_dang,
        })
        .collect();
    Ok((tong, ds))
}

/// File của một lần: `goc` = trước khi chèn, không thì sau khi chèn.
pub async fn tep_cua_lan(p: &PgPool, me: &AuthUser, id: Uuid, goc: bool) -> Result<Option<(String, Vec<u8>)>, sqlx::Error> {
    let ai = (!me.role.is_admin()).then_some(me.id);
    let c = if goc { "goc" } else { "moi" };
    let _cho = xin_cho((MB_TOI_DA * 1024 * 1024) as u64).await;
    let mut noi = p.acquire().await?;
    let r = sqlx::query_as(&format!("SELECT ten, {c} FROM chen_anh_lan WHERE id = $1 AND ($2::uuid IS NULL OR nguoi_id = $2) AND luc > now() - make_interval(days => $3)"))
        .bind(id)
        .bind(ai)
        .bind(GIU_NGAY as i32)
        .fetch_optional(&mut *noi)
        .await;
    noi.shrink_buffers();
    let r: Option<(String, Option<Vec<u8>>)> = r?;
    Ok(r.and_then(|(t, b)| Some((t, b?))))
}

/// Ghi lại file gốc lên Drive. File đã được sửa thêm sau lần chèn thì hỏi lại (`canh_bao`), đồng ý mới ghi (`van_tra`).
pub async fn tra_lai(p: &PgPool, me: &AuthUser, id: &str, van_tra: bool) -> Result<KetQua, sqlx::Error> {
    let Ok(id) = id.parse::<Uuid>() else { return Ok(KetQua::loi("Không thấy lần chèn này.")) };
    let _mot = GHI.lock().await;
    let _cho = xin_cho((MB_TOI_DA * 1024 * 1024) as u64).await;
    let ai = (!me.role.is_admin()).then_some(me.id);
    type R = (String, Option<String>, Option<Vec<u8>>, String, bool, bool, bool);
    let r: Option<R> = sqlx::query_as("SELECT ten, drive_id, goc, dau_moi, xong, tra_lai IS NOT NULL, nguoi_id IS NULL AND nguoi = $3 FROM chen_anh_lan WHERE id = $1 AND ($2::uuid IS NULL OR nguoi_id = $2)").bind(id).bind(ai).bind(TU_DONG).fetch_optional(p).await?;
    let (ten, drive_id, goc, dau_moi, xong, da_tra, tu_dong) = match r {
        Some((t, Some(d), Some(g), m, x, tra, a)) => (t, d, g, m, x, tra, a),
        _ => return Ok(KetQua::loi("Không còn file gốc của lần chèn này.")),
    };
    if da_tra {
        return Ok(KetQua::loi("Lần chèn này đã trả lại rồi."));
    }
    let lam = async {
        // Sheet của lượt tự động chỉ chia sẻ cho khóa của Sửa chữa
        let d = if tu_dong { Drive::noi_bang(GoogleApp::SuaChua).await? } else { Drive::noi().await? };
        let tin = d.tin(&drive_id).await?;
        if !van_tra && (!xong || tin.dau != dau_moi) {
            return Ok(false);
        }
        d.ghi(&drive_id, &tin, goc).await?;
        Ok::<_, String>(true)
    };
    match lam.await {
        Ok(true) => {}
        Ok(false) => return Ok(KetQua { canh_bao: true, message: format!("File {ten} đã được sửa thêm sau lần chèn này. Trả lại thì mất cả phần sửa thêm đó."), ..Default::default() }),
        Err(e) => return Ok(KetQua::loi(e)),
    }
    sqlx::query("UPDATE chen_anh_lan SET tra_lai = now(), nguoi_tra = $2, xong = true WHERE id = $1").bind(id).bind(ten_nguoi(me)).execute(p).await?;
    if tu_dong {
        crate::server::sync_schedule::wake();
    }
    Ok(KetQua::xong(format!("Đã trả file {ten} về như trước khi chèn."), id.to_string()))
}

#[cfg(test)]
mod tests {
    #[test]
    fn doan_dong_tieu_de() {
        let b = |s: &[&str]| s.iter().map(|r| r.split('|').map(String::from).collect()).collect::<Vec<Vec<String>>>();
        assert_eq!(super::dong_tieu_de(&b(&["STT|Mã|Tên|Hình ảnh", "1|TB1|Tủ|"])), 0);
        assert_eq!(super::dong_tieu_de(&b(&["BIÊN BẢN KIỂM KÊ|||", "Ngày 1/1|||", "||", "STT|Mã|Tên|Vị trí|Hình ảnh", "1|TB1|Tủ|Kho|"])), 3);
        assert_eq!(super::dong_tieu_de(&[]), 0);
    }
}
