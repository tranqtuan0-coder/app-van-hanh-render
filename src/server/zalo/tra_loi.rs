//! Lấy số liệu cho một câu hỏi, đúng quyền của người hỏi. Số ở đây lấy cùng chỗ với các trang của app.

use chrono::{Datelike, NaiveDate};
use leptos::prelude::ServerFnError;

use super::hoi::{gon_tin, hieu, Cau};
use crate::api::auth::feature_allowed;
use crate::api::equipment::EquipmentFilter;
use crate::components::ui::day::Day;
use crate::components::ui::PeriodQuery;
use crate::server::auth::users::AuthUser;
use crate::server::auto_plan::{self, fmt_full, fmt_short, today_vn};
use crate::server::{can_xu_ly, db, equipment, maintenance_overview};
use crate::nang_luong::api::KyTin;
use crate::vat_tu::api::{Loc, VatTu};

const TRO_GIUP: &str = "Hỏi được các câu sau (gõ có dấu hay không đều được):\n\
    • việc hôm nay\n\
    • tiệc hôm nay, tiệc ngày mai, tiệc tuần này, tiệc tuần sau, tiệc 31/12\n\
    • phiếu chưa sửa\n\
    • bảo trì trễ\n\
    • tồn + tên hoặc mã vật tư. Ví dụ: tồn bóng đèn\n\
    • vật tư sắp hết\n\
    • hồ sơ sắp hết hạn\n\
    • thiết bị + tên hoặc ID. Ví dụ: thiết bị máy lạnh\n\
    • điện nước";
const KHONG_QUYEN: &str = "Bạn chưa có quyền xem mục này trong app.";
/// Số thiết bị, vật tư tối đa kể ra một lần.
const KE: usize = 10;

pub async fn tra_loi(u: &AuthUser, cau: &str) -> String {
    let c = hieu(cau, today_vn());
    match tim(u, c).await {
        Ok(d) => gon_tin(&d),
        Err(e) => {
            tracing::warn!("zalo: {e}");
            "Chưa lấy được số liệu. Thử lại sau ít phút.".into()
        }
    }
}

/// Một phần của báo cáo tự gửi (`api::zalo::NOI_DUNG`). `None` = người này không có quyền xem.
pub async fn phan(u: &AuthUser, ma: &str, ky: KyTin) -> Result<Option<Vec<String>>, ServerFnError> {
    let nay = today_vn();
    let c = match ma {
        "nang_luong" => Cau::NangLuong,
        "viec" => Cau::Viec,
        // Gửi hằng ngày: tiệc hôm nay; hằng tuần, hằng tháng: 7 ngày từ hôm nay
        "tiec" => Cau::Tiec(nay, if ky == KyTin::Ngay { nay } else { nay + chrono::Duration::days(6) }),
        "phieu" => Cau::Phieu,
        "bao_tri" => Cau::BaoTri,
        "sap_het" => Cau::SapHet,
        "ho_so" => Cau::HoSo,
        _ => return Ok(None),
    };
    if !duoc(u, &c).await? {
        return Ok(None);
    }
    match c {
        Cau::Viec => Ok(can_xu_ly::load(u).await?.map(dong_viec)),
        Cau::NangLuong => crate::nang_luong::api::tin_dinh_ky(db::pool(), ky, Day::from(nay)).await.map(Some).map_err(loi),
        c => lay(u, c).await.map(Some),
    }
}

fn loi(e: sqlx::Error) -> ServerFnError {
    ServerFnError::new(e.to_string())
}

async fn duoc(u: &AuthUser, c: &Cau) -> Result<bool, ServerFnError> {
    let quyen = match c {
        // `can_xu_ly::load` tự xét quyền từng ứng dụng
        Cau::TroGiup | Cau::KhongHieu | Cau::Viec => return Ok(true),
        Cau::Tiec(..) => "events.week",
        Cau::Phieu => "suachua.view",
        Cau::BaoTri => "maintenance.overview",
        Cau::Ton(_) | Cau::SapHet => "vattu.view",
        Cau::HoSo => "hoso.view",
        Cau::ThietBi(_) => "maintenance.equipment_view",
        Cau::NangLuong => "nangluong.overview",
    };
    feature_allowed(u, quyen).await
}

async fn tim(u: &AuthUser, c: Cau) -> Result<Vec<String>, ServerFnError> {
    if duoc(u, &c).await? { lay(u, c).await } else { Ok(vec![KHONG_QUYEN.into()]) }
}

/// Người gọi đã xét quyền bằng `duoc`.
async fn lay(u: &AuthUser, c: Cau) -> Result<Vec<String>, ServerFnError> {
    match c {
        Cau::TroGiup => Ok(vec![TRO_GIUP.into()]),
        Cau::KhongHieu => Ok(vec!["Bot chưa hiểu câu này.".into(), TRO_GIUP.into()]),
        Cau::Viec => Ok(can_xu_ly::load(u).await?.map_or_else(|| vec![KHONG_QUYEN.into()], dong_viec)),
        Cau::Tiec(tu, den) => tiec(tu, den).await,
        Cau::Phieu => phieu(u).await,
        Cau::BaoTri => bao_tri().await,
        Cau::Ton(t) => ton(t).await,
        Cau::SapHet => sap_het().await,
        Cau::HoSo => ho_so().await,
        Cau::ThietBi(t) => thiet_bi(u, t).await,
        Cau::NangLuong => nang_luong().await,
    }
}

/// Ghép các phần khác rỗng bằng " · ".
fn noi(phan: &[&str]) -> String {
    phan.iter().map(|s| s.trim()).filter(|s| !s.is_empty()).collect::<Vec<_>>().join(" · ")
}

fn dong_viec(b: crate::api::can_xu_ly::TodoBox) -> Vec<String> {
    if b.total == 0 {
        return vec!["Hôm nay không có việc cần xử lý.".into()];
    }
    let mut ra = vec![format!("Cần xử lý hôm nay: {} việc", b.total)];
    ra.extend(b.rows.iter().map(|r| format!("• {}", noi(&r.cells.iter().map(String::as_str).collect::<Vec<_>>()))));
    ra
}

async fn tiec(tu: NaiveDate, den: NaiveDate) -> Result<Vec<String>, ServerFnError> {
    let khoang = if tu == den { format!("ngày {}", fmt_full(tu)) } else { format!("{} đến {}", fmt_short(tu), fmt_full(den)) };
    // Tối đa 7 ngày, nên nằm trong một hoặc hai tuần
    let (t, s) = (tu.iso_week(), den.iso_week());
    let mut cac_ngay = crate::event_visual::api::tuan_beo(Some(t.year()), Some(t.week())).await?.days;
    if s != t {
        cac_ngay.extend(crate::event_visual::api::tuan_beo(Some(s.year()), Some(s.week())).await?.days);
    }
    let (tu, den) = (tu.to_string(), den.to_string());
    let ngay: Vec<_> = cac_ngay.iter().filter(|d| d.date >= tu && d.date <= den && !d.cards.is_empty()).collect();
    let tong: usize = ngay.iter().map(|d| d.cards.len()).sum();
    if tong == 0 {
        return Ok(vec![format!("Tiệc {khoang}: Lịch tuần không có tiệc nào.")]);
    }
    let mut ra = vec![format!("Tiệc {khoang}: {tong} tiệc")];
    for d in ngay {
        if tu != den {
            ra.push(format!("{} {} ({} tiệc)", d.label, d.display, d.cards.len()));
        }
        ra.extend(d.cards.iter().map(|c| format!("• {}", noi(&[&c.time, &c.title, &c.hall_label]))));
    }
    Ok(ra)
}

async fn phieu(u: &AuthUser) -> Result<Vec<String>, ServerFnError> {
    let [cho, dang, duyet] = crate::sua_chua::api::phieu_dang_mo(u, 500).await?;
    if cho.len() + dang.len() + duyet.len() == 0 {
        return Ok(vec!["Không có phiếu sửa chữa nào đang mở.".into()]);
    }
    let mut ra = vec![format!("Phiếu sửa chữa: {} chờ xử lý, {} đang sửa, {} chờ duyệt", cho.len(), dang.len(), duyet.len())];
    for (ten, ds) in [("Chờ xử lý", cho), ("Đang sửa", dang), ("Chờ duyệt", duyet)] {
        if ds.is_empty() {
            continue;
        }
        ra.push(format!("{ten}:"));
        ra.extend(ds.iter().map(|p| {
            let tre = if p.age_level >= 2 { "QUÁ HẠN" } else { "" };
            format!("• {}", noi(&[&p.code, &p.target, &p.description.replace('\n', " "), &p.location, tre]))
        }));
    }
    Ok(ra)
}

async fn bao_tri() -> Result<Vec<String>, ServerFnError> {
    let nay = today_vn();
    let o = maintenance_overview::load(db::pool(), PeriodQuery::default().resolve(Day::from(nay)), nay).await.map_err(loi)?;
    let mut ra = vec![format!("Bảo trì {}: {} đã làm, {} sắp đến hạn, {} trễ hạn", o.label.to_lowercase(), o.done, o.upcoming, o.late)];
    if !o.late_rows.is_empty() {
        ra.push("Trễ hạn:".into());
        ra.extend(o.late_rows.iter().map(|r| format!("• {} · {} · {}", r.code, r.name, if r.days > 0 { format!("{} ngày", r.days) } else { "đến hạn hôm nay".into() })));
    }
    if o.upcoming_total > 0 {
        ra.push(format!("7 ngày tới: {} việc", o.upcoming_total));
        ra.extend(o.upcoming_rows.iter().map(|r| format!("• {} · {} · {}", r.due, r.code, r.name)));
    }
    Ok(ra)
}

fn dong_vat_tu(v: &VatTu) -> String {
    let so = crate::vat_tu::api::viet_so;
    let con = match v.con {
        None => "chưa kiểm kê".to_string(),
        Some(c) => format!("còn {} {}", so(c), v.dvt),
    };
    let kho: Vec<String> = v.kho.iter().filter(|k| k.con != 0.0).map(|k| format!("{} {}", k.kho, so(k.con))).collect();
    let kho = if v.con.is_some() && kho.len() > 1 { format!("({})", kho.join(", ")) } else { String::new() };
    let it = v.toi_thieu.map(|t| format!("tối thiểu {}", so(t))).unwrap_or_default();
    format!("• {}", noi(&[&v.ma, &v.ten, &v.quy_cach, format!("{con} {kho}").trim(), &it]))
}

async fn ton(tim: String) -> Result<Vec<String>, ServerFnError> {
    let t = crate::vat_tu::api::tim_vat_tu(&Loc { tim: tim.clone(), trang: 1, ..Default::default() }).await?;
    if t.tong == 0 {
        return Ok(vec![format!("Không tìm thấy vật tư \"{tim}\".")]);
    }
    let mut ra = vec![format!("Vật tư \"{tim}\": {}", t.tong)];
    ra.extend(t.dong.iter().take(KE).map(dong_vat_tu));
    if t.tong > KE {
        ra.push(format!("… còn {} vật tư. Gõ tên rõ hơn.", t.tong - KE));
    }
    Ok(ra)
}

async fn sap_het() -> Result<Vec<String>, ServerFnError> {
    let theo = |muc: &str| Loc { muc: muc.into(), trang: 1, ..Default::default() };
    let (het, sap) = (theo("het"), theo("sap-het"));
    let (het, sap) = futures_util::try_join!(crate::vat_tu::api::tim_vat_tu(&het), crate::vat_tu::api::tim_vat_tu(&sap))?;
    if het.tong + sap.tong == 0 {
        return Ok(vec!["Không có vật tư nào hết hoặc sắp hết.".into()]);
    }
    let mut ra = Vec::new();
    for (ten, t) in [("Vật tư đã hết", het), ("Vật tư sắp hết", sap)] {
        if t.tong > 0 {
            ra.push(format!("{ten}: {}", t.tong));
            ra.extend(t.dong.iter().map(dong_vat_tu));
            if t.tong > t.dong.len() {
                ra.push(format!("… còn {} vật tư, xem trong app.", t.tong - t.dong.len()));
            }
        }
    }
    Ok(ra)
}

async fn ho_so() -> Result<Vec<String>, ServerFnError> {
    let l = match crate::ho_so::api::danh_sach_cho_bot().await {
        Ok(Some(l)) => l,
        Ok(None) => return Ok(vec!["Hồ sơ chưa có nguồn dữ liệu.".into()]),
        // Câu của gói Hồ sơ viết cho người dùng (chưa đồng bộ lần nào, thiếu cột...)
        Err(e) => return Ok(vec![format!("Hồ sơ chưa xem được. {}", crate::components::ui::err_text(&e))]),
    };
    let mut ra = vec![format!("Hồ sơ: {} hết hạn, {} hết hạn trong {} ngày tới, {} còn hiệu lực", l.counts.expired, l.counts.soon, l.soon_days, l.counts.valid)];
    for (ten, ma) in [("Hết hạn", "r"), ("Sắp hết hạn", "a")] {
        let ds: Vec<_> = l.rows.iter().filter(|r| r.status == ma).collect();
        if !ds.is_empty() {
            ra.push(format!("{ten}:"));
            ra.extend(ds.iter().map(|r| format!("• {}", noi(&[&r.name, &r.kind, &r.end, &r.label]))));
        }
    }
    Ok(ra)
}

async fn thiet_bi(u: &AuthUser, tim: String) -> Result<Vec<String>, ServerFnError> {
    let p = db::pool();
    let t = equipment::list(p, &EquipmentFilter { search: tim.clone(), page: 1, page_size: KE as i64, ..Default::default() }).await.map_err(loi)?;
    let Some(dau) = t.items.first() else { return Ok(vec![format!("Không tìm thấy thiết bị \"{tim}\".")]) };
    if t.total > 1 {
        let mut ra = vec![format!("Thiết bị \"{tim}\": {}", t.total)];
        ra.extend(t.items.iter().map(|e| format!("• {}", noi(&[&e.code, &e.name, e.location.as_deref().unwrap_or("")]))));
        if t.total > KE as i64 {
            ra.push(format!("… còn {} thiết bị. Gõ tên rõ hơn hoặc gõ ID.", t.total - KE as i64));
        }
        return Ok(ra);
    }
    let mut ra = vec![
        format!("{} · {}", dau.code, dau.name),
        format!("Nhóm: {}", dau.group_name),
        format!("Vị trí: {}", dau.location.as_deref().unwrap_or("chưa ghi")),
        format!("Tần suất bảo trì: {}", if dau.frequency_label.is_empty() { "chưa ghi" } else { &dau.frequency_label }),
    ];
    if feature_allowed(u, "maintenance.equipment_detail").await? {
        let nay = today_vn();
        if let Some(d) = auto_plan::load_one(p, &dau.code, nay, nay).await.map_err(loi)? {
            ra.push(format!("Bảo trì gần nhất: {}", d.last.map(fmt_full).unwrap_or_else(|| "chưa có".into())));
            if let Some(n) = d.last.and_then(|l| auto_plan::next_due(l, d.frequency_months)) {
                ra.push(format!("Lần tới: {}{}", fmt_full(n), if n < nay { " (trễ hạn)" } else { "" }));
            }
        }
    }
    Ok(ra)
}

async fn nang_luong() -> Result<Vec<String>, ServerFnError> {
    let t = crate::nang_luong::api::dung_the(db::pool(), Day::from(today_vn())).await.map_err(loi)?;
    if !t.co_nguon {
        return Ok(vec!["Năng Lượng chưa có nguồn dữ liệu.".into()]);
    }
    let so = crate::vat_tu::api::viet_so;
    let mut ra = vec![t.nhan.clone()];
    ra.extend(t.so.iter().map(|o| {
        let gia = o.gia_tri.map(|g| format!("{} {}", so(g), o.don_vi)).unwrap_or_else(|| "chưa có số liệu".into());
        let hon = match (o.gia_tri, o.ky_truoc.phan_tram) {
            (Some(_), Some(p)) if p != 0.0 => format!("{} {}% so với {}", if p > 0.0 { "tăng" } else { "giảm" }, so(p.abs()), o.ky_truoc.voi),
            _ => String::new(),
        };
        let thieu = if o.gia_tri.is_some() && o.thieu > 0 { format!("thiếu số {} ngày", o.thieu) } else { String::new() };
        format!("• {}: {}", o.ten, noi(&[&gia, &hon, &thieu]))
    }));
    Ok(ra)
}
