//! Bộ số lấy từ các thẻ, qua cửa `bao_cao` của từng thẻ nên số khớp với file xuất của thẻ đó. Chỉ đọc.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::{Arc, LazyLock, Mutex};
use std::time::{Duration, Instant};

use futures_util::future::{join, join_all, try_join};
use futures_util::stream::{self, StreamExt};
use leptos::prelude::ServerFnError;

use super::{hong, ngoai};
use crate::api::auth::feature_allowed;
use crate::bao_cao::ghep::{self, chon_cot_ngay, khac_ten, khoang_ngay, loc_ky};
use crate::bao_cao::goi_y::{self, GoiYBo};
use crate::bao_cao::ket_hop::{la_ket_hop, KetHop};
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

/// Bảng một tháng của một bộ số, đọc thẳng từ database (cho bot Zalo). `None` = không được xem hoặc không có bộ này.
pub async fn bang_thang(u: &AuthUser, khoa: &str, k: Period) -> Result<Option<Table>, ServerFnError> {
    match moi_bo().into_iter().find(|b| b.khoa == khoa) {
        Some(b) if duoc(u, &b).await? => mot_thang(u, &b, k).await,
        _ => Ok(None),
    }
}

/// Giữ bảng vừa đọc trong hai phút: chỉnh slide gọi tính lại liên tục, số không cần đọc lại. Quyền xem kiểm trước mỗi lần lấy.
pub const GIU: Duration = Duration::from_secs(120);
const GIU_TOI_DA: usize = 48;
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
    khac_ten(&mut ten);
    let b = Arc::new(nhan_cot(ten, dong, &so));
    let mut nho = NHO.lock().unwrap_or_else(|e| e.into_inner());
    nho.retain(|_, (luc, _)| luc.elapsed() < GIU);
    if nho.len() < GIU_TOI_DA {
        nho.insert(khoa, (Instant::now(), b.clone()));
    }
    Ok(Some(b))
}

/// Một bộ số ở một kỳ. `None` = không được xem hoặc không có bộ này.
pub async fn doc_khoa(u: &AuthUser, khoa: &str, ky: KyBaoCao) -> Result<Option<Arc<Bang>>, ServerFnError> {
    match moi_bo().into_iter().find(|k| k.khoa == khoa) {
        Some(k) => doc(u, &k, ky, false).await,
        None => Ok(None),
    }
}

/// Số bộ đọc cùng lúc: kỳ dài thì mỗi bộ đã đọc nhiều tháng cùng lúc nên bớt lại, không chiếm hết kết nối database.
fn cung_luc(ky: KyBaoCao) -> usize {
    match ky.loai {
        LoaiKy::Thang(_) => 6,
        LoaiKy::Quy(_) => 2,
        LoaiKy::Nam => 1,
    }
}

/// Các thẻ có số chọn được trong kỳ, kèm số dòng của kỳ. Kỳ so sánh để bước gợi ý đọc, chỉ của nguồn đã chọn.
pub async fn cac_bo(u: &AuthUser, ky: KyBaoCao, kh: &KetHop) -> Result<Vec<BoSo>, ServerFnError> {
    let khai = moi_bo();
    let mut ra = Vec::new();
    for b in nhieu_bo(u, &khai, ky, None).await {
        ra.extend(b?.map(|b| b.0));
    }
    let rieng = khoa_ket_hop(kh);
    if !rieng.is_empty() {
        // Bảng của các thẻ vừa đọc ở trên nên không phải đọc lại
        let d = doc_het(u, kh, &rieng, ky, None, false).await?;
        ra.extend(rieng.iter().map(|k| bo_ket_hop(kh, k, &d)));
    }
    Ok(ra)
}

/// Mọi nguồn ngoài, phần ghép, phần so sánh, theo thứ tự tính được.
fn khoa_ket_hop(kh: &KetHop) -> Vec<String> {
    kh.ngoai.iter().map(|x| x.khoa()).chain(kh.ghep.iter().map(|x| x.khoa())).chain(kh.cheo.iter().map(|x| x.khoa())).collect()
}

fn bo_ket_hop(kh: &KetHop, khoa: &str, d: &DocHet) -> BoSo {
    let the = khoa.split('.').next().unwrap_or_default();
    let trong = Arc::<Bang>::default();
    let b = d.nay.get(khoa).unwrap_or(&trong);
    BoSo {
        khoa: khoa.into(),
        the: the.into(),
        ten_the: match the {
            "ngoai" => "Nguồn ngoài",
            "ghep" => "Ghép nguồn",
            _ => "So sánh",
        }
        .into(),
        ten: kh.ten(khoa).unwrap_or_default().into(),
        cot: b.cot.clone(),
        gia_tri: gia_tri(b),
        so_dong: b.dong.len(),
        so_dong_truoc: d.cu.get(khoa).map_or(0, |b| b.dong.len()),
        bao: d.bao.get(khoa).cloned().unwrap_or_default(),
        loi: d.loi.get(khoa).cloned().unwrap_or_default(),
    }
}

type MotBo = Result<Option<(BoSo, Arc<Bang>)>, ServerFnError>;

/// Đọc các bộ theo thứ tự, luôn có tối đa `cung_luc` bộ đang đọc: bộ nào xong thì bộ sau vào ngay.
async fn nhieu_bo(u: &AuthUser, khai: &[Khai], ky: KyBaoCao, cu: Option<KyBaoCao>) -> Vec<MotBo> {
    let viec: Vec<_> = khai.iter().map(|k| mot_bo(u, k, ky, cu)).collect();
    stream::iter(viec).buffered(cung_luc(ky)).collect().await
}

async fn mot_bo(u: &AuthUser, k: &Khai, ky: KyBaoCao, cu: Option<KyBaoCao>) -> MotBo {
    let mut b = BoSo {
        khoa: k.khoa.clone(),
        the: k.the.clone(),
        ten_the: crate::apps::find(&k.the).map(|a| crate::components::nav::card_name(a.key)).unwrap_or_default().into(),
        ten: k.ten.clone(),
        cot: vec![],
        gia_tri: Default::default(),
        so_dong: 0,
        so_dong_truoc: 0,
        bao: String::new(),
        loi: String::new(),
    };
    let truoc = async {
        match cu.filter(|_| k.theo_ky) {
            Some(c) => doc(u, k, c, false).await.ok().flatten().map_or(0, |t| t.dong.len()),
            None => 0,
        }
    };
    let (bang, truoc) = join(doc(u, k, ky, false), truoc).await;
    let bang = match bang {
        Ok(Some(t)) => t,
        Ok(None) => return Ok(None),
        Err(e) => {
            // Một thẻ đang lỗi (Sheet, database phụ) thì các thẻ khác vẫn chọn được
            b.loi = cau(&e);
            return Ok(Some((b, Arc::default())));
        }
    };
    (b.cot, b.gia_tri, b.so_dong) = (bang.cot.clone(), gia_tri(&bang), bang.dong.len());
    b.so_dong_truoc = truoc;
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

/// Bảng của các bộ số đang cần, ở kỳ này và kỳ so sánh.
#[derive(Default)]
struct DocHet {
    nay: HashMap<String, Arc<Bang>>,
    cu: HashMap<String, Arc<Bang>>,
    /// Mức đủ số liệu ở kỳ này
    bao: HashMap<String, String>,
    /// Vì sao không đọc, không ghép được
    loi: HashMap<String, String>,
    /// Lỗi đọc số của một thẻ (thẻ của app, không phải nguồn ngoài)
    loi_the: Option<ServerFnError>,
}

async fn doc_het(u: &AuthUser, kh: &KetHop, can: &[String], ky: KyBaoCao, cu: Option<KyBaoCao>, moi: bool) -> Result<DocHet, ServerFnError> {
    let mut het: Vec<String> = can.iter().flat_map(|k| kh.can(k)).collect();
    het.sort_unstable();
    het.dedup();
    let mut d = DocHet::default();
    let khai: Vec<Khai> = moi_bo().into_iter().filter(|k| het.contains(&k.khoa)).collect();
    for nhom in khai.chunks(cung_luc(ky)) {
        let doc_hai = nhom.iter().map(|k| async move {
            let truoc = async {
                match cu.filter(|_| k.theo_ky) {
                    Some(cu) => doc(u, k, cu, moi).await,
                    None => Ok(None),
                }
            };
            try_join(doc(u, k, ky, moi), truoc).await
        });
        for (k, r) in nhom.iter().zip(join_all(doc_hai).await) {
            match r {
                Ok((nay, truoc)) => {
                    d.nay.extend(nay.map(|t| (k.khoa.clone(), t)));
                    d.cu.extend(truoc.map(|t| (k.khoa.clone(), t)));
                }
                Err(e) => {
                    d.loi.insert(k.khoa.clone(), cau(&e));
                    d.loi_the = Some(e);
                }
            }
        }
    }
    let can_ngoai: Vec<_> = kh.ngoai.iter().filter(|n| het.contains(&n.khoa())).collect();
    let p = crate::server::db::pool();
    for (n, r) in can_ngoai.iter().zip(join_all(can_ngoai.iter().map(|n| ngoai::doc(p, n, moi))).await) {
        match r {
            Ok((b, luc)) => {
                let mut b = (*b).clone();
                chon_cot_ngay(&mut b, &n.cot_ngay);
                let nay = loc_ky(&b, ky);
                let mut bao = khoang_ngay(&b);
                if nay.dong.is_empty() && n.la_tep() && !b.dong.is_empty() {
                    bao = format!("File không có số của {}. {bao}. Chọn file mới.", ky.ten());
                }
                if !luc.is_empty() {
                    bao = format!("{bao}{}Google Sheet đồng bộ {luc}", if bao.is_empty() { "" } else { " · " });
                }
                d.bao.insert(n.khoa(), bao);
                d.nay.insert(n.khoa(), Arc::new(nay));
                if let Some(cu) = cu.filter(|_| b.cot_ngay().is_some()) {
                    d.cu.insert(n.khoa(), Arc::new(loc_ky(&b, cu)));
                }
            }
            Err(e) => {
                d.loi.insert(n.khoa(), e);
            }
        }
    }
    let ten_bo: HashMap<String, String> = moi_bo().into_iter().map(|k| (k.khoa, k.ten)).collect();
    let ten = |k: &str| kh.ten(k).map(String::from).or_else(|| ten_bo.get(k).cloned()).unwrap_or_else(|| "Nguồn đã bỏ".into());
    // Phần so sánh dùng được phần ghép nên ghép trước
    for g in kh.ghep.iter().filter(|g| het.contains(&g.khoa())) {
        dat(&mut d, &g.khoa(), |bang| ghep::ghep(g, bang, &ten));
    }
    for c in kh.cheo.iter().filter(|c| het.contains(&c.khoa())) {
        dat(&mut d, &c.khoa(), |bang| ghep::so_sanh(c, bang, &ten));
    }
    Ok(d)
}

/// Tính bảng của một phần ghép, so sánh cho kỳ này và kỳ so sánh.
fn dat(d: &mut DocHet, khoa: &str, f: impl Fn(&dyn Fn(&str) -> Option<Arc<Bang>>) -> Result<(Bang, String), String>) {
    match f(&|k| d.nay.get(k).cloned()) {
        Ok((b, bao)) => {
            // Danh sách hiện tại không có kỳ trước: kỳ so sánh vẫn dùng danh sách đó
            let cu = f(&|k| d.cu.get(k).or(d.nay.get(k)).cloned()).ok().filter(|_| !d.cu.is_empty());
            d.nay.insert(khoa.into(), Arc::new(b));
            d.bao.insert(khoa.into(), bao);
            d.cu.extend(cu.map(|c| (khoa.to_string(), Arc::new(c.0))));
        }
        Err(e) => {
            d.loi.insert(khoa.into(), e);
        }
    }
}

fn het_slide(n: &NoiDung) -> Vec<String> {
    let mut can: Vec<String> = n.slide.iter().flat_map(|s| if s.hien.khong_so() { s.phan_so_lieu().map(|c| c.bo.as_str()).collect() } else { s.cac_bo() }).filter(|b| !b.is_empty()).map(String::from).collect();
    can.sort_unstable();
    can.dedup();
    can
}

/// Slide trống vì nguồn ngoài: ghi rõ nguồn nào, vì sao.
fn ghi_ly_do(s: &Slide, k: &mut KetQua, kh: &KetHop, d: &DocHet) {
    s.con.iter().zip(k.con.iter_mut()).chain(s.phan_so_lieu().zip(k.phan.iter_mut())).for_each(|(s, k)| ghi_ly_do(s, k, kh, d));
    if k.trong.is_empty() || !la_ket_hop(&s.bo) {
        return;
    }
    let can = kh.can(&s.bo);
    if let Some((b, e)) = can.iter().rev().find_map(|b| Some((b, d.loi.get(b)?))) {
        k.trong = format!("{}: {e}", kh.ten(b).or(kh.ten(&s.bo)).unwrap_or("Nguồn"));
    } else if let Some(n) = kh.ngoai.iter().find(|n| n.la_tep() && can.contains(&n.khoa()) && d.nay.get(&n.khoa()).is_some_and(|b| b.dong.is_empty())) {
        k.trong = format!("{}: {}", n.ten, d.bao.get(&n.khoa()).map_or("", |b| b));
    } else if kh.ten(&s.bo).is_none() {
        k.trong = "Nguồn của slide này đã bỏ khỏi báo cáo".into();
    }
}

/// Tính mọi slide. `moi` = đọc lại số từ thẻ, từ file, không dùng bản vừa giữ; khi đó nguồn nào lỗi thì dừng để không mất số cũ.
pub async fn tinh(u: &AuthUser, n: &NoiDung, moi: bool) -> Result<Vec<KetQua>, ServerFnError> {
    let kh = &n.ket_hop;
    let can = het_slide(n);
    let mut d = doc_het(u, kh, &can, n.ky, n.ky.so_voi(n.so_voi), moi).await?;
    if let Some(e) = d.loi_the.take() {
        return Err(e);
    }
    if let Some((k, e)) = d.loi.iter().find(|(k, _)| moi && kh.ten(k).is_some()) {
        return Err(ServerFnError::new(format!("“{}”: {e}", kh.ten(k).unwrap_or_default())));
    }
    let mut kq = tinh_het(n, &|k| d.nay.get(k).map(|t| &**t), &|k| d.cu.get(k).map(|t| &**t));
    n.slide.iter().zip(kq.iter_mut()).for_each(|(s, k)| ghi_ly_do(s, k, kh, &d));
    Ok(kq)
}

/// Các bộ báo cáo gợi ý từ các nguồn đã chọn.
pub async fn goi_y(u: &AuthUser, ky: KyBaoCao, so_voi: SoVoi, nguon: &[String], kh: &KetHop) -> Result<Vec<(String, Vec<Slide>)>, ServerFnError> {
    let cu = ky.so_voi(so_voi);
    let mut cac: Vec<GoiYBo> = Vec::new();
    let mut bang: HashMap<String, Arc<Bang>> = HashMap::new();
    let khai: Vec<Khai> = moi_bo().into_iter().filter(|k| nguon.contains(&k.khoa)).collect();
    let doc_duoc = nhieu_bo(u, &khai, ky, cu).await;
    for (k, r) in khai.iter().zip(doc_duoc) {
        let Some((b, t)) = r? else { continue };
        let tong = FILES.iter().find(|f| f.feature == k.khoa).map(|f| (f.so[f.tong].ten, f.don_vi));
        cac.push(goi_y::cho_bo(&b, &t, ky, tong));
        bang.insert(k.khoa.clone(), t);
    }
    let rieng: Vec<String> = khoa_ket_hop(kh).into_iter().filter(|k| nguon.contains(k)).collect();
    if !rieng.is_empty() {
        let d = doc_het(u, kh, &rieng, ky, cu, false).await?;
        for k in &rieng {
            let (b, t) = (bo_ket_hop(kh, k, &d), d.nay.get(k).cloned().unwrap_or_default());
            cac.push(match kh.cheo.iter().find(|c| c.khoa() == *k) {
                Some(c) if b.so_dong > 0 => goi_y::cho_so_sanh(c, ky),
                _ => goi_y::cho_bo(&b, &t, ky, None),
            });
            bang.insert(k.clone(), t);
        }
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
    // Kỳ sau hỏng một thẻ thì chỉ thiếu việc của thẻ đó
    let viec: Vec<Vec<ViecKH>> = super::ke_hoach::cac_nhom(u, ky, Some(nguon)).await.into_iter().map(|n| n.viec).filter(|v| !v.is_empty()).collect();
    Ok(vec![
        ("Tóm tắt cho cấp trên".into(), goi_y::them_ke_hoach(goi_y::bao_cao(ky, &cac, 1), ky, &viec, VIEC_MOT_SLIDE)),
        (format!("Đầy đủ trong {}", match ky.loai { LoaiKy::Thang(_) => "tháng", LoaiKy::Quy(_) => "quý", LoaiKy::Nam => "năm" }), goi_y::them_ke_hoach(goi_y::bao_cao(ky, &cac, 9), ky, &viec, 3 * VIEC_MOT_SLIDE)),
        ("Trang tổng hợp".into(), goi_y::tong_hop(ky, &cac)),
        ("Chỉ điểm bất thường".into(), goi_y::bat_thuong(ky, &cac, can_chu_y)),
    ])
}
