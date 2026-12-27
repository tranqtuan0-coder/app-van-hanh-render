//! Thẻ tự tạo trên Postgres thật: gọi đúng hàm server mà giao diện gọi, theo từng vai trò. Cần TEST_DATABASE_URL (database thử,
//! bị xóa sạch), không có thì bỏ qua.
#![cfg(feature = "ssr")]

use std::future::Future;

use leptos::prelude::{provide_context, Owner};
use leptos::reactive::computed::ScopedFuture;
use maintenance_dashboard::server::auth::session;
use maintenance_dashboard::server::{db, giao_dien};
use maintenance_dashboard::the_moi::api::*;
use maintenance_dashboard::the_tu_tao::{khoa, mau, Dong, KieuNoi};
use sqlx::postgres::PgPoolOptions;
use sqlx::types::Uuid;
use sqlx::PgPool;

struct Nguoi(PgPool, String);

impl Nguoi {
    async fn moi(p: &PgPool, ten: &str, vai: &str) -> Self {
        let id: Uuid = sqlx::query_scalar("INSERT INTO users (username, full_name, password_hash, role) VALUES ($1, $1, 'x', $2) RETURNING id").bind(ten).bind(vai).fetch_one(p).await.unwrap();
        Nguoi(p.clone(), session::create(p, id).await.unwrap())
    }

    /// Chạy một hàm server như người này đang đăng nhập.
    async fn goi<T>(&self, f: impl Future<Output = T>) -> T {
        let u = session::tra(&self.0, &self.1).await.unwrap().unwrap();
        let (mut phan, _) = axum::http::Request::new(()).into_parts();
        phan.extensions.insert(session::RequestUser(u));
        let owner = Owner::new();
        owner.with(|| {
            provide_context(phan);
            ScopedFuture::new(f)
        }).await
    }
}

async fn dem(p: &PgPool, bang: &str) -> i64 {
    sqlx::query_scalar(&format!("SELECT COUNT(*) FROM {bang}")).fetch_one(p).await.unwrap()
}

#[tokio::test]
async fn quyen_theo_tung_the_va_xoa_that() {
    let Ok(url) = std::env::var("TEST_DATABASE_URL") else {
        eprintln!("Bỏ qua: chưa đặt TEST_DATABASE_URL");
        return;
    };
    let p = PgPoolOptions::new().max_connections(6).connect(&url).await.unwrap();
    sqlx::raw_sql("DROP SCHEMA public CASCADE; CREATE SCHEMA public;").execute(&p).await.unwrap();
    db::run_migrations(&p).await.unwrap();
    db::init_pool(p.clone());
    giao_dien::nap(&p).await.unwrap();
    maintenance_dashboard::server::apps::ensure_defaults(&p).await.unwrap();
    let (ad, ed, a, b) = (Nguoi::moi(&p, "admin_a", "ADMIN").await, Nguoi::moi(&p, "quan_tri_b", "EDITOR").await, Nguoi::moi(&p, "xem_a", "VIEWER").await, Nguoi::moi(&p, "xem_b", "VIEWER").await);

    sqlx::query("UPDATE users SET must_change_password = false").execute(&p).await.unwrap();

    // Chỉ Admin thêm, xem danh sách quản lý, xóa thẻ
    let het = || ["ADMIN", "EDITOR", "VIEWER"].map(String::from).to_vec();
    let l = LuuThe { the: (mau::MAU[0].tao)(), mau: "#7a4fa3".into(), vi_tri: 0, vai_tro: het(), vai_tro_nhap: het(), ..Default::default() };
    assert!(ed.goi(the_moi_luu(l.clone())).await.is_err());
    let r = ad.goi(the_moi_luu(l.clone())).await.unwrap();
    assert!(r.ok, "{}", r.message);
    let so = r.so;
    let k = khoa(so);
    assert!(ed.goi(the_moi_ds()).await.is_err());
    assert!(ed.goi(the_moi_xoa(so)).await.is_err());
    let t = ad.goi(the_moi_ds()).await.unwrap().remove(0);
    assert_eq!((t.vi_tri, t.mau.as_str(), t.vai_tro.len(), t.so_dong), (0, "#7a4fa3", 3, 0), "đứng đầu, đúng màu");
    assert!(maintenance_dashboard::apps::find(&k).is_some());

    // Người theo dõi được nhập; chỉ sửa, xóa dòng của mình. Người quản trị sửa được mọi dòng
    let ma = |ten: &str| l.the.o.iter().find(|o| o.ten == ten).unwrap().ma.clone();
    let d: Dong = [("Ngày", "24/12/2026"), ("Người làm", "xem_a"), ("Công việc", "Thay đèn"), ("Tình trạng", "Xong")].map(|(t, v)| (ma(t), v.to_string())).into();
    let r = a.goi(the_moi_luu_dong(so, 0, 0, d.clone())).await.unwrap();
    assert!(r.ok, "{}", r.message);
    let id: i64 = r.code.parse().unwrap();
    assert!(!b.goi(the_moi_luu_dong(so, id, 1, d.clone())).await.unwrap().ok);
    assert!(!b.goi(the_moi_xoa_dong(so, id, 1)).await.unwrap().ok);
    assert!(ed.goi(the_moi_luu_dong(so, id, 1, { let mut d = d.clone(); d.insert(ma("Công việc"), "Thay 2 đèn".into()); d })).await.unwrap().ok);
    // Quá 24h ngày hôm sau: người nhập không sửa, xóa được nữa
    sqlx::query(&format!("UPDATE {k}_dong SET created_at = created_at - interval '2 days'")).execute(&p).await.unwrap();
    let r = a.goi(the_moi_luu_dong(so, id, 2, d.clone())).await.unwrap();
    assert!(!r.ok && r.message.contains("24h"), "{}", r.message);
    assert!(!a.goi(the_moi_xoa_dong(so, id, 2)).await.unwrap().ok);
    let ds = b.goi(the_moi_danh_sach(so, None, Some(2026), "2 đèn".into(), 1)).await.unwrap().unwrap();
    assert_eq!(ds.dong.len(), 1);

    // Bỏ quyền nhập của Người theo dõi, rồi bỏ cả quyền xem
    let t = ad.goi(the_moi_ds()).await.unwrap().remove(0);
    let sua = LuuThe { so, ban: t.ban, vai_tro_nhap: vec!["ADMIN".into(), "EDITOR".into()], ..l.clone() };
    assert!(ad.goi(the_moi_luu(sua.clone())).await.unwrap().ok);
    assert!(!a.goi(the_moi_luu_dong(so, 0, 0, d.clone())).await.unwrap().ok);
    assert!(!a.goi(the_moi_xoa_dong(so, id, 2)).await.unwrap().ok, "hết quyền nhập thì dòng của mình cũng không xóa được");
    assert_eq!(a.goi(the_moi_trang_chu()).await.unwrap().len(), 1);
    let t = ad.goi(the_moi_ds()).await.unwrap().remove(0);
    assert!(ad.goi(the_moi_luu(LuuThe { ban: t.ban, vai_tro: vec!["ADMIN".into(), "EDITOR".into()], ..sua.clone() })).await.unwrap().ok);
    assert!(a.goi(the_moi_trang_chu()).await.unwrap().is_empty());
    assert!(!matches!(a.goi(the_moi_danh_sach(so, None, Some(2026), String::new(), 1)).await, Ok(Some(_))));
    assert!(!matches!(a.goi(the_moi_tong_quan(so, None, None)).await, Ok(Some(_))));
    assert!(!matches!(a.goi(the_moi_mau_nhap(so)).await, Ok(Some(_))));

    // Chuyển sang đọc từ Sheet mà thiếu link: báo lỗi, dữ liệu còn nguyên
    let t = ad.goi(the_moi_ds()).await.unwrap().remove(0);
    let mut the = l.the.clone();
    the.noi.kieu = KieuNoi::DocSheet;
    assert!(!ad.goi(the_moi_luu(LuuThe { ban: t.ban, the, ..sua.clone() })).await.unwrap().ok);
    assert_eq!((t.so_dong, dem(&p, &format!("{k}_dong")).await), (1, 1));

    // Xóa thẻ là xóa thật, cả dòng, quyền, màu, thứ tự; mở lại thì không còn
    assert!(ad.goi(the_moi_xoa(so)).await.unwrap().ok);
    let con: bool = sqlx::query_scalar("SELECT to_regclass($1) IS NOT NULL").bind(format!("{k}_dong")).fetch_one(&p).await.unwrap();
    assert_eq!((dem(&p, "the_tu_tao").await, con), (0, false));
    assert!(maintenance_dashboard::apps::find(&k).is_none());
    assert!(!ad.goi(the_moi_luu_dong(so, 0, 0, d)).await.unwrap().ok);
}
