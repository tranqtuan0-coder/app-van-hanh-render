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
    let y = YeuCau { tep: t.id.clone(), trang: vec![TrangChen { trang: TEN.into(), anh: vec![AnhVaoO { anh: anh.clone(), dong: 1, cot: 1 }] }], ..Default::default() };
    assert!(!viec::ghi(&p, &b, y.clone()).await.unwrap().ok);
    assert!(!viec::ghi(&p, &a, YeuCau { trang: vec![TrangChen { trang: TEN.into(), anh: vec![AnhVaoO { anh: anh.clone(), dong: 8, cot: 0 }] }], ..y.clone() }).await.unwrap().ok, "ô ẩn");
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

    // Hai sheet của một file ghi trong một lần; một ảnh vào cả hai sheet
    let goc = tep_hai_trang(RUOT, "<sheetData><row r=\"1\"><c r=\"A1\"><v>5</v></c></row></sheetData>");
    let t2 = viec::nhan(&p, a.id, "Hai.xlsx", goc.clone(), None).await.unwrap().unwrap();
    assert_eq!(t2.trang, [TEN, TEN2]);
    let (x, z) = (viec::nhan_anh(&p, a.id, &jpeg(30, 20)).await.unwrap().unwrap(), viec::nhan_anh(&p, a.id, &jpeg(40, 50)).await.unwrap().unwrap());
    let o = |anh: &str, dong, cot| AnhVaoO { anh: anh.into(), dong, cot };
    let mot = |trang: &str, anh| TrangChen { trang: trang.into(), anh };
    let y = |trang| YeuCau { tep: t2.id.clone(), trang, giu: vec![z.clone()], ..Default::default() };
    // Một sheet không ghi được thì cả file không ghi, ảnh còn nguyên
    let k = viec::ghi(&p, &a, y(vec![mot(TEN2, vec![o(&x, 0, 1)]), mot(TEN, vec![o(&z, 8, 0)])])).await.unwrap();
    assert!(!k.ok);
    assert_eq!(viec::bang(&p, a.id, &t2.id, TEN2.into()).await.unwrap().unwrap().anh, []);
    assert!(!viec::ghi(&p, &a, y(vec![mot(TEN2, vec![o(&x, 0, 1)]), mot(TEN2, vec![o(&z, 1, 1)])])).await.unwrap().ok, "trùng sheet");
    let k = viec::ghi(&p, &a, y(vec![mot(TEN, vec![o(&x, 1, 1), o(&z, 3, 1)]), mot(TEN2, vec![o(&x, 0, 1)])])).await.unwrap();
    assert!(k.ok && k.message.contains("3 ảnh"), "{}", k.message);
    let (_, moi) = viec::tep_cua_lan(&p, &a, k.ma.parse().unwrap(), false).await.unwrap().unwrap();
    for (trang, cac) in [(TEN, vec![((1, 1), jpeg(30, 20)), ((3, 1), jpeg(40, 50))]), (TEN2, vec![((0, 1), jpeg(30, 20))])] {
        let mut m = xlsx::Tep::mo(&moi).unwrap();
        let tr = m.trang(trang).unwrap();
        let mut co: Vec<_> = m.anh_co(&tr).unwrap().into_iter().map(|c| (c.o, c.phan)).collect();
        co.sort();
        assert_eq!(co.into_iter().map(|(o, f)| (o, m.doc(&f).unwrap())).collect::<Vec<_>>(), cac);
    }
    assert_eq!(viec::cac_lan(&p, &a, 1).await.unwrap().1[0].trang, format!("{TEN}, {TEN2}"));
    assert_eq!(viec::tep_cua_lan(&p, &a, k.ma.parse().unwrap(), true).await.unwrap().unwrap().1, goc);
    // `giu`: ảnh còn dùng cho file khác thì chưa xóa
    assert_eq!(sqlx::query_scalar::<_, String>("SELECT id::text FROM chen_anh_anh WHERE nguoi_id = $1").bind(a.id).fetch_all(&p).await.unwrap(), [z]);

    // Quá 30 ngày: không giữ file nữa, dòng lịch sử vẫn còn
    sqlx::query("UPDATE chen_anh_lan SET luc = now() - interval '31 days'").execute(&p).await.unwrap();
    assert!(viec::tep_cua_lan(&p, &a, lan, true).await.unwrap().is_none());
    viec::nhan(&p, a.id, "y.xlsx", tep(&trang(RUOT), &[]), None).await.unwrap().unwrap();
    assert!(sqlx::query_scalar::<_, bool>("SELECT bool_and(goc IS NULL AND moi IS NULL) FROM chen_anh_lan").fetch_one(&p).await.unwrap());
    assert!(!viec::cac_lan(&p, &a, 1).await.unwrap().1[0].con_goc);
}
