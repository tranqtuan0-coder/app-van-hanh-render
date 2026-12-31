//! Tra cứu mọi bảng số liệu của app (người dùng 31/12/2026: "trong app có thông tin gì thì bot có thể trả lời thông tin đó").
//! Câu hỏi: tên bảng, thêm ngày hoặc kỳ, thêm chữ để lọc. Số lấy từ bảng xuất file của từng thẻ nên khớp với thẻ; chi tiết chọn được là các
//! cột của bảng đó. Thẻ tự tạo và danh sách của Dữ liệu chung tự có mặt ở đây.

use chrono::{Datelike, Duration, NaiveDate};
use leptos::prelude::ServerFnError;
use sqlx::types::Uuid;
use sqlx::PgPool;

use super::hoi::{bo_cum, cac_tu, hieu, khoang_ngay, Cau};
use super::noi_dung::Chon;
use crate::api::auth::feature_allowed;
use crate::api::export::ExportParams;
use crate::api::zalo::{ZaloCo, BOT_CO};
use crate::components::ui::day::parse_dmy;
use crate::components::ui::period::{Ky, Period};
use crate::components::ui::text_fold::fold;
use crate::nang_luong::cot::FILES;
use crate::server::auth::users::AuthUser;
use crate::server::auto_plan::fmt_full;
use crate::server::export::data::{self, ExportError};
use crate::server::export::Table;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Nguon {
    /// Bộ số của thẻ Báo cáo, đọc từng tháng
    ThangBaoCao,
    /// Bộ số của thẻ Báo cáo, danh sách hiện tại
    HienTai,
    LsBaoTri,
    LsSuaChua,
    Phieu,
    KiemKe,
    Ccdc,
    HuongDan,
    Dlc(Uuid),
    BaoCao,
    ThietBi,
    /// Phiếu BEO: chỉ dùng cho tự báo, câu hỏi về BEO có lời trả lời riêng
    Beo,
}

/// Câu hỏi không nói ngày thì lấy khoảng nào.
#[derive(Clone, Copy, Debug, PartialEq)]
enum MacDinh {
    /// Bảng không theo ngày
    Khong,
    /// 30 ngày qua; có chữ lọc thì 12 tháng qua
    VuaQua,
    /// Tháng này; có chữ lọc thì từ đầu tháng tới 12 tháng sau
    SapToi,
    ThangNay,
    HomNay,
    /// Không nói ngày thì không phải hỏi bảng này
    PhaiCo,
}

#[derive(Clone, Debug)]
pub(super) struct BangCo {
    pub ma: String,
    pub ten: String,
    /// Câu mở đầu, đã bỏ dấu
    goi: Vec<String>,
    cau: Vec<String>,
    the: String,
    quyen: Vec<String>,
    nguon: Nguon,
    khoa: String,
    mac: MacDinh,
}

impl BangCo {
    pub fn co(&self) -> ZaloCo {
        ZaloCo { ma: self.ma.clone(), ten: self.ten.clone(), cau: self.cau.clone(), nguon: self.the.clone(), chi_tiet: Vec::new(), bang: true }
    }

    pub async fn duoc(&self, u: &AuthUser) -> Result<bool, ServerFnError> {
        for q in &self.quyen {
            if !feature_allowed(u, q).await? {
                return Ok(false);
            }
        }
        Ok(true)
    }
}

fn gon(s: &str) -> String {
    cac_tu(s).into_iter().map(|t| t.1).collect::<Vec<_>>().join(" ")
}

/// Gõ thẳng tên thẻ tự tạo là đủ: không trùng tên bảng, câu mẫu có sẵn; tên ngắn thì bot cũng chưa hiểu theo nghĩa khác.
fn ten_rieng(ten: &str, v: &[BangCo], nay: NaiveDate) -> bool {
    let g = gon(ten);
    let trung = v.iter().any(|x| x.goi.contains(&g)) || BOT_CO.iter().flat_map(|b| b.cau).any(|c| format!("{} ", gon(c)).starts_with(&format!("{g} ")));
    !g.is_empty() && !trung && (g.split(' ').count() >= 3 || hieu(ten, nay) == Cau::KhongHieu)
}

/// Mọi bảng hỏi được. `dlc` = danh sách của Dữ liệu chung.
fn moi_bang(dlc: &[(Uuid, String)]) -> Vec<BangCo> {
    let b = |ma: &str, ten: &str, goi: &[&str], cau: &[&str], the: &str, quyen: &[&str], nguon, khoa: &str, mac| BangCo {
        ma: format!("bang.{ma}"),
        ten: ten.into(),
        goi: goi.iter().map(|g| gon(g)).collect(),
        cau: cau.iter().map(|c| c.to_string()).collect(),
        the: the.into(),
        quyen: quyen.iter().map(|q| q.to_string()).collect(),
        nguon,
        khoa: khoa.into(),
        mac,
    };
    use MacDinh::*;
    let mut v: Vec<BangCo> = FILES
        .iter()
        .map(|f| {
            let t = f.ten.to_lowercase();
            b(f.feature, &format!("{} từng ngày", f.ten), &[f.ten], &[&format!("{t} hôm qua"), &format!("{t} tháng này")], "Năng Lượng", &[f.feature], Nguon::ThangBaoCao, f.feature, PhaiCo)
        })
        .collect();
    let bt = "Bảo trì";
    v.extend([
        b("thiet_bi", "Danh sách thiết bị", &["danh sách thiết bị"], &["danh sách thiết bị", "danh sách thiết bị máy lạnh"], bt, &["maintenance.equipment_view"], Nguon::ThietBi, "", Khong),
        b("kh_bao_tri", "Kế hoạch bảo trì", &["kế hoạch bảo trì", "lịch bảo trì"], &["kế hoạch bảo trì tháng này", "kế hoạch bảo trì máy lạnh"], bt, &["maintenance.overview"], Nguon::ThangBaoCao, "baotri.viec", SapToi),
        b("ls_bao_tri", "Lịch sử bảo trì", &["lịch sử bảo trì", "đã bảo trì"], &["lịch sử bảo trì tháng này", "lịch sử bảo trì máy lạnh"], bt, &["maintenance.history_view"], Nguon::LsBaoTri, "", VuaQua),
        b("ls_sua_chua", "Lịch sử sửa chữa", &["lịch sử sửa chữa", "đã sửa chữa"], &["lịch sử sửa chữa tháng này", "lịch sử sửa chữa máy bơm"], bt, &["maintenance.repairs"], Nguon::LsSuaChua, "", VuaQua),
        b("phieu", "Phiếu báo sửa chữa, kể cả đã đóng", &["phiếu báo", "phiếu sửa chữa"], &["phiếu báo tháng này", "phiếu báo máy lạnh"], "Sửa chữa", &["suachua.view"], Nguon::Phieu, "", VuaQua),
        b("lich_thang", "Lịch tháng (từ Google Sheet)", &["lịch"], &["lịch tháng này", "lịch tháng 1 felix"], "Lịch tiệc", &["events.month"], Nguon::ThangBaoCao, "events.tiec", PhaiCo),
        b("ccdc", "CHECKS-CC-DC", &["checks-cc-dc", "cc-dc", "ccdc"], &["ccdc hôm nay", "ccdc tháng này ghế"], "Lịch tiệc", &["events.ccdc"], Nguon::Ccdc, "", HomNay),
        b("vat_tu", "Danh sách vật tư", &["danh sách vật tư"], &["danh sách vật tư", "danh sách vật tư bóng đèn"], "Vật tư", &["vattu.view"], Nguon::HienTai, "vattu.ton", Khong),
        b("nhap_xuat", "Nhập, xuất kho", &["nhập xuất", "phiếu nhập xuất", "lịch sử nhập xuất"], &["nhập xuất tháng này", "nhập xuất bóng đèn"], "Vật tư", &["vattu.phieu"], Nguon::ThangBaoCao, "vattu.nhap_xuat", VuaQua),
        b("kiem_ke", "Kiểm kê", &["kiểm kê"], &["kiểm kê tháng này", "kiểm kê bóng đèn"], "Vật tư", &["vattu.kiem", "vattu.view"], Nguon::KiemKe, "", ThangNay),
        b("ho_so", "Danh sách hồ sơ", &["danh sách hồ sơ", "hồ sơ"], &["danh sách hồ sơ", "hồ sơ thang máy"], "Hồ sơ", &["hoso.view"], Nguon::HienTai, "hoso.danh_sach", Khong),
        b("huong_dan", "Hướng dẫn vận hành", &["hướng dẫn vận hành", "hướng dẫn"], &["hướng dẫn vận hành", "hướng dẫn máy phát"], "Hồ sơ", &["hoso.guide"], Nguon::HuongDan, "", Khong),
        b("bao_cao", "Danh sách báo cáo", &["danh sách báo cáo", "báo cáo"], &["danh sách báo cáo"], "Báo cáo", &["baocao.xem"], Nguon::BaoCao, "", Khong),
    ]);
    let nay = NaiveDate::from_ymd_opt(2026, 1, 1).unwrap_or_default();
    for t in &crate::giao_dien::dang().the_moi {
        let (thuong, xem) = (t.ten.to_lowercase(), format!("{}.view", t.khoa));
        // Tên thẻ trùng một câu bot đã hiểu theo nghĩa khác thì phải gõ thêm chữ "thẻ"
        let rieng = ten_rieng(&t.ten, &v, nay);
        let mau = if rieng { thuong.clone() } else { format!("thẻ {thuong}") };
        let mut x = b(&format!("{}.dong", t.khoa), &t.ten, &[&format!("thẻ {thuong}")], &[&format!("{mau} tháng này"), &format!("{mau} + chữ cần tìm")], &t.ten, &[&xem], Nguon::ThangBaoCao, &format!("{}.dong", t.khoa), VuaQua);
        if rieng {
            x.goi.push(gon(&t.ten));
        }
        v.push(x);
    }
    for (id, ten) in dlc {
        let mau = format!("dữ liệu chung {}", ten.to_lowercase());
        v.push(b(&format!("dlc.{id}"), &format!("Dữ liệu chung: {ten}"), &[&mau], &[&mau, &format!("{mau} + chữ cần tìm")], "Dữ liệu chung", &["tool.dlc"], Nguon::Dlc(*id), "", Khong));
    }
    v
}

/// Phiếu BEO, để tự báo khi có phiếu mới hoặc phiếu cập nhật.
pub(super) fn beo() -> BangCo {
    BangCo {
        ma: "beo".into(),
        ten: "Phiếu BEO".into(),
        goi: Vec::new(),
        cau: Vec::new(),
        the: "Lịch tiệc".into(),
        quyen: vec!["events.beo".into()],
        nguon: Nguon::Beo,
        khoa: String::new(),
        mac: MacDinh::SapToi,
    }
}

pub(super) async fn doc_ds(p: &PgPool) -> Result<Vec<BangCo>, sqlx::Error> {
    Ok(moi_bang(&crate::server::du_lieu_chung::danh_sach::ten(p).await?))
}

/// Câu hỏi về một bảng.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Hoi {
    pub khoang: Option<(NaiveDate, NaiveDate)>,
    /// Chữ để lọc, đã bỏ dấu
    pub tim: String,
    pub trang: usize,
    /// Xem đủ chi tiết dòng thứ mấy
    pub dong: Option<usize>,
}

/// Khoảng dài nhất đọc một lần: 12 tháng.
const DAI: i64 = 366;

fn thang_cua(nam: i32, tu: u32, so: u32) -> Option<(NaiveDate, NaiveDate)> {
    let a = NaiveDate::from_ymd_opt(nam, tu, 1)?;
    Some((a, a.checked_add_months(chrono::Months::new(so))? - Duration::days(1)))
}

/// "năm 2026", "năm nay", "quý 4", "quý 4/2026", "tháng 12/2026", "tháng 12 năm 2026": bỏ khỏi `tu`, trả khoảng ngày.
fn ky_dai(tu: &mut Vec<(&str, String)>, nay: NaiveDate) -> Option<(NaiveDate, NaiveDate)> {
    let nam_so = |t: &str| t.parse::<i32>().ok().filter(|n| (2000..2100).contains(n));
    let nam_chu = |t: &str| match t {
        "nay" => Some(nay.year()),
        "ngoai" | "truoc" => Some(nay.year() - 1),
        "sau" | "toi" => Some(nay.year() + 1),
        _ => nam_so(t),
    };
    for i in 0..tu.len().saturating_sub(1) {
        let (a, b) = (tu[i].1.clone(), tu[i + 1].1.clone());
        if a == "nam" {
            // "tháng 12 năm 2026", "quý 4 năm 2026" xử lý ở dưới, từ chữ tháng, quý
            if let Some(n) = nam_chu(&b).filter(|_| i < 2 || !["thang", "quy"].contains(&tu[i - 2].1.as_str())) {
                tu.drain(i..i + 2);
                return thang_cua(n, 1, 12);
            }
        }
        if a != "thang" && a != "quy" {
            continue;
        }
        let quy_nay = nay.month0() / 3 + 1;
        let lech = |n: i32| {
            let k = nay.year() * 4 + quy_nay as i32 - 1 + n;
            (k.div_euclid(4), k.rem_euclid(4) as u32 + 1)
        };
        let (so, nam) = b.split_once('/').map_or((b.as_str(), None), |(s, n)| (s, nam_so(n)));
        let sau = if tu.get(i + 2).is_some_and(|t| t.1 == "nam") { tu.get(i + 3).and_then(|t| nam_chu(&t.1)) } else { None };
        let mut dai = if sau.is_some() { 4 } else { 2 };
        let (nam, so) = match (a.as_str(), so.parse::<u32>().ok(), nam.or(sau)) {
            ("quy", None, _) => match b.as_str() {
                "nay" => lech(0),
                "truoc" => lech(-1),
                "sau" | "toi" => lech(1),
                _ => continue,
            },
            (_, Some(s), Some(n)) => (n, s),
            ("quy", Some(s), None) => (nay.year(), s),
            // "tháng 1" không nói năm: `khoang_ngay` lo
            _ => continue,
        };
        dai = dai.min(tu.len() - i);
        let kq = if a == "quy" { (1..=4).contains(&so).then(|| thang_cua(nam, 3 * so - 2, 3)).flatten() } else { thang_cua(nam, so, 1) };
        if kq.is_some() {
            tu.drain(i..i + dai);
            return kq;
        }
    }
    None
}

/// Câu này hỏi bảng nào; `None` = không phải câu hỏi bảng.
pub(super) fn nhan<'a>(ds: &'a [BangCo], cau: &str, nay: NaiveDate) -> Option<(&'a BangCo, Hoi)> {
    let mut tu = cac_tu(cau);
    const MO: [&[&str]; 9] = [&["gui"], &["xem"], &["tim"], &["cho", "toi"], &["cho", "anh"], &["cho", "em"], &["thong", "tin"], &["so", "lieu"], &["chi", "tiet"]];
    let (b, dai) = loop {
        let chu = format!("{} ", tu.iter().map(|t| t.1.as_str()).collect::<Vec<_>>().join(" "));
        let hop = ds.iter().flat_map(|b| b.goi.iter().map(move |g| (b, g))).filter(|(_, g)| chu.starts_with(&format!("{g} "))).max_by_key(|(_, g)| g.len());
        if let Some((b, g)) = hop {
            break (b, g.split(' ').count());
        }
        let bo = MO.iter().find(|m| tu.len() >= m.len() && m.iter().zip(&tu).all(|(a, t)| *a == t.1))?;
        tu.drain(..bo.len());
    };
    tu.drain(..dai);
    // "trang 2", "dòng 3" ở cuối câu
    let cuoi = |tu: &mut Vec<(&str, String)>, chu: &str| {
        let n = tu.len().checked_sub(2)?;
        let so = tu[n + 1].1.parse::<usize>().ok().filter(|s| *s > 0 && tu[n].1 == chu)?;
        tu.truncate(n);
        Some(so)
    };
    let dong = cuoi(&mut tu, "dong");
    let trang = cuoi(&mut tu, "trang").unwrap_or(1);
    let nguyen: Vec<String> = tu.iter().map(|t| t.1.clone()).collect();
    let co_ngay = b.mac != MacDinh::Khong;
    let (khoang, con) = if co_ngay {
        match ky_dai(&mut tu, nay) {
            Some(k) => (Some(k), tu.iter().map(|t| t.1.as_str()).collect::<Vec<_>>().join(" ")),
            None => khoang_ngay(&tu, nay, DAI),
        }
    } else {
        (None, tu.iter().map(|t| t.1.as_str()).collect::<Vec<_>>().join(" "))
    };
    // "lịch sử bảo trì 7 ngày": bảng nói chuyện đã qua thì tính lùi
    let dem_ngay = nguyen.windows(2).any(|t| ["ngay", "tuan"].contains(&t[1].as_str()) && t[0].chars().all(|c| c.is_ascii_digit()));
    let khoang = khoang.map(|(a, z)| if b.mac == MacDinh::VuaQua && dem_ngay && a == nay { (nay - (z - a), nay) } else { (a, z) });
    let mut chu = format!(" {con} ");
    for c in ["cho toi", "cho anh", "cho em", "cua", "ve"] {
        bo_cum(&mut chu, c);
    }
    let tim = chu.trim().to_string();
    let hop = match (b.nguon, b.mac) {
        // "điện nước", "điện": câu trả lời chung của Năng lượng
        (Nguon::ThangBaoCao, MacDinh::PhaiCo) if b.khoa != "events.tiec" => khoang.is_some() && tim.is_empty(),
        // "lịch tiệc hôm nay" là Lịch tuần, đã có câu trả lời riêng
        (_, MacDinh::PhaiCo) => khoang.is_some() && !tim.split(' ').any(|t| t == "tiec"),
        // "hồ sơ sắp hết hạn"
        (Nguon::HienTai, _) if b.khoa == "hoso.danh_sach" => !(tim.is_empty() && dai < 4) && !tim.starts_with("sap het") && !tim.starts_with("het han"),
        // Gõ "hướng dẫn" trống là hỏi cách dùng bot
        (Nguon::HuongDan, _) => !(tim.is_empty() && dai < 4),
        // "phiếu sửa chữa SC-2026-000001"
        (Nguon::Phieu, _) => khoang.is_some() || tim.is_empty() || tim.contains(' ') || !tim.chars().any(|c| c.is_ascii_digit()),
        _ => true,
    };
    hop.then_some((b, Hoi { khoang, tim, trang, dong }))
}

/// Dòng một trang.
const MOI_TRANG: usize = 10;
const O_DAI: usize = 160;

fn cot_ngay(t: &Table) -> Option<usize> {
    (0..t.headers.len()).find(|i| {
        let gt: Vec<&str> = t.rows.iter().filter_map(|r| r.get(*i)).map(|s| s.trim()).filter(|s| !s.is_empty()).take(200).collect();
        !gt.is_empty() && gt.iter().filter(|g| ngay_cua(g).is_some()).count() * 10 >= gt.len() * 9
    })
}

fn ngay_cua(s: &str) -> Option<NaiveDate> {
    let d = parse_dmy(s.split_whitespace().next()?)?;
    NaiveDate::from_ymd_opt(d.year, d.month, d.day)
}

fn khop(dong: &[String], tim: &str) -> bool {
    let co = fold(&dong.join(" "));
    let tu: Vec<&str> = co.split(|c: char| !c.is_alphanumeric()).collect();
    // Theo từng từ: "a" chỉ khớp chữ A đứng riêng, "bong" khớp "bóng"
    tim.split(|c: char| !c.is_alphanumeric()).filter(|t| !t.is_empty()).all(|t| tu.iter().any(|x| *x == t || (t.len() > 2 && x.starts_with(t))))
}

fn khoang_mac_dinh(b: &BangCo, h: &Hoi, nay: NaiveDate) -> Option<(NaiveDate, NaiveDate)> {
    let thang = thang_cua(nay.year(), nay.month(), 1);
    h.khoang.or(match b.mac {
        MacDinh::Khong | MacDinh::PhaiCo => None,
        MacDinh::VuaQua => Some((nay - Duration::days(if h.tim.is_empty() { 29 } else { DAI - 1 }), nay)),
        MacDinh::SapToi if h.tim.is_empty() => thang,
        MacDinh::SapToi => thang.map(|t| (t.0, t.0 + Duration::days(DAI - 1))),
        MacDinh::ThangNay => thang,
        MacDinh::HomNay => Some((nay, nay)),
    })
}

/// Câu của `ExportError` viết cho người dùng.
fn xuat(e: ExportError) -> ServerFnError {
    match e {
        ExportError::Invalid(m) => ServerFnError::new(m),
        ExportError::TooMany => ServerFnError::new("Quá nhiều dòng. Hỏi khoảng ngày ngắn hơn."),
        ExportError::Db(e) => he_thong(e),
    }
}

fn he_thong(e: impl std::fmt::Display) -> ServerFnError {
    tracing::error!("zalo, tra bảng: {e}");
    ServerFnError::new("Chưa lấy được số liệu. Thử lại sau ít phút.")
}

/// `None` = không được xem. Người gọi đã xét `BangCo::duoc`.
async fn doc(u: &AuthUser, p: &PgPool, b: &BangCo, khoang: Option<(NaiveDate, NaiveDate)>, tim: &str, nay: NaiveDate) -> Result<Option<Table>, ServerFnError> {
    let (tu, den) = khoang.unwrap_or((nay, nay));
    let ky = |d: NaiveDate| Period { ky: Ky::Month(d.month()), year: d.year() };
    match b.nguon {
        Nguon::HienTai => return crate::bao_cao::bot::bang_thang(u, &b.khoa, ky(nay)).await,
        Nguon::HuongDan => return crate::ho_so::bao_cao::bang_huong_dan(u).await.map(Some),
        Nguon::BaoCao => return crate::bao_cao::bot::bang_ds(p).await.map(Some).map_err(he_thong),
        Nguon::ThietBi => return data::equipment(p, &ExportParams::default()).await.map(Some).map_err(xuat),
        Nguon::Beo => return super::tra_loi::bang_beo(tu, den).await.map(Some),
        Nguon::KiemKe => return crate::vat_tu::bao_cao::bang_kiem_ke(tu.with_day(1).unwrap_or(tu)).await.map(Some).map_err(he_thong),
        Nguon::Dlc(id) => {
            use crate::server::du_lieu_chung::{muc, xuat_file};
            let l = crate::api::du_lieu_chung::LocMuc { ds: id.to_string(), tim: tim.into(), ..Default::default() };
            let Some((ds, m)) = muc::tat_ca(p, &l, data::MAX_ROWS).await.map_err(he_thong)? else { return Err(ServerFnError::new("Danh sách này không còn.")) };
            return Ok(Some(xuat_file::bang(&ds, m)));
        }
        Nguon::Ccdc => {
            let pham_vi = match (den - tu).num_days() {
                0 => "ngay",
                1..=6 => "tuan",
                _ => "thang",
            };
            let q = crate::event_visual::api::ccdc::CcdcQuery { pham_vi: pham_vi.into(), ngay: tu.to_string(), ..Default::default() };
            return Ok(Some(crate::event_visual::bao_cao::bang_ccdc(&crate::event_visual::bao_cao::ccdc(u, q).await?)));
        }
        Nguon::ThangBaoCao | Nguon::LsBaoTri | Nguon::LsSuaChua | Nguon::Phieu => {}
    }
    let mut thang = vec![tu.with_day(1).unwrap_or(tu)];
    while let Some(t) = thang.last().and_then(|t| t.checked_add_months(chrono::Months::new(1))).filter(|t| *t <= den) {
        thang.push(t);
    }
    let mot = |d: NaiveDate| async move {
        let ep = ExportParams { year: d.year(), month: d.month() as i32, ..Default::default() };
        match b.nguon {
            Nguon::LsBaoTri => data::history(p, d.year(), &ep).await.map(Some).map_err(xuat),
            Nguon::LsSuaChua => data::repairs(p, d.year(), &ep).await.map(Some).map_err(xuat),
            Nguon::Phieu => crate::sua_chua::bao_cao::phieu_bao(u, ky(d)).await,
            _ => crate::bao_cao::bot::bang_thang(u, &b.khoa, ky(d)).await,
        }
    };
    let mut ra: Option<Table> = None;
    // Bốn tháng một lượt: không chiếm hết kết nối database
    for nhom in thang.chunks(4) {
        for t in futures_util::future::try_join_all(nhom.iter().map(|d| mot(*d))).await? {
            let Some(t) = t else { return Ok(None) };
            match &mut ra {
                Some(r) => r.rows.extend(t.rows),
                None => ra = Some(t),
            }
        }
    }
    Ok(ra)
}

/// Các dòng của một bảng, xếp theo kỳ đã đọc ("2026-12"; rỗng = bảng không theo ngày). So hai lần đọc chỉ so kỳ có ở cả hai, nên sang
/// tháng mới không thành "có dòng mới".
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub(super) struct Moc {
    pub cot: Vec<String>,
    /// Cột số: đứng một mình thì phải kèm tên cột
    pub so: Vec<usize>,
    pub ky: std::collections::BTreeMap<String, Vec<Vec<String>>>,
}

/// Cột tự đổi theo ngày, không phải ai sửa: để trống trong `Moc`.
const TU_DOI: &[&str] = &["Trễ (ngày)", "NHÓM HẠN", "CÒN (NGÀY)"];
/// Cột chỉ để nhận ra dòng, không gửi.
pub(super) const COT_AN: &str = "id phiếu";

impl Moc {
    fn them(&mut self, ky: String, t: Table) {
        let o = |r: &Vec<String>, i: usize| match r.get(i) {
            Some(_) if TU_DOI.contains(&t.headers[i].as_str()) => String::new(),
            Some(g) if t.number_cols.contains(&i) => viet(&t, i, g),
            // Giữ xuống dòng: ô dài thì so từng dòng
            g => g.map(|g| g.trim().to_string()).unwrap_or_default(),
        };
        let dong = t.rows.iter().map(|r| (0..t.headers.len()).map(|i| o(r, i)).collect()).collect();
        self.ky.insert(ky, dong);
        (self.cot, self.so) = (t.headers, t.number_cols);
    }
}

/// Số dòng nhiều nhất giữ lại để so một bảng.
const MOC_TOI_DA: usize = 10_000;

/// Đọc bảng để so với lần trước: bảng theo ngày thì vài tháng gần nhất (lịch tiệc, BEO: 12 tháng tới). `None` = không được xem.
pub(super) async fn moc(u: &AuthUser, p: &PgPool, b: &BangCo, nay: NaiveDate) -> Result<Option<Moc>, ServerFnError> {
    if !b.duoc(u).await? {
        return Ok(None);
    }
    let dau = nay.with_day(1).unwrap_or(nay);
    let thang = |k: i32| (if k < 0 { dau.checked_sub_months(chrono::Months::new(k.unsigned_abs())) } else { dau.checked_add_months(chrono::Months::new(k as u32)) }).unwrap_or(dau);
    let ten = |d: NaiveDate| d.format("%Y-%m").to_string();
    let mut m = Moc::default();
    let (a, z) = match (b.nguon, b.mac) {
        (Nguon::Beo, _) => {
            // Một lần đọc cho 12 tháng tới
            let Some(t) = doc(u, p, b, Some((dau, thang(12) - Duration::days(1))), "", nay).await? else { return Ok(None) };
            let mut theo: std::collections::BTreeMap<String, Vec<Vec<String>>> = (0..12).map(|k| (ten(thang(k)), Vec::new())).collect();
            for r in &t.rows {
                if let Some(d) = r.get(1).and_then(|s| ngay_cua(s)) {
                    theo.entry(ten(d)).or_default().push(r.clone());
                }
            }
            for (k, rows) in theo {
                m.them(k, Table { rows, headers: t.headers.clone(), number_cols: t.number_cols.clone(), sheet_name: String::new(), preamble: vec![], widths: vec![], centered_from: None });
            }
            return Ok(Some(m));
        }
        (Nguon::Ccdc, _) => {
            let Some(t) = doc(u, p, b, Some((nay, nay)), "", nay).await? else { return Ok(None) };
            m.them(nay.to_string(), t);
            return Ok(Some(m));
        }
        (Nguon::KiemKe, _) => (0, 0),
        (_, MacDinh::Khong) => {
            let Some(t) = doc(u, p, b, None, "", nay).await? else { return Ok(None) };
            m.them(String::new(), t);
            (1, 0)
        }
        (_, MacDinh::SapToi) => (0, 1),
        (_, MacDinh::PhaiCo) if b.khoa == "events.tiec" => (0, 11),
        (_, MacDinh::PhaiCo) => (-1, 0),
        _ => (-2, 0),
    };
    for nhom in (a..=z).collect::<Vec<_>>().chunks(4) {
        let ds = nhom.iter().map(|k| {
            let d = thang(*k);
            async move { Ok::<_, ServerFnError>((ten(d), doc(u, p, b, Some((d, d)), "", nay).await?)) }
        });
        for (k, t) in futures_util::future::try_join_all(ds).await? {
            let Some(t) = t else { return Ok(None) };
            m.them(k, t);
        }
    }
    if m.ky.values().map(Vec::len).sum::<usize>() > MOC_TOI_DA {
        return Err(ServerFnError::new("Bảng quá nhiều dòng, chưa theo dõi được."));
    }
    Ok(Some(m))
}

/// Một dòng của bảng viết gọn trên một hàng.
pub(super) fn dong_gon(cot: &[usize], ten: &[String], so: &[usize], r: &[String]) -> String {
    cot.iter()
        .filter_map(|i| Some((i, r.get(*i)?.trim())).filter(|x| !x.1.is_empty()))
        .map(|(i, g)| {
            let mut g = g.replace('\n', " ");
            if g.chars().count() > O_DAI {
                g = g.chars().take(O_DAI).collect::<String>() + "…";
            }
            // Số đứng một mình thì không biết là số gì
            if so.contains(i) { format!("{} {g}", ten[*i]) } else { g }
        })
        .collect::<Vec<_>>()
        .join(" · ")
}

/// Tên các cột, để chọn chi tiết.
pub(super) async fn cot(u: &AuthUser, p: &PgPool, b: &BangCo) -> Result<Vec<String>, ServerFnError> {
    let nay = crate::server::auto_plan::today_vn();
    // Bảng không theo ngày: chữ tìm không có ở dòng nào nên chỉ lấy tiêu đề
    let t = doc(u, p, b, khoang_mac_dinh(b, &Hoi { khoang: thang_cua(nay.year(), nay.month(), 1), tim: String::new(), trang: 1, dong: None }, nay), "\u{1}", nay).await?;
    let mut ra: Vec<String> = Vec::new();
    for h in t.map(|t| t.headers).unwrap_or_default() {
        if !ra.contains(&h) {
            ra.push(h);
        }
    }
    Ok(ra)
}

fn viet(t: &Table, i: usize, gia: &str) -> String {
    let gia = gia.trim();
    if t.number_cols.contains(&i) {
        // Bảng xuất ghi số thập phân bằng dấu phẩy, không có dấu ngăn hàng nghìn
        if let Ok(n) = gia.replace(',', ".").parse::<f64>() {
            return crate::vat_tu::api::viet_so(n);
        }
    }
    gia.replace('\n', " ")
}

pub(super) fn tin(b: &BangCo, h: &Hoi, khoang: Option<(NaiveDate, NaiveDate)>, mut t: Table, chon: &Chon) -> Vec<String> {
    if let (Some(i), Some((tu, den)), true) = (cot_ngay(&t), khoang, b.nguon != Nguon::KiemKe && b.nguon != Nguon::Ccdc) {
        // Đọc theo tháng nên còn phải bỏ ngày ngoài khoảng hỏi
        t.rows.retain(|r| r.get(i).and_then(|s| ngay_cua(s)).is_none_or(|d| d >= tu && d <= den));
        // Cùng ngày thì giữ thứ tự của thẻ
        let ngay = |r: &Vec<String>| r.get(i).and_then(|s| ngay_cua(s));
        if b.mac == MacDinh::VuaQua {
            t.rows.sort_by_key(|r| std::cmp::Reverse(ngay(r)));
        } else {
            t.rows.sort_by_key(ngay);
        }
    }
    if !h.tim.is_empty() {
        t.rows.retain(|r| khop(r, &h.tim));
    }
    let ky = match (b.nguon, khoang) {
        (Nguon::KiemKe, Some((a, _))) => format!(" tháng {}/{}", a.month(), a.year()),
        (Nguon::Ccdc, _) => t.preamble.first().and_then(|r| r.first()).map(|s| format!(" {s}")).unwrap_or_default(),
        (_, Some((a, b))) if a == b => format!(" {}", fmt_full(a)),
        (_, Some((a, b))) => format!(" {} đến {}", fmt_full(a), fmt_full(b)),
        _ => String::new(),
    };
    let loc = if h.tim.is_empty() { String::new() } else { format!(", có \"{}\"", h.tim) };
    let tong = t.rows.len();
    let dau = format!("{}{ky}{loc}", b.ten);
    if tong == 0 {
        return vec![format!("{dau}: không có dòng nào.")];
    }
    let cot: Vec<usize> = (0..t.headers.len()).filter(|i| chon.co(&t.headers[*i])).collect();
    let du = |r: &Vec<String>| {
        cot.iter().filter_map(|i| Some((i, r.get(*i)?.trim())).filter(|x| !x.1.is_empty())).map(|(i, g)| format!("▪ {}: {}", t.headers[*i], if t.number_cols.contains(i) { viet(&t, *i, g) } else { g.to_string() })).collect::<Vec<_>>()
    };
    if let Some(n) = h.dong.or((tong == 1).then_some(1)) {
        let Some(r) = t.rows.get(n - 1) else { return vec![format!("{dau}: chỉ có {tong} dòng.")] };
        let mut ra = vec![if tong == 1 { dau } else { format!("{dau}, dòng {n}/{tong}") }];
        ra.extend(du(r));
        return ra;
    }
    let trang = tong.div_ceil(MOI_TRANG);
    if h.trang > trang {
        return vec![format!("{dau}: chỉ có {trang} trang.")];
    }
    let mut ra = vec![format!("{dau}: {tong} dòng{}", if trang > 1 { format!(", trang {}/{trang}", h.trang) } else { String::new() })];
    for (k, r) in t.rows.iter().enumerate().skip((h.trang - 1) * MOI_TRANG).take(MOI_TRANG) {
        let o: Vec<String> = r.iter().enumerate().map(|(i, g)| viet(&t, i, g)).collect();
        ra.push(format!("{}. {}", k + 1, dong_gon(&cot, &t.headers, &t.number_cols, &o)));
    }
    let mut goi = vec!["\"dòng 1\" để xem đủ một dòng".to_string()];
    if h.trang < trang {
        goi.push(format!("\"trang {}\" để xem tiếp", h.trang + 1));
    }
    ra.push(format!("Gõ lại câu vừa hỏi, thêm {}{}.", goi.join(", "), if h.tim.is_empty() { ", thêm chữ để lọc" } else { "" }));
    ra
}

const CHUA_RO: &str = "Bot chưa hiểu ngày trong câu này. Gõ được: hôm nay, hôm qua, tuần này, tháng này, tháng 12, tháng 12/2026, quý 4, năm 2026, 31/12, từ 1/12 đến 15/12.";

/// "99 ngày", "tháng 13", "tuần kia"; "thang máy" thì không phải.
fn con_ngay(tim: &str) -> bool {
    let t: Vec<&str> = tim.split(' ').collect();
    let la = |x: Option<&&str>| x.is_some_and(|x| x.chars().all(|c| c.is_ascii_digit()) || ["kia", "nay", "truoc", "sau", "toi", "qua"].contains(x));
    (0..t.len()).any(|i| ["ngay", "tuan", "thang"].contains(&t[i]) && (la(t.get(i + 1)) || (t[i] != "thang" && i > 0 && la(t.get(i - 1)))))
}

/// Người gọi đã xét quyền.
pub(super) async fn tra(u: &AuthUser, p: &PgPool, b: &BangCo, h: &Hoi, chon: &Chon, nay: NaiveDate) -> Result<Option<Vec<String>>, ServerFnError> {
    // Còn chữ nói ngày mà không hiểu: hỏi lại, không tự lấy khoảng khác
    if b.mac != MacDinh::Khong && h.khoang.is_none() && con_ngay(&h.tim) {
        return Ok(Some(vec![CHUA_RO.into()]));
    }
    let khoang = khoang_mac_dinh(b, h, nay);
    Ok(doc(u, p, b, khoang, &h.tim, nay).await?.map(|t| tin(b, h, khoang, t, chon)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(n: u32, t: u32, y: i32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, t, n).unwrap()
    }

    fn hoi(cau: &str) -> Option<(String, Hoi)> {
        let ds = moi_bang(&[(Uuid::nil(), "Danh mục dự án".into())]);
        nhan(&ds, cau, d(31, 12, 2026)).map(|(b, h)| (b.ma.trim_start_matches("bang.").to_string(), h))
    }

    #[test]
    fn nhan_dung_bang_ngay_va_chu_loc() {
        let nay = d(31, 12, 2026);
        let thang = Some((d(1, 12, 2026), nay));
        for (cau, ma, khoang, tim) in [
            ("điện hôm qua", "nangluong.dien", Some((d(30, 12, 2026), d(30, 12, 2026))), ""),
            ("gửi số liệu điện tháng này", "nangluong.dien", thang, ""),
            ("lịch sử bảo trì máy lạnh", "ls_bao_tri", None, "may lanh"),
            ("cho tôi xem lịch sử bảo trì tháng 12/2026 KT-ML-0001", "ls_bao_tri", thang, "kt-ml-0001"),
            ("lịch sử sửa chữa quý 4", "ls_sua_chua", Some((d(1, 10, 2026), nay)), ""),
            ("lịch sử sửa chữa quý trước", "ls_sua_chua", Some((d(1, 7, 2026), d(30, 9, 2026))), ""),
            ("lịch sử sửa chữa năm 2025 bơm", "ls_sua_chua", Some((d(1, 1, 2025), d(31, 12, 2025))), "bom"),
            ("lịch sử bảo trì tháng 3 năm 2026", "ls_bao_tri", Some((d(1, 3, 2026), d(31, 3, 2026))), ""),
            ("lịch sử bảo trì quý 1/2026", "ls_bao_tri", Some((d(1, 1, 2026), d(31, 3, 2026))), ""),
            ("lịch sử bảo trì từ 1/1/2026 đến 30/6/2026", "ls_bao_tri", Some((d(1, 1, 2026), d(30, 6, 2026))), ""),
            ("kế hoạch bảo trì tuần sau", "kh_bao_tri", Some((d(4, 1, 2027), d(10, 1, 2027))), ""),
            ("lịch bảo trì", "kh_bao_tri", None, ""),
            ("phiếu báo máy lạnh tầng 2", "phieu", None, "may lanh tang 2"),
            ("phiếu sửa chữa tháng này", "phieu", thang, ""),
            ("lịch tháng này felix", "lich_thang", thang, "felix"),
            ("CHECKS-CC-DC hôm nay", "ccdc", Some((nay, nay)), ""),
            ("nhập xuất bóng đèn", "nhap_xuat", None, "bong den"),
            ("kiểm kê", "kiem_ke", None, ""),
            ("danh sách vật tư bóng", "vat_tu", None, "bong"),
            ("hồ sơ thang máy", "ho_so", None, "thang may"),
            ("danh sách hồ sơ", "ho_so", None, ""),
            ("hướng dẫn máy phát", "huong_dan", None, "may phat"),
            ("danh sách báo cáo", "bao_cao", None, ""),
            ("dữ liệu chung danh mục dự án A12", &format!("dlc.{}", Uuid::nil()), None, "a12"),
        ] {
            let co = hoi(cau).unwrap_or_else(|| panic!("không nhận: {cau}"));
            assert_eq!((co.0.as_str(), co.1.khoang, co.1.tim.as_str()), (ma, khoang, tim), "{cau}");
        }
        let h = hoi("lịch sử bảo trì tháng này trang 3").unwrap().1;
        assert_eq!((h.trang, h.dong, h.khoang), (3, None, thang));
        assert_eq!(hoi("lịch sử bảo trì 7 ngày").unwrap().1.khoang, Some((d(25, 12, 2026), nay)));
        assert_eq!(hoi("lịch sử bảo trì 7 ngày qua").unwrap().1.khoang, Some((d(25, 12, 2026), nay)));
        assert_eq!(hoi("kế hoạch bảo trì 7 ngày").unwrap().1.khoang, Some((nay, d(6, 1, 2027))));
        for (tim, y) in [("thang may", false), ("thang may tang 2", false), ("tuan kia", true), ("thang 13", true), ("999 ngay", true), ("quy trinh", false), ("anh nam", false)] {
            assert_eq!(con_ngay(tim), y, "{tim}");
        }
        let h = hoi("lịch sử bảo trì máy lạnh dòng 2").unwrap().1;
        assert_eq!((h.trang, h.dong, h.tim.as_str()), (1, Some(2), "may lanh"));
    }

    #[test]
    fn khong_lay_cau_cua_noi_dung_cu() {
        for cau in ["điện nước", "điện", "năng lượng", "hồ sơ sắp hết hạn", "hồ sơ", "hướng dẫn", "phiếu chưa sửa", "phiếu SC-2026-000001", "phiếu sửa chữa SC-2026-000001", "chi tiết phiếu SC-0012", "bảo trì trễ", "tiệc tháng này", "vật tư sắp hết", "vật tư VT0012", "tồn bóng đèn", "thiết bị máy lạnh", "việc hôm nay", "lịch tiệc hôm nay", "abc xyz", ""] {
            assert_eq!(hoi(cau), None, "{cau}");
        }
        for b in crate::api::zalo::BOT_CO {
            for c in b.cau {
                assert_eq!(hoi(c), None, "{c}");
            }
        }
    }

    #[test]
    fn moi_cau_mau_deu_ra_dung_bang() {
        for b in moi_bang(&[(Uuid::nil(), "Danh mục dự án".into())]) {
            for c in &b.cau {
                assert_eq!(hoi(c).map(|x| x.0).as_deref(), Some(b.ma.trim_start_matches("bang.")), "{c}");
            }
        }
    }

    #[test]
    fn ten_the_tu_tao_go_thang_duoc_hay_khong() {
        let v = moi_bang(&[]);
        for (ten, y) in [("Báo cáo công việc hằng ngày", true), ("Nhật ký ca", true), ("Bể bơi", true), ("Tiệc VIP", false), ("Kiểm kê", false), ("Việc hôm nay", false), ("Bảo trì trễ", false), ("Lịch sử bảo trì", false), ("", false)] {
            assert_eq!(ten_rieng(ten, &v, d(31, 12, 2026)), y, "{ten}");
        }
    }

    fn bang(n: usize) -> Table {
        Table {
            sheet_name: String::new(),
            preamble: vec![],
            headers: ["Ngày", "Tên", "Tổng", "Ghi chú"].map(String::from).to_vec(),
            rows: (1..=n).map(|i| vec![format!("{i:02}/12/2026"), format!("Bơm {i}"), "1234,5".into(), if i == 1 { "x\ny".into() } else { String::new() }]).collect(),
            widths: vec![],
            centered_from: None,
            number_cols: vec![2],
        }
    }

    #[test]
    fn viet_tin_theo_trang_dong_va_chi_tiet_da_chon() {
        let ds = moi_bang(&[]);
        let b = ds.iter().find(|b| b.ma == "bang.ls_bao_tri").unwrap();
        let h = |tim: &str, trang, dong| Hoi { khoang: None, tim: tim.into(), trang, dong };
        let ky = Some((d(1, 12, 2026), d(25, 12, 2026)));
        let t = tin(b, &h("", 1, None), ky, bang(31), &Chon::default());
        assert_eq!(t[0], "Lịch sử bảo trì 01/12/2026 đến 25/12/2026: 25 dòng, trang 1/3");
        assert_eq!(t[1], "1. 25/12/2026 · Bơm 25 · Tổng 1.234,5", "mới nhất trước, bỏ ngày ngoài khoảng");
        assert!(t.len() == 12 && t[11].contains("trang 2"));
        assert!(tin(b, &h("", 3, None), ky, bang(31), &Chon::default())[1].starts_with("21. 05/12"));
        assert_eq!(tin(b, &h("", 4, None), ky, bang(31), &Chon::default()), ["Lịch sử bảo trì 01/12/2026 đến 25/12/2026: chỉ có 3 trang."]);
        assert_eq!(tin(b, &h("", 1, Some(25)), ky, bang(31), &Chon::default())[1..], ["▪ Ngày: 01/12/2026", "▪ Tên: Bơm 1", "▪ Tổng: 1.234,5", "▪ Ghi chú: x\ny"]);
        assert!(tin(b, &h("", 1, Some(99)), ky, bang(31), &Chon::default())[0].ends_with("chỉ có 25 dòng."));
        assert_eq!(tin(b, &h("bom 7", 1, None), ky, bang(31), &Chon::bo(&["Tổng"]))[1..], ["▪ Ngày: 07/12/2026", "▪ Tên: Bơm 7"], "một dòng thì gửi đủ, trừ chi tiết đã bỏ");
        assert!(tin(b, &h("khong co", 1, None), ky, bang(31), &Chon::default())[0].ends_with("không có dòng nào."));
        assert!(tin(b, &h("", 1, None), ky, bang(0), &Chon::default())[0].ends_with("không có dòng nào."));
    }
}
