//! Nguồn Google Sheet của thẻ tự tạo: tìm cột theo ô của thẻ, đọc dòng, đồng bộ vào bảng riêng của thẻ. App chỉ đọc Sheet của nguồn.

use std::collections::BTreeMap;

use sqlx::types::Uuid;
use sqlx::PgPool;

use super::auto_plan::today_vn;
use super::nguon_chung::{can_xac_nhan, doc_chu, luu, luu_y};
use super::sheet_sources::SheetSourceRow;
use super::sheet_sync::db::SyncError;
use super::sheet_sync::parse::header_report_for;
use super::sheets::{column_letter, range_tab};
use super::the_tu_tao::{self as kho, Loi};
use crate::api::ghep_cot::CotCan;
use crate::api::sheet_sources::HeaderReport;
use crate::api::sheet_sync::{SyncColumn, SyncLine, SyncPreview, MAX_LIST};
use crate::the_tu_tao::tu_bang::tim_cot;
use crate::the_tu_tao::{so_cua, Dong, KieuNoi, TheTuTao};

/// Tiêu đề nằm trong mấy dòng đầu.
const DAU: usize = 15;

/// Cột của một bảng theo các ô của thẻ.
pub struct CotNguon {
    /// Hàng tiêu đề, đếm từ 0
    pub hang: usize,
    /// (mã ô, vị trí cột)
    pub cot: Vec<(String, usize)>,
    pub bao_cao: HeaderReport,
}

/// Các ô nhập chữ, số của thẻ kèm tên cột: cột đã ghép lúc tạo thẻ, không thấy thì theo tên ô.
fn cot_o_hang(the: &TheTuTao, tieu_de: &[String]) -> (Vec<(String, usize)>, Vec<(String, bool)>) {
    let (mut cot, mut can) = (Vec::new(), Vec::new());
    for o in the.o.iter().filter(|o| !o.loai.la_tep()) {
        let ten: Vec<&String> = the.noi.ghep.get(&o.ma).into_iter().chain([&o.ten]).collect();
        let thay = ten.iter().find_map(|t| tim_cot(&BTreeMap::from([(o.ma.clone(), t.to_string())]), tieu_de).0.pop().map(|c| (c, t.to_string())));
        let bat_buoc = o.bat_buoc;
        can.push((thay.as_ref().map_or_else(|| ten[0].clone(), |t| t.1.clone()), bat_buoc));
        cot.extend(thay.map(|t| t.0));
    }
    (cot, can)
}

/// Các ô của thẻ để ghép cột. Khóa là tên cột mà `cot_o_hang` tìm trước.
pub fn cot_can(the: &TheTuTao) -> Vec<CotCan> {
    the.o.iter().filter(|o| !o.loai.la_tep()).map(|o| CotCan { khoa: the.noi.ghep.get(&o.ma).unwrap_or(&o.ten).clone(), ten: o.ten.clone(), bat_buoc: o.bat_buoc, ..Default::default() }).collect()
}

/// Tìm hàng tiêu đề: hàng đã đặt ở nguồn nếu có cột của thẻ, không thì hàng khớp nhiều cột nhất trong các dòng đầu.
/// `None` = không hàng nào có cột của thẻ.
pub fn tim(the: &TheTuTao, luoi: &[Vec<String>], hang_dat: i32) -> Option<CotNguon> {
    let khop = |h: usize| luoi.get(h).map_or(0, |r| cot_o_hang(the, r).0.len());
    let dat = usize::try_from(hang_dat - 1).ok().filter(|h| khop(*h) > 0);
    let hang = dat.or_else(|| (0..luoi.len().min(DAU)).rev().max_by_key(|h| khop(*h)).filter(|h| khop(*h) > 0))?;
    let (cot, can) = cot_o_hang(the, &luoi[hang]);
    let can: Vec<(&str, bool)> = can.iter().map(|(t, b)| (t.as_str(), *b)).collect();
    Some(CotNguon { hang, cot, bao_cao: header_report_for(&can, &luoi[hang]) })
}

/// Vì sao chưa đồng bộ được bảng này (rỗng = được).
pub fn loi_cot(the: &TheTuTao, c: Option<&CotNguon>) -> String {
    match c {
        None => format!("Sheet không có cột nào trùng tên ô của thẻ: {}.", the.o.iter().filter(|o| !o.loai.la_tep()).map(|o| o.ten.as_str()).collect::<Vec<_>>().join(", ")),
        Some(c) if !c.bao_cao.missing_required.is_empty() => format!("Sheet không có cột: {}.", c.bao_cao.missing_required.join(", ")),
        Some(_) => String::new(),
    }
}

/// Thẻ đang ghi dòng mới lên chính tab này: đọc về nữa thì mỗi dòng ra hai lần.
pub fn trung_noi_ghi(the: &TheTuTao, sheet_id: &str, vung: &str) -> Option<String> {
    let n = &the.noi;
    let trung = n.kieu == KieuNoi::GhiSheet && n.link == sheet_id && (range_tab(vung).as_deref() == Some(n.tab.as_str()) || vung == kho::vung(&n.tab) || vung == n.tab);
    trung.then(|| format!("Thẻ đang ghi dòng mới lên tab \"{}\" này, không đọc về được nữa. Chọn tab khác, hoặc sửa thẻ, đổi Nơi lưu.", n.tab))
}

/// Kiểm trước khi thêm, sửa nguồn. `Ok` cho loại nguồn không phải của thẻ tự tạo.
pub async fn kiem(pool: &PgPool, kind: &str, sheet_id: &str, vung: &str) -> Result<Result<(), String>, sqlx::Error> {
    let Some(so) = so_cua(kind) else { return Ok(Ok(())) };
    let Some(t) = kho::mot(pool, so).await? else { return Ok(Err("Thẻ này không còn. Hãy tải lại trang.".into())) };
    Ok(trung_noi_ghi(&t.the, sheet_id, vung).map_or(Ok(()), Err))
}

/// Dòng rút gọn để xem trước: vài ô đầu có chữ.
fn tom_tat(the: &TheTuTao, d: &Dong) -> SyncLine {
    let mut o = the.o.iter().map(|o| the.hien(&o.ma, d)).filter(|v| !v.is_empty());
    let code = o.next().unwrap_or_default();
    SyncLine { code, text: o.take(4).collect::<Vec<_>>().join(" · ") }
}

async fn chay_trong(pool: &PgPool, actor: Uuid, src: &SheetSourceRow, so: i32, the: &TheTuTao, luoi: &[Vec<String>], c: Option<&CotNguon>, commit: bool, xac_nhan: bool) -> Result<SyncPreview, SyncError> {
    if let Some(m) = trung_noi_ghi(the, &src.sheet_id, &src.sheet_range) {
        return Err(SyncError::Blocked(m));
    }
    let loi = loi_cot(the, c);
    let Some(c) = c.filter(|_| loi.is_empty()) else { return Err(SyncError::Blocked(loi)) };
    let (mut dong, mut issues, mut trong, mut so_loi) = (Vec::new(), Vec::new(), 0, 0);
    for (i, h) in luoi.iter().enumerate().skip(c.hang + 1) {
        let mut sai = BTreeMap::new();
        let Some(d) = the.tu_hang(&c.cot, h, &mut sai) else {
            trong += 1;
            continue;
        };
        so_loi += usize::from(!sai.is_empty());
        for o in sai.keys() {
            let cot = the.o.iter().find(|x| x.ten == *o).and_then(|x| c.cot.iter().find(|y| y.0 == x.ma)).map(|y| y.1);
            let mut l = luu_y(i + 1, format!("Ô \"{o}\" không đọc được, để trống."));
            l.cell = cot.map(|k| format!("{}{}", column_letter(k), i + 1)).unwrap_or_default();
            l.content = cot.and_then(|k| h.get(k)).map(|v| v.chars().take(80).collect()).unwrap_or_default();
            issues.push(l);
        }
        dong.push(d);
    }
    let cat = issues.len() > MAX_LIST;
    issues.truncate(MAX_LIST);
    let mut p = SyncPreview {
        ok: true,
        kind: src.kind.clone(),
        label: src.label.clone(),
        total_rows: dong.len(),
        blank_rows: trong,
        error_rows: so_loi,
        columns: c.cot.iter().map(|(ma, i)| SyncColumn { expected: the.ten_o(ma).to_string(), letter: column_letter(*i), header: luoi[c.hang].get(*i).cloned().unwrap_or_default() }).collect(),
        issues,
        issues_truncated: cat,
        ..Default::default()
    };
    let kq = match kho::dong_bo_nguon(pool, actor, so, src, dong, today_vn(), commit, xac_nhan).await {
        Ok(Some(k)) => k,
        Ok(None) => return Err(SyncError::Busy),
        Err(Loi::Bao(m)) => return Err(SyncError::Blocked(m)),
        Err(Loi::Db(e)) => return Err(SyncError::Db(e)),
    };
    p.new_rows = kq.moi.len();
    p.unchanged_rows = kq.giu;
    p.new_items = kq.moi.iter().take(MAX_LIST).map(|d| tom_tat(the, d)).collect();
    p.not_in_sheet_total = kq.bo.len();
    p.not_in_sheet = kq.bo.iter().take(MAX_LIST).map(|d| tom_tat(the, d)).map(|l| if l.text.is_empty() { l.code } else { format!("{} · {}", l.code, l.text) }).collect();
    p.confirm_reason = kq.can_xac_nhan;
    if commit && !kq.da_ghi {
        can_xac_nhan(&mut p);
    } else if commit {
        p.committed = true;
        p.message = format!("Đã đồng bộ {}: thêm {}, xóa {}, không đổi {}", the.ten, p.new_rows, p.not_in_sheet_total, p.unchanged_rows);
    }
    Ok(p)
}

/// Xem trước (`commit = false`) hoặc đồng bộ thật từ bảng đã đọc.
pub async fn chay_du_lieu(pool: &PgPool, actor: Uuid, src: &SheetSourceRow, luoi: &[Vec<String>], commit: bool, xac_nhan: bool, tu_dong: bool) -> Result<SyncPreview, SyncError> {
    let the = match so_cua(&src.kind) {
        Some(so) => kho::mot(pool, so).await.map_err(SyncError::Db)?,
        None => None,
    };
    let Some(t) = the else { return Err(SyncError::Blocked("Thẻ của nguồn này không còn.".into())) };
    let c = tim(&t.the, luoi, src.header_row);
    let kq = chay_trong(pool, actor, src, t.so, &t.the, luoi, c.as_ref(), commit, xac_nhan).await;
    luu(pool, src, &kq, c.map(|c| c.bao_cao), commit, tu_dong).await;
    kq
}

/// Đọc Sheet của nguồn rồi chạy. Dùng cho cả nút bấm và bộ lập lịch.
pub async fn chay_nguon(pool: &PgPool, actor: Uuid, src: &SheetSourceRow, commit: bool, xac_nhan: bool, tu_dong: bool) -> Result<SyncPreview, SyncError> {
    let luoi = doc_chu(pool, src, commit, tu_dong).await?;
    chay_du_lieu(pool, actor, src, &luoi, commit, xac_nhan, tu_dong).await
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::the_tu_tao::{LoaiO, O};

    fn luoi(d: &[&[&str]]) -> Vec<Vec<String>> {
        d.iter().map(|r| r.iter().map(|c| c.to_string()).collect()).collect()
    }

    #[test]
    fn tim_hang_tieu_de_va_cot() {
        let mut t = TheTuTao { ten: "Chi".into(), ..Default::default() };
        t.them_o(O { ten: "Ngày".into(), loai: LoaiO::Ngay, bat_buoc: true, ..Default::default() });
        t.them_o(O { ten: "Số tiền".into(), loai: LoaiO::So, ..Default::default() });
        t.them_o(O { ten: "Ảnh".into(), loai: LoaiO::Anh, ..Default::default() });
        let ma = t.o[1].ma.clone();
        t.noi.ghep.insert(ma, "TỔNG CHI".into());
        let b = luoi(&[&["SỔ CHI 2026"], &["STT", "NGÀY", "Tổng chi"], &["1", "24/12/2026", "5"]]);
        let c = tim(&t, &b, 1).unwrap();
        assert_eq!((c.hang, c.cot.iter().map(|x| x.1).collect::<Vec<_>>(), c.bao_cao.matched, c.bao_cao.expected), (1, vec![1, 2], 2, 2));
        assert!(loi_cot(&t, Some(&c)).is_empty());
        // Sheet khác đặt tên cột theo tên ô
        assert_eq!(tim(&t, &luoi(&[&["Ngày", "Số tiền"]]), 1).unwrap().cot.len(), 2);
        assert!(loi_cot(&t, tim(&t, &luoi(&[&["Số tiền"]]), 1).as_ref()).contains("Ngày"));
        assert!(tim(&t, &luoi(&[&["A", "B"]]), 1).is_none());
        assert!(loi_cot(&t, None).contains("Số tiền"));
    }

    #[test]
    fn khong_doc_lai_tab_dang_ghi() {
        let mut t = TheTuTao::default();
        (t.noi.kieu, t.noi.link, t.noi.tab) = (KieuNoi::GhiSheet, "ID".into(), "Sổ 'A'".into());
        assert!(trung_noi_ghi(&t, "ID", "'Sổ ''A'''!A:Z").is_some());
        assert!(trung_noi_ghi(&t, "ID", &kho::vung("Sổ 'A'")).is_some());
        assert!(trung_noi_ghi(&t, "ID", "'Khác'!A:Z").is_none());
        t.noi.kieu = KieuNoi::App;
        assert!(trung_noi_ghi(&t, "ID", &kho::vung("Sổ 'A'")).is_none());
    }
}
