//! Loại ngày của từng ngày số liệu và Điều kiện kiểm tra (đọc, lưu cài đặt, tìm số bất thường).
//! Ngày trước `tu_ngay`: chữ và số line người dùng đã gõ ở file Điện. Từ `tu_ngay`: tự lấy từ Lịch tiệc, dùng cho cả 4 file.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use chrono::{Datelike, NaiveDate};
use leptos::prelude::ServerFnError;
use serde_json::json;
use sqlx::types::{Json, Uuid};
use sqlx::PgPool;

use super::{loi_he_thong, NHOM};
use crate::api::auth::require_admin;
use crate::api::ghep_cot::{la_cot, la_tinh, Ghep};
use crate::api::equipment::MutationResult;
use crate::components::ui::day::Day;
use crate::components::ui::tong_quan::due_label;
use crate::components::ui::{Period, PeriodQuery, TodoItem, Tone};
use crate::event_visual::api::{tiec_theo_ngay, TiecTheoNgay};
use crate::nang_luong::api::{BatThuong, KieuBatThuong, KiemCaiDat, KiemLuu, MucKy, Ngay, TrungBinhLoai};
use crate::nang_luong::cot::{FileNangLuong, So, COT_SU_KIEN, DIEN, FILES, KINDS, SO_LINE, W_CAFE};
use crate::nang_luong::kiem::{LoaiNgay, Nguong, TrungBinh, LOAI_NGAY};
use crate::nang_luong::logic::{tron, viet_so, MucNgay};
use crate::server::auto_plan::today_vn;
use crate::server::databases::routing;

#[derive(Clone, Debug, PartialEq)]
pub struct CaiDat {
    pub tu_ngay: NaiveDate,
    /// Theo thứ tự `FILES`
    pub nguong: [Nguong; 4],
    /// Đối chiếu chữ, số line gõ tay với Lịch tiệc
    pub doi_su_kien: bool,
    pub doi_line: bool,
    pub lech_line: i32,
}

impl CaiDat {
    fn dang_luu(&self) -> KiemLuu {
        KiemLuu { tu_ngay: self.tu_ngay.to_string(), doi_su_kien: self.doi_su_kien, doi_line: self.doi_line, lech_line: self.lech_line, nguong: self.nguong.to_vec() }
    }
}

pub async fn cai_dat(pool: &PgPool) -> Result<CaiDat, sqlx::Error> {
    let (tu_ngay, nguong, doi_su_kien, doi_line, lech_line): (NaiveDate, serde_json::Value, bool, bool, i32) = sqlx::query_as("SELECT tu_ngay, nguong, doi_su_kien, doi_line, lech_line FROM nang_luong_dieu_kien WHERE id = 1").fetch_one(pool).await?;
    Ok(CaiDat { tu_ngay, nguong: KINDS.map(|k| serde_json::from_value(nguong[k].clone()).unwrap_or_default()), doi_su_kien, doi_line, lech_line })
}

/// Một ngày: chữ hiện ở cột Sự kiện, loại ngày, số line sảnh.
#[derive(Clone, Debug, PartialEq)]
pub struct MotNgay {
    pub chu: String,
    pub loai: LoaiNgay,
    pub line: Option<f64>,
}

/// Phần Sự kiện, Số line sảnh của một ngày trong file Điện.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Tay {
    /// `None` = file không có cột SỰ KIỆN
    pub chu: Option<String>,
    pub line: Option<f64>,
    /// File không có cột, người dùng chọn lấy từ Lịch tiệc
    pub tinh_chu: bool,
    pub tinh_line: bool,
}

impl Tay {
    fn moi(chu: String, line: Option<f64>, ghep: Option<&Ghep>) -> Self {
        let g = ghep.filter(|g| !g.is_empty());
        let cua = |t: &str| g.map(|g| g.get(t).map_or("", String::as_str));
        let (c, l) = (cua(COT_SU_KIEN), cua(FILES[DIEN].so[SO_LINE].sheet));
        let tinh = |v: Option<&str>| v.is_some_and(|v| la_tinh(v).is_some());
        Tay { chu: c.is_none_or(la_cot).then(|| chu.trim().to_string()), line, tinh_chu: tinh(c), tinh_line: tinh(l) }
    }
}

pub struct Lich {
    pub tu_ngay: NaiveDate,
    /// Từng ngày của file Điện
    pub tay: HashMap<NaiveDate, Tay>,
    pub tiec: TiecTheoNgay,
}

impl Lich {
    /// `None` = không biết loại ngày: ngày cũ không có ở file Điện, ngày mới nằm ngoài khoảng Lịch tiệc có phiếu.
    pub fn cua(&self, ngay: NaiveDate) -> Option<MotNgay> {
        let t = self.tay.get(&ngay);
        let tay = |t: &Tay| t.chu.as_ref().map(|chu| MotNgay { chu: chu.clone(), loai: LoaiNgay::tu_chu(chu), line: t.line });
        if ngay >= self.tu_ngay {
            return self.tu_lich(ngay).or_else(|| t.filter(|t| t.chu.as_ref().is_some_and(|c| !c.is_empty())).and_then(tay));
        }
        let t = t?;
        let lich = if t.tinh_chu || t.tinh_line { self.tu_lich(ngay) } else { None };
        let mut n = if t.tinh_chu { MotNgay { line: t.line, ..lich.clone()? } } else { tay(t)? };
        if t.tinh_line {
            n.line = lich.and_then(|l| l.line);
        }
        Some(n)
    }

    /// Chỉ theo Lịch tiệc.
    pub fn tu_lich(&self, ngay: NaiveDate) -> Option<MotNgay> {
        self.tiec.pham_vi.filter(|(a, b)| (*a..=*b).contains(&ngay))?;
        let t = self.tiec.ngay.get(&ngay).copied().unwrap_or_default();
        let loai = match (t.so_tiec, t.setup) {
            (0, false) => LoaiNgay::NoEvent,
            (0, true) => LoaiNgay::Setup,
            _ => LoaiNgay::Event,
        };
        // Có tiệc chưa biết số line thì tổng line của ngày chưa đúng: để trống, không đem đi tính
        Some(MotNgay { chu: loai.ten().to_string(), loai, line: (t.chua_line == 0).then_some(t.line as f64) })
    }

    /// Chữ, số line đã gõ ở file Điện lệch Lịch tiệc. Ô Sự kiện trống của ngày tự lấy, ô số line trống: bỏ qua.
    fn lech(&self, ngay: NaiveDate, cd: &CaiDat) -> Option<String> {
        let (Some(Tay { chu, line, .. }), Some(lich)) = (self.tay.get(&ngay), self.tu_lich(ngay)) else { return None };
        let khong_cot = chu.is_none();
        let chu = chu.as_deref().unwrap_or_default();
        let mut ra = Vec::new();
        let co_go = !chu.is_empty() || ngay < self.tu_ngay;
        if cd.doi_su_kien && !khong_cot && co_go && (LoaiNgay::tu_chu(chu) == LoaiNgay::Event) != (lich.loai == LoaiNgay::Event) {
            let go = if chu.is_empty() { "để trống".to_string() } else { format!("ghi \"{chu}\"") };
            ra.push(format!("Sự kiện {go}, Lịch tiệc: {}", lich.chu));
        }
        if let (true, Some(go), Some(l)) = (cd.doi_line, *line, lich.line) {
            if (go - l).abs() > cd.lech_line as f64 {
                ra.push(format!("Số line sảnh ghi {}, Lịch tiệc: {}", viet_so(go, So::Luong), viet_so(l, So::Luong)));
            }
        }
        (!ra.is_empty()).then(|| ra.join(". "))
    }
}

type HangDien = (NaiveDate, String, Vec<Option<f64>>, Uuid);

/// Lịch của khoảng `tu`–`den`. Lịch tiệc đọc lỗi thì ghi log và coi như chưa có phiếu: trang số liệu vẫn mở được.
pub async fn lich(pool: &PgPool, tu_ngay: NaiveDate, tu: NaiveDate, den: NaiveDate) -> Result<Lich, sqlx::Error> {
    let nhom = routing::pool_or(NHOM, pool);
    let dien = sqlx::query_as::<_, HangDien>(
        "SELECT DISTINCT ON (ngay) ngay, su_kien, so, source_id FROM nang_luong_ngay WHERE loai = $1 AND ngay BETWEEN $2 AND $3 ORDER BY ngay, ghi_luc DESC, source_id",
    )
    .bind(KINDS[DIEN])
    .bind(tu)
    .bind(den)
    .fetch_all(&nhom);
    let tiec = async {
        tiec_theo_ngay(pool, tu, den).await.unwrap_or_else(|e| {
            tracing::error!("Năng Lượng: không đọc được Lịch tiệc: {e}");
            TiecTheoNgay::default()
        })
    };
    let ghep = sqlx::query_as::<_, (Uuid, Json<Ghep>)>("SELECT id, ghep_cot FROM sheet_sources WHERE kind = $1").bind(KINDS[DIEN]).fetch_all(pool);
    let (dien, tiec, ghep) = tokio::join!(dien, tiec, ghep);
    let ghep: HashMap<Uuid, Json<Ghep>> = ghep?.into_iter().collect();
    let tay = dien?.into_iter().map(|(d, chu, so, id)| (d, Tay::moi(chu, so.get(SO_LINE).copied().flatten(), ghep.get(&id).map(|g| &g.0)))).collect();
    Ok(Lich { tu_ngay, tay, tiec })
}

/// Điền Sự kiện, Số line sảnh cho các ngày của một trang số liệu.
pub fn dien_ngay(f: &FileNangLuong, l: &Lich, ngay: NaiveDate, n: &mut Ngay) {
    let Some(m) = l.cua(ngay) else { return };
    n.su_kien = m.chu;
    n.line = m.line;
    if f.co_su_kien {
        if let Some(o) = n.so.get_mut(SO_LINE) {
            *o = m.line;
        }
    }
}

type HangKiem = (String, NaiveDate, String, Vec<Option<f64>>);

/// Một số tiêu thụ kèm loại ngày, số line.
struct MotSo {
    ngay: NaiveDate,
    so: f64,
    loai: LoaiNgay,
    line: Option<f64>,
    nguoi: String,
}

/// Mọi số của một kỳ kèm loại ngày và trung bình từng loại ngày của 4 file.
pub struct Kiem {
    /// Theo thứ tự `FILES`
    so: [Vec<MotSo>; 4],
    pub trung_binh: [TrungBinh; 4],
    nguong: [Nguong; 4],
    /// Chữ, số line gõ tay ở file Điện lệch Lịch tiệc: (ngày, lỗi, user nhập)
    lech: Vec<(NaiveDate, String, String)>,
}

/// Trung bình từng loại ngày có trong kỳ, để hiện.
pub fn muc_ky(t: &TrungBinh) -> Vec<MucKy> {
    LOAI_NGAY.iter().map(|l| mot_muc(t, *l)).filter(|m| m.ngay > 0).collect()
}

fn mot_muc(t: &TrungBinh, l: LoaiNgay) -> MucKy {
    let m = t.cua(l);
    MucKy { ten: l.ten().into(), ngay: m.ngay as u32, mot_ngay: m.mot_ngay, mot_line: m.mot_line, ngay_line: m.ngay_line as u32 }
}

pub async fn doc_kiem(pool: &PgPool, cd: &CaiDat, p: Period) -> Result<Kiem, sqlx::Error> {
    let (tu, den) = p.range();
    let (Some(tu), Some(den)) = (tu.to_naive(), den.to_naive()) else {
        return Ok(Kiem { so: Default::default(), trung_binh: Default::default(), nguong: cd.nguong, lech: Vec::new() });
    };
    let nhom = routing::pool_or(NHOM, pool);
    let hang = sqlx::query_as::<_, HangKiem>(
        "SELECT DISTINCT ON (loai, ngay) loai, ngay, nguoi_nhap, so FROM nang_luong_ngay WHERE loai = ANY($1) AND ngay BETWEEN $2 AND $3 ORDER BY loai, ngay, ghi_luc DESC, source_id",
    )
    .bind(KINDS.map(String::from).to_vec())
    .bind(tu)
    .bind(den)
    .fetch_all(&nhom);
    let (hang, l) = tokio::try_join!(hang, lich(pool, cd.tu_ngay, tu, den))?;
    let mut so: [Vec<_>; 4] = Default::default();
    let mut lech = Vec::new();
    for (loai, ngay, nguoi, s) in hang {
        let Some(k) = KINDS.iter().position(|x| *x == loai) else { continue };
        if k == DIEN {
            lech.extend(l.lech(ngay, cd).into_iter().map(|x| (ngay, x, nguoi.clone())));
        }
        if let (Some(v), Some(m)) = (s.get(FILES[k].tong).copied().flatten(), l.cua(ngay)) {
            so[k].push(MotSo { ngay, so: v, loai: m.loai, line: m.line, nguoi });
        }
    }
    let trung_binh = std::array::from_fn(|k| TrungBinh::tinh(so[k].iter().map(|x| (x.loai, x.line, x.so))));
    Ok(Kiem { so, trung_binh, nguong: cd.nguong, lech })
}

/// Một dòng bất thường: vị trí file, ngày, dòng để hiện.
pub struct Thay {
    pub file: usize,
    pub ngay: NaiveDate,
    /// Số tiêu thụ cao / thấp (tô đỏ biểu đồ); không thì là lệch Lịch tiệc
    pub so: bool,
    pub dong: BatThuong,
}

fn dong(file: usize, ngay: NaiveDate, kieu: KieuBatThuong, loi: String, nguoi: &str) -> BatThuong {
    let f = &FILES[file];
    BatThuong { ngay: Day::from(ngay).dmy(), slug: f.slug.into(), ky: format!("t{}", ngay.month()), nam: ngay.year(), ten: f.ten.into(), dien: matches!(file, DIEN | W_CAFE), kieu, loi, nguoi_nhap: nguoi.into() }
}

impl Kiem {
    /// Số bất thường trong kỳ, ngày mới nhất trước, cùng ngày thì theo thứ tự file.
    pub fn bat_thuong(&self) -> Vec<Thay> {
        let mut ra = Vec::new();
        for (k, f) in FILES.iter().enumerate() {
            let t = &self.trung_binh[k];
            for x in &self.so[k] {
                let Some(cao) = t.bat_thuong(x.loai, x.line, x.so, self.nguong[k]) else { continue };
                let muc = t.muc(x.loai, x.line).unwrap_or_default();
                let viet = |v: f64| format!("{} {}", viet_so(tron(v), So::Luong), f.don_vi);
                let (kieu, hon) = if cao { (KieuBatThuong::Cao, "hơn") } else { (KieuBatThuong::Thap, "kém") };
                let cach_tinh = match (t.cua(x.loai).mot_line, x.line.filter(|l| *l > 0.0)) {
                    (Some(l), Some(n)) => format!("{}: {} line × {} = {}", x.loai.ten(), viet_so(n, So::Luong), viet(l), viet(muc)),
                    _ => format!("Trung bình ngày {}: {}", x.loai.ten(), viet(muc)),
                };
                let loi = format!("{} {}, {hon} trung bình {} ({}%). {cach_tinh}", viet_so(x.so, So::Luong), f.don_vi, viet((x.so - muc).abs()), ((x.so - muc).abs() * 100.0 / muc).round());
                ra.push(Thay { file: k, ngay: x.ngay, so: true, dong: dong(k, x.ngay, kieu, loi, &x.nguoi) });
            }
        }
        for (ngay, loi, nguoi) in &self.lech {
            ra.push(Thay { file: DIEN, ngay: *ngay, so: false, dong: dong(DIEN, *ngay, KieuBatThuong::Lech, loi.clone(), nguoi) });
        }
        ra.sort_by(|a, b| b.ngay.cmp(&a.ngay).then(a.file.cmp(&b.file)));
        ra
    }

    /// Loại ngày và mức trung bình của từng ngày một file, để so trên biểu đồ.
    pub fn muc_ngay(&self, file: usize) -> MucNgay {
        let t = &self.trung_binh[file];
        self.so[file].iter().filter_map(|x| Some((Day::from(x.ngay), (x.loai.ten(), t.muc(x.loai, x.line)?)))).collect()
    }
}

/// Các ngày bất thường của một file, để tô đỏ biểu đồ.
pub fn ngay_do(thay: &[Thay], file: usize) -> BTreeSet<Day> {
    thay.iter().filter(|t| t.so && t.file == file).map(|t| Day::from(t.ngay)).collect()
}

/// Ô "Cần xử lý hôm nay": một dòng cho tháng này, cột Hạn là ngày bất thường mới nhất.
pub async fn viec_hom_nay(kinds: &[&str]) -> Result<Vec<TodoItem>, ServerFnError> {
    if !kinds.contains(&"nangluong.abnormal") {
        return Ok(Vec::new());
    }
    let pool = crate::server::db::pool();
    let today = Day::from(today_vn());
    let ky = PeriodQuery::default().resolve(today);
    let doc = async { doc_kiem(pool, &cai_dat(pool).await?, ky).await };
    let thay = doc.await.map_err(loi_he_thong)?.bat_thuong();
    // Số đã tiêu thụ thì không "xử lý xong" được từng ngày: gộp một dòng, khỏi lấp việc của ứng dụng khác
    Ok(thay
        .first()
        .map(|moi| TodoItem {
            at: moi.ngay.to_string(),
            work: format!("Số liệu bất thường · {}", ky.label()),
            due: due_label(Day::from(moi.ngay), today),
            status: format!("{} dòng", thay.len()),
            tone: Tone::Late,
            href: Some("/nang-luong/tong-quan".into()),
        })
        .into_iter()
        .collect())
}

pub async fn xem_cai_dat() -> Result<KiemCaiDat, ServerFnError> {
    require_admin().await?;
    let pool = crate::server::db::pool();
    let cd = cai_dat(pool).await.map_err(loi_he_thong)?;
    dung_cai_dat(pool, &cd).await.map_err(loi_he_thong)
}

/// Bảng trung bình ở Cài đặt không có ô chọn kỳ: lấy tháng này.
pub async fn dung_cai_dat(pool: &PgPool, cd: &CaiDat) -> Result<KiemCaiDat, sqlx::Error> {
    let ky = PeriodQuery::default().resolve(Day::from(today_vn()));
    let k = doc_kiem(pool, cd, ky).await?;
    let trung_binh = LOAI_NGAY.map(|l| TrungBinhLoai { ten: l.ten().into(), file: k.trung_binh.iter().map(|t| mot_muc(t, l)).collect() }).to_vec();
    Ok(KiemCaiDat { luu: cd.dang_luu(), ky: ky.label(), trung_binh })
}

pub async fn bam_luu(n: KiemLuu) -> Result<MutationResult, ServerFnError> {
    let toi = require_admin().await?;
    luu(crate::server::db::pool(), toi.id, &n).await.map_err(loi_he_thong)
}

pub async fn luu(pool: &PgPool, nguoi: Uuid, n: &KiemLuu) -> Result<MutationResult, sqlx::Error> {
    let Some(tu_ngay) = n.tu_ngay.parse::<NaiveDate>().ok().filter(|d| (2000..=2100).contains(&d.year())) else {
        return Ok(MutationResult::failure("Ngày bắt đầu không hợp lệ."));
    };
    let Ok(nguong) = <[Nguong; 4]>::try_from(n.nguong.clone()) else { return Ok(MutationResult::failure("Thiếu số đo, tải lại trang rồi thử lại.")) };
    for (f, x) in FILES.iter().zip(&nguong) {
        if let Err(e) = x.kiem_nhap() {
            return Ok(MutationResult::failure(format!("{}: {e}", f.ten)));
        }
    }
    if !(0..=1000).contains(&n.lech_line) {
        return Ok(MutationResult::failure("Số line được lệch từ 0 đến 1000."));
    }
    let cu = cai_dat(pool).await?;
    let moi = CaiDat { tu_ngay, nguong, doi_su_kien: n.doi_su_kien, doi_line: n.doi_line, lech_line: n.lech_line };
    if cu == moi {
        return Ok(MutationResult { ok: true, message: "Không có gì thay đổi.".into(), code: String::new() });
    }
    let theo_loai: BTreeMap<&str, Nguong> = KINDS.into_iter().zip(nguong).collect();
    let mut tx = pool.begin().await?;
    sqlx::query("UPDATE nang_luong_dieu_kien SET tu_ngay = $1, nguong = $2, updated_by = $3, doi_su_kien = $4, doi_line = $5, lech_line = $6, updated_at = now() WHERE id = 1")
        .bind(tu_ngay)
        .bind(json!(theo_loai))
        .bind(nguoi)
        .bind(n.doi_su_kien)
        .bind(n.doi_line)
        .bind(n.lech_line)
        .execute(&mut *tx)
        .await?;
    sqlx::query(
        "INSERT INTO maintenance_history (user_id, entity_type, entity_id, action, summary, before_data, after_data) \
         VALUES ($1, 'app', NULL, 'UPDATE', 'Sửa Điều kiện kiểm tra Năng Lượng', $2, $3)",
    )
    .bind(nguoi)
    .bind(json!(cu.dang_luu()))
    .bind(json!(moi.dang_luu()))
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(MutationResult { ok: true, message: "Đã lưu.".into(), code: String::new() })
}
