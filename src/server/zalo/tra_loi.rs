//! Lấy số liệu cho một câu hỏi, đúng quyền của người hỏi. Số ở đây lấy cùng chỗ với các trang của app.

use chrono::{Datelike, NaiveDate};
use leptos::prelude::ServerFnError;

use super::bang::{self, BangCo};
use super::hoi::{gon_tin, hieu, tach_tin, Cau};
use super::noi_dung::{self, Chon};
use crate::api::auth::feature_allowed;
use crate::api::equipment::EquipmentFilter;
use crate::api::zalo::{ZaloNoiDung, BOT_CO};
use crate::components::ui::text_fold::fold;
use crate::components::ui::day::Day;
use crate::components::ui::PeriodQuery;
use crate::event_visual::api::BeoBot;
use crate::server::auth::users::AuthUser;
use crate::server::auto_plan::{self, fmt_full, fmt_short, today_vn};
use crate::server::{can_xu_ly, db, equipment, maintenance_overview};
use crate::nang_luong::api::KyTin;
use crate::vat_tu::api::{Loc, VatTu};

const KHONG_QUYEN: &str = "Bạn chưa có quyền xem mục này trong app.";
/// Số thiết bị, vật tư tối đa kể ra một lần.
const KE: usize = 10;

const DA_TAT: &str = "Admin chưa bật nội dung này cho bot.";

async fn tro_giup(u: &AuthUser, cai: &[ZaloNoiDung], bang: &[BangCo]) -> Result<Vec<String>, ServerFnError> {
    let mut ra = vec!["Hỏi được các câu sau (gõ có dấu hay không đều được):".to_string()];
    ra.extend(BOT_CO.iter().filter(|b| noi_dung::cua(cai, b.ma).0).map(|b| format!("• {}: {}", b.ten, b.cau.join(", "))));
    let dau = ra.len();
    for b in bang {
        // Chỉ kể bảng người này xem được
        if noi_dung::cua(cai, &b.ma).0 && b.duoc(u).await? {
            ra.push(format!("• {}: {}", b.ten, b.co().cau.join(", ")));
        }
    }
    if ra.len() > dau {
        ra.insert(dau, "Tra bảng: gõ tên bảng, thêm ngày (hôm qua, tuần này, tháng 12, quý 4, năm 2026, từ 1/12 đến 15/12) và chữ cần tìm:".into());
    }
    Ok(ra)
}

/// Các tin trả lời, thường là một; phiếu BEO dài, bảng, "trợ giúp" thì có khi nhiều tin.
pub async fn tra_loi(u: &AuthUser, cau: &str) -> Vec<String> {
    match tim(u, cau).await {
        Ok((d, true)) => tach_tin(&d),
        Ok((d, false)) => vec![gon_tin(&d)],
        Err(e) => {
            tracing::warn!("zalo: {e}");
            vec!["Chưa lấy được số liệu. Thử lại sau ít phút.".into()]
        }
    }
}

/// Mã trong `BOT_CO`.
fn ma_cua(c: &Cau) -> Option<&'static str> {
    Some(match c {
        Cau::TroGiup | Cau::KhongHieu => return None,
        Cau::Viec => "viec",
        Cau::Tiec(..) | Cau::ChuaRoNgay => "tiec",
        Cau::Beo(..) => "beo",
        Cau::Phieu => "phieu",
        Cau::PhieuMa(_) => "phieu_ct",
        Cau::BaoTri => "bao_tri",
        Cau::Ton(_) => "ton",
        Cau::SapHet => "sap_het",
        Cau::HoSo => "ho_so",
        Cau::ThietBi(_) => "thiet_bi",
        Cau::NangLuong => "nang_luong",
    })
}

/// Một phần của báo cáo tự gửi (`api::zalo::NOI_DUNG`). `None` = người này không có quyền xem.
pub async fn phan(u: &AuthUser, ma: &str, ky: KyTin) -> Result<Option<Vec<String>>, ServerFnError> {
    let nay = today_vn();
    let den = if ky == KyTin::Ngay { nay } else { nay + chrono::Duration::days(6) };
    let c = match ma {
        "nang_luong" => Cau::NangLuong,
        "viec" => Cau::Viec,
        // Gửi hằng ngày: tiệc hôm nay; hằng tuần, hằng tháng: 7 ngày từ hôm nay
        "tiec" => Cau::Tiec(nay, den),
        "beo" => Cau::Beo(nay, den, String::new(), None),
        "phieu" => Cau::Phieu,
        "bao_tri" => Cau::BaoTri,
        "sap_het" => Cau::SapHet,
        "ho_so" => Cau::HoSo,
        _ => return Ok(None),
    };
    if !duoc(u, &c).await? {
        return Ok(None);
    }
    let chon = noi_dung::cua(&noi_dung::doc(db::pool()).await.map_err(loi)?, ma).1;
    match c {
        Cau::Viec => Ok(can_xu_ly::load(u).await?.map(dong_viec)),
        Cau::NangLuong => crate::nang_luong::api::tin_dinh_ky(db::pool(), ky, Day::from(nay), &bo_dong_ho(&chon)).await.map(Some).map_err(loi),
        Cau::Beo(tu, den, ..) => {
            let ds = crate::event_visual::api::beo_cho_bot(tu, den).await?;
            if ds.is_empty() {
                return Ok(Some(vec!["Chi tiết tiệc: không có phiếu BEO nào.".into()]));
            }
            Ok(Some(ds.iter().flat_map(|b| [beo_dong(b, &chon), vec![String::new()]].concat()).collect()))
        }
        c => lay(u, c, &chon).await.map(Some),
    }
}

fn loi(e: sqlx::Error) -> ServerFnError {
    ServerFnError::new(e.to_string())
}

async fn duoc(u: &AuthUser, c: &Cau) -> Result<bool, ServerFnError> {
    let quyen = match c {
        // `can_xu_ly::load` tự xét quyền từng ứng dụng
        Cau::TroGiup | Cau::KhongHieu | Cau::Viec => return Ok(true),
        Cau::Tiec(..) | Cau::ChuaRoNgay => "events.week",
        // Nội dung lấy từ phiếu BEO: cùng quyền với xem phiếu
        Cau::Beo(..) => "events.beo",
        Cau::Phieu => "suachua.view",
        Cau::PhieuMa(_) => "suachua.detail",
        Cau::BaoTri => "maintenance.overview",
        Cau::Ton(_) | Cau::SapHet => "vattu.view",
        Cau::HoSo => "hoso.view",
        Cau::ThietBi(_) => "maintenance.equipment_view",
        Cau::NangLuong => "nangluong.overview",
    };
    feature_allowed(u, quyen).await
}

/// Các dòng trả lời; `true` = dài thì tách nhiều tin, không bớt dòng.
async fn tim(u: &AuthUser, cau: &str) -> Result<(Vec<String>, bool), ServerFnError> {
    let (nay, p) = (today_vn(), db::pool());
    let (cai, ds) = futures_util::try_join!(noi_dung::doc(p), bang::doc_ds(p)).map_err(loi)?;
    if let Some((b, h)) = bang::nhan(&ds, cau, nay) {
        let (bat, chon) = noi_dung::cua(&cai, &b.ma);
        if !bat {
            return Ok((vec![DA_TAT.into()], false));
        }
        if !b.duoc(u).await? {
            return Ok((vec![KHONG_QUYEN.into()], false));
        }
        return Ok(match bang::tra(u, p, b, &h, &chon, nay).await {
            Ok(d) => (d.unwrap_or_else(|| vec![KHONG_QUYEN.into()]), true),
            // Câu của từng thẻ viết cho người dùng (chưa có nguồn, thiếu cột, quá nhiều dòng...)
            Err(e) => (vec![format!("{} chưa xem được. {}", b.ten, crate::components::ui::err_text(&e))], false),
        });
    }
    let c = hieu(cau, nay);
    let Some(ma) = ma_cua(&c) else {
        let mut ra = tro_giup(u, &cai, &ds).await?;
        if c == Cau::KhongHieu {
            ra.insert(0, "Nội dung có thể trả lời".into());
        }
        return Ok((ra, true));
    };
    let (bat, chon) = noi_dung::cua(&cai, ma);
    let nhieu_tin = matches!(c, Cau::Beo(..));
    let ra = if !bat {
        vec![DA_TAT.into()]
    } else if duoc(u, &c).await? {
        lay(u, c, &chon).await?
    } else {
        vec![KHONG_QUYEN.into()]
    };
    Ok((ra, nhieu_tin))
}

/// Người gọi đã xét quyền bằng `duoc`.
async fn lay(u: &AuthUser, c: Cau, chon: &Chon) -> Result<Vec<String>, ServerFnError> {
    match c {
        Cau::TroGiup | Cau::KhongHieu => Ok(Vec::new()),
        Cau::ChuaRoNgay => Ok(vec!["Bot chưa hiểu ngày trong câu này. Gõ được: hôm nay, ngày mai, 7 ngày tới, thứ bảy, cuối tuần, tuần sau, tháng 1, 31/12, từ 1/1 đến 5/1.".into()]),
        Cau::Viec => Ok(can_xu_ly::load(u).await?.map_or_else(|| vec![KHONG_QUYEN.into()], dong_viec)),
        Cau::Tiec(tu, den) => tiec(tu, den, chon).await,
        Cau::Beo(tu, den, chu, thu) => beo(tu, den, &chu, thu, chon).await,
        Cau::Phieu => phieu(u, chon).await,
        Cau::PhieuMa(ma) => phieu_ma(u, &ma, chon).await,
        Cau::BaoTri => bao_tri(chon).await,
        Cau::Ton(t) => ton(t, chon).await,
        Cau::SapHet => sap_het(chon).await,
        Cau::HoSo => ho_so(chon).await,
        Cau::ThietBi(t) => thiet_bi(u, t, chon).await,
        Cau::NangLuong => nang_luong(chon).await,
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

async fn tiec(tu: NaiveDate, den: NaiveDate, chon: &Chon) -> Result<Vec<String>, ServerFnError> {
    let khoang = if tu == den { format!("ngày {}", fmt_full(tu)) } else { format!("{} đến {}", fmt_short(tu), fmt_full(den)) };
    let dau = tu - chrono::Duration::days(tu.weekday().num_days_from_monday().into());
    let tuan = (0..).map(|k| dau + chrono::Duration::days(7 * k)).take_while(|d| *d <= den).map(|d| {
        let t = d.iso_week();
        crate::event_visual::api::tuan_beo(Some(t.year()), Some(t.week()))
    });
    let cac_ngay: Vec<_> = futures_util::future::try_join_all(tuan).await?.into_iter().flat_map(|t| t.days).collect();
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
        ra.extend(d.cards.iter().map(|c| format!("• {}", noi(&[chon.neu("gio", &c.time), &c.title, chon.neu("sanh", &c.hall_label)]))));
    }
    Ok(ra)
}

/// Tên các đồng hồ không gửi (tên trong Năng Lượng).
fn bo_dong_ho(chon: &Chon) -> Vec<&'static str> {
    [("dien", "Điện"), ("w_cafe", "W Cafe"), ("nuoc", "Nước")].into_iter().filter(|d| !chon.co(d.0)).map(|d| d.1).collect()
}

fn beo_ten(b: &BeoBot) -> String {
    noi(&[&b.loai, &b.ten])
}

/// Từng chi tiết của phiếu: (mã trong `BOT_CO`, tên, nội dung).
fn beo_o(b: &BeoBot) -> [(&'static str, &'static str, String); 14] {
    let khach = match (b.khach, b.khach_du_phong) {
        (None, None) => String::new(),
        (k, None | Some(0)) => k.map(|k| k.to_string()).unwrap_or_default(),
        (k, Some(d)) => format!("{} đảm bảo, {d} dự phòng", k.unwrap_or(0)),
    };
    let hop_dong = if b.hop_dong.is_empty() { String::new() } else { format!("{}, lần sửa {}", b.hop_dong, b.lan) };
    [
        ("vi_tri", "Vị trí", b.vi_tri.clone()),
        ("gio", "Giờ sự kiện", b.gio.clone()),
        ("setup", "Giờ set up", b.setup.clone()),
        ("khach", "Số khách", khach),
        ("cu_the", "Cụ thể", b.cu_the.clone()),
        ("thuc_don", "Thực đơn", b.thuc_don.clone()),
        ("thuc_uong", "Thức uống", b.thuc_uong.clone()),
        ("sap_xep", "Sắp xếp", b.sap_xep.clone()),
        ("phuc_vu", "Hình thức phục vụ", b.phuc_vu.clone()),
        ("ky_thuat", "Kỹ thuật", b.ky_thuat.clone()),
        ("so_tam", "Số tấm", b.so_tam.clone()),
        ("bieu_ngu", "Biểu ngữ & phông màn", b.bieu_ngu.clone()),
        ("huong_dan", "Thông tin hướng dẫn", b.huong_dan.clone()),
        ("hop_dong", "Hợp đồng", hop_dong),
    ]
}

fn beo_dong(b: &BeoBot, chon: &Chon) -> Vec<String> {
    let mut ra = vec![format!("{} · {}", fmt_full(b.ngay), beo_ten(b)).to_uppercase()];
    for (ct, nhan, chu) in beo_o(b) {
        let chu = chu.trim();
        // Phiếu không ghi thì không kể
        if chon.co(ct) && !chu.is_empty() {
            ra.push(if chu.contains('\n') { format!("▪ {nhan}:\n{chu}") } else { format!("▪ {nhan}: {chu}") });
        }
    }
    ra
}

/// Phiếu BEO thành bảng, để so với lần trước. Cột đầu chỉ để nhận ra phiếu.
pub(super) async fn bang_beo(tu: NaiveDate, den: NaiveDate) -> Result<crate::server::export::Table, ServerFnError> {
    let ds = crate::event_visual::api::beo_cho_bot(tu, den).await?;
    let mut headers = vec![bang::COT_AN.to_string(), "Ngày".into(), "Tiệc".into()];
    headers.extend(BOT_CO.iter().filter(|b| b.ma == "beo").flat_map(|b| b.chi_tiet).map(|c| c.1.to_string()));
    let rows = ds.iter().map(|b| [b.id.to_string(), fmt_full(b.ngay), beo_ten(b)].into_iter().chain(beo_o(b).into_iter().map(|o| o.2)).collect()).collect();
    Ok(crate::server::export::Table { sheet_name: String::new(), preamble: vec![], headers, rows, widths: vec![], centered_from: None, number_cols: vec![] })
}

async fn beo(tu: NaiveDate, den: NaiveDate, tim: &str, thu: Option<usize>, chon: &Chon) -> Result<Vec<String>, ServerFnError> {
    let khoang = if tu == den { format!("ngày {}", fmt_full(tu)) } else { format!("{} đến {}", fmt_short(tu), fmt_full(den)) };
    let ds: Vec<BeoBot> = crate::event_visual::api::beo_cho_bot(tu, den)
        .await?
        .into_iter()
        .filter(|b| {
            let co = fold(&format!("{} {}", beo_ten(b), b.vi_tri));
            // Theo từng từ: "a" chỉ khớp tên có chữ A đứng riêng, "fel" khớp Felix
            let tu: Vec<&str> = co.split(|c: char| !c.is_alphanumeric()).collect();
            tim.split(|c: char| !c.is_alphanumeric()).filter(|t| !t.is_empty()).all(|t| tu.iter().any(|x| *x == t || (t.len() > 2 && x.starts_with(t))))
        })
        .collect();
    if ds.is_empty() {
        return Ok(vec![if tim.is_empty() { format!("Không có phiếu BEO nào {khoang}.") } else { format!("Không có phiếu BEO nào {khoang} có \"{tim}\" trong tên tiệc hoặc sảnh.") }]);
    }
    if let Some(b) = thu.and_then(|n| ds.get(n.checked_sub(1)?)).or(if ds.len() == 1 && thu.is_none() { ds.first() } else { None }) {
        return Ok(beo_dong(b, chon));
    }
    let mut ra = vec![format!("Có {} phiếu BEO {khoang}. Gõ lại câu vừa hỏi, thêm \"số 1\", \"số 2\"… để xem từng phiếu:", ds.len())];
    ra.extend(ds.iter().enumerate().map(|(i, b)| format!("{}. {}", i + 1, noi(&[&fmt_short(b.ngay), &b.gio, &beo_ten(b), &b.vi_tri.replace('\n', " ")]))));
    Ok(ra)
}

async fn phieu_ma(u: &AuthUser, ma: &str, chon: &Chon) -> Result<Vec<String>, ServerFnError> {
    use crate::sua_chua::api::{ten_trang_thai, ten_uu_tien};
    let Some(p) = crate::sua_chua::bao_cao::phieu_theo_ma(u, ma).await? else {
        return Ok(vec![format!("Không thấy phiếu nào có mã {ma}, hoặc bạn không được xem phiếu này. Gõ \"phiếu chưa sửa\" hoặc \"phiếu báo tháng này\" để xem mã.")]);
    };
    let mut ra = vec![format!("{} · {}", p.code, p.target)];
    let phan_hoi = p.reply.as_ref().map(|r| format!("{}: {}", r.head, r.text)).unwrap_or_default();
    for (ct, nhan, chu) in [
        ("trang_thai", "Trạng thái", noi(&[ten_trang_thai(&p.status, p.confirm_status.as_deref()), &p.closed_at.as_deref().map(|l| format!("đóng {l}")).unwrap_or_default()])),
        ("mo_ta", "Mô tả", p.description.clone()),
        ("vi_tri", "Vị trí", p.location.clone()),
        ("so_luong", "Số lượng", format!("{} {}", p.quantity, p.unit)),
        ("uu_tien", "Mức ưu tiên", ten_uu_tien(&p.priority).to_string()),
        ("nguoi_bao", "Người báo", noi(&[&p.requester, &p.department, &p.reported_at])),
        ("nguoi_nhan", "Người nhận sửa", noi(&[p.claimer.as_deref().unwrap_or(""), p.claimed_at.as_deref().unwrap_or("")])),
        ("phan_hoi", "Phản hồi", phan_hoi),
    ] {
        if chon.co(ct) && !chu.trim().is_empty() {
            ra.push(format!("▪ {nhan}: {}", chu.trim()));
        }
    }
    Ok(ra)
}

async fn phieu(u: &AuthUser, chon: &Chon) -> Result<Vec<String>, ServerFnError> {
    let [cho, dang, duyet] = crate::sua_chua::api::phieu_dang_mo(u, 500).await?;
    if cho.len() + dang.len() + duyet.len() == 0 {
        return Ok(vec!["Không có phiếu sửa chữa nào đang mở.".into()]);
    }
    let dem = [("cho", cho.len(), "chờ xử lý"), ("dang", dang.len(), "đang sửa"), ("duyet", duyet.len(), "chờ duyệt")];
    let dem = dem.iter().filter(|d| chon.co(d.0)).map(|d| format!("{} {}", d.1, d.2)).collect::<Vec<_>>().join(", ");
    let mut ra = vec![if dem.is_empty() { "Phiếu sửa chữa: chưa chọn loại phiếu nào để gửi.".into() } else { format!("Phiếu sửa chữa: {dem}") }];
    for (ct, ten, ds) in [("cho", "Chờ xử lý", cho), ("dang", "Đang sửa", dang), ("duyet", "Chờ duyệt", duyet)] {
        if ds.is_empty() || !chon.co(ct) {
            continue;
        }
        ra.push(format!("{ten}:"));
        ra.extend(ds.iter().map(|p| {
            let tre = if p.age_level >= 2 && chon.co("qua_han") { "QUÁ HẠN" } else { "" };
            format!("• {}", noi(&[&p.code, &p.target, chon.neu("mo_ta", &p.description.replace('\n', " ")), chon.neu("vi_tri", &p.location), tre]))
        }));
    }
    Ok(ra)
}

async fn bao_tri(chon: &Chon) -> Result<Vec<String>, ServerFnError> {
    let nay = today_vn();
    let o = maintenance_overview::load(db::pool(), PeriodQuery::default().resolve(Day::from(nay)), nay).await.map_err(loi)?;
    let mut ra = vec![format!("Bảo trì {}: {} đã làm, {} sắp đến hạn, {} trễ hạn", o.label.to_lowercase(), o.done, o.upcoming, o.late)];
    if !o.late_rows.is_empty() && chon.co("tre") {
        ra.push("Trễ hạn:".into());
        ra.extend(o.late_rows.iter().map(|r| format!("• {} · {} · {}", r.code, r.name, if r.days > 0 { format!("{} ngày", r.days) } else { "đến hạn hôm nay".into() })));
    }
    if o.upcoming_total > 0 && chon.co("sap_toi") {
        ra.push(format!("7 ngày tới: {} việc", o.upcoming_total));
        ra.extend(o.upcoming_rows.iter().map(|r| format!("• {} · {} · {}", r.due, r.code, r.name)));
    }
    Ok(ra)
}

fn dong_vat_tu(v: &VatTu, chon: &Chon) -> String {
    let so = crate::vat_tu::api::viet_so;
    let con = match v.con {
        None => "chưa kiểm kê".to_string(),
        Some(c) => format!("còn {} {}", so(c), v.dvt),
    };
    let kho: Vec<String> = v.kho.iter().filter(|k| k.con != 0.0).map(|k| format!("{} {}", k.kho, so(k.con))).collect();
    let kho = if chon.co("kho") && v.con.is_some() && kho.len() > 1 { format!("({})", kho.join(", ")) } else { String::new() };
    let it = v.toi_thieu.map(|t| format!("tối thiểu {}", so(t))).unwrap_or_default();
    format!("• {}", noi(&[chon.neu("ma", &v.ma), &v.ten, chon.neu("quy_cach", &v.quy_cach), format!("{con} {kho}").trim(), chon.neu("toi_thieu", &it)]))
}

async fn ton(tim: String, chon: &Chon) -> Result<Vec<String>, ServerFnError> {
    let t = crate::vat_tu::api::tim_vat_tu(&Loc { tim: tim.clone(), trang: 1, ..Default::default() }).await?;
    if t.tong == 0 {
        return Ok(vec![format!("Không tìm thấy vật tư \"{tim}\".")]);
    }
    let mut ra = vec![format!("Vật tư \"{tim}\": {}", t.tong)];
    ra.extend(t.dong.iter().take(KE).map(|v| dong_vat_tu(v, chon)));
    if t.tong > KE {
        ra.push(format!("… còn {} vật tư. Gõ tên rõ hơn.", t.tong - KE));
    }
    Ok(ra)
}

async fn sap_het(chon: &Chon) -> Result<Vec<String>, ServerFnError> {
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
            ra.extend(t.dong.iter().map(|v| dong_vat_tu(v, chon)));
            if t.tong > t.dong.len() {
                ra.push(format!("… còn {} vật tư, xem trong app.", t.tong - t.dong.len()));
            }
        }
    }
    Ok(ra)
}

async fn ho_so(chon: &Chon) -> Result<Vec<String>, ServerFnError> {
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
            ra.extend(ds.iter().map(|r| format!("• {}", noi(&[&r.name, chon.neu("loai", &r.kind), chon.neu("ngay", &r.end), chon.neu("con", &r.label)]))));
        }
    }
    Ok(ra)
}

async fn thiet_bi(u: &AuthUser, tim: String, chon: &Chon) -> Result<Vec<String>, ServerFnError> {
    let p = db::pool();
    let t = equipment::list(p, &EquipmentFilter { search: tim.clone(), page: 1, page_size: KE as i64, ..Default::default() }).await.map_err(loi)?;
    let Some(dau) = t.items.first() else { return Ok(vec![format!("Không tìm thấy thiết bị \"{tim}\".")]) };
    if t.total > 1 {
        let mut ra = vec![format!("Thiết bị \"{tim}\": {}", t.total)];
        ra.extend(t.items.iter().map(|e| format!("• {}", noi(&[&e.code, &e.name, chon.neu("vi_tri", e.location.as_deref().unwrap_or(""))]))));
        if t.total > KE as i64 {
            ra.push(format!("… còn {} thiết bị. Gõ tên rõ hơn hoặc gõ ID.", t.total - KE as i64));
        }
        return Ok(ra);
    }
    let mut ra = vec![format!("{} · {}", dau.code, dau.name)];
    let tan_suat = if dau.frequency_label.is_empty() { "chưa ghi" } else { &dau.frequency_label };
    for (ct, ten, gia) in [("nhom", "Nhóm", dau.group_name.as_str()), ("vi_tri", "Vị trí", dau.location.as_deref().unwrap_or("chưa ghi")), ("tan_suat", "Tần suất bảo trì", tan_suat)] {
        if chon.co(ct) {
            ra.push(format!("{ten}: {gia}"));
        }
    }
    if chon.co("bao_tri") && feature_allowed(u, "maintenance.equipment_detail").await? {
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

async fn nang_luong(chon: &Chon) -> Result<Vec<String>, ServerFnError> {
    let t = crate::nang_luong::api::dung_the(db::pool(), Day::from(today_vn())).await.map_err(loi)?;
    if !t.co_nguon {
        return Ok(vec!["Năng Lượng chưa có nguồn dữ liệu.".into()]);
    }
    let so = crate::vat_tu::api::viet_so;
    let mut ra = vec![t.nhan.clone()];
    let bo = bo_dong_ho(chon);
    ra.extend(t.so.iter().filter(|o| !bo.contains(&o.ten.as_str())).map(|o| {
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
