//! Test với Postgres thật (TEST_DATABASE_URL; database thử, bị xóa sạch: DROP SCHEMA public). Chạy `--test-threads=1`.
//! Dữ liệu giả, tên giả; không gọi Google.

use serde_json::{json, Value};
use sqlx::postgres::PgPoolOptions;
use sqlx::types::Uuid;
use sqlx::PgPool;

use super::{doc, dong_bo::chay_du_lieu, kiem, nhap, NHOM};
use crate::components::ui::day::Day;
use crate::components::ui::period::{Ky, Period};
use crate::nang_luong::api::{NhapNgay, Nguong};
use crate::nang_luong::cot::{DIEN, FILES, NUOC_CAP};
use crate::server::databases::group_migrations::run_bundled_on;
use crate::server::sheet_sources::SheetSourceRow;
use crate::server::sheet_sync::db::SyncError;

pub(super) async fn dung() -> Option<(PgPool, Uuid)> {
    let Ok(url) = std::env::var("TEST_DATABASE_URL") else {
        eprintln!("Bỏ qua: chưa đặt TEST_DATABASE_URL");
        return None;
    };
    let p = PgPoolOptions::new().max_connections(4).connect(&url).await.expect("kết nối database thử");
    sqlx::raw_sql("DROP SCHEMA public CASCADE; CREATE SCHEMA public;").execute(&p).await.unwrap();
    crate::server::db::run_migrations(&p).await.expect("chạy migration");
    for nhom in [NHOM, "tiec", "kho_cc_dc"] {
        run_bundled_on(&p, nhom).await.expect("cập nhật nhóm");
    }
    let me = sqlx::query_scalar("INSERT INTO users (username, full_name, password_hash, role) VALUES ('thu', 'Thử', 'x', 'ADMIN') RETURNING id").fetch_one(&p).await.unwrap();
    Some((p, me))
}

pub(super) async fn nguon(p: &PgPool, kind: &str, ma: &str) -> SheetSourceRow {
    let id: Uuid = sqlx::query_scalar("INSERT INTO sheet_sources (kind, label, sheet_id) VALUES ($1, $2, $3) RETURNING id")
        .bind(kind)
        .bind(format!("Nguồn {ma}"))
        .bind(ma.repeat(30))
        .fetch_one(p)
        .await
        .unwrap();
    crate::server::sheet_sources::get(p, id).await.unwrap().unwrap()
}

/// Sheet nước thủy cục: (ngày tháng 11/2026, chỉ số mới, tổng m3)
fn sheet(ngay: &[(u32, i64, Value)]) -> Vec<Vec<Value>> {
    let mut v = vec![["NGÀY", "CHỈ SỐ CỦ", "CHỈ SỐ MỚI", "TỔNG/M3", "ĐƠN GIÁ", "THÀNH TIỀN", "USER NHẬP"].map(|s| json!(s)).to_vec()];
    v.extend(ngay.iter().map(|(d, moi, tong)| vec![json!(format!("{d:02}/11/2026")), json!(0), json!(moi), tong.clone(), json!(15700), json!(1000), json!("ktv01")]));
    v
}

async fn dem(p: &PgPool, sql: &str) -> i64 {
    sqlx::query_scalar(sql).fetch_one(p).await.unwrap()
}

#[tokio::test]
async fn dong_bo_them_sua_xoa_va_doc_lai() {
    let Some((p, me)) = dung().await else { return };
    let a = nguon(&p, "energy_nuoc_cap", "a").await;
    let b = nguon(&p, "energy_nuoc_cap", "b").await;
    let so = |s: &SheetSourceRow| format!("SELECT count(*) FROM nang_luong_ngay WHERE source_id = '{}'", s.id);
    let nhat_ky = "SELECT count(*) FROM maintenance_history WHERE entity_type = 'sheet_source'";
    let v1 = sheet(&[(1, 150, json!(50)), (2, 210, json!(60.5)), (3, 260, json!(""))]);

    // xem trước: không ghi gì
    let r = chay_du_lieu(&p, me, &a, &v1, false, false, false).await.unwrap();
    assert!(r.ok && !r.committed && r.has_changes());
    assert_eq!((r.new_rows, dem(&p, &so(&a)).await, dem(&p, nhat_ky).await), (3, 0, 0));

    let r = chay_du_lieu(&p, me, &a, &v1, true, false, false).await.unwrap();
    assert!(r.committed, "{r:?}");
    assert_eq!((r.new_rows, dem(&p, &so(&a)).await, dem(&p, nhat_ky).await), (3, 3, 1));
    // cảnh báo thiếu tổng được lưu cho Chi tiết lỗi, kèm kết quả khớp cột
    let ct = crate::server::source_issues::detail(&p, a.id).await.unwrap();
    assert_eq!(ct.sync.issues.len(), 1);
    assert_eq!((ct.sync.issues[0].row_no, ct.sync.issues[0].cell.as_str()), (4, "D4"));
    assert_eq!(ct.header.map(|h| (h.matched, h.expected)), Some((6, 6)));

    // chạy lại y nguyên: không đổi, không thêm nhật ký
    let r = chay_du_lieu(&p, me, &a, &v1, true, false, true).await.unwrap();
    assert!(r.committed && !r.has_changes());
    assert_eq!((r.unchanged_rows, dem(&p, nhat_ky).await), (3, 1));

    // sửa ngày 2, bỏ ngày 3, thêm ngày 4
    let v2 = sheet(&[(1, 150, json!(50)), (2, 210, json!(61)), (4, 300, json!(40))]);
    let r = chay_du_lieu(&p, me, &a, &v2, false, false, false).await.unwrap();
    assert_eq!((r.new_rows, r.updated_rows, r.unchanged_rows, r.not_in_sheet_total), (1, 1, 1, 1));
    assert_eq!(r.changes[0].detail, "Tổng/m3: 60,5 → 61");
    assert_eq!(r.not_in_sheet, ["03/11/2026"]);
    chay_du_lieu(&p, me, &a, &v2, true, false, false).await.unwrap();
    assert_eq!(dem(&p, &so(&a)).await, 3);

    // thiếu cột: từ chối, số cũ giữ nguyên
    let mut thieu = v2.clone();
    thieu[0][3] = json!("TỔNG M³");
    let e = chay_du_lieu(&p, me, &a, &thieu, true, false, false).await.unwrap_err();
    assert!(matches!(&e, SyncError::Blocked(m) if m.starts_with("Không tìm thấy cột bắt buộc: TỔNG/M3")), "{e}");
    assert_eq!(dem(&p, &so(&a)).await, 3);

    // nguồn khác cùng loại không đụng nguồn a; ngày trùng thì lấy dòng ghi sau
    chay_du_lieu(&p, me, &b, &sheet(&[(1, 999, json!(99))]), true, false, false).await.unwrap();
    assert_eq!((dem(&p, &so(&a)).await, dem(&p, &so(&b)).await), (3, 1));
    let ky = Period { ky: Ky::Month(11), year: 2026 };
    let (ngay, _) = doc::dong_cua(&p, &FILES[NUOC_CAP], ky).await.unwrap();
    assert_eq!(ngay.iter().map(|n| n.ngay.as_str()).collect::<Vec<_>>(), ["04/11/2026", "02/11/2026", "01/11/2026"]);
    assert_eq!(ngay[2].so[1], Some(99.0));

    let tq = doc::dung_tong_quan(&p, ky, Day { year: 2026, month: 12, day: 23 }).await.unwrap();
    assert!(tq.co_nguon);
    assert_eq!((tq.o_so.len(), tq.bieu_do.len()), (6, 4));
    assert_eq!((tq.o_so[2].ten.as_str(), tq.o_so[2].gia_tri), ("Nước thủy cục · Tổng/m3", Some(200.0)));
    assert_eq!(tq.o_so[0].gia_tri, None);
    let the = doc::dung_the(&p, Day { year: 2026, month: 11, day: 30 }).await.unwrap();
    assert_eq!((the.nhan.as_str(), the.so[2].gia_tri), ("Tháng 11/2026", Some(200.0)));
}

/// Mất hơn một nửa số ngày (nhầm file, nhầm tab): phải có người xác nhận, lượt tự động dừng.
#[tokio::test]
async fn mat_nhieu_ngay_phai_xac_nhan() {
    let Some((p, me)) = dung().await else { return };
    let a = nguon(&p, "energy_nuoc_cap", "c").await;
    let du: Vec<_> = (1..=24).map(|d| (d, 100, json!(5))).collect();
    chay_du_lieu(&p, me, &a, &sheet(&du), true, false, false).await.unwrap();
    let it = sheet(&du[..5]);
    let r = chay_du_lieu(&p, me, &a, &it, true, false, true).await.unwrap();
    assert!(!r.ok && !r.committed && r.confirm_reason.contains("19/24"), "{r:?}");
    assert_eq!(dem(&p, "SELECT count(*) FROM nang_luong_ngay").await, 24);
    let r = chay_du_lieu(&p, me, &a, &it, true, true, false).await.unwrap();
    assert!(r.committed);
    assert_eq!(dem(&p, "SELECT count(*) FROM nang_luong_ngay").await, 5);
}

/// Ngày cũ giữ chữ gõ tay, ngày mới lấy từ Lịch tiệc và dùng cho cả file nước; báo số cao và chỗ lệch Lịch tiệc.
#[tokio::test]
async fn loai_ngay_tu_lich_tiec_va_so_bat_thuong() {
    let Some((p, me)) = dung().await else { return };
    let d = |ngay: u32| chrono::NaiveDate::from_ymd_opt(2026, 12, ngay).unwrap();
    sqlx::query("UPDATE nang_luong_dieu_kien SET tu_ngay = $1").bind(d(10)).execute(&p).await.unwrap();
    // Tiệc: 02 (2 tiệc, 2 + 4 line), 12 (Grand Felix 9 line), 20; setup ngày 11 cho tiệc 12
    sqlx::query(
        "INSERT INTO events (event_key, event_date, slot, event_name, location, setup_time) VALUES \
         ('T/1', '2026-12-02', 8, 'Tiệc thử một', 'FELIX 1 - 2 LINES', 'N/A'), ('T/2', '2026-12-02', 18, 'Tiệc thử hai', 'FELIX 2 - 4 LINES', '10:00'), \
         ('T/3', '2026-12-12', 18, 'Tiệc thử ba', 'GRAND FELIX', '21h00 tối Ngày 11/12/2026'), ('T/4', '2026-12-20', 18, 'Tiệc thử bốn', 'NORA 1', '')",
    )
    .execute(&p)
    .await
    .unwrap();
    let dien = nguon(&p, "energy_dien", "d").await;
    let nuoc = nguon(&p, "energy_nuoc_cap", "n").await;
    for ngay in 1..=13u32 {
        // Người nhập ghi "Tiệc cưới", 5 line cho ngày 02 (đúng là 6); các ngày khác để trống
        let (chu, line) = if ngay == 2 { ("Tiệc cưới", Some(5.0)) } else { ("", None) };
        let kw = if ngay == 13 { 500.0 } else { 100.0 };
        let mut so: Vec<Option<f64>> = vec![None; 12];
        (so[FILES[DIEN].tong], so[11]) = (Some(kw), line);
        for (s, loai, chu, so) in [(&dien, "energy_dien", chu, so), (&nuoc, "energy_nuoc_cap", "", vec![Some(1.0), Some(10.0), None, None])] {
            sqlx::query("INSERT INTO nang_luong_ngay (source_id, loai, ngay, su_kien, nguoi_nhap, so) VALUES ($1, $2, $3, $4, 'ktv01', $5)")
                .bind(s.id)
                .bind(loai)
                .bind(d(ngay))
                .bind(chu)
                .bind(so)
                .execute(&p)
                .await
                .unwrap();
        }
    }
    let ky = Period { ky: Ky::Month(12), year: 2026 };
    for file in [DIEN, NUOC_CAP] {
        let (ngay, tb) = doc::dong_cua(&p, &FILES[file], ky).await.unwrap();
        let cua = |k: u32| ngay.iter().find(|n| n.ngay == format!("{k:02}/12/2026")).map(|n| (n.su_kien.clone(), n.line)).unwrap();
        assert_eq!(cua(1), (String::new(), None));
        assert_eq!(cua(2), ("Tiệc cưới".into(), Some(5.0)), "ngày cũ giữ như đã gõ");
        assert_eq!(cua(10), ("No event".into(), Some(0.0)));
        assert_eq!(cua(11), ("Setup".into(), Some(0.0)));
        assert_eq!(cua(12), ("Event".into(), Some(9.0)));
        assert_eq!(tb.iter().map(|m| (m.ten.as_str(), m.ngay, m.ngay_line)).collect::<Vec<_>>(), [("Event", 2, 2), ("Setup", 1, 0), ("No event", 10, 0)]);
    }
    let tq = doc::dung_tong_quan(&p, ky, Day { year: 2026, month: 12, day: 24 }).await.unwrap();
    // No event: 01, 03–10, 13 = 10 ngày, trung bình (9 × 100 + 500) / 10 = 140
    assert_eq!(
        tq.bat_thuong.iter().map(|b| (b.ngay.as_str(), b.loi.as_str())).collect::<Vec<_>>(),
        [("13/12/2026", "500 Kw, hơn trung bình 360 Kw (257%). Trung bình ngày No event: 140 Kw"), ("02/12/2026", "Số line sảnh ghi 5, Lịch tiệc: 6")]
    );
    use crate::nang_luong::api::{Dong, KieuBatThuong};
    assert!(tq.bat_thuong.iter().map(|b| (b.dien, b.kieu)).eq([(true, KieuBatThuong::Cao), (true, KieuBatThuong::Lech)]));
    let do_: Vec<_> = tq.bieu_do[0].dong.iter().filter_map(|x| if let Dong::So { nhan, bat_thuong: true, .. } = x { Some(nhan.as_str()) } else { None }).collect();
    assert_eq!(do_, ["13/12"], "chỉ tô ngày có số bất thường");

    // Cài đặt: lưu, ghi nhật ký, tắt kiểm Điện và cho lệch 1 line thì hết báo
    let mut moi = kiem::dung_cai_dat(&p, &kiem::cai_dat(&p).await.unwrap()).await.unwrap().luu;
    moi.nguong[DIEN] = Nguong { bat: false, cao: 200, thap: 10 };
    moi.lech_line = 1;
    let mut sai = moi.clone();
    sai.nguong[1].cao = 90;
    assert!(!kiem::luu(&p, me, &sai).await.unwrap().ok);
    assert!(kiem::luu(&p, me, &moi).await.unwrap().ok);
    let cd = kiem::cai_dat(&p).await.unwrap();
    assert_eq!((cd.nguong[DIEN].cao, cd.nguong[1], cd.lech_line), (200, Nguong::default(), 1));
    assert_eq!(dem(&p, "SELECT count(*) FROM maintenance_history WHERE summary = 'Sửa Điều kiện kiểm tra Năng Lượng'").await, 1);
    assert!(kiem::doc_kiem(&p, &cd, ky).await.unwrap().bat_thuong().is_empty());

    // Sửa ngày mới: chữ, số line gửi lên bị bỏ qua, chỉ chỉ số vào hàng chờ
    let o = [("so0", "5"), ("so1", "5"), ("so2", "5"), ("su_kien", "gõ tay"), ("so11", "99")].map(|(k, v)| (k.to_string(), v.to_string())).into();
    let r = nhap::luu(&p, &FILES[DIEN], me, "Thử", &NhapNgay { loai: "dien".into(), ngay: d(12).to_string(), sua: true, o }).await.unwrap();
    assert!(r.0.ok, "{:?}", r.0);
    let khoa: Vec<String> = sqlx::query_scalar("SELECT khoa FROM sheet_cho_ghi ORDER BY khoa").fetch_all(&p).await.unwrap();
    assert_eq!(khoa, ["so0", "so1", "so2"]);
}

/// Người dùng 29/12/2026: trang Nước thủy cục mất nút thêm mà không nói vì sao.
#[tokio::test]
async fn khong_nhap_duoc_thi_noi_ly_do() {
    let Some((p, _)) = dung().await else { return };
    let f = &FILES[NUOC_CAP];
    sqlx::query("DELETE FROM sheet_sources WHERE kind = $1").bind(f.kind).execute(&p).await.unwrap();
    let hoi = |du_cot: bool| { let p = p.clone(); async move { nhap::vi_sao_khong_nhap(&p, f, du_cot).await.unwrap() } };
    assert_eq!(hoi(true).await, Some("Chưa nối file Google Sheet"));
    let a = nguon(&p, f.kind, "a").await;
    assert_eq!(hoi(true).await, None);
    assert_eq!(hoi(false).await, Some("File không có cột chỉ số"));
    nguon(&p, f.kind, "b").await;
    assert_eq!(hoi(true).await, Some("Chưa chọn file nhận dòng mới"));
    sqlx::query("UPDATE sheet_sources SET nhan_dong_moi = true WHERE id = $1").bind(a.id).execute(&p).await.unwrap();
    assert_eq!(hoi(true).await, None);
    sqlx::query("UPDATE sheet_sources SET is_active = false WHERE kind = $1").bind(f.kind).execute(&p).await.unwrap();
    assert_eq!(hoi(true).await, Some("File Google Sheet đang tắt"));
}

/// File Điện không có SỰ KIỆN, SỐ LINE SẢNH (người dùng 28/12/2026): ngày cũ lấy từ Lịch tiệc hoặc bỏ qua, tùy người dùng chọn.
#[tokio::test]
async fn file_dien_khong_co_su_kien_va_so_line() {
    let Some((p, me)) = dung().await else { return };
    let d = |ngay: u32| chrono::NaiveDate::from_ymd_opt(2026, 12, ngay).unwrap();
    sqlx::query("UPDATE nang_luong_dieu_kien SET tu_ngay = $1").bind(d(20)).execute(&p).await.unwrap();
    sqlx::query("INSERT INTO events (event_key, event_date, slot, event_name, location, setup_time) VALUES ('T/1', '2026-12-01', 8, 'A', 'FELIX 1 - 2 LINES', ''), ('T/2', '2026-12-03', 18, 'B', 'FELIX 2 - 4 LINES', ''), ('T/3', '2026-12-09', 18, 'C', 'FELIX 2 - 4 LINES', '')").execute(&p).await.unwrap();
    let s = nguon(&p, "energy_dien", "d").await;
    let dat = |cach: Value| {
        let p = p.clone();
        async move {
            sqlx::query("UPDATE sheet_sources SET ghep_cot = $2 WHERE id = $1").bind(s.id).bind(cach).execute(&p).await.unwrap();
            crate::server::sheet_sources::get(&p, s.id).await.unwrap().unwrap()
        }
    };
    let rows: Vec<Vec<Value>> = [json!(["NGÀY", "CHỈ SỐ THẤP ĐIỂM"]), json!(["01/12/2026", 100]), json!(["02/12/2026", 150]), json!(["03/12/2026", 250])].iter().map(|r| r.as_array().unwrap().clone()).collect();
    let mut cach = json!({"NGÀY": "NGÀY", "CHỈ SỐ THẤP ĐIỂM": "CHỈ SỐ THẤP ĐIỂM", "CHỈ SỐ TIÊU THỤ THẤP ĐIỂM": "=TÍNH 1", "TỔNG KW": "=TÍNH", "SỰ KIỆN": "=TÍNH", "SỐ LINE SẢNH": "=TÍNH", "TỔNG TIỀN": ""});
    let src = dat(cach.clone()).await;
    let r = chay_du_lieu(&p, me, &src, &rows, true, false, false).await.unwrap();
    assert!(r.committed, "{r:?}");
    let ky = Period { ky: Ky::Month(12), year: 2026 };
    let xem = || async { doc::dong_cua(&p, &FILES[DIEN], ky).await.unwrap().0.into_iter().rev().map(|n| (n.su_kien, n.line, n.so[6], n.muc)).collect::<Vec<_>>() };
    // Event: 02/12 không tính được lượng ngày đầu; 100 Kw cho 4 line
    assert_eq!(xem().await, [("Event".into(), Some(2.0), None, Some(50.0)), ("No event".into(), Some(0.0), Some(50.0), Some(50.0)), ("Event".into(), Some(4.0), Some(100.0), Some(100.0))]);
    let tq = doc::dung_tong_quan(&p, ky, Day { year: 2026, month: 12, day: 23 }).await.unwrap();
    assert!(tq.o_so.iter().all(|o| o.ten != "Điện · Tổng tiền") && tq.o_so.len() == 5, "bỏ qua phần tiền thì không hiện ô tiền");
    let t = doc::cot_thieu(&p).await.unwrap();
    assert!(t[DIEN].bo.contains(&10) && !t[DIEN].bo.contains(&6) && !t[DIEN].bo.contains(&11));
    assert_eq!(t[DIEN].o, ["so1", "so2", "su_kien", "so11"]);
    assert!(t[NUOC_CAP].bo.is_empty() && t[NUOC_CAP].o.is_empty());

    // Bỏ qua: không gọi ngày cũ là No event, không so trung bình
    cach["SỰ KIỆN"] = json!("");
    cach["SỐ LINE SẢNH"] = json!("");
    dat(cach).await;
    assert!(xem().await.iter().all(|n| n.0.is_empty() && n.1.is_none() && n.3.is_none()));
    // Nguồn cũ chưa có cách ghép: như trước nay
    dat(json!({})).await;
    assert_eq!(xem().await[1].3, Some(75.0));
}
