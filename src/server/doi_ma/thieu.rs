//! Dòng trên Google Sheet (Danh sách thiết bị) mà app không nhận: trống ID, trùng ID, thiếu tên… (người dùng, 30/12/2026:
//! "tổng tôi có là 1089 thiết bị. lấy chỉ được 995 thiết bị, không có chõ nào để sửa hay kiểm tra").
//! Sheet chỉ mở khi người dùng bấm Kiểm tra. Admin đồng ý thì app ghi ID vào đúng ô ID của dòng đó rồi đồng bộ; ô khác giữ nguyên.

use std::collections::{HashMap, HashSet};

use sqlx::types::Uuid;
use sqlx::PgPool;

use super::kiem;
use super::soan;
use crate::api::validate::check_code;
use crate::server::auth::users::AuthUser;
use crate::server::ghi_sheet::google::{self, Bang, SheetThat};
use crate::server::ghi_sheet::logic::{lenh_o, vung_doc, O};
use crate::server::ghi_sheet::{self, hang_cho, THIET_BI};
use crate::server::import::text::{clean, key, khoa_id};
use crate::server::ma_thiet_bi::{dang_do, so_tiep_n, BangMa, DANG_DOI};
use crate::server::sheet_sources::{self, SheetSourceRow};
use crate::server::sheet_sync::db::{self, RunOpts};
use crate::server::sheet_sync::parse::{map_columns, parse_equipment, split_header, Kind};
use crate::tool::kieu::KetQua;
use crate::tool::kieu_doi_ma::{DongThieu, NguonThieu, TrangThieu};

pub const TOI_DA: usize = 5000;

/// Một bảng vừa đọc, soi theo đúng luật của lượt đồng bộ.
pub struct Soi {
    pub tong: usize,
    /// khoa_id của các dòng nhận được
    pub nhan: Vec<String>,
    pub bo: Vec<DongThieu>,
    /// Mọi ID đang ghi trên Sheet
    pub ma: Vec<String>,
}

pub fn soi(rows: &[Vec<String>], hang: i32, bang: &BangMa) -> Result<Soi, String> {
    let p = parse_equipment(rows, hang, bang)?;
    let (tieu_de, data) = split_header(rows, hang)?;
    let cot = map_columns(Kind::Equipment, tieu_de)?;
    let nhan: HashSet<usize> = p.rows.iter().map(|r| r.line).collect();
    let ly_do: HashMap<usize, &str> = p.issues.iter().filter(|i| i.line > 0 && !nhan.contains(&i.line)).map(|i| (i.line, i.message.as_str())).collect();
    let o = |r: &[String], ten: &str| cot.idx(ten).and_then(|c| r.get(c)).map(|s| clean(s)).unwrap_or_default();
    let mut dong_cua: HashMap<String, Vec<usize>> = HashMap::new();
    let mut bo = Vec::new();
    for (i, r) in data.iter().enumerate() {
        let dong = hang as usize + 1 + i;
        let ma = o(r, "code");
        if !ma.is_empty() {
            dong_cua.entry(khoa_id(&bang.nay(&ma))).or_default().push(dong);
        }
        if let Some(ly_do) = ly_do.get(&dong) {
            bo.push(DongThieu { dong, ma, ten: o(r, "name"), nhom: o(r, "group"), vi_tri: o(r, "location"), ly_do: ly_do.to_string(), ..Default::default() });
        }
    }
    let co_nhom = cot.idx("group").is_some();
    for d in &mut bo {
        let du = !d.ten.is_empty() && (!d.nhom.is_empty() || !co_nhom);
        let trung = dong_cua.get(&khoa_id(&bang.nay(&d.ma))).filter(|v| !d.ma.is_empty() && v.len() > 1);
        d.sua = du && (d.ma.is_empty() || trung.is_some());
        if d.sua {
            d.ly_do = match trung {
                Some(v) => format!("Trùng ID với dòng {}", v.iter().filter(|x| **x != d.dong).map(usize::to_string).collect::<Vec<_>>().join(", ")),
                None => "Chưa có ID".into(),
            };
        }
    }
    let ma = data.iter().map(|r| o(r, "code")).filter(|m| !m.is_empty()).collect();
    Ok(Soi { tong: p.total_rows, nhan: p.rows.iter().map(|r| khoa_id(&r.code)).collect(), bo, ma })
}

/// Mỗi nhóm trùng ID một dòng giữ ID: dòng cùng tên với thiết bị mang ID đó trong app, không có thì dòng đầu.
pub fn chon_giu(ds: &mut [DongThieu], ten_app: &HashMap<String, String>) {
    let mut nhom: HashMap<String, Vec<usize>> = HashMap::new();
    for (i, d) in ds.iter().enumerate().filter(|(_, d)| d.sua && !d.ma.is_empty()) {
        nhom.entry(khoa_id(&d.ma)).or_default().push(i);
    }
    for (ma, v) in nhom {
        let cung_ten = v.iter().find(|&&i| ten_app.get(&ma).is_some_and(|t| key(t) == key(&ds[i].ten)));
        let i = *cung_ten.unwrap_or(&v[0]);
        ds[i].giu = true;
    }
}

/// Điền ID gợi ý theo mẫu cho các dòng chỉ vướng ID, trừ dòng giữ ID. Không dùng lại ID nào đang có ở app, lịch sử hay trên Sheet.
pub fn goi_y(dau: &str, ds: &mut [DongThieu], mut da_co: Vec<String>) {
    let Some(dau) = kiem::dau_ma(dau) else { return };
    for d in ds.iter_mut().filter(|d| d.sua && !d.giu) {
        d.ma_moi = so_tiep_n(&kiem::tien_to(&dau, &d.nhom, &[]), &da_co, 4);
        da_co.push(d.ma_moi.clone());
    }
}

/// Số dòng bị bỏ ở lượt đồng bộ gần nhất (đọc database, không mở Sheet).
pub async fn dem(main: &PgPool) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar("SELECT count(DISTINCT (i.source_id, i.row_no)) FROM sheet_source_issues i JOIN sheet_sources s ON s.id = i.source_id WHERE s.kind = 'equipment' AND s.is_active AND i.run_kind = 'sync' AND i.row_no > 0 AND (i.level = 'ERROR' OR i.code = 'duplicate')")
        .fetch_one(main)
        .await
}

pub async fn xem(main: &PgPool, nguoi: Uuid, dau: &str) -> Result<TrangThieu, sqlx::Error> {
    let (nguon, b) = tokio::try_join!(hang_cho::nguon_bat(main, THIET_BI), soan::doc(main, nguoi))?;
    let doc = futures_util::future::join_all(nguon.iter().map(db::fetch)).await;
    let (mut ra, mut da_co, mut tren, mut du) = (TrangThieu::default(), soan::da_co(&b, &b.nhap), HashSet::new(), !nguon.is_empty());
    for (src, kq) in nguon.iter().zip(doc) {
        let mut n = NguonThieu { id: src.id.to_string(), ten: src.label.clone(), sheet_id: src.sheet_id.clone(), ..Default::default() };
        let doc = match kq {
            Ok(r) => {
                crate::server::source_issues::ensure_gid(main, src, false).await;
                n.gid = sqlx::query_scalar("SELECT sheet_gid FROM sheet_sources WHERE id = $1").bind(src.id).fetch_one(main).await?;
                // Làm thử một lượt đồng bộ (không lưu) để biết phần nhận được có khớp app không
                match db::run_rows(main, nguoi, src, &r, false).await {
                    Ok(p) if p.ok => {
                        (n.moi, n.khac) = (p.new_rows, p.updated_rows);
                        soi(&r, src.header_row, &b.bang)
                    }
                    Ok(p) => Err(p.message),
                    Err(e) => Err(e.to_string()),
                }
            }
            Err(e) => Err(e.to_string()),
        };
        match doc {
            Ok(s) => {
                (n.tong, n.nhan) = (s.tong, s.nhan.len());
                tren.extend(s.nhan);
                tren.extend(s.ma.iter().map(|m| khoa_id(&b.bang.nay(m))));
                da_co.extend(s.ma.iter().map(|m| m.to_uppercase()));
                ra.dong.extend(s.bo.into_iter().map(|d| DongThieu { nguon: n.id.clone(), ..d }));
            }
            Err(m) => (n.loi, du) = (m, false),
        }
        ra.nguon.push(n);
    }
    let ten_app = b.ds.iter().map(|t| (khoa_id(&t.ma), t.ten.clone())).collect();
    for n in &ra.nguon {
        // Mỗi file một nhóm riêng: hai file cùng ghi một ID là chuyện thường
        if let Some(i) = ra.dong.iter().position(|d| d.nguon == n.id) {
            let het = i + ra.dong[i..].iter().take_while(|d| d.nguon == n.id).count();
            chon_giu(&mut ra.dong[i..het], &ten_app);
        }
    }
    goi_y(dau, &mut ra.dong, da_co);
    if du {
        ra.chi_app = b.ds.iter().filter(|t| !tren.contains(&khoa_id(&t.ma))).map(|t| format!("{} {}", t.ma, t.ten)).collect();
    }
    Ok(ra)
}

/// Ghi ID mới vào ô ID của từng dòng trong một file. Sheet đã đổi khác lúc xem, hoặc có một dòng không hợp lệ, thì không ghi dòng nào.
pub async fn ghi_mot<B: Bang>(bang: &B, src: &SheetSourceRow, ds: &[DongThieu], ma: &BangMa, cam: &HashSet<String>) -> Result<(), String> {
    let vung = vung_doc(&src.sheet_range).ok_or_else(|| format!("Vùng đọc \"{}\" là vùng đặt tên, app không biết ghi vào ô nào. Hãy đổi thành dạng Tên tab!A:Z.", src.sheet_range))?;
    let loi = |e| google::cau_loi(&e, src);
    let nd = bang.doc().await.map_err(loi)?;
    let s = soi(&nd.chu, src.header_row, ma)?;
    let cot = map_columns(Kind::Equipment, split_header(&nd.chu, src.header_row)?.0)?.idx("code").ok_or("Không thấy cột ID trên Sheet.")?;
    let bo: HashMap<usize, &DongThieu> = s.bo.iter().filter(|d| d.sua).map(|d| (d.dong, d)).collect();
    let tren: HashSet<String> = s.ma.iter().map(|m| khoa_id(m)).collect();
    let mut moi = HashSet::new();
    let mut lenh = Vec::new();
    let (gid, _) = bang.tab().await.map_err(loi)?.ok_or("Không tìm thấy tab của nguồn trên Google Sheet.")?;
    for d in ds {
        if !bo.get(&d.dong).is_some_and(|c| khoa_id(&c.ma) == khoa_id(&d.ma) && clean(&c.ten) == clean(&d.ten)) {
            return Err(format!("Dòng {} trên Sheet đã đổi sau khi kiểm tra. Bấm Kiểm tra lại.", d.dong));
        }
        if nd.cong_thuc.get(d.dong - 1).and_then(|r| r.get(cot)).is_some_and(|c| !c.is_empty()) {
            return Err(format!("Ô ID ở dòng {} là công thức, app không ghi đè.", d.dong));
        }
        check_code(&d.ma_moi).map_err(|m| format!("Dòng {}: {m}", d.dong))?;
        let k = khoa_id(&d.ma_moi);
        if tren.contains(&k) || cam.contains(&k) || !moi.insert(k) {
            return Err(format!("Dòng {}: ID {} đã có rồi, chọn ID khác.", d.dong, d.ma_moi));
        }
        lenh.push(lenh_o(gid, vung.dong + d.dong - 1, vung.cot + cot, &O::Chu(d.ma_moi.clone())));
    }
    // Mất câu trả lời giữa đường thì vẫn đọc lại để biết đã ghi chưa
    let gui = bang.gui(lenh).await;
    let sau = bang.doc().await.map_err(loi)?;
    let dung = ds.iter().all(|d| sau.chu.get(d.dong - 1).and_then(|r| r.get(cot)).is_some_and(|o| clean(o) == d.ma_moi));
    match gui {
        _ if dung => Ok(()),
        Err(e) => Err(loi(e)),
        Ok(()) => Err(ghi_sheet::ghi::KHONG_KHOP.into()),
    }
}

/// Admin đã đồng ý: ghi ID lên Sheet rồi đồng bộ để thiết bị vào app.
pub async fn ghi(main: &PgPool, me: &AuthUser, ds: Vec<DongThieu>) -> Result<KetQua, sqlx::Error> {
    if ds.is_empty() || ds.len() > TOI_DA {
        return Ok(KetQua::loi(format!("Chọn từ 1 đến {TOI_DA} dòng.")));
    }
    if dang_do(main).await? {
        return Ok(KetQua::loi(DANG_DOI));
    }
    let b = soan::doc(main, me.id).await?;
    let mut cam: HashSet<String> = soan::da_co(&b, &b.nhap).iter().map(|m| khoa_id(m)).collect();
    let mut theo: Vec<(String, Vec<DongThieu>)> = Vec::new();
    for mut d in ds {
        d.ma_moi = clean(&d.ma_moi).to_uppercase();
        match theo.iter_mut().find(|t| t.0 == d.nguon) {
            Some(t) => t.1.push(d),
            None => theo.push((d.nguon.clone(), vec![d])),
        }
    }
    let (mut xong, mut them, mut loi) = (0, 0, Vec::new());
    for (nguon, ds) in theo {
        let Ok(id) = nguon.parse::<Uuid>() else { return Ok(KetQua::loi("Nguồn không hợp lệ.")) };
        let Some(src) = sheet_sources::get(main, id).await?.filter(|s| s.kind == THIET_BI && s.is_active) else {
            loi.push("Nguồn này đã tắt hoặc không còn.".into());
            continue;
        };
        let kq = {
            let _khoa = ghi_sheet::khoa().await;
            match SheetThat::mo(&src).await {
                Ok(bang) => ghi_mot(&bang, &src, &ds, &b.bang, &cam).await,
                Err(e) => Err(google::cau_loi(&e, &src)),
            }
        };
        if let Err(m) = kq {
            loi.push(format!("{}: {m}", src.label));
            continue;
        }
        xong += ds.len();
        cam.extend(ds.iter().map(|d| khoa_id(&d.ma_moi)));
        ghi_nhat_ky(main, me.id, id, &ds).await?;
        match db::run(main, me.id, id, &RunOpts::auto()).await {
            Ok(p) if p.ok => them += p.new_rows,
            Ok(p) => loi.push(format!("{}: đã ghi ID lên Sheet nhưng chưa nhận vào app: {}", src.label, p.message)),
            Err(e) => loi.push(format!("{}: đã ghi ID lên Sheet nhưng chưa nhận vào app: {e}", src.label)),
        }
    }
    let dau = if xong > 0 { format!("Đã ghi ID cho {xong} dòng trên Google Sheet") } else { String::new() };
    Ok(match (xong, loi.is_empty()) {
        (_, true) => KetQua { ok: true, message: format!("{dau}. App nhận thêm {them} thiết bị."), ..Default::default() },
        (0, _) => KetQua::loi(loi.join(" ")),
        _ => KetQua::loi(format!("{dau}. {}", loi.join(" "))),
    })
}

pub async fn ghi_nhat_ky(main: &PgPool, nguoi: Uuid, nguon: Uuid, ds: &[DongThieu]) -> Result<(), sqlx::Error> {
    let ke: Vec<String> = ds.iter().take(5).map(|d| format!("dòng {} {}→ {}", d.dong, if d.ma.is_empty() { String::new() } else { format!("{} ", d.ma) }, d.ma_moi)).collect();
    let dong: Vec<serde_json::Value> = ds.iter().map(|d| serde_json::json!({ "dong": d.dong, "cu": d.ma, "moi": d.ma_moi })).collect();
    sqlx::query("INSERT INTO maintenance_history (user_id, entity_type, entity_id, action, summary, after_data) VALUES ($1, 'sheet_source', $2, 'UPDATE', $3, $4)")
        .bind(nguoi)
        .bind(nguon)
        .bind(format!("Ghi ID cho {} dòng trống hoặc trùng ID trên Google Sheet: {}{}", ds.len(), ke.join(", "), if ds.len() > 5 { "…" } else { "" }))
        .bind(serde_json::json!({ "id": dong }))
        .execute(main)
        .await
        .map(|_| ())
}

#[cfg(test)]
#[test]
fn soi_dong_bi_bo_va_goi_y() {
    let r = |v: [&str; 4]| v.map(String::from).to_vec();
    let luoi = [
        r(["ID THIẾT BỊ", "TÊN THIẾT BỊ", "NHÓM THIẾT BỊ", "VỊ TRÍ"]),
        r(["A1", "Loa", "Âm thanh", "Kho"]),
        r(["", "Loa 2", "Âm thanh", "Sảnh"]),
        r(["A2", "Loa 3", "Âm thanh", ""]),
        r(["a 2", "Mixer", "Âm thanh", ""]),
        r(["", "", "Âm thanh", ""]),
        r(["", "", "", ""]),
    ];
    let mut s = soi(&luoi, 1, &BangMa::default()).unwrap();
    assert_eq!((s.tong, s.nhan.len(), s.bo.len()), (5, 1, 4), "mọi dòng: nhận được hoặc có trong danh sách bị bỏ");
    chon_giu(&mut s.bo, &HashMap::from([(khoa_id("a 2"), "MIXER".to_string())]));
    assert_eq!(s.bo.iter().filter(|d| d.giu).map(|d| d.dong).collect::<Vec<_>>(), [5], "dòng cùng tên với app giữ ID");
    s.bo.iter_mut().for_each(|d| d.giu = false);
    chon_giu(&mut s.bo, &HashMap::new());
    assert_eq!(s.bo.iter().filter(|d| d.giu).map(|d| d.dong).collect::<Vec<_>>(), [4], "app chưa có thì dòng đầu giữ ID");
    goi_y("tec", &mut s.bo, vec!["TEC-AT-0007".into()]);
    let xem: Vec<_> = s.bo.iter().map(|d| (d.dong, d.sua, d.ly_do.as_str(), d.ma_moi.as_str())).collect();
    assert_eq!(xem[..3], [(3, true, "Chưa có ID", "TEC-AT-0008"), (4, true, "Trùng ID với dòng 5", ""), (5, true, "Trùng ID với dòng 4", "TEC-AT-0009")]);
    assert!(!xem[3].1 && xem[3].2.contains("TÊN THIẾT BỊ") && xem[3].3.is_empty(), "{:?}", xem[3]);
}
