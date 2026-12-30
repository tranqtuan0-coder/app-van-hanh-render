//! Bảng đang soạn: mỗi người một bảng, chưa đụng tới thiết bị nào cho tới khi bấm đổi (`chay`).

use std::collections::{HashMap, HashSet};

use sqlx::types::Uuid;
use sqlx::PgPool;

use super::kiem::{self, Doi, Tb};
use crate::components::ui::text_fold::fold;
use crate::server::chuyen_doi::tinh::Nguon;
use crate::server::databases::lookup::{BAO_TRI, SUA_CHUA, THIET_BI};
use crate::server::databases::routing;
use crate::server::ma_thiet_bi::{self, BangMa};
use crate::tool::kieu::KetQua;
use crate::server::import::text::khoa_id;
use crate::server::sheet_sync::parse::norm_header;
use crate::tool::kieu_doi_ma::{CotDoi, DongDoi, LocDoi, OCot, TrangDoi, MOI_TRANG};

/// Mọi thứ cần để kiểm tra một bảng đang soạn.
pub struct Bo {
    pub ds: Vec<Tb>,
    pub nhap: HashMap<Uuid, (String, String)>,
    pub doi: Vec<Doi>,
    pub loi: HashMap<Uuid, String>,
    pub bang: BangMa,
    /// ID đã ẩn hoặc chỉ có trong lịch sử, chữ in hoa
    pub la: HashSet<String>,
}

pub async fn doc(main: &PgPool, nguoi: Uuid) -> Result<Bo, sqlx::Error> {
    let kho = routing::pool_or(THIET_BI, main);
    type Dong = (Uuid, String, String, String, String, Option<String>);
    let ds = sqlx::query_as::<_, Dong>(
        "SELECT e.id, e.code, e.name, g.name, e.type_label, e.location FROM equipment e JOIN equipment_groups g ON g.id = e.group_id WHERE e.deleted_at IS NULL ORDER BY e.code",
    )
    .fetch_all(&kho);
    let an = sqlx::query_scalar::<_, String>("SELECT DISTINCT upper(code) FROM equipment WHERE deleted_at IS NOT NULL").fetch_all(&kho);
    let (kho_bt, kho_sc) = (routing::pool_or(BAO_TRI, main), routing::pool_or(SUA_CHUA, main));
    let bt = sqlx::query_scalar::<_, String>("SELECT DISTINCT upper(equipment_code) FROM maintenance_log_entries").fetch_all(&kho_bt);
    let sc = sqlx::query_scalar::<_, String>("SELECT DISTINCT upper(equipment_code) FROM repair_log_entries WHERE equipment_code IS NOT NULL").fetch_all(&kho_sc);
    let nhap = sqlx::query_as::<_, (Uuid, String, String)>("SELECT thiet_bi_id, ma_moi, ten_moi FROM doi_ma_nhap WHERE nguoi_id = $1").bind(nguoi).fetch_all(main);
    let (ds, an, bt, sc, nhap, bang) = tokio::try_join!(ds, an, bt, sc, nhap, BangMa::doc(main))?;
    let ds: Vec<Tb> = ds.into_iter().map(|(id, ma, ten, nhom, loai, vi_tri)| Tb { id, ma, ten, nhom, loai, vi_tri: vi_tri.unwrap_or_default() }).collect();
    let dang: HashSet<String> = ds.iter().map(|t| t.ma.to_uppercase()).collect();
    let la: HashSet<String> = an.into_iter().chain(bt).chain(sc).filter(|m| !dang.contains(m)).collect();
    let nhap: HashMap<Uuid, (String, String)> = nhap.into_iter().map(|(id, m, t)| (id, (m, t))).collect();
    let doi: Vec<Doi> = ds.iter().filter_map(|t| nhap.get(&t.id).and_then(|n| kiem::doi_cua(t, &n.0, &n.1))).collect();
    let mut loi = kiem::loi(&ds, &doi, &bang, &la);
    let ghi_chu = kiem::la_ghi_chu(&ds);
    loi.extend(doi.iter().filter(|d| d.ma_moi != d.ma_cu && ghi_chu(&d.ma_moi)).map(|d| (d.id, kiem::GHI_CHU.to_string())));
    Ok(Bo { ds, nhap, doi, loi, bang, la })
}

fn hop(t: &Tb, tim: &str, l: &LocDoi) -> bool {
    let o = |chon: &str, co: &str| chon.is_empty() || chon == co;
    o(&l.nhom, &t.nhom) && o(&l.loai, &t.loai) && o(&l.vi_tri, &t.vi_tri) && (tim.is_empty() || [&t.ma, &t.ten, &t.vi_tri].iter().any(|s| fold(s).contains(tim)))
}

/// Giá trị chọn được ở một ô lọc: chỉ những gì còn khớp các ô lọc kia.
fn muc_loc(b: &Bo, l: &LocDoi, cua: fn(&Tb) -> &String) -> Vec<String> {
    let v: std::collections::BTreeSet<&String> = b.ds.iter().filter(|t| hop(t, "", l)).map(cua).filter(|s| !s.is_empty()).collect();
    v.into_iter().cloned().collect()
}

/// Các dòng theo bộ lọc, cả bảng (để xuất file) hoặc một trang.
fn cac_dong(b: &Bo, l: &LocDoi) -> Vec<DongDoi> {
    let doi: HashSet<Uuid> = b.doi.iter().map(|d| d.id).collect();
    let tim = fold(l.tim.trim());
    b.ds
        .iter()
        .filter(|t| hop(t, &tim, l))
        .filter(|t| match l.xem.as_str() {
            "doi" => doi.contains(&t.id),
            "loi" => b.loi.contains_key(&t.id),
            _ => true,
        })
        .map(|t| {
            let (ma_moi, ten_moi) = b.nhap.get(&t.id).cloned().unwrap_or_default();
            let lay = |m: &HashMap<Uuid, String>| m.get(&t.id).cloned().unwrap_or_default();
            DongDoi { id: t.id.to_string(), ma: t.ma.clone(), ten: t.ten.clone(), nhom: t.nhom.clone(), vi_tri: t.vi_tri.clone(), ma_moi, ten_moi, loi: lay(&b.loi) }
        })
        .collect()
}

pub async fn trang(main: &PgPool, nguoi: Uuid, l: &LocDoi) -> Result<TrangDoi, sqlx::Error> {
    let bo_phan = sqlx::query_scalar::<_, String>("SELECT code FROM departments WHERE is_active ORDER BY sort_order, lower(name)").fetch_all(main);
    let (b, do_dang, bo_phan, thieu) = tokio::try_join!(doc(main, nguoi), ma_thiet_bi::dang_do(main), bo_phan, super::thieu::dem(main))?;
    let mut dau_ma_ds: Vec<String> = bo_phan.iter().filter_map(|m| kiem::dau_ma(&m.replace('_', ""))).collect();
    dau_ma_ds.dedup();
    let dong = cac_dong(&b, l);
    Ok(TrangDoi {
        tong: dong.len(),
        dong: dong.into_iter().skip(l.trang.max(1).saturating_sub(1).saturating_mul(MOI_TRANG)).take(MOI_TRANG).collect(),
        tat_ca: b.ds.len(),
        so_doi: b.doi.len(),
        so_loi: b.loi.len(),
        nhom: muc_loc(&b, &LocDoi { nhom: String::new(), ..l.clone() }, |t| &t.nhom),
        loai: muc_loc(&b, &LocDoi { loai: String::new(), ..l.clone() }, |t| &t.loai),
        vi_tri: muc_loc(&b, &LocDoi { vi_tri: String::new(), ..l.clone() }, |t| &t.vi_tri),
        do_dang,
        thieu,
        dau_ma: kiem::dau_dang_dung(&b.ds),
        dau_ma_ds,
    })
}

/// Bảng để tải về, sửa bằng Excel rồi đưa lại.
pub async fn het_dong(main: &PgPool, nguoi: Uuid) -> Result<Vec<DongDoi>, sqlx::Error> {
    Ok(cac_dong(&doc(main, nguoi).await?, &LocDoi::default()))
}

async fn ghi(main: &PgPool, nguoi: Uuid, ds: &[(Uuid, String, String)]) -> Result<(), sqlx::Error> {
    let id: Vec<Uuid> = ds.iter().map(|d| d.0).collect();
    let ma: Vec<&str> = ds.iter().map(|d| d.1.as_str()).collect();
    let ten: Vec<&str> = ds.iter().map(|d| d.2.as_str()).collect();
    let mut tx = main.begin().await?;
    sqlx::query(
        "INSERT INTO doi_ma_nhap (nguoi_id, thiet_bi_id, ma_moi, ten_moi) SELECT $1, * FROM UNNEST($2::uuid[], $3::text[], $4::text[]) \
         ON CONFLICT (nguoi_id, thiet_bi_id) DO UPDATE SET ma_moi = EXCLUDED.ma_moi, ten_moi = EXCLUDED.ten_moi",
    )
    .bind(nguoi)
    .bind(&id)
    .bind(&ma)
    .bind(&ten)
    .execute(&mut *tx)
    .await?;
    sqlx::query("DELETE FROM doi_ma_nhap WHERE nguoi_id = $1 AND ma_moi = '' AND ten_moi = ''").bind(nguoi).execute(&mut *tx).await?;
    tx.commit().await
}

fn gon(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(300).collect()
}

/// Sửa một dòng. Ô rỗng = giữ nguyên.
pub async fn sua(main: &PgPool, nguoi: Uuid, id: &str, ma_moi: &str, ten_moi: &str) -> Result<KetQua, sqlx::Error> {
    let Ok(id) = Uuid::parse_str(id) else { return Ok(KetQua::loi("Không tìm thấy thiết bị này.")) };
    ghi(main, nguoi, &[(id, gon(ma_moi).to_uppercase(), gon(ten_moi))]).await?;
    Ok(KetQua { ok: true, ..Default::default() })
}

pub async fn bo_het(main: &PgPool, nguoi: Uuid) -> Result<KetQua, sqlx::Error> {
    sqlx::query("DELETE FROM doi_ma_nhap WHERE nguoi_id = $1").bind(nguoi).execute(main).await?;
    Ok(KetQua { ok: true, message: "Đã bỏ bảng đang soạn.".into(), ..Default::default() })
}

/// Mọi ID không được cấp cho thiết bị khác: đang dùng, từng dùng, đang soạn, chỉ còn trong lịch sử.
pub(super) fn da_co(b: &Bo, nhap: &HashMap<Uuid, (String, String)>) -> Vec<String> {
    let mut v: Vec<String> = b.ds.iter().flat_map(|t| b.bang.moi_ma(&t.ma)).collect();
    v.extend(nhap.values().map(|n| n.0.clone()));
    v.extend(b.la.iter().cloned());
    v
}

/// Điền ID gợi ý cho các dòng theo bộ lọc mà ô ID mới còn trống, là chữ ghi chú, hoặc là ID gợi ý lần trước (đổi đầu mã, đổi ô lọc thì gợi ý lại).
pub async fn goi_y(main: &PgPool, nguoi: Uuid, l: &LocDoi, dau: &str) -> Result<KetQua, sqlx::Error> {
    let Some(dau) = kiem::dau_ma(dau) else { return Ok(KetQua::loi("Đầu mã chỉ gồm chữ không dấu và số, tối đa 12 ký tự.")) };
    let b = doc(main, nguoi).await?;
    let ghi_chu = kiem::la_ghi_chu(&b.ds);
    let co: HashSet<String> = cac_dong(&b, l).into_iter().filter(|d| d.ma_moi.is_empty() || ghi_chu(&d.ma_moi) || kiem::la_goi_y(&d.ma_moi, &d.nhom)).map(|d| d.id).collect();
    let chon: Vec<&Tb> = b.ds.iter().filter(|t| co.contains(&t.id.to_string())).collect();
    let loc: Vec<&str> = [&l.loai, &l.vi_tri].into_iter().map(String::as_str).filter(|s| !s.is_empty()).collect();
    let mut con_lai = b.nhap.clone();
    con_lai.retain(|id, _| !co.contains(&id.to_string()));
    let da_co = da_co(&b, &con_lai);
    let moi: Vec<(Uuid, String, String)> =
        kiem::goi_y(&dau, &loc, &chon, da_co, &b.bang).into_iter().map(|(id, ma)| (id, ma, b.nhap.get(&id).map(|n| n.1.clone()).unwrap_or_default())).collect();
    ghi(main, nguoi, &moi).await?;
    Ok(KetQua { ok: true, message: if moi.is_empty() { "Không còn dòng nào cần gợi ý.".into() } else { format!("Đã gợi ý ID cho {} thiết bị.", moi.len()) }, ..Default::default() })
}

const CU: &[&str] = &["id cu", "ma cu"];
const CU_KHAC: &[&str] = &["id dang dung", "ma dang dung", "id thiet bi", "ma thiet bi", "id", "ma"];
const MOI: &[&str] = &["id moi", "ma moi"];
const TEN: &[&str] = &["ten moi"];

/// Nhìn các dòng đầu của tab: hàng tiêu đề (đếm từ 0), các cột, cột đoán sẵn. Chỉ là gợi ý, người dùng chọn lại được.
pub fn doan_cot(luoi: &[Vec<String>], hang: usize) -> (usize, Vec<OCot>, CotDoi) {
    let vi_tri = |r: &[String], ten: &[&str]| ten.iter().find_map(|t| r.iter().position(|c| fold(&gon(c)) == *t));
    let hang = luoi.iter().take(20).position(|r| vi_tri(r, CU).is_some() && (vi_tri(r, MOI).is_some() || vi_tri(r, TEN).is_some())).unwrap_or(hang);
    let r: &[String] = luoi.get(hang).map_or(&[], Vec::as_slice);
    let mau = |o: usize| luoi.iter().skip(hang + 1).map(|r| r.get(o).map(|c| gon(c).chars().take(80).collect()).unwrap_or_default()).collect();
    let mot = |o: usize| OCot { o, ten: gon(&r[o]), mau: mau(o) };
    let cot = (0..r.len()).map(mot).filter(|c| !c.ten.is_empty()).collect();
    let o = |ten: &[&str]| vi_tri(r, ten).map(mot);
    (hang, cot, CotDoi { cu: o(CU).or_else(|| o(CU_KHAC)), moi: o(MOI), ten: o(TEN) })
}

/// Hàng có đúng các tiêu đề đã chọn, đếm từ 0.
fn hang_cua(luoi: &[Vec<String>], c: &CotDoi) -> Option<usize> {
    let ds: Vec<&OCot> = [&c.cu, &c.moi, &c.ten].into_iter().flatten().collect();
    luoi.iter().take(50).position(|r| ds.iter().all(|c| r.get(c.o).is_some_and(|x| norm_header(x) == norm_header(&c.ten))))
}

/// Bảng ID mới, tên mới đưa vào từ Excel hoặc Google Sheet, đọc theo cột người dùng chọn. Dòng có trong bảng thì thay dòng đang soạn.
pub async fn nhan(main: &PgPool, nguoi: Uuid, n: &Nguon, c: &CotDoi) -> Result<KetQua, sqlx::Error> {
    if !c.thieu().is_empty() {
        return Ok(KetQua::loi(c.thieu()));
    }
    let Some(i) = hang_cua(&n.luoi, c) else { return Ok(KetQua::loi("Tiêu đề cột của tab đã đổi. Bỏ file rồi đưa lại để chọn cột.")) };
    let [cu, moi, ten] = [&c.cu, &c.moi, &c.ten].map(|c| c.as_ref().map(|c| c.o));
    let (b, mut ra) = (doc(main, nguoi).await?, HashMap::<Uuid, (usize, String, String)>::new());
    let theo: HashMap<String, &Tb> = b.ds.iter().map(|t| (khoa_id(&t.ma), t)).collect();
    let ghi_chu = kiem::la_ghi_chu(&b.ds);
    let (mut sai, mut giong) = (Vec::new(), 0);
    for (k, r) in n.luoi.iter().enumerate().skip(i + 1) {
        let o = |c: Option<usize>| c.and_then(|c| r.get(c)).map(|s| gon(s)).unwrap_or_default();
        let (ma, mut ma_moi, ten_moi) = (o(cu), o(moi).to_uppercase(), o(ten));
        // Chọn nhầm cột Ghi chú làm ID mới (người dùng gặp 30/12/2026)
        if ghi_chu(&ma_moi) {
            sai.push(format!("dòng {}: \"{}\" ở cột ID mới giống ghi chú, không giống ID", k + 1, o(moi)));
            ma_moi.clear();
        }
        if ma_moi.is_empty() && ten_moi.is_empty() {
            continue;
        }
        let Some(t) = theo.get(&khoa_id(&b.bang.nay(&ma))) else {
            sai.push(if ma.is_empty() { format!("dòng {}: thiếu ID đang dùng", k + 1) } else { format!("dòng {}: không có thiết bị {ma}", k + 1) });
            continue;
        };
        // Giống app thì không phải thay đổi: đưa cả danh sách thiết bị vào chỉ lấy dòng khác
        let (ma_moi, ten_moi) = (if ma_moi == t.ma.to_uppercase() { String::new() } else { ma_moi }, if ten_moi == t.ten { String::new() } else { ten_moi });
        if ma_moi.is_empty() && ten_moi.is_empty() {
            giong += 1;
            continue;
        }
        if let Some(t) = ra.get(&t.id) {
            sai.push(format!("dòng {}: {ma} đã có ở dòng {}", k + 1, t.0));
            continue;
        }
        ra.insert(t.id, (k + 1, ma_moi, ten_moi));
    }
    if ra.is_empty() && sai.is_empty() {
        return Ok(KetQua::loi(if giong > 0 { "ID mới, tên mới trong bảng này giống hệt app, không có gì để đổi." } else { "Bảng này chưa có dòng nào có ID mới hoặc tên mới." }));
    }
    let ds: Vec<(Uuid, String, String)> = ra.into_iter().map(|(id, (_, m, t))| (id, m, t)).collect();
    let them = if sai.len() > 5 { format!("; và {} dòng khác", sai.len() - 5) } else { String::new() };
    let bo_qua = format!("Bỏ qua {} dòng: {}{them}.", sai.len(), sai[..sai.len().min(5)].join("; "));
    if ds.is_empty() {
        return Ok(KetQua::loi(bo_qua));
    }
    ghi(main, nguoi, &ds).await?;
    let nhan = format!("Đã nhận {} thiết bị.", ds.len());
    if sai.is_empty() {
        return Ok(KetQua { ok: true, message: nhan, ..Default::default() });
    }
    Ok(KetQua { ok: true, message: format!("{nhan} {bo_qua}"), ..Default::default() })
}
