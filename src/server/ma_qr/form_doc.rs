//! Chỉ đọc database, không mở Google Sheet (`server/ban_sao.rs`).
//!
//! Đọc nguồn cho ô Hiện dữ liệu và Bảng lịch sử, theo mã. Mỗi nguồn chỉ giữ các cột form cần, trong bộ nhớ tối đa 1 phút, để
//! nhiều người quét liền nhau không phải đọc lại cả bảng.

use std::collections::HashMap;
use std::sync::{Arc, LazyLock, Mutex};
use std::time::{Duration, Instant};

use sqlx::types::Uuid;
use sqlx::PgPool;
use tokio::sync::Semaphore;

use super::mau::{doc_nguon, tach};
use crate::server::auth::users;
use crate::server::chuyen_doi::tinh::Nguon;
use crate::server::import::text::khoa_id;
use crate::tool::kieu_form::*;
use crate::tool::kieu_qr::NguonQr;

const GIU: Duration = Duration::from_secs(60);
const GIU_LOI: Duration = Duration::from_secs(10);
const CHO_DOC: Duration = Duration::from_secs(20);
const SO_BANG: usize = 20;

/// Phần cần dùng của một nguồn: mã viết hoa -> các dòng.
#[derive(Debug, Default)]
pub struct Rut {
    cot: Vec<String>,
    dong: HashMap<String, Vec<Vec<String>>>,
}

/// Các cột form cần ở một nguồn.
pub fn cot_can(o: &[O], nguon: &str) -> Vec<String> {
    let mut ra: Vec<String> = Vec::new();
    for o in o.iter().filter(|o| o.nguon == nguon && !o.loai.la_nhap()) {
        let cot: Vec<&String> = if o.loai == LoaiO::Hien { vec![&o.cot] } else { o.cot_ls.iter().chain([&o.cot_ngay]).collect() };
        for c in cot {
            if !c.is_empty() && !ra.contains(c) {
                ra.push(c.clone());
            }
        }
    }
    ra
}

pub fn vi_tri(dau: &[String], cot: &str) -> Result<usize, String> {
    match dau.iter().filter(|d| !cot.is_empty() && *d == cot).count() {
        0 if cot.is_empty() => Err("Chưa chọn cột khớp với mã.".into()),
        0 => Err(format!("Nguồn không có cột “{cot}”.")),
        1 => Ok(dau.iter().position(|d| d == cot).unwrap_or_default()),
        n => Err(format!("Nguồn có {n} cột cùng tên “{cot}”.")),
    }
}

pub fn rut(n: &Nguon, cot_ma: &str, can: &[String]) -> Result<Rut, String> {
    let (dau, dong) = tach(n);
    let m = vi_tri(dau, cot_ma)?;
    let vt = can.iter().map(|c| vi_tri(dau, c)).collect::<Result<Vec<_>, _>>()?;
    let mut ra = Rut { cot: can.to_vec(), ..Default::default() };
    for d in dong.iter().filter(|d| !d[m].is_empty()) {
        ra.dong.entry(khoa_id(&d[m])).or_default().push(vt.iter().map(|i| d[*i].clone()).collect());
    }
    Ok(ra)
}

impl Rut {
    pub fn co(&self, ma: &str) -> bool {
        self.dong.contains_key(&khoa_id(ma))
    }

    /// Dữ liệu của một ô cho các mã (một thiết bị có thể có vài ID cũ).
    pub fn lay(&self, o: &O, ma: &[String]) -> OMo {
        let i = |c: &str| self.cot.iter().position(|x| x == c);
        let khoa: std::collections::BTreeSet<String> = ma.iter().map(|m| khoa_id(m)).collect();
        let dong: Vec<&Vec<String>> = khoa.iter().filter_map(|m| self.dong.get(m)).flatten().collect();
        let mut ra = OMo { o: o.clone(), ..Default::default() };
        if o.loai == LoaiO::Hien {
            ra.gia_tri = i(&o.cot).and_then(|i| dong.first().map(|d| d[i].clone())).unwrap_or_default();
            return ra;
        }
        // Không có cột ngày thì coi dòng nằm dưới là mới hơn
        let mut dong: Vec<&Vec<String>> = dong.into_iter().rev().collect();
        if let Some(n) = i(&o.cot_ngay) {
            dong.sort_by_cached_key(|d| std::cmp::Reverse(khoa_ngay(&d[n])));
        }
        let cot: Vec<usize> = o.cot_ls.iter().filter_map(|c| i(c)).collect();
        ra.dong = dong.into_iter().take(o.so_dong).map(|d| cot.iter().map(|c| d[*c].clone()).collect()).collect();
        ra
    }
}

type Khoa = (Uuid, i32, i32, String);
type Ket = Arc<Result<Rut, String>>;
static KHO: LazyLock<Mutex<HashMap<Khoa, (Instant, Ket)>>> = LazyLock::new(Default::default);
/// Mỗi lúc chỉ đọc một nguồn, để máy chủ không giữ nhiều bảng lớn cùng lúc.
static LUOT: Semaphore = Semaphore::const_new(1);

fn trong_kho(k: &Khoa) -> Option<Ket> {
    let mut kho = KHO.lock().unwrap_or_else(|e| e.into_inner());
    kho.retain(|_, (l, r)| l.elapsed() < if r.is_ok() { GIU } else { GIU_LOI });
    kho.get(k).map(|x| x.1.clone())
}

/// Vừa đồng bộ xong: lần quét sau lấy bản mới.
pub fn quen() {
    KHO.lock().unwrap_or_else(|e| e.into_inner()).clear();
}

/// Đọc theo quyền của người lưu form lần cuối.
async fn doc(pool: &PgPool, nguoi: Option<Uuid>, n: &NguonQr, cot_ma: &str, can: &[String]) -> Result<Rut, String> {
    let loi = |e: sqlx::Error| {
        tracing::error!("form mã QR: {e}");
        "Không đọc được dữ liệu.".to_string()
    };
    let ai = async {
        match nguoi {
            Some(id) => users::theo_id(pool, id).await,
            None => Ok(None),
        }
    };
    let (me, anh) = tokio::try_join!(ai, crate::server::apps::snapshot(pool)).map_err(loi)?;
    let Some(me) = me else { return Err("Tài khoản lưu form này không còn hoạt động.".into()) };
    let quyen = crate::server::apps::allowed_feature_keys(&anh, &crate::server::apps::Who::of(&me));
    rut(&doc_nguon(pool, &me, &quyen, n, false).await?, cot_ma, can)
}

pub struct CanDoc<'a> {
    pub form: Uuid,
    pub ban: i32,
    pub ban_mau: i32,
    pub nguoi: Option<Uuid>,
    /// Nguồn mã của mẫu và cột mã
    pub goc: (&'a NguonQr, &'a str),
    /// `false` = chỉ lấy nguồn đang có sẵn trong bộ nhớ, còn lại để `cho`
    pub doc: bool,
}

/// Các ô của form cho một mã. Nguồn nào không đọc được thì chỉ ô của nguồn đó báo lỗi, form vẫn mở.
pub async fn cac_o(pool: &PgPool, c: &CanDoc<'_>, ch: &CauHinhForm, ma: &[String]) -> Vec<OMo> {
    let mut nguon: HashMap<&str, Ket> = HashMap::new();
    for o in ch.o.iter().filter(|o| !o.loai.la_nhap()) {
        if nguon.contains_key(o.nguon.as_str()) {
            continue;
        }
        let khoa = (c.form, c.ban, c.ban_mau, o.nguon.clone());
        let ket = match trong_kho(&khoa) {
            Some(k) => k,
            None if !c.doc => continue,
            None => {
                let _luot = LUOT.acquire().await;
                match trong_kho(&khoa) {
                    Some(k) => k,
                    None => {
                        let (n, cot) = ch.nguon.iter().find(|n| n.ma == o.nguon).map_or(c.goc, |n| (&n.nguon, n.cot_ma.as_str()));
                        let can = cot_can(&ch.o, &o.nguon);
                        let r = tokio::time::timeout(CHO_DOC, doc(pool, c.nguoi, n, cot, &can)).await.unwrap_or_else(|_| Err("Đọc nguồn quá lâu.".into()));
                        if let Err(e) = &r {
                            tracing::warn!("form mã QR {}: nguồn “{}”: {e}", c.form, n.ten);
                        }
                        let r = Arc::new(r);
                        let mut kho = KHO.lock().unwrap_or_else(|e| e.into_inner());
                        if kho.len() >= SO_BANG {
                            kho.clear();
                        }
                        kho.insert(khoa, (Instant::now(), r.clone()));
                        r
                    }
                }
            }
        };
        nguon.insert(&o.nguon, ket);
    }
    ch.o.iter()
        .map(|o| match nguon.get(o.nguon.as_str()).filter(|_| !o.loai.la_nhap()).map(|r| r.as_ref()) {
            Some(Ok(r)) => r.lay(o, ma),
            // Người quét có thể là người ngoài: không đưa lý do chi tiết ra
            Some(Err(_)) => OMo { o: o.clone(), loi: "Chưa đọc được dữ liệu.".into(), ..Default::default() },
            None => OMo { o: o.clone(), cho: !o.loai.la_nhap(), ..Default::default() },
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lay_dong_moi_nhat_theo_ngay() {
        let r = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        let n = Nguon { luoi: vec![r(&["ID", "Ngày", "Việc"]), r(&["a1", "05/03/2026", "B"]), r(&["A1", "01/12/2026", "C"]), r(&["A1", "", "Không ngày"]), r(&["A1", "02/01/2025", "A"]), r(&["A2", "01/01/2026", "X"]), r(&["", "", "Y"])], ..Default::default() };
        let mut o = O { loai: LoaiO::LichSu, cot_ls: r(&["Việc"]), so_dong: 3, cot_ngay: "Ngày".into(), ..Default::default() };
        let x = rut(&n, "ID", &cot_can(std::slice::from_ref(&o), "")).unwrap();
        assert_eq!(x.lay(&o, &r(&["A1"])).dong, [r(&["C"]), r(&["B"]), r(&["A"])]);
        o.cot_ngay.clear();
        assert_eq!(x.lay(&o, &r(&["A1"])).dong[0], r(&["A"]), "không có cột ngày: dòng dưới cùng trước");
        let h = O { loai: LoaiO::Hien, cot: "Việc".into(), ..Default::default() };
        assert_eq!((x.lay(&h, &r(&["A2"])).gia_tri.as_str(), x.lay(&h, &r(&["A9"])).gia_tri.as_str()), ("X", ""));
        assert!(rut(&n, "Mã", &[]).is_err() && rut(&n, "", &[]).is_err() && rut(&n, "ID", &r(&["Khu"])).is_err());
    }
}
