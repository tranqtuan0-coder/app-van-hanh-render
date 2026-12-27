//! Bộ số lấy từ các thẻ, qua cửa `bao_cao` của từng thẻ nên số khớp với file xuất của thẻ đó. Chỉ đọc.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::{Arc, LazyLock, Mutex};
use std::time::{Duration, Instant};

use futures_util::future::join_all;
use leptos::prelude::ServerFnError;

use super::hong;
use crate::api::auth::feature_allowed;
use crate::bao_cao::goi_y::{self, GoiYBo};
use crate::bao_cao::kieu::*;
use crate::bao_cao::tinh::{nhan_cot, tinh_het, tinh_slide, Bang};
use crate::components::ui::day::Day;
use crate::components::ui::Period;
use crate::nang_luong::cot::FILES;
use crate::server::auth::users::AuthUser;
use crate::server::auto_plan::{load_devices, today_vn};
use crate::server::export::Table;
use crate::server::maintenance_summary::{month_cells, period_jobs, JobState};

struct Khai {
    khoa: String,
    the: String,
    ten: String,
    quyen: String,
    /// Đọc theo từng tháng của kỳ; `false` = danh sách hiện tại, kỳ nào cũng như nhau
    theo_ky: bool,
}

fn khai(khoa: &str, the: &str, ten: &str, quyen: &str, theo_ky: bool) -> Khai {
    Khai { khoa: khoa.into(), the: the.into(), ten: ten.into(), quyen: quyen.into(), theo_ky }
}

fn moi_bo() -> Vec<Khai> {
    let mut v: Vec<Khai> = FILES.iter().map(|f| khai(f.feature, "nangluong", f.ten, f.feature, true)).collect();
    v.extend([
        khai("baotri.viec", "maintenance", "Việc bảo trì theo kế hoạch", "maintenance.overview", true),
        khai("suachua.phieu", "suachua", "Phiếu báo trong kỳ", "suachua.view", true),
        khai("events.tiec", "events", "Tiệc trong kỳ", "events.month", true),
        khai("vattu.nhap_xuat", "vattu", "Nhập, xuất", "vattu.phieu", true),
        khai("vattu.ton", "vattu", "Danh sách vật tư (hiện tại)", "vattu.view", false),
        khai("hoso.danh_sach", "hoso", "Danh sách hồ sơ (hiện tại)", "hoso.view", false),
    ]);
    v.extend(crate::giao_dien::dang().the_moi.iter().map(|t| khai(&format!("{}.dong", t.khoa), &t.khoa, &t.ten, &format!("{}.view", t.khoa), true)));
    v
}

async fn duoc(u: &AuthUser, k: &Khai) -> Result<bool, ServerFnError> {
    if k.khoa == "suachua.phieu" {
        return crate::sua_chua::bao_cao::thay_het(u).await;
    }
    feature_allowed(u, &k.quyen).await
}

/// Các bộ số người này được xem.
pub async fn khoa_duoc_xem(u: &AuthUser) -> Result<Vec<String>, ServerFnError> {
    let mut ra = Vec::new();
    for k in moi_bo() {
        if duoc(u, &k).await? {
            ra.push(k.khoa);
        }
    }
    Ok(ra)
}

async fn bao_tri(u: &AuthUser, k: Period) -> Result<Option<Table>, ServerFnError> {
    if !feature_allowed(u, "maintenance.overview").await? {
        return Ok(None);
    }
    let thang = month_cells(k);
    let (Some(a), Some(b)) = (thang.first(), thang.last()) else { return Ok(None) };
    let nay = today_vn();
    let ds = load_devices(crate::server::db::pool(), "", "", a.0, b.1).await.map_err(hong)?;
    let dong = period_jobs(&ds, &thang, nay)
        .into_iter()
        .map(|j| {
            let d = &ds[j.device];
            let (tt, tre) = match j.state {
                JobState::Done => ("Đã làm", String::new()),
                JobState::Upcoming => ("Sắp đến hạn", String::new()),
                JobState::Late => ("Trễ hạn", (nay - j.date).num_days().to_string()),
            };
            vec![d.code.clone(), d.name.clone(), d.group_name.clone(), Day::from(j.date).dmy(), tt.to_string(), tre]
        })
        .collect();
    Ok(Some(Table {
        sheet_name: String::new(),
        preamble: vec![],
        headers: ["ID thiết bị", "Tên thiết bị", "Nhóm", "Ngày", "Tình trạng", "Trễ (ngày)"].map(String::from).to_vec(),
        rows: dong,
        widths: vec![],
        centered_from: None,
        number_cols: vec![5],
    }))
}

async fn mot_thang(u: &AuthUser, bo: &Khai, k: Period) -> Result<Option<Table>, ServerFnError> {
    match bo.the.as_str() {
        "nangluong" => crate::nang_luong::bao_cao::bang(u, &bo.khoa, k).await,
        "maintenance" => bao_tri(u, k).await,
        "suachua" => crate::sua_chua::bao_cao::bang(u, &bo.khoa, k).await,
        "events" => crate::event_visual::bao_cao::bang(u, &bo.khoa, k).await,
        "vattu" => crate::vat_tu::bao_cao::bang(u, &bo.khoa, k).await,
        "hoso" => crate::ho_so::bao_cao::bang(u, &bo.khoa).await,
        _ => crate::the_moi::bao_cao::bang(u, &bo.khoa, k).await,
    }
}

/// Giữ bảng vừa đọc trong hai phút: chỉnh slide gọi tính lại liên tục, số không cần đọc lại. Quyền xem kiểm trước mỗi lần lấy.
const GIU: Duration = Duration::from_secs(120);
const GIU_TOI_DA: usize = 32;
type Nho = HashMap<(String, String), (Instant, Arc<Bang>)>;
static NHO: LazyLock<Mutex<Nho>> = LazyLock::new(Default::default);

/// `Ok(None)` = không được xem.
async fn doc(u: &AuthUser, bo: &Khai, ky: KyBaoCao, moi: bool) -> Result<Option<Arc<Bang>>, ServerFnError> {
    if !duoc(u, bo).await? {
        return Ok(None);
    }
    let khoa = (bo.khoa.clone(), if bo.theo_ky { ky.ten() } else { String::new() });
    if !moi {
        let nho = NHO.lock().unwrap_or_else(|e| e.into_inner());
        if let Some((_, b)) = nho.get(&khoa).filter(|(luc, _)| luc.elapsed() < GIU) {
            return Ok(Some(b.clone()));
        }
    }
    let mut thang = ky.tung_thang();
    if !bo.theo_ky {
        thang.truncate(1);
    }
    let (mut ten, mut dong, mut so): (Vec<String>, Vec<Vec<String>>, Vec<usize>) = Default::default();
    // Bốn tháng một lượt: đủ nhanh mà không chiếm hết kết nối database
    for nhom in thang.chunks(4) {
        for t in join_all(nhom.iter().map(|p| mot_thang(u, bo, *p))).await {
            let Some(t) = t? else { return Ok(None) };
            (ten, so) = (t.headers, t.number_cols);
            dong.extend(t.rows);
        }
    }
    // Hai cột trùng tên thì cột sau thêm số, để chọn đúng cột
    for i in 1..ten.len() {
        let trung = ten[..i].iter().filter(|t| **t == ten[i]).count();
        if trung > 0 {
            ten[i] = format!("{} ({})", ten[i], trung + 1);
        }
    }
    let b = Arc::new(nhan_cot(ten, dong, &so));
    let mut nho = NHO.lock().unwrap_or_else(|e| e.into_inner());
    nho.retain(|_, (luc, _)| luc.elapsed() < GIU);
    if nho.len() < GIU_TOI_DA {
        nho.insert(khoa, (Instant::now(), b.clone()));
    }
    Ok(Some(b))
}

/// Số bộ đọc cùng lúc: kỳ dài thì mỗi bộ đã đọc nhiều tháng cùng lúc nên bớt lại, không chiếm hết kết nối database.
fn cung_luc(ky: KyBaoCao) -> usize {
    match ky.loai {
        LoaiKy::Thang(_) => 6,
        LoaiKy::Quy(_) => 2,
        LoaiKy::Nam => 1,
    }
}

/// Các thẻ có số chọn được trong kỳ, kèm số dòng của kỳ và kỳ so sánh.
pub async fn cac_bo(u: &AuthUser, ky: KyBaoCao, so_voi: SoVoi) -> Result<Vec<BoSo>, ServerFnError> {
    let cu = ky.so_voi(so_voi);
    let khai = moi_bo();
    let mut ra = Vec::new();
    for nhom in khai.chunks(cung_luc(ky)) {
        for b in join_all(nhom.iter().map(|k| mot_bo(u, k, ky, cu))).await {
            ra.extend(b?.map(|b| b.0));
        }
    }
    Ok(ra)
}

async fn mot_bo(u: &AuthUser, k: &Khai, ky: KyBaoCao, cu: Option<KyBaoCao>) -> Result<Option<(BoSo, Arc<Bang>)>, ServerFnError> {
    let mut b = BoSo {
        khoa: k.khoa.clone(),
        the: k.the.clone(),
        ten_the: crate::apps::find(&k.the).map(|a| crate::components::nav::card_name(a.key)).unwrap_or_default().into(),
        ten: k.ten.clone(),
        cot: vec![],
        gia_tri: Default::default(),
        so_dong: 0,
        so_dong_truoc: 0,
        loi: String::new(),
    };
    let bang = match doc(u, k, ky, false).await {
        Ok(Some(t)) => t,
        Ok(None) => return Ok(None),
        Err(e) => {
            // Một thẻ đang lỗi (Sheet, database phụ) thì các thẻ khác vẫn chọn được
            b.loi = cau(&e);
            return Ok(Some((b, Arc::default())));
        }
    };
    (b.cot, b.gia_tri, b.so_dong) = (bang.cot.clone(), gia_tri(&bang), bang.dong.len());
    if let Some(c) = cu.filter(|_| k.theo_ky) {
        b.so_dong_truoc = doc(u, k, c, false).await.ok().flatten().map_or(0, |t| t.dong.len());
    }
    Ok(Some((b, bang)))
}

/// Giá trị của các cột chữ có không quá 30 giá trị khác nhau.
fn gia_tri(b: &Bang) -> BTreeMap<String, Vec<String>> {
    let mot = |i: usize| {
        let mut co = BTreeSet::new();
        for d in &b.dong {
            let v = d.get(i).map_or("", |v| v.trim());
            if !v.is_empty() && co.insert(v) && co.len() > 30 {
                return None;
            }
        }
        (!co.is_empty()).then(|| co.into_iter().map(String::from).collect())
    };
    b.cot.iter().enumerate().filter(|(_, c)| c.1 == LoaiCot::Chu).filter_map(|(i, c)| Some((c.0.clone(), mot(i)?))).collect()
}

fn cau(e: &ServerFnError) -> String {
    match e {
        ServerFnError::ServerError(m) => m.clone(),
        _ => "Chưa đọc được số liệu.".into(),
    }
}

type HaiKy = (HashMap<String, Arc<Bang>>, HashMap<String, Arc<Bang>>);

async fn hai_ky(u: &AuthUser, n: &NoiDung, moi: bool) -> Result<HaiKy, ServerFnError> {
    let mut can: Vec<&str> = n.slide.iter().flat_map(|s| s.cac_bo()).filter(|b| !b.is_empty()).collect();
    can.sort_unstable();
    can.dedup();
    let khai: Vec<Khai> = moi_bo().into_iter().filter(|k| can.contains(&k.khoa.as_str())).collect();
    let (mut a, mut b) = (HashMap::new(), HashMap::new());
    for nhom in khai.chunks(cung_luc(n.ky)) {
        let doc_hai = nhom.iter().map(|k| async move {
            let cu = n.ky.so_voi(n.so_voi).filter(|_| k.theo_ky);
            let nay = doc(u, k, n.ky, moi).await?;
            let truoc = match cu {
                Some(cu) => doc(u, k, cu, moi).await?,
                None => None,
            };
            Ok::<_, ServerFnError>((&k.khoa, nay, truoc))
        });
        for r in join_all(doc_hai).await {
            let (khoa, nay, cu) = r?;
            a.extend(nay.map(|t| (khoa.clone(), t)));
            b.extend(cu.map(|t| (khoa.clone(), t)));
        }
    }
    Ok((a, b))
}

/// Tính mọi slide. `moi` = đọc lại số từ thẻ, không dùng bản vừa giữ.
pub async fn tinh(u: &AuthUser, n: &NoiDung, moi: bool) -> Result<Vec<KetQua>, ServerFnError> {
    let (a, b) = hai_ky(u, n, moi).await?;
    Ok(tinh_het(n, &|k| a.get(k).map(|t| &**t), &|k| b.get(k).map(|t| &**t)))
}

/// Các bộ báo cáo gợi ý từ các nguồn đã chọn.
pub async fn goi_y(u: &AuthUser, ky: KyBaoCao, so_voi: SoVoi, nguon: &[String]) -> Result<Vec<(String, Vec<Slide>)>, ServerFnError> {
    let cu = ky.so_voi(so_voi);
    let mut cac: Vec<GoiYBo> = Vec::new();
    let mut bang: HashMap<String, Arc<Bang>> = HashMap::new();
    let khai: Vec<Khai> = moi_bo().into_iter().filter(|k| nguon.contains(&k.khoa)).collect();
    let mut doc_duoc = Vec::new();
    for nhom in khai.chunks(cung_luc(ky)) {
        doc_duoc.extend(join_all(nhom.iter().map(|k| mot_bo(u, k, ky, cu))).await);
    }
    for (k, r) in khai.iter().zip(doc_duoc) {
        let Some((b, t)) = r? else { continue };
        let tong = FILES.iter().find(|f| f.feature == k.khoa).map(|f| (f.so[f.tong].ten, f.don_vi));
        cac.push(goi_y::cho_bo(&b, &t, ky, tong));
        bang.insert(k.khoa.clone(), t);
    }
    let can_chu_y = |s: &Slide| match s.hien {
        Hien::Bang => s.loc.is_some(),
        Hien::CotNhanXet => {
            let k = tinh_slide(s, &|b| bang.get(b).map(|t| &**t), &|_| None, ky, None);
            let tb = k.trung_binh.unwrap_or(f64::MAX);
            k.chuoi.last().is_some_and(|c| c.so.iter().flatten().any(|v| *v >= tb * 1.5))
        }
        _ => false,
    };
    Ok(vec![
        ("Tóm tắt cho cấp trên".into(), goi_y::bao_cao(ky, &cac, 1)),
        (format!("Đầy đủ trong {}", match ky.loai { LoaiKy::Thang(_) => "tháng", LoaiKy::Quy(_) => "quý", LoaiKy::Nam => "năm" }), goi_y::bao_cao(ky, &cac, 9)),
        ("Trang tổng hợp".into(), goi_y::tong_hop(ky, &cac)),
        ("Chỉ điểm bất thường".into(), goi_y::bat_thuong(ky, &cac, can_chu_y)),
    ])
}
