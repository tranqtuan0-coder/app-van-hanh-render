//! Google Sheet và Excel của thẻ: xem cột để dựng thẻ, đưa dữ liệu vào một lần, đọc theo lịch, ghi thêm dòng mới.
//! App chỉ dùng cột đang có và chỉ thêm dòng ở cuối; không thêm cột, không tạo tab, không sửa dòng cũ trên Sheet.

use std::collections::BTreeMap;
use std::time::Duration;

use leptos::prelude::ServerFnError;
use sqlx::types::Uuid;

use super::{hong, ket_qua, p};
use crate::api::equipment::MutationResult;
use crate::api::nhieu_bang::TepXem;
use crate::server::auth::users::AuthUser;
use crate::server::auto_plan::today_vn;
use crate::server::doc_bang::dong_tieu_de;
use crate::server::ghi_sheet::google::{Bang, SheetThat};
use crate::server::ghi_sheet::logic::O as OSheet;
use crate::server::ghi_sheet::them_cuoi::{self, Cot};
use crate::server::nhieu_bang;
use crate::server::sheets::{self, GoogleApp, SheetError};
use crate::server::the_tu_tao::{self as kho};
use crate::the_moi::api::DocTab;
use crate::the_tu_tao::tu_bang::{tim_cot, tu_bang};
use crate::the_tu_tao::{Dong, KieuNoi, LoaiO, TheTuTao};

/// Dùng khóa Google của Dữ liệu chung.
const KHOA: GoogleApp = GoogleApp::CommonData;
/// Số dòng gửi Google mỗi lượt.
const MOI_LUOT: i64 = 200;
const CHO: Duration = Duration::from_secs(90);

fn vung(tab: &str) -> String {
    format!("'{}'", tab.replace('\'', "''"))
}

fn cau_loi(e: SheetError, link: &str, tab: &str) -> String {
    let email = sheets::service_account_email(KHOA);
    match e {
        SheetError::NotShared => format!("Chưa có quyền ghi. Mở Sheet, bấm Chia sẻ, đặt email {} thành Người chỉnh sửa.", email.as_deref().unwrap_or("(chưa có khóa Google)")),
        e => sheets::user_message(&e, link, &vung(tab), email.as_deref()),
    }
}

pub async fn xem_tab(u: &AuthUser, links: &str) -> Vec<TepXem> {
    nhieu_bang::xem(p(), KHOA, u.id, links, |_, t, l| nhieu_bang::nhan_chung(t, l)).await
}

/// (tên file, tiêu đề cột, các hàng dữ liệu có chữ).
async fn bang(u: Uuid, link: &str, tab: &str) -> Result<(String, Vec<String>, Vec<Vec<String>>), String> {
    let (file, mut luoi) = nhieu_bang::doc(p(), KHOA, u, link, tab).await?;
    let hang = dong_tieu_de(&luoi[..luoi.len().min(15)]);
    if luoi.len() <= hang {
        return Err(format!("Tab {tab} chưa có dữ liệu."));
    }
    let dong = luoi.split_off(hang + 1).into_iter().filter(|r| r.iter().any(|c| !c.trim().is_empty())).collect();
    Ok((file, luoi.pop().unwrap_or_default(), dong))
}

pub async fn doc_tab(u: &AuthUser, link: &str, tab: &str) -> Result<DocTab, ServerFnError> {
    let (file, cot, dong) = bang(u.id, link, tab).await.map_err(ServerFnError::new)?;
    let mut the = tu_bang(&file, &cot, &dong);
    the.noi.tab = tab.to_string();
    if !link.starts_with(crate::api::nhieu_bang::DAU_TAM) {
        the.noi.link = sheets::parse_sheet_input(link).map_err(ServerFnError::new)?;
    }
    let rut = |r: Vec<String>| r.into_iter().map(|c| c.chars().take(80).collect()).collect();
    Ok(DocTab { the, so_hang: dong.len(), mau: dong.into_iter().take(3).map(rut).collect(), cot: cot.into_iter().map(|c| c.trim().to_string()).filter(|c| !c.is_empty()).collect() })
}

/// Các hàng của file thành dòng của thẻ. Cột tìm theo `ghep`, ô chưa ghép thì theo tên ô.
fn doi(the: &TheTuTao, ghep: &BTreeMap<String, String>, tieu_de: &[String], hang: &[Vec<String>]) -> Result<(Vec<Dong>, BTreeMap<String, usize>), String> {
    let mut day_du: BTreeMap<String, String> = the.o.iter().filter(|o| !o.loai.la_tep()).map(|o| (o.ma.clone(), o.ten.clone())).collect();
    day_du.extend(ghep.iter().map(|(o, c)| (o.clone(), c.clone())));
    let (cot, _) = tim_cot(&day_du, tieu_de);
    if cot.is_empty() {
        return Err(format!("File không có cột nào trùng tên ô của thẻ: {}.", the.o.iter().map(|o| o.ten.as_str()).collect::<Vec<_>>().join(", ")));
    }
    let mut sai = BTreeMap::new();
    let dong = hang.iter().filter_map(|h| the.tu_hang(&cot, h, &mut sai)).collect();
    Ok((dong, sai))
}

fn ke_sai(sai: &BTreeMap<String, usize>) -> String {
    if sai.is_empty() {
        return String::new();
    }
    format!(" Để trống các ô không đọc được: {}.", sai.iter().map(|(o, n)| format!("{o} {n} dòng")).collect::<Vec<_>>().join(", "))
}

/// Đưa một tab vào thẻ, một lần.
pub async fn dua_vao(u: &AuthUser, so: i32, link: &str, tab: &str) -> Result<MutationResult, ServerFnError> {
    let bao = |c: String| Ok(MutationResult::failure(c));
    let Some(the) = super::the(so).await? else { return bao("Thẻ này không còn. Hãy tải lại trang.".into()) };
    if the.the.noi.kieu == KieuNoi::DocSheet {
        return bao("Thẻ này đang đọc thẳng từ Google Sheet, không đưa thêm file vào được.".into());
    }
    let (file, tieu_de, hang) = match bang(u.id, link, tab).await {
        Ok(b) => b,
        Err(e) => return bao(e),
    };
    let (dong, sai) = match doi(&the.the, &the.the.noi.ghep, &tieu_de, &hang) {
        Ok(d) => d,
        Err(e) => return bao(e),
    };
    let chinh_no = the.the.noi.kieu == KieuNoi::GhiSheet && the.the.noi.tab == tab && sheets::parse_sheet_input(link).is_ok_and(|id| id == the.the.noi.link);
    let r = kho::them_nhieu(p(), u.id, so, dong, today_vn(), &format!("{file} › {tab}"), chinh_no).await;
    let r = ket_qua(r, |(moi, trung)| {
        let co = if trung > 0 { format!(" Bỏ qua {trung} dòng đã có.") } else { String::new() };
        MutationResult { ok: true, message: format!("Đã đưa vào {moi} dòng.{co}{}", ke_sai(&sai)), code: String::new() }
    })?;
    if r.ok && the.the.noi.kieu == KieuNoi::GhiSheet {
        ghi_nen(so);
    }
    Ok(r)
}

/// Kiểm trước khi lưu thẻ: đọc được tab, đủ cột; thẻ ghi Sheet thì thử luôn quyền ghi (thêm một dòng trống rồi xóa trong
/// cùng một lô, Sheet không đổi).
pub async fn kiem(the: &TheTuTao) -> Result<(), String> {
    let n = &the.noi;
    if !n.co_sheet() {
        return Ok(());
    }
    let cau = |e| cau_loi(e, &n.link, &n.tab);
    let viec = async {
        let b = SheetThat::mo_tab(KHOA, &n.link, &vung(&n.tab)).await.map_err(cau)?;
        let nd = b.doc().await.map_err(cau)?;
        let can: Vec<&str> = n.ghep.values().map(|c| c.as_str()).collect();
        if n.kieu == KieuNoi::DocSheet {
            let hang = them_cuoi::hang_tieu_de(&nd.chu, &can);
            let (_, thieu) = tim_cot(&n.ghep, nd.chu.get(hang).map(|r| r.as_slice()).unwrap_or_default());
            return if thieu.is_empty() { Ok(()) } else { Err(format!("Sheet không có cột: {}.", thieu.join(", "))) };
        }
        them_cuoi::vi_tri(&nd, &can)?;
        let (gid, so_dong) = b.tab().await.map_err(cau)?.ok_or("Tab này không còn trong file.")?;
        use crate::server::ghi_sheet::logic::{lenh_them_dong, lenh_xoa_dong};
        b.gui(vec![lenh_them_dong(gid, so_dong, so_dong, false), lenh_xoa_dong(gid, so_dong)]).await.map_err(cau)
    };
    tokio::time::timeout(Duration::from_secs(40), viec).await.unwrap_or_else(|_| Err("Google không trả lời. Thử lại sau.".into()))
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

/// Đọc cả tab rồi thay nội dung của thẻ. Sheet thiếu cột đã ghép thì dừng, giữ số liệu cũ.
async fn doc_ve(pool: &sqlx::PgPool, so: i32, the: &TheTuTao) -> Result<String, Hong> {
    let n = &the.noi;
    let luoi = sheets::fetch_values(KHOA, &n.link, &vung(&n.tab)).await.map_err(|e| sheets::user_message(&e, &n.link, &vung(&n.tab), sheets::service_account_email(KHOA).as_deref()))?;
    let can: Vec<&str> = n.ghep.values().map(|c| c.as_str()).collect();
    let hang = them_cuoi::hang_tieu_de(&luoi, &can);
    let (cot, thieu) = tim_cot(&n.ghep, luoi.get(hang).map(|r| r.as_slice()).unwrap_or_default());
    if !thieu.is_empty() {
        return Err(format!("Sheet không còn cột: {}. App giữ số liệu của lần đọc trước.", thieu.join(", ")).into());
    }
    let mut sai = BTreeMap::new();
    let dong: Vec<Dong> = luoi.iter().skip(hang + 1).filter_map(|h| the.tu_hang(&cot, h, &mut sai)).collect();
    kho::thay_het(pool, so, &dong, today_vn()).await?;
    Ok(format!("Đã đọc {} dòng.{}", dong.len(), ke_sai(&sai)))
}

fn cot_cua(the: &TheTuTao, d: &Dong) -> Cot {
    let o = |(ma, cot): (&String, &String)| {
        let v = d.get(ma)?;
        let gt = match the.o(ma)?.loai {
            LoaiO::So => v.parse().map(OSheet::So).unwrap_or_else(|_| OSheet::Chu(v.clone())),
            LoaiO::Ngay => v.parse().map(OSheet::Ngay).unwrap_or_else(|_| OSheet::Chu(v.clone())),
            _ => OSheet::Chu(the.hien(ma, d)),
        };
        Some((them_cuoi::gon(cot), gt))
    };
    the.noi.ghep.iter().filter_map(o).collect()
}

/// Ghi các dòng chưa có trên Sheet vào cuối tab, mỗi lượt một lô: Google làm hết hoặc không làm gì.
async fn ghi_ra(pool: &sqlx::PgPool, so: i32, the: &TheTuTao, b: &impl Bang) -> Result<usize, Hong> {
    let n = &the.noi;
    let cau = |e| cau_loi(e, &n.link, &n.tab);
    let can: Vec<String> = n.ghep.values().map(|c| them_cuoi::gon(c)).collect();
    let can: Vec<&str> = can.iter().map(|c| c.as_str()).collect();
    let mut tong = 0;
    loop {
        let mut cho: Vec<(i64, Cot)> = kho::cho_len_sheet(pool, so, MOI_LUOT).await?.into_iter().map(|(id, d)| (id, cot_cua(the, &d))).collect();
        if cho.is_empty() {
            return Ok(tong);
        }
        let du = cho.len() < MOI_LUOT as usize;
        let nd = b.doc().await.map_err(cau)?;
        let v = them_cuoi::vi_tri(&nd, &can)?;
        // Lần gửi trước mất mạng giữa chừng: dòng nào đã nằm trên Sheet thì không ghi lại
        if let Some(tu) = kho::dang_gui(pool, so).await? {
            let co = them_cuoi::da_co(&nd, &v, cho.iter().map(|c| &c.1), tu.max(0) as usize);
            let id: Vec<i64> = co.iter().map(|i| cho[*i].0).collect();
            kho::da_len_sheet(pool, &id).await?;
            kho::dat_dang_gui(pool, so, None).await?;
            cho.retain(|c| !id.contains(&c.0));
        }
        let id: Vec<i64> = cho.iter().map(|c| c.0).collect();
        // Dòng không có ô nào ghép với cột: không có gì để ghi
        cho.retain(|c| !c.1.is_empty());
        if !cho.is_empty() {
            let (gid, so_dong) = b.tab().await.map_err(cau)?.ok_or_else(|| "Tab này không còn trong file.".to_string())?;
            kho::dat_dang_gui(pool, so, Some(v.cuoi as i32)).await?;
            b.gui(them_cuoi::lenh(gid, so_dong, &v, cho.iter().map(|c| &c.1))).await.map_err(cau)?;
        }
        kho::da_len_sheet(pool, &id).await?;
        kho::dat_dang_gui(pool, so, None).await?;
        tong += cho.len();
        if du {
            return Ok(tong);
        }
    }
}

/// Một lượt đọc hoặc ghi của một thẻ. `None` = lượt khác đang chạy thẻ này.
async fn chay(pool: &sqlx::PgPool, so: i32) -> Result<Option<Result<String, String>>, sqlx::Error> {
    let mut giu = pool.begin().await?;
    if !sqlx::query_scalar::<_, bool>("SELECT pg_try_advisory_xact_lock(hashtextextended('the_sheet', $1))").bind(so as i64).fetch_one(&mut *giu).await? {
        return Ok(None);
    }
    let Some(the) = kho::mot(pool, so).await? else { return Ok(None) };
    let the = the.the;
    let viec = async {
        match the.noi.kieu {
            KieuNoi::App => Ok(String::new()),
            KieuNoi::DocSheet => doc_ve(pool, so, &the).await,
            KieuNoi::GhiSheet => {
                let b = SheetThat::mo_tab(KHOA, &the.noi.link, &vung(&the.noi.tab)).await.map_err(|e| cau_loi(e, &the.noi.link, &the.noi.tab))?;
                ghi_ra(pool, so, &the, &b).await.map(|n| if n == 0 { "Mọi dòng đã có trên Google Sheet.".into() } else { format!("Đã ghi {n} dòng lên Google Sheet.") })
            }
        }
    };
    let kq = match tokio::time::timeout(CHO, viec).await {
        Ok(Ok(c)) => Ok(c),
        Ok(Err(Hong::Cau(c))) => Err(c),
        Ok(Err(Hong::Db(e))) => return Err(e),
        Err(_) => Err("Google không trả lời. App sẽ tự thử lại.".into()),
    };
    kho::ghi_sheet_xong(pool, so, kq.as_ref().err().map(|c| c.as_str()).unwrap_or("")).await?;
    if let Err(c) = &kq {
        tracing::warn!("Thẻ tự tạo {so}, Google Sheet: {c}");
    }
    Ok(Some(kq))
}

/// Sau khi nhập: ghi lên Sheet ở nền, người nhập không phải chờ.
pub fn ghi_nen(so: i32) {
    tokio::spawn(async move {
        if let Err(e) = chay(p(), so).await {
            tracing::error!("Thẻ tự tạo {so}, ghi Google Sheet: {e}");
        }
        // Lỗi thì để bộ lập lịch tính lại giờ thử
        crate::server::sync_schedule::wake();
    });
}

pub async fn dong_bo_ngay(_: &AuthUser, so: i32) -> Result<MutationResult, ServerFnError> {
    Ok(match chay(p(), so).await.map_err(hong)? {
        None => MutationResult::failure("Đang đọc hoặc ghi Google Sheet, đợi một chút rồi thử lại."),
        Some(Ok(message)) => MutationResult { ok: true, message, code: String::new() },
        Some(Err(c)) => MutationResult::failure(c),
    })
}

pub async fn tick(pool: &sqlx::PgPool) {
    match kho::toi_han_sheet(pool).await {
        Ok(ds) => {
            for (so, _) in ds.into_iter().filter(|d| d.1 <= 0.5) {
                if let Err(e) = chay(pool, so).await {
                    tracing::error!("Thẻ tự tạo {so}, Google Sheet: {e}");
                }
            }
        }
        Err(e) => tracing::error!("Thẻ tự tạo, tìm lượt đọc Sheet: {e}"),
    }
}

pub async fn secs_until_next(pool: &sqlx::PgPool) -> Option<f64> {
    kho::toi_han_sheet(pool).await.unwrap_or_default().into_iter().map(|d| d.1).reduce(f64::min)
}
