//! Đọc số liệu đã đồng bộ cho Trang chủ, Tổng quan, các trang số liệu và file xuất.
//! Một ngày có ở nhiều nguồn cùng loại (ví dụ đổi file) thì lấy dòng ghi sau cùng.

use std::future::Future;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use chrono::NaiveDate;
use leptos::prelude::ServerFnError;
use sqlx::types::Json;
use sqlx::PgPool;

use super::{kiem, loi_he_thong, NHOM};
use crate::api::auth::{feature_allowed, require_user};
use crate::api::ghep_cot::{la_cot, Ghep};
use crate::components::ui::day::Day;
use crate::components::ui::period::{Ky, Period, PeriodQuery};
use crate::nang_luong::api::{CotThieu, MucKy, Ngay, OSo, SoLieu, TheTrangChu, TongQuan};
use crate::nang_luong::cot::{CachSo, FileNangLuong, DIEN, FILES, KINDS, NUOC_CAP, NUOC_THAI, W_CAFE};
use crate::nang_luong::kiem::TrungBinh;
use crate::nang_luong::tin::{self, KyTin};
use crate::nang_luong::logic::{bieu_do, ky_truoc, nam_truoc, o_so, TheoNgay};
use crate::server::auto_plan::today_vn;
use crate::server::databases::routing;

type Dong = (NaiveDate, String, String, Vec<Option<f64>>);

/// Các ngày của một file trong kỳ, mới nhất trước, kèm Sự kiện, Số line sảnh, mức trung bình của ngày; và trung bình từng loại ngày.
pub async fn dong_cua(pool: &PgPool, f: &FileNangLuong, p: Period) -> Result<(Vec<Ngay>, Vec<MucKy>), sqlx::Error> {
    let (tu, den) = p.range();
    let (Some(tu), Some(den)) = (tu.to_naive(), den.to_naive()) else { return Ok(Default::default()) };
    dong_theo_lich(pool, f, tu, den, doc_lich(pool, tu, den)).await
}

async fn doc_lich(pool: &PgPool, tu: NaiveDate, den: NaiveDate) -> Result<Arc<kiem::Lich>, sqlx::Error> {
    Ok(Arc::new(kiem::lich(pool, kiem::cai_dat(pool).await?.tu_ngay, tu, den).await?))
}

type MotLich = Arc<tokio::sync::OnceCell<Arc<kiem::Lich>>>;
/// Lịch vừa đọc của từng khoảng ngày, giữ vài giây.
static LICH_CHUNG: Mutex<Vec<(NaiveDate, NaiveDate, Instant, MotLich)>> = Mutex::new(Vec::new());
const GIU_LICH: Duration = Duration::from_secs(3);

/// Như `dong_cua`, cho báo cáo đọc nhiều sổ cùng một kỳ trong một lượt: các sổ dùng chung một lần đọc lịch.
pub async fn dong_cho_bao_cao(pool: &PgPool, f: &FileNangLuong, p: Period) -> Result<Vec<Ngay>, sqlx::Error> {
    let (tu, den) = p.range();
    let (Some(tu), Some(den)) = (tu.to_naive(), den.to_naive()) else { return Ok(Default::default()) };
    let o = {
        let mut l = LICH_CHUNG.lock().unwrap_or_else(|e| e.into_inner());
        l.retain(|x| x.2.elapsed() < GIU_LICH);
        match l.iter().find(|x| (x.0, x.1) == (tu, den)) {
            Some(x) => x.3.clone(),
            None => {
                let o = MotLich::default();
                l.push((tu, den, Instant::now(), o.clone()));
                o
            }
        }
    };
    let lich = async { o.get_or_try_init(|| doc_lich(pool, tu, den)).await.cloned() };
    Ok(dong_theo_lich(pool, f, tu, den, lich).await?.0)
}

async fn dong_theo_lich(pool: &PgPool, f: &FileNangLuong, tu: NaiveDate, den: NaiveDate, lich: impl Future<Output = Result<Arc<kiem::Lich>, sqlx::Error>>) -> Result<(Vec<Ngay>, Vec<MucKy>), sqlx::Error> {
    let nhom = routing::pool_or(NHOM, pool);
    let rows = sqlx::query_as::<_, Dong>(
        "SELECT DISTINCT ON (ngay) ngay, su_kien, nguoi_nhap, so FROM nang_luong_ngay \
         WHERE loai = $1 AND ngay BETWEEN $2 AND $3 ORDER BY ngay DESC, ghi_luc DESC, source_id",
    )
    .bind(f.kind)
    .bind(tu)
    .bind(den)
    .fetch_all(&nhom);
    let (rows, lich) = tokio::try_join!(rows, lich)?;
    let tb = TrungBinh::tinh(rows.iter().filter_map(|r| {
        let m = lich.cua(r.0)?;
        Some((m.loai, m.line, r.3.get(f.tong).copied().flatten()?))
    }));
    let ngay = rows
        .into_iter()
        .map(|(d, su_kien, nguoi_nhap, so)| {
            let mut n = Ngay { ngay: Day::from(d).dmy(), su_kien, nguoi_nhap, line: None, so, muc: lich.cua(d).and_then(|m| tb.muc(m.loai, m.line)), editable: false };
            kiem::dien_ngay(f, &lich, d, &mut n);
            n
        })
        .collect();
    Ok((ngay, kiem::muc_ky(&tb)))
}

/// Số của 4 file (theo thứ tự `FILES`) trong kỳ, kỳ trước và cùng kỳ năm trước.
struct SoBonFile(Vec<Vec<(Day, Vec<Option<f64>>)>>);

impl SoBonFile {
    fn cot(&self, file: usize, cot: usize) -> TheoNgay {
        self.0[file].iter().filter_map(|(d, so)| Some((*d, so.get(cot).copied().flatten()?))).collect()
    }
}

async fn so_bon_file(pool: &PgPool, p: Period) -> Result<SoBonFile, sqlx::Error> {
    let ky = [p, ky_truoc(p), nam_truoc(p)].map(|k| k.range());
    let rows: Vec<(String, NaiveDate, Vec<Option<f64>>)> = sqlx::query_as(
        "SELECT DISTINCT ON (loai, ngay) loai, ngay, so FROM nang_luong_ngay \
         WHERE loai = ANY($1) AND (ngay BETWEEN $2 AND $3 OR ngay BETWEEN $4 AND $5 OR ngay BETWEEN $6 AND $7) \
         ORDER BY loai, ngay, ghi_luc DESC, source_id",
    )
    .bind(KINDS.map(String::from).to_vec())
    .bind(ky[0].0.to_naive())
    .bind(ky[0].1.to_naive())
    .bind(ky[1].0.to_naive())
    .bind(ky[1].1.to_naive())
    .bind(ky[2].0.to_naive())
    .bind(ky[2].1.to_naive())
    .fetch_all(&routing::pool_or(NHOM, pool))
    .await?;
    let mut out = vec![Vec::new(); FILES.len()];
    for (loai, ngay, so) in rows {
        if let Some(i) = KINDS.iter().position(|k| *k == loai) {
            out[i].push((Day::from(ngay), so));
        }
    }
    Ok(SoBonFile(out))
}

/// Đã khai nguồn loại này chưa (`None` = bất kỳ loại nào của Năng Lượng).
async fn co_nguon(pool: &PgPool, loai: Option<&str>) -> Result<bool, sqlx::Error> {
    let loai: Vec<String> = loai.map_or(KINDS.map(String::from).to_vec(), |k| vec![k.to_string()]);
    sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM sheet_sources WHERE kind = ANY($1))").bind(loai).fetch_one(pool).await
}

/// Cột file không có của từng loại, theo thứ tự `FILES`.
pub async fn cot_thieu(pool: &PgPool) -> Result<[CotThieu; 4], sqlx::Error> {
    let ds: Vec<(String, Json<Ghep>)> = sqlx::query_as("SELECT kind, ghep_cot FROM sheet_sources WHERE is_active AND kind = ANY($1)").bind(KINDS.map(String::from).to_vec()).fetch_all(pool).await?;
    Ok(std::array::from_fn(|i| {
        let f = &FILES[i];
        let g: Vec<&Ghep> = ds.iter().filter(|d| d.0 == f.kind).map(|d| &d.1 .0).collect();
        let het = |dk: &dyn Fn(&str) -> bool, t: &str| !g.is_empty() && g.iter().all(|g| !g.is_empty() && dk(g.get(t).map_or("", String::as_str)));
        CotThieu {
            // Số line sảnh vẫn lấy từ Lịch tiệc theo ngày đặt ở Điều kiện kiểm tra
            bo: (0..f.so.len()).filter(|k| f.cach_so(*k) != Some(CachSo::LichTiec) && het(&|v| v.is_empty(), f.so[*k].sheet)).collect(),
            o: f.o_nhap().into_iter().filter(|o| het(&|v| !la_cot(v), o.sheet)).map(|o| o.khoa).collect(),
        }
    }))
}

/// Bỏ khỏi `bo` cột vẫn có số trong các ngày đang xem (số của file cũ).
pub fn chi_cot_trong(mut t: CotThieu, ngay: &[Ngay]) -> CotThieu {
    t.bo.retain(|k| ngay.iter().all(|n| n.so.get(*k).copied().flatten().is_none()));
    t
}

pub async fn dung_tong_quan(pool: &PgPool, p: Period, today: Day) -> Result<TongQuan, sqlx::Error> {
    let tim = async { kiem::doc_kiem(pool, &kiem::cai_dat(pool).await?, p).await };
    let (so, co_nguon, k, thieu) = tokio::try_join!(so_bon_file(pool, p), co_nguon(pool, None), tim, cot_thieu(pool))?;
    let thay = k.bat_thuong();
    let o = |ten: &str, don_vi: &str, file: usize, cot: usize| o_so(ten, don_vi, &so.cot(file, cot), p, today);
    let tien = |file: usize| FILES[file].tien.expect("file có cột tiền");
    // Thứ tự và tên theo bản vẽ NangLuong
    let mut o_so = vec![
        o("Điện · Tổng Kw", "Kw", DIEN, FILES[DIEN].tong),
        o("Điện · Tổng tiền", "đ", DIEN, tien(DIEN)),
        o("Nước thủy cục · Tổng/m3", "m³", NUOC_CAP, FILES[NUOC_CAP].tong),
        o("Nước thủy cục · Thành tiền", "đ", NUOC_CAP, tien(NUOC_CAP)),
        o("Nước thải · Tổng/m3", "m³", NUOC_THAI, FILES[NUOC_THAI].tong),
        o("Điện W Cafe · Tổng W-Cafe (Kw)", "Kw", W_CAFE, FILES[W_CAFE].tong),
    ];
    // Người dùng bỏ qua phần tiền thì không để ô trống
    for (vi_tri, file) in [(3, NUOC_CAP), (1, DIEN)] {
        if thieu[file].bo.contains(&tien(file)) && so.cot(file, tien(file)).is_empty() {
            o_so.remove(vi_tri);
        }
    }
    let ve = |ten: &str, file: usize| bieu_do(ten, FILES[file].don_vi, &so.cot(file, FILES[file].tong), p, today, &kiem::ngay_do(&thay, file), &k.muc_ngay(file), kiem::muc_ky(&k.trung_binh[file]));
    let bieu_do = vec![
        ve("Điện · Tổng Kw", DIEN),
        ve("Điện W Cafe · Tổng W-Cafe", W_CAFE),
        ve("Nước thủy cục · Tổng/m3", NUOC_CAP),
        ve("Nước thải · Tổng/m3", NUOC_THAI),
    ];
    Ok(TongQuan { co_nguon, o_so, bieu_do, ky: p.label(), bat_thuong: thay.into_iter().map(|t| t.dong).collect() })
}

pub async fn dung_the(pool: &PgPool, today: Day) -> Result<TheTrangChu, sqlx::Error> {
    let p = Period { ky: Ky::Month(today.month), year: today.year };
    let (so, co_nguon) = tokio::try_join!(so_bon_file(pool, p), co_nguon(pool, None))?;
    let o = |ten: &str, file: usize| -> OSo { o_so(ten, FILES[file].don_vi, &so.cot(file, FILES[file].tong), p, today) };
    Ok(TheTrangChu { co_nguon, nhan: p.label(), so: vec![o("Điện", DIEN), o("W Cafe", W_CAFE), o("Nước", NUOC_CAP)] })
}

/// Báo cáo năng lượng bot Zalo gửi theo lịch.
/// `bo` = tên các đồng hồ không gửi.
pub async fn tin_dinh_ky(pool: &PgPool, ky: KyTin, today: Day, bo: &[&str]) -> Result<Vec<String>, sqlx::Error> {
    // Kỳ đọc luôn kèm kỳ liền trước, nên đủ 14 ngày kể cả đầu tháng. Ngày 1 vẫn nói lũy kế của tháng vừa hết.
    let qua = tin::lui(today, 1);
    let p = if ky == KyTin::Thang { tin::thang_truoc(today) } else { Period { ky: Ky::Month(qua.month), year: qua.year } };
    let cd = kiem::cai_dat(pool);
    let (so, co, cd) = tokio::try_join!(so_bon_file(pool, p), co_nguon(pool, None), cd)?;
    if !co {
        return Ok(vec!["Năng Lượng chưa có nguồn dữ liệu.".into()]);
    }
    let mut la = kiem::doc_kiem(pool, &cd, p).await?.bat_thuong();
    if ky != KyTin::Thang && !p.contains(tin::lui(today, 7)) {
        la.extend(kiem::doc_kiem(pool, &cd, ky_truoc(p)).await?.bat_thuong());
    }
    let cot = |f: usize| so.cot(f, FILES[f].tong);
    let do_: Vec<_> = [("Điện", DIEN), ("W Cafe", W_CAFE), ("Nước", NUOC_CAP)].into_iter().filter(|d| !bo.contains(&d.0)).collect();
    let ten_bo: Vec<&str> = [("Điện", DIEN), ("W Cafe", W_CAFE), ("Nước", NUOC_CAP)].iter().filter(|d| bo.contains(&d.0)).map(|d| FILES[d.1].ten).collect();
    la.retain(|t| !ten_bo.contains(&t.dong.ten.as_str()));
    let luy_ke = if ky == KyTin::Thang { Vec::new() } else { do_.iter().map(|(ten, f)| o_so(ten, FILES[*f].don_vi, &cot(*f), p, today)).collect() };
    let so_do: Vec<_> = do_.iter().map(|&(ten, f)| tin::SoDo { ten, don_vi: FILES[f].don_vi, so: cot(f) }).collect();
    Ok(tin::tin(ky, &so_do, &luy_ke, &la.into_iter().map(|t| t.dong).collect::<Vec<_>>(), today))
}

async fn duoc_xem(feature: &str) -> Result<bool, ServerFnError> {
    // Khi dựng trang trên máy chủ, lớp chặn theo đường dẫn không chạy: tự kiểm ở đây
    feature_allowed(&require_user().await?, feature).await
}

pub async fn tong_quan(ky: Option<String>, nam: Option<i32>) -> Result<Option<TongQuan>, ServerFnError> {
    if !duoc_xem("nangluong.overview").await? {
        return Ok(None);
    }
    let today = Day::from(today_vn());
    let p = PeriodQuery::from_raw(ky.as_deref(), nam).resolve(today);
    dung_tong_quan(crate::server::db::pool(), p, today).await.map(Some).map_err(loi_he_thong)
}

pub async fn the_trang_chu() -> Result<Option<TheTrangChu>, ServerFnError> {
    if !duoc_xem("nangluong.overview").await? {
        return Ok(None);
    }
    dung_the(crate::server::db::pool(), Day::from(today_vn())).await.map(Some).map_err(loi_he_thong)
}

/// Trang số liệu của một file (vị trí trong `FILES`).
pub async fn so_lieu(file: usize, ky: Option<String>, nam: Option<i32>) -> Result<Option<SoLieu>, ServerFnError> {
    let f = &FILES[file];
    let toi = require_user().await?;
    if !feature_allowed(&toi, f.feature).await? {
        return Ok(None);
    }
    let pool = crate::server::db::pool();
    let p = PeriodQuery::from_raw(ky.as_deref(), nam).resolve(Day::from(today_vn()));
    let ((mut ngay, trung_binh), co_nguon, mut cho, cua, cd, thieu) = tokio::try_join!(
        dong_cua(pool, f, p),
        co_nguon(pool, Some(f.kind)),
        super::nhap::dang_cho(pool, f),
        super::nhap::ngay_cua_minh(pool, f, &toi),
        kiem::cai_dat(pool),
        cot_thieu(pool)
    )
    .map_err(loi_he_thong)?;
    let duoc = |ngay: &String| toi.role.can_edit() || cua.contains(ngay);
    ngay.iter_mut().for_each(|n| n.editable = duoc(&n.ngay));
    cho.iter_mut().for_each(|c| c.cua_minh = duoc(&c.ngay));
    // Không có cột chỉ số nào để ghi thì không nhập trong app
    let du_cot = !f.nhap.iter().all(|k| thieu[file].o.contains(&format!("so{k}")));
    let vi_sao = super::nhap::vi_sao_khong_nhap(pool, f, du_cot).await.map_err(loi_he_thong)?.unwrap_or_default().to_string();
    let thieu = chi_cot_trong(thieu.into_iter().nth(file).unwrap_or_default(), &ngay);
    Ok(Some(SoLieu { thieu, tu_lich: cd.tu_ngay.to_string(), co_nguon, ky: p.label(), ngay, trung_binh, nhap: vi_sao.is_empty(), vi_sao, hom_nay: today_vn().to_string(), cho }))
}
