//! Test với Postgres thật (TEST_DATABASE_URL; database thử, bị xóa sạch). File trong máy; phần Google Drive kiểm bằng máy Google giả khi chạy app.

use sqlx::postgres::PgPoolOptions;
use sqlx::types::Uuid;
use sqlx::PgPool;

use super::{viec, xlsx, xlsx_tests::*};
use crate::server::auth::users::{AuthUser, Role};
use crate::tool::kieu_chen_anh::*;

async fn nguoi(p: &PgPool, ten: &str, vai: &str) -> AuthUser {
    let id: Uuid = sqlx::query_scalar("INSERT INTO users (username, full_name, password_hash, role) VALUES ($1, $1, 'x', $2) RETURNING id").bind(ten).bind(vai).fetch_one(p).await.unwrap();
    AuthUser { id, username: ten.into(), full_name: ten.into(), role: Role::parse(vai).unwrap(), must_change_password: false, department_id: None, xem_thu: false }
}

#[tokio::test]
async fn chen_anh_file_trong_may() {
    let Ok(url) = std::env::var("TEST_DATABASE_URL") else {
        eprintln!("Bỏ qua: chưa đặt TEST_DATABASE_URL");
        return;
    };
    let p = PgPoolOptions::new().max_connections(4).connect(&url).await.expect("kết nối database thử");
    sqlx::raw_sql("DROP SCHEMA public CASCADE; CREATE SCHEMA public;").execute(&p).await.unwrap();
    crate::server::db::run_migrations(&p).await.expect("chạy migration");
    let (ad, a, b) = (nguoi(&p, "quan", "ADMIN").await, nguoi(&p, "sua", "EDITOR").await, nguoi(&p, "khac", "EDITOR").await);

    let goc = tep(&trang(RUOT), &[]);
    assert!(viec::nhan(&p, a.id, "x.xlsx", b"rac".to_vec(), None).await.unwrap().is_err());
    let t = viec::nhan(&p, a.id, "Kiểm kê.xlsm", goc.clone(), None).await.unwrap().unwrap();
    assert_eq!((t.trang.as_slice(), t.drive), (&[TEN.to_string()][..], false));
    let bang = viec::bang(&p, a.id, &t.id, TEN.into()).await.unwrap().unwrap();
    assert_eq!((bang.dong[1][0].as_str(), bang.gop.as_slice(), bang.dong_an.as_slice(), bang.anh.len()), ("1", &[(3, 1, 4, 2)][..], &[8][..], 0));
    assert!(bang.cot_an.contains(&3));
    assert_eq!(viec::cac_link(&p, a.id, &t.id, TEN.into()).await.unwrap().unwrap(), []);
    assert!(viec::cac_link(&p, b.id, &t.id, TEN.into()).await.unwrap().is_err());
    // Người khác không dùng được file, ảnh của người này
    assert!(viec::bang(&p, b.id, &t.id, TEN.into()).await.unwrap().is_err());
    assert!(viec::nhan_anh(&p, a.id, b"khong phai anh").await.unwrap().is_err());
    let anh = viec::nhan_anh(&p, a.id, &jpeg(30, 20)).await.unwrap().unwrap();
    let y = YeuCau { tep: t.id.clone(), trang: TEN.into(), anh: vec![AnhVaoO { anh: anh.clone(), dong: 1, cot: 1 }], thay: false, cao: 0 };
    assert!(!viec::ghi(&p, &b, y.clone()).await.unwrap().ok);
    assert!(!viec::ghi(&p, &a, YeuCau { anh: vec![AnhVaoO { anh: anh.clone(), dong: 8, cot: 0 }], ..y.clone() }).await.unwrap().ok, "ô ẩn");
    let k = viec::ghi(&p, &a, y.clone()).await.unwrap();
    assert!(k.ok, "{}", k.message);
    // Ảnh đã dùng không còn; file đang mở là bản đã chèn, chèn tiếp được
    assert!(viec::ghi(&p, &a, y).await.unwrap().message.contains("hết hạn"));
    let bang = viec::bang(&p, a.id, &t.id, TEN.into()).await.unwrap().unwrap();
    assert_eq!(bang.anh.iter().map(|a| (a.dong, a.cot)).collect::<Vec<_>>(), [(1, 1)]);
    assert_eq!(viec::anh_trong_tep(&p, a.id, &t.id, bang.anh[0].phan.clone()).await.unwrap().unwrap(), jpeg(30, 20));
    assert!(viec::anh_trong_tep(&p, a.id, &t.id, "xl/workbook.xml".into()).await.unwrap().is_err());

    // Lịch sử: Admin thấy hết, người khác không thấy
    let lan: Uuid = k.ma.parse().unwrap();
    assert_eq!((viec::cac_lan(&p, &ad, 1).await.unwrap().0, viec::cac_lan(&p, &a, 1).await.unwrap().0, viec::cac_lan(&p, &b, 1).await.unwrap().0), (1, 1, 0));
    assert_eq!(viec::tep_cua_lan(&p, &a, lan, true).await.unwrap().unwrap(), ("Kiểm kê.xlsm".to_string(), goc));
    let (_, moi) = viec::tep_cua_lan(&p, &ad, lan, false).await.unwrap().unwrap();
    let mut m = xlsx::Tep::mo(&moi).unwrap();
    let tr = m.trang(TEN).unwrap();
    assert_eq!(m.anh_co(&tr).unwrap().len(), 1);
    assert!(viec::tep_cua_lan(&p, &b, lan, false).await.unwrap().is_none());
    assert!(!viec::tra_lai(&p, &a, &k.ma, true).await.unwrap().ok, "file trong máy không có gì để trả lại");

    // Quá 30 ngày: không giữ file nữa, dòng lịch sử vẫn còn
    sqlx::query("UPDATE chen_anh_lan SET luc = now() - interval '31 days'").execute(&p).await.unwrap();
    assert!(viec::tep_cua_lan(&p, &a, lan, true).await.unwrap().is_none());
    viec::nhan(&p, a.id, "y.xlsx", tep(&trang(RUOT), &[]), None).await.unwrap().unwrap();
    assert!(sqlx::query_scalar::<_, bool>("SELECT goc IS NULL AND moi IS NULL FROM chen_anh_lan").fetch_one(&p).await.unwrap());
    assert!(!viec::cac_lan(&p, &a, 1).await.unwrap().1[0].con_goc);
}
