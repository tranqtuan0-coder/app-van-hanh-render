//! Đặt ảnh của phiếu sửa chữa vào ô của Google Sheet, thay cho link (người dùng yêu cầu 28/12/2026: dùng lại code tool Chèn ảnh vào ô,
//! không tạo file hay tab mới). Nằm ở khối ứng dụng vì cần cả gói Sửa chữa (ô nào, ảnh nào) và tool Chèn ảnh (đặt vào file).
//!
//! Mỗi lượt: đọc Sheet chọn ô → tải ảnh, ghép nhỏ → lấy bản Excel của Sheet, đặt ảnh, soát → ghi đè chính Sheet đó (link giữ nguyên)
//! → đọc lại Sheet, ô nào khác trước thì tắt và báo Admin. Giữ khóa `KHOA_SHEET` suốt lượt để không dòng nào của app bị ghi giữa chừng.

use std::sync::Mutex;
use std::time::{Duration, Instant};

use sqlx::PgPool;

use crate::server::chen_anh::tu_dong::{self, Ket, OCan};
use crate::server::chen_anh::viec::{self, KetTuDong};
use crate::server::sheets::{self, GoogleApp};
use crate::sua_chua::sync::anh_trong_o::{self as o_anh, OAnh};
use crate::sua_chua::sync::{store, Google, KHOA_SHEET};

/// Lượt tự động chỉ ghi khi Sheet không ai sửa trong bấy nhiêu giây (người đang gõ thì ghi đè sẽ mất chữ).
const YEN: i64 = 120;
/// Thời điểm được hỏi lại sau khi gặp Sheet đang có người sửa.
static HOI_LAI: Mutex<Option<Instant>> = Mutex::new(None);

enum Luot {
    Xong(String),
    DangSua,
}

/// Chạy nếu đến lượt; trả về số giây tới lượt kế tiếp (`None`: không có việc).
pub async fn tick(pool: &PgPool) -> Option<f64> {
    let s = store::load(pool).await.ok()?;
    let tra = viec::lan_da_tra(pool, &s.nguon.sheet_id).await.unwrap_or_default();
    if o_anh::da_tra_lai(pool, &tra).await.unwrap_or(false) {
        // Để lượt đồng bộ ghi link chạy ngay
        return Some(1.0);
    }
    let cho = o_anh::cho_toi_luot(pool, &s).await?;
    if cho > 0.0 {
        return Some(cho);
    }
    let hoi = HOI_LAI.lock().ok().and_then(|h| *h).map_or(Duration::ZERO, |h| h.saturating_duration_since(Instant::now()));
    if !s.anh_ngay && !hoi.is_zero() {
        return Some(hoi.as_secs_f64());
    }
    let (ok, tin) = match chay(pool, &s).await {
        Ok(Luot::Xong(m)) => (true, m),
        Ok(Luot::DangSua) => {
            if let Ok(mut h) = HOI_LAI.lock() {
                *h = Some(Instant::now() + Duration::from_secs(YEN as u64 + 10));
            }
            return Some(YEN as f64 + 10.0);
        }
        Err(m) => (false, m),
    };
    tracing::info!("sua_chua: đặt ảnh vào ô: {} - {tin}", if ok { "ok" } else { "lỗi" });
    if let Err(e) = o_anh::ghi_ket_qua(pool, ok, &tin).await {
        tracing::warn!("sua_chua: chưa ghi được kết quả đặt ảnh: {e}");
        return Some(600.0);
    }
    let s = store::load(pool).await.ok()?;
    o_anh::cho_toi_luot(pool, &s).await
}

fn db(e: sqlx::Error) -> String {
    tracing::error!("sua_chua: đặt ảnh vào ô: {e}");
    "Lỗi database.".into()
}

async fn chay(pool: &PgPool, s: &store::Settings) -> Result<Luot, String> {
    // Ghi lại cả file làm các tab khác đổi mã trang: nguồn đồng bộ khác trong cùng file sẽ hỏng
    let khac: bool = sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM sheet_sources WHERE sheet_id = $1) OR EXISTS (SELECT 1 FROM ho_so_settings WHERE $1 IN (sheet_id, hd_sheet_id))").bind(&s.nguon.sheet_id).fetch_one(pool).await.map_err(db)?;
    if khac {
        return Err("Google Sheet này còn là nguồn dữ liệu khác của app nên app không ghi lại cả file. Ảnh vẫn ghi bằng link.".into());
    }
    let g = Google::connect().await.map_err(|e| e.message(sheets::service_account_email(GoogleApp::SuaChua).as_deref()))?;
    let _mot = KHOA_SHEET.lock().await;
    let v = o_anh::lay(pool, &g, s).await.map_err(|e| e.message())?;
    if v.o.is_empty() {
        return Ok(Luot::Xong("Không có ô nào cần đặt ảnh.".into()));
    }
    let yen = if s.anh_ngay { 0 } else { YEN };
    if viec::dang_sua(GoogleApp::SuaChua, &s.nguon.sheet_id, yen).await? {
        return Ok(Luot::DangSua);
    }
    let mut can: Vec<(OAnh, OCan)> = Vec::new();
    let mut hong = 0;
    for o in v.o {
        match anh_cua_o(&g, &o).await {
            Ok(jpeg) => can.push((o.clone(), OCan { o: o.o, jpeg, thay: o.thay, chu: o.chu, doi_chieu: o.doi_chieu })),
            Err(e) => {
                tracing::warn!("sua_chua: ảnh của một ô chưa lấy được: {e}");
                hong += 1;
            }
        }
    }
    if can.is_empty() {
        return Err("Chưa lấy được ảnh nào từ Google Drive.".into());
    }
    let (o, can): (Vec<OAnh>, Vec<OCan>) = can.into_iter().unzip();
    let (ket, lan) = match viec::chen_tu_dong(pool, GoogleApp::SuaChua, &s.nguon.sheet_id, &v.tab, can, yen).await.map_err(db)?? {
        KetTuDong::DangSua => return Ok(Luot::DangSua),
        KetTuDong::Xong(k, g) => (k, g),
    };
    for (kq, chu) in [("XONG", &[Ket::Xong][..]), ("CO_ANH", &[Ket::CoAnh]), ("CO_CHU", &[Ket::CoChu, Ket::An])] {
        let anh: Vec<_> = o.iter().zip(&ket).filter(|x| chu.contains(x.1)).flat_map(|x| x.0.anh.clone()).collect();
        o_anh::danh_dau(pool, &anh, kq, lan.filter(|_| kq == "XONG")).await.map_err(db)?;
    }
    let dem = |k: Ket| ket.iter().filter(|x| **x == k).count();
    if lan.is_some() {
        let sau = g.read(&s.nguon.sheet_id, &v.tab).await.map_err(|e| format!("Đã đặt ảnh nhưng chưa đọc lại được Sheet để kiểm tra. {}", e.message(None)))?;
        let da: Vec<(u32, u32)> = o.iter().zip(&ket).filter(|x| *x.1 == Ket::Xong).map(|x| x.0.o).collect();
        if let Some(x) = o_anh::khac_nhau(&v.truoc, &sau, &da) {
            o_anh::tat(pool).await.map_err(db)?;
            return Err(format!("Đã đặt {} ô ảnh, nhưng ô {x} trên Sheet đọc ra khác trước nên app đã tắt mục này. Xem lại Sheet; cần thì vào Tool hỗ trợ › Chèn ảnh vào ô › Lịch sử, bấm Trả lại như cũ.", da.len()));
        }
    } else if dem(Ket::LechDong) == ket.len() {
        return Err("Dòng trên Sheet không khớp với phiếu nên chưa đặt ảnh nào.".into());
    }
    let mut m = format!("Đã đặt ảnh vào {} ô", dem(Ket::Xong));
    for (n, chu) in [(dem(Ket::CoAnh), "ô đã có ảnh khác, giữ nguyên"), (dem(Ket::CoChu) + dem(Ket::An), "ô có chữ riêng hoặc đang ẩn, ghi link"), (dem(Ket::LechDong), "ô chưa khớp dòng"), (hong, "ô chưa lấy được ảnh")] {
        if n > 0 {
            m += &format!(", {n} {chu}");
        }
    }
    Ok(Luot::Xong(m + if v.con { ". Còn ô khác, lượt sau làm tiếp." } else { "." }))
}

/// Tối đa 4 ảnh của ô, thu nhỏ và ghép thành một.
async fn anh_cua_o(g: &Google, o: &OAnh) -> Result<Vec<u8>, String> {
    let loi = |e: crate::sua_chua::sync::GErr| e.message(None);
    let mut anh: Vec<Vec<u8>> = Vec::new();
    for hai in o.tep[..o.tep.len().min(4)].chunks(2) {
        match hai {
            [a, b] => {
                let (a, b) = tokio::join!(g.download(a), g.download(b));
                anh.extend([a.map_err(loi)?, b.map_err(loi)?]);
            }
            _ => anh.push(g.download(&hai[0]).await.map_err(loi)?),
        }
    }
    tokio::task::spawn_blocking(move || tu_dong::ghep(&anh)).await.map_err(|e| e.to_string())?
}
