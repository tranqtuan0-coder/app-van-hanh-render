//! Test với Postgres thật cho nguồn Google Sheet, bảng riêng và database riêng của thẻ tự tạo. Cần TEST_DATABASE_URL,
//! TEST_TARGET_DATABASE_URL (hai database thử, bị xóa sạch, `--test-threads=1`). Dữ liệu giả, không gọi Google.

use std::time::Duration;

use sqlx::types::{Json, Uuid};
use sqlx::PgPool;

use super::databases::{routing, store, transfer};
use super::sheet_sources;
use super::the_nguon::chay_du_lieu;
use super::the_tu_tao::*;
use crate::the_tu_tao::{khoa, Dong, KieuNoi, LoaiO, TheTuTao, O};

async fn dung() -> Option<(PgPool, Uuid)> {
    let Ok(url) = std::env::var("TEST_DATABASE_URL") else {
        eprintln!("Bỏ qua: chưa đặt TEST_DATABASE_URL");
        return None;
    };
    let p = PgPool::connect(&url).await.unwrap();
    sqlx::raw_sql("DROP SCHEMA public CASCADE; CREATE SCHEMA public;").execute(&p).await.unwrap();
    super::db::run_migrations(&p).await.unwrap();
    std::env::set_var("DATABASE_URL", &url);
    let a = sqlx::query_scalar("INSERT INTO users (username, full_name, password_hash, role) VALUES ('admin_a', 'Người A', 'x', 'ADMIN') RETURNING id").fetch_one(&p).await.unwrap();
    Some((p, a))
}

fn the_chi(kieu: KieuNoi) -> TheTuTao {
    let mut t = TheTuTao { ten: "Chi phí".into(), goi: "khoản".into(), ..Default::default() };
    t.them_o(O { ten: "Ngày".into(), loai: LoaiO::Ngay, bat_buoc: true, ..Default::default() });
    t.them_o(O { ten: "Nội dung".into(), loai: LoaiO::Chu, ..Default::default() });
    t.them_o(O { ten: "Số tiền".into(), loai: LoaiO::So, ..Default::default() });
    if kieu != KieuNoi::App {
        (t.noi.link, t.noi.tab, t.noi.phut) = ("a".repeat(44), "Sổ chi".into(), 60);
        t.noi.ghep = t.o.iter().map(|o| (o.ma.clone(), o.ten.clone())).collect();
    }
    t.noi.kieu = kieu;
    t
}

fn luoi(dong: &[[&str; 3]]) -> Vec<Vec<String>> {
    std::iter::once(&["NGÀY", "NỘI DUNG", "SỐ TIỀN"]).chain(dong).map(|r| r.map(String::from).to_vec()).collect()
}

async fn nguon(p: &PgPool, so: i32) -> sheet_sources::SheetSourceRow {
    sheet_sources::list(p).await.unwrap().into_iter().find(|s| s.kind == khoa(so)).expect("thẻ có nguồn")
}

async fn co_bang(p: &PgPool, ten: &str) -> bool {
    sqlx::query_scalar("SELECT to_regclass($1) IS NOT NULL").bind(ten).fetch_one(p).await.unwrap()
}

fn cau<T: std::fmt::Debug>(r: Result<T, Loi>) -> String {
    match r {
        Err(Loi::Bao(c)) => c,
        k => panic!("phải báo cho người dùng: {k:?}"),
    }
}

#[tokio::test]
async fn nguon_cua_the_dong_bo_nhu_the_co_san() {
    let Some((p, a)) = dung().await else { return };
    let so = them(&p, a, the_chi(KieuNoi::DocSheet)).await.unwrap();
    let s = nguon(&p, so).await;
    let phut: Option<i32> = sqlx::query_scalar("SELECT sync_interval_minutes FROM sheet_sources WHERE id = $1").bind(s.id).fetch_one(&p).await.unwrap();
    assert_eq!((phut, s.is_active, s.sheet_range.as_str()), (Some(60), true, "'Sổ chi'"));

    let b = luoi(&[["24/12/2026", "Thay đèn", "120000"], ["24/12/2026", "Thay đèn", "120000"], ["", "", ""], ["25/12/2026", "Dây", "abc"]]);
    // Xem trước không ghi gì
    let xem = chay_du_lieu(&p, a, &s, &b, false, false, false).await.unwrap();
    assert_eq!((xem.ok, xem.new_rows, xem.blank_rows, xem.error_rows, xem.issues.len()), (true, 3, 1, 1, 1));
    assert_eq!((xem.issues[0].cell.as_str(), xem.issues[0].content.as_str()), ("C5", "abc"));
    assert_eq!(dem(&p, so).await.unwrap().0, 0);
    let k = chay_du_lieu(&p, a, &s, &b, true, false, false).await.unwrap();
    assert!(k.committed, "{}", k.message);
    // Hai dòng giống hệt là hai dòng; chạy lại không đổi gì
    assert_eq!(dem(&p, so).await.unwrap().0, 3);
    let lai = chay_du_lieu(&p, a, &s, &b, true, false, false).await.unwrap();
    assert_eq!((lai.new_rows, lai.unchanged_rows, lai.not_in_sheet_total), (0, 3, 0));
    // Dòng của Sheet không sửa được trong app
    let ds = ds_dong(&p, so, None, None).await.unwrap();
    assert!(ds.iter().all(|d| d.tu_sheet));
    assert!(cau(xoa_dong(&p, a, so, ds[0].id, 1).await).contains("Google Sheet"));

    // Dòng nhập trong app không bị đụng tới; sửa một dòng trên Sheet = bỏ dòng cũ, thêm dòng mới
    let ma: Vec<String> = the_chi(KieuNoi::App).o.iter().map(|o| o.ma.clone()).collect();
    let tay: Dong = [(ma[0].clone(), "2026-12-20".to_string()), (ma[1].clone(), "Nhập tay".into())].into();
    them_dong(&p, a, so, &tay, "2026-12-25".parse().unwrap()).await.unwrap();
    let b2 = luoi(&[["24/12/2026", "Thay đèn", "120000"], ["24/12/2026", "Thay đèn", "130000"], ["25/12/2026", "Dây", ""]]);
    let k = chay_du_lieu(&p, a, &s, &b2, true, false, false).await.unwrap();
    assert_eq!((k.new_rows, k.not_in_sheet_total, dem(&p, so).await.unwrap().0), (1, 1, 4));

    // Thiếu cột bắt buộc, sai Sheet: không ghi, có báo cáo cột
    let sai: Vec<Vec<String>> = vec![vec!["Nội dung".into()], vec!["x".into()]];
    let e = chay_du_lieu(&p, a, &s, &sai, true, false, false).await.unwrap_err().to_string();
    assert!(e.contains("Ngày"), "{e}");
    assert_eq!(dem(&p, so).await.unwrap().0, 4);

    // Mất hơn một nửa của bảng từ 20 dòng: phải xác nhận
    let nhieu: Vec<[String; 3]> = (0..30).map(|i| ["24/12/2026".into(), format!("Việc {i}"), "1".into()]).collect();
    let nhieu: Vec<[&str; 3]> = nhieu.iter().map(|r| [r[0].as_str(), r[1].as_str(), r[2].as_str()]).collect();
    chay_du_lieu(&p, a, &s, &luoi(&nhieu), true, false, false).await.unwrap();
    let k = chay_du_lieu(&p, a, &s, &luoi(&nhieu[..3]), true, false, true).await.unwrap();
    assert!(!k.ok && !k.committed && !k.confirm_reason.is_empty(), "{k:?}");
    assert_eq!(dem(&p, so).await.unwrap().0, 31);
    assert!(chay_du_lieu(&p, a, &s, &luoi(&nhieu[..3]), true, true, false).await.unwrap().committed);
    assert_eq!(dem(&p, so).await.unwrap().0, 4);

    // Xóa nguồn: dòng ở lại, sửa được; thêm lại nguồn đó thì nhận lại đúng dòng, không ra hai lần
    nguon_go(&p, so, s.id).await.unwrap();
    assert!(ds_dong(&p, so, None, None).await.unwrap().iter().all(|d| !d.tu_sheet));
    let k = chay_du_lieu(&p, a, &s, &luoi(&nhieu[..3]), true, false, false).await.unwrap();
    assert_eq!((k.new_rows, dem(&p, so).await.unwrap().0), (0, 4));

    // Xóa thẻ: hết bảng, hết nguồn
    xoa(&p, a, so).await.unwrap();
    assert!(!co_bang(&p, &format!("{}_dong", khoa(so))).await && sheet_sources::list(&p).await.unwrap().is_empty());
}

#[tokio::test]
async fn sua_noi_luu_doi_nguon_khong_xoa_du_lieu() {
    let Some((p, a)) = dung().await else { return };
    let so = them(&p, a, the_chi(KieuNoi::App)).await.unwrap();
    let ma = the_chi(KieuNoi::App).o[0].ma.clone();
    them_dong(&p, a, so, &[(ma, "2026-12-20".to_string())].into(), "2026-12-25".parse().unwrap()).await.unwrap();
    assert!(sheet_sources::list(&p).await.unwrap().is_empty());
    sua(&p, a, so, 1, the_chi(KieuNoi::DocSheet), false).await.unwrap();
    assert_eq!((dem(&p, so).await.unwrap().0, sheet_sources::list(&p).await.unwrap().len()), (1, 1));
    // Đổi tab: sửa đúng nguồn đó, không thêm nguồn thứ hai
    let mut t = the_chi(KieuNoi::DocSheet);
    t.noi.tab = "Sổ 2027".into();
    sua(&p, a, so, 2, t, false).await.unwrap();
    let ds = sheet_sources::list(&p).await.unwrap();
    assert_eq!((ds.len(), ds[0].sheet_range.as_str()), (1, "'Sổ 2027'"));
}

/// Bản app trước để dòng của mọi thẻ ở bảng chung: chuyển đủ, giữ số dòng, giữ ảnh.
#[tokio::test]
async fn chuyen_dong_tu_bang_chung() {
    let Some((p, a)) = dung().await else { return };
    let (doc, app) = (them(&p, a, the_chi(KieuNoi::DocSheet)).await.unwrap(), them(&p, a, TheTuTao { ten: "Thẻ nhập".into(), ..the_chi(KieuNoi::App) }).await.unwrap());
    let ma: Vec<String> = the_chi(KieuNoi::App).o.iter().map(|o| o.ma.clone()).collect();
    let d = |nd: &str| Json(Dong::from([(ma[0].clone(), "2026-12-24".to_string()), (ma[1].clone(), nd.to_string()), (ma[2].clone(), "5".into())]));
    let mut id = Vec::new();
    for (so, nd, ai) in [(doc, "Dòng Sheet", None), (app, "Nhập tay", Some(a)), (app, "Nhập tay 2", Some(a))] {
        id.push(sqlx::query_scalar::<_, i64>("INSERT INTO the_tu_tao_dong (the_so, du_lieu, ngay, nguoi_id) VALUES ($1, $2, '2026-12-24', $3) RETURNING id").bind(so).bind(d(nd)).bind(ai).fetch_one(&p).await.unwrap());
    }
    let tep_id: Uuid = sqlx::query_scalar("INSERT INTO the_tu_tao_tep (dong_id, o, ten, kieu, du_lieu, nguoi_id) VALUES ($1, 'x', 'a.jpg', 'image/jpeg', '\\x01', $2) RETURNING id").bind(id[1]).bind(a).fetch_one(&p).await.unwrap();

    chuyen_bang_cu(&p).await.unwrap();
    let con: i64 = sqlx::query_scalar("SELECT (SELECT count(*) FROM the_tu_tao_dong) + (SELECT count(*) FROM the_tu_tao_tep)").fetch_one(&p).await.unwrap();
    assert_eq!((con, dem(&p, doc).await.unwrap(), dem(&p, app).await.unwrap()), (0, (1, 0), (2, 1)));
    let ds = ds_dong(&p, app, None, None).await.unwrap();
    assert_eq!((ds.iter().map(|d| d.id).collect::<Vec<_>>(), ds[0].nguoi.as_str(), ds[0].tu_sheet), (vec![id[2], id[1]], "Người A", false));
    assert_eq!(tep(&p, app, tep_id).await.unwrap().unwrap().0, "a.jpg");
    // Dòng của thẻ đọc Sheet thuộc nguồn: đồng bộ tiếp không ra hai lần
    let s = nguon(&p, doc).await;
    assert!(ds_dong(&p, doc, None, None).await.unwrap()[0].tu_sheet);
    let k = chay_du_lieu(&p, a, &s, &luoi(&[["24/12/2026", "Dòng Sheet", "5"]]), true, false, true).await.unwrap();
    assert_eq!((k.new_rows, k.unchanged_rows), (0, 1));
    // Bản app cũ còn ghi vào bảng chung trong lúc deploy: lượt sau chuyển tiếp, không trùng số
    let moi = them_dong(&p, a, app, &d("Bản mới").0, "2026-12-25".parse().unwrap()).await.unwrap();
    assert!(moi > id[2] + 900);
    sqlx::query("INSERT INTO the_tu_tao_dong (the_so, du_lieu, ngay, nguoi_id) VALUES ($1, $2, '2026-12-24', $3)").bind(app).bind(d("Bản cũ")).bind(a).execute(&p).await.unwrap();
    chuyen_bang_cu(&p).await.unwrap();
    assert_eq!(dem(&p, app).await.unwrap().0, 4);
}

/// Mỗi thẻ là một nhóm dữ liệu: chuyển sang database khác, đọc, ghi, đồng bộ ở đó, rồi xóa hết ở cả hai nơi.
#[tokio::test]
async fn the_o_database_rieng() {
    let Ok(turl) = std::env::var("TEST_TARGET_DATABASE_URL") else {
        eprintln!("Bỏ qua: chưa đặt TEST_TARGET_DATABASE_URL");
        return;
    };
    let Some((p, a)) = dung().await else { return };
    let dich = PgPool::connect(&turl).await.unwrap();
    sqlx::raw_sql("DROP SCHEMA public CASCADE; CREATE SCHEMA public;").execute(&dich).await.unwrap();
    let so = them(&p, a, the_chi(KieuNoi::DocSheet)).await.unwrap();
    let (k, s) = (khoa(so), nguon(&p, so).await);
    routing::set(&k, None);
    super::giao_dien::nap(&p).await.unwrap();
    chay_du_lieu(&p, a, &s, &luoi(&[["24/12/2026", "Thay đèn", "1"], ["25/12/2026", "Dây", "2"]]), true, false, false).await.unwrap();
    store::add(&p, Some(a), "Database thẻ", &turl).await.unwrap();
    let db: Uuid = sqlx::query_scalar("SELECT id FROM data_databases").fetch_one(&p).await.unwrap();

    transfer::start(&p, Some(a), &k, Some(db)).await.unwrap();
    for i in 0.. {
        let t = transfer::last_transfer(&p, &k).await.unwrap().unwrap();
        if t.status != "running" && !routing::is_moving(&k) {
            assert_eq!(t.status, "done", "{}", t.error_text);
            break;
        }
        assert!(i < 300, "chuyển không xong");
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    let o_dich = || async { sqlx::query_scalar::<_, i64>(&format!("SELECT count(*) FROM {k}_dong")).fetch_one(&dich).await.unwrap() };
    assert_eq!((o_dich().await, dem(&p, so).await.unwrap().0), (2, 2));
    // Từ nay nhập, đồng bộ ở database mới; nhật ký và tên người vẫn ở database chính
    let ma = the_chi(KieuNoi::App).o[0].ma.clone();
    them_dong(&p, a, so, &[(ma, "2026-12-26".to_string())].into(), "2026-12-26".parse().unwrap()).await.unwrap();
    let kq = chay_du_lieu(&p, a, &s, &luoi(&[["24/12/2026", "Thay đèn", "1"]]), true, false, true).await.unwrap();
    assert_eq!((kq.not_in_sheet_total, o_dich().await), (1, 2));
    assert_eq!(ds_dong(&p, so, None, None).await.unwrap()[0].nguoi, "Người A");
    let cu: i64 = sqlx::query_scalar(&format!("SELECT count(*) FROM {k}_dong")).fetch_one(&p).await.unwrap();
    assert_eq!(cu, 2, "bản cũ ở database chính giữ nguyên tới khi xóa");

    // Xóa thẻ: mất ở cả hai database, không còn dấu vết của nhóm
    xoa(&p, a, so).await.unwrap();
    assert!(!co_bang(&p, &format!("{k}_dong")).await && !co_bang(&dich, &format!("{k}_dong")).await && !co_bang(&dich, &format!("{k}_tep")).await);
    assert_eq!((routing::database_of(&k), transfer::database_in_use(&p, db).await.unwrap()), (None, None));
    super::giao_dien::nap(&p).await.unwrap();
}
