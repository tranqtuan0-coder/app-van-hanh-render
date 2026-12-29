//! Nguồn bên ngoài của báo cáo: đọc bản của Google Sheet đã đồng bộ trong database (`server/ban_sao.rs`), đọc tab của file Excel, CSV giữ cùng báo cáo. Chỉ đọc.

use std::collections::HashMap;
use std::sync::{Arc, LazyLock, Mutex};
use std::time::Instant;

use sqlx::types::Uuid;
use sqlx::PgPool;

use super::kho;
use super::nguon::GIU;
use crate::api::nhieu_bang::{TabChon, TepXem, DAU_TAM};
use crate::bao_cao::ghep::{doc_ngoai, gop_csv, gop_excel, gop_sheet};
use crate::bao_cao::ket_hop::{NguonNgoai, DAU_TEP};
use crate::bao_cao::tinh::Bang;
use crate::server::ban_sao;
use crate::server::auth::users::AuthUser;
use crate::server::nhieu_bang;
use crate::server::sheets::{self, GoogleApp};

/// Cùng khóa Google với các chỗ dán link khác (Dữ liệu chung, Chuyển đổi dữ liệu).
const KHOA: GoogleApp = GoogleApp::CommonData;

type Nho = HashMap<(String, String), (Instant, Arc<Bang>, String)>;
static NHO: LazyLock<Mutex<Nho>> = LazyLock::new(Default::default);
const GIU_TOI_DA: usize = 12;

fn he_thong(e: sqlx::Error) -> String {
    tracing::error!("Báo cáo, nguồn ngoài: {e}");
    "Lỗi hệ thống, vui lòng thử lại sau.".into()
}

/// Các tab của những link vừa dán, file vừa chọn.
pub async fn cac_tab(p: &PgPool, u: &AuthUser, links: &str) -> Vec<TepXem> {
    nhieu_bang::xem(p, KHOA, u.id, links, |_, tab, dau| nhieu_bang::nhan_chung(tab, dau)).await
}

/// Đưa một tab đã tick vào báo cáo. Đọc thử ngay để báo lỗi tại chỗ.
pub async fn them(p: &PgPool, u: &AuthUser, t: &TabChon) -> Result<NguonNgoai, String> {
    // Tab tên chung chung thì lấy tên file
    let chung = ["csv", "sheet", "trang tính", "trang"].iter().any(|d| t.tab.ten.to_lowercase().strip_prefix(d).is_some_and(|x| x.trim().chars().all(|c| c.is_ascii_digit())));
    let ten: String = if chung && !t.tep.trim().is_empty() { t.tep.trim() } else { t.tab.ten.trim() }.chars().take(80).collect();
    let mut n = NguonNgoai { ten, link: t.link.clone(), tep: t.tep.chars().take(200).collect(), tab: t.tab.ten.clone(), ..Default::default() };
    if t.link.starts_with(DAU_TAM) {
        let (ten, luoi) = nhieu_bang::doc(p, KHOA, u.id, &t.link, &t.tab.ten).await?;
        let luoi = if t.tab.ten == "CSV" { gop_csv(luoi) } else { gop_excel(luoi) };
        doc_ngoai(luoi.clone())?;
        n.link = format!("{DAU_TEP}{}", kho::giu_tep(p, u.id, &ten, &t.tab.ten, &luoi).await.map_err(he_thong)?);
        return Ok(n);
    }
    n.link = sheets::parse_sheet_input(&t.link)?;
    ban_sao::dong_bo(p, &n.link, &n.tab, true).await?;
    doc(p, &n, true).await?;
    Ok(n)
}

/// Cả bảng, chưa lọc theo kỳ, kèm giờ đồng bộ nếu là Google Sheet. `moi` = đọc lại, không dùng bản vừa giữ.
pub async fn doc(p: &PgPool, n: &NguonNgoai, moi: bool) -> Result<(Arc<Bang>, String), String> {
    let khoa = (n.link.clone(), n.tab.clone());
    if !moi {
        let nho = NHO.lock().unwrap_or_else(|e| e.into_inner());
        if let Some((_, b, luc)) = nho.get(&khoa).filter(|(luc, ..)| luc.elapsed() < GIU) {
            return Ok((b.clone(), luc.clone()));
        }
    }
    let mut luc = String::new();
    let luoi = match n.link.strip_prefix(DAU_TEP) {
        Some(id) => {
            let het = || "File này không còn giữ trong báo cáo. Chọn lại file.".to_string();
            kho::tep(p, Uuid::parse_str(id).map_err(|_| het())?).await.map_err(he_thong)?.ok_or_else(het)?
        }
        None => {
            let id = sheets::parse_sheet_input(&n.link)?;
            let b = ban_sao::hoac_dong_bo(p, &id, &n.tab, true).await?;
            luc = b.luc;
            gop_sheet(b.luoi, &b.that.unwrap_or_default())
        }
    };
    let b = tokio::task::spawn_blocking(move || doc_ngoai(luoi)).await.unwrap_or_else(|_| Err("Không đọc được bảng này.".into()))?;
    let b = Arc::new(b);
    let mut nho = NHO.lock().unwrap_or_else(|e| e.into_inner());
    nho.retain(|_, (luc, ..)| luc.elapsed() < GIU);
    if nho.len() < GIU_TOI_DA {
        nho.insert(khoa, (Instant::now(), b.clone(), luc.clone()));
    }
    Ok((b, luc))
}
