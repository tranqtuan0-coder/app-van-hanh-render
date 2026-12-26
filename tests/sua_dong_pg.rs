//! Sửa dòng đã nhập (người dùng yêu cầu 26/12/2026): Người theo dõi chỉ sửa dòng của mình, tới 24h ngày hôm sau; sửa lần bảo trì đã có
//! trên Google Sheet thì chờ Admin duyệt. Bỏ qua (pass) khi không có TEST_DATABASE_URL. Test TỰ XÓA và tạo lại schema `public`.
#![cfg(feature = "ssr")]

use maintenance_dashboard::api::equipment::{EquipmentFilter, EquipmentInput};
use maintenance_dashboard::api::repair_history::RepairFilter;
use maintenance_dashboard::server::auth::users::{AuthUser, Role};
use maintenance_dashboard::server::history::{self, HistoryError, NewEntry};
use maintenance_dashboard::server::repair_history::{self, NewRepair, RepairError};
use maintenance_dashboard::server::{anh_thiet_bi, auto_plan, equipment, han_sua};
use sqlx::postgres::PgPoolOptions;
use sqlx::types::Uuid;
use sqlx::PgPool;

async fn nguoi(pool: &PgPool, ten: &str, role: Role) -> AuthUser {
    let vai = match role {
        Role::Admin => "ADMIN",
        Role::Editor => "EDITOR",
        Role::Viewer => "VIEWER",
    };
    let id = sqlx::query_scalar("INSERT INTO users (username, full_name, password_hash, role) VALUES ($1, $1, 'x', $2) RETURNING id").bind(ten).bind(vai).fetch_one(pool).await.unwrap();
    AuthUser { id, username: ten.into(), full_name: ten.into(), role, must_change_password: false, department_id: None, xem_thu: false }
}

async fn lui(pool: &PgPool, bang: &str) {
    // Coi như nhập từ đầu ngày hôm kia
    sqlx::query(&format!("UPDATE {bang} SET created_at = created_at - interval '2 days'")).execute(pool).await.unwrap();
}

#[tokio::test]
async fn nguoi_theo_doi_chi_sua_dong_cua_minh_con_han() {
    let Ok(url) = std::env::var("TEST_DATABASE_URL") else {
        eprintln!("Bỏ qua: chưa đặt TEST_DATABASE_URL");
        return;
    };
    let pool = PgPoolOptions::new().max_connections(4).connect(&url).await.expect("kết nối database thử");
    sqlx::raw_sql("DROP SCHEMA public CASCADE; CREATE SCHEMA public;").execute(&pool).await.unwrap();
    maintenance_dashboard::server::db::run_migrations(&pool).await.expect("chạy migration");
    maintenance_dashboard::server::databases::group_migrations::run_bundled_on(&pool, "lich_su_sua_chua").await.expect("cập nhật nhóm");
    let toi = nguoi(&pool, "theo_doi", Role::Viewer).await;
    let khac = nguoi(&pool, "theo_doi_2", Role::Viewer).await;
    let quan_tri = nguoi(&pool, "quan_tri", Role::Editor).await;
    sqlx::query("INSERT INTO equipment_groups (name) VALUES ('Điện')").execute(&pool).await.unwrap();
    sqlx::query("INSERT INTO equipment (code, name, group_id, type_label, frequency_label) SELECT 'M1', 'Mẫu', id, 'TỦ', 'Chưa đặt' FROM equipment_groups").execute(&pool).await.unwrap();
    let today = auto_plan::today(&pool).await.unwrap();
    let hom_nay = today.format("%d/%m/%Y").to_string();

    // ---- Thiết bị ----
    let tb = |code: &str, name: &str| EquipmentInput { code: code.into(), name: name.into(), group: "Điện".into(), type_label: "TỦ".into(), frequency_label: "6 tháng".into(), ..Default::default() };
    equipment::create(&pool, toi.id, &tb("A0001", "Tủ điện")).await.unwrap();
    equipment::create(&pool, khac.id, &tb("A0002", "Máy phát")).await.unwrap();
    let sua_duoc = |u: AuthUser| {
        let pool = pool.clone();
        async move {
            let mut r = equipment::list(&pool, &EquipmentFilter::default()).await.unwrap();
            equipment::sua_duoc(&pool, &u, &mut r.items).await.unwrap();
            let mut ma: Vec<String> = r.items.into_iter().filter(|i| i.editable).map(|i| i.code).collect();
            ma.sort();
            ma.join(",")
        }
    };
    assert_eq!(sua_duoc(toi.clone()).await, "A0001");
    assert_eq!(sua_duoc(quan_tri.clone()).await, "A0001,A0002,M1");
    assert!(anh_thiet_bi::duoc_sua(&pool, &toi, "a0001").await.unwrap());
    assert!(!anh_thiet_bi::duoc_sua(&pool, &toi, "A0002").await.unwrap());

    // ---- Lần bảo trì ----
    let lan = |nd: &str| NewEntry { code: "A0001".into(), date: hom_nay.clone(), form: "Định kỳ".into(), content: nd.into(), performed_by: "An".into(), helper: String::new(), note: String::new() };
    history::add_entry(&pool, toi.id, lan("Vệ sinh"), today).await.unwrap();
    history::add_entry(&pool, khac.id, lan("Siết ốc"), today).await.unwrap();
    let ma = |nd: &'static str| {
        let pool = pool.clone();
        async move { sqlx::query_scalar::<_, Uuid>("SELECT id FROM maintenance_log_entries WHERE content = $1").bind(nd).fetch_one(&pool).await.unwrap().to_string() }
    };
    let loi = |r: Result<String, HistoryError>| match r {
        Err(HistoryError::Invalid(m)) => m,
        Err(HistoryError::Db(e)) => panic!("{e}"),
        Ok(m) => panic!("phải bị từ chối: {m}"),
    };
    let (cua_toi, cua_khac) = (ma("Vệ sinh").await, ma("Siết ốc").await);
    assert_eq!(history::update_entry(&pool, &toi, &cua_toi, lan("Vệ sinh, thay lọc"), today).await.unwrap(), format!("Đã sửa lần bảo trì A0001 ngày {hom_nay}."));
    assert!(loi(history::update_entry(&pool, &toi, &cua_toi, lan("Siết ốc"), today).await).contains("giống hệt"));
    assert_eq!(loi(history::update_entry(&pool, &toi, &cua_khac, lan("Đổi"), today).await), han_sua::HET_HAN);
    lui(&pool, "maintenance_log_entries").await;
    assert_eq!(loi(history::update_entry(&pool, &toi, &cua_toi, lan("Đổi"), today).await), han_sua::HET_HAN, "qua 24h ngày hôm sau");
    history::update_entry(&pool, &quan_tri, &cua_toi, lan("Người quản trị sửa"), today).await.unwrap();

    // ---- Lần sửa chữa ----
    let sc = |tt: &str| NewRepair { code: "A0001".into(), recorded_on: hom_nay.clone(), status: tt.into(), cause: String::new(), solution: String::new(), status_after: String::new(), started_on: String::new(), completed_on: String::new() };
    repair_history::add_entry(&pool, toi.id, "Tôi", sc("Kêu to"), today).await.unwrap();
    repair_history::add_entry(&pool, khac.id, "Khác", sc("Rò nước"), today).await.unwrap();
    let ds = |u: AuthUser| {
        let pool = pool.clone();
        async move {
            let mut r = repair_history::list(&pool, chrono::Datelike::year(&today), &RepairFilter { page: 1, page_size: 50, ..Default::default() }).await.unwrap();
            repair_history::sua_duoc(&pool, &u, &mut r.items).await.unwrap();
            r.items
        }
    };
    let cac = ds(toi.clone()).await;
    let (a, b) = (cac.iter().find(|i| i.status == "Kêu to").unwrap(), cac.iter().find(|i| i.status == "Rò nước").unwrap());
    assert_eq!((a.editable, b.editable), (true, false));
    repair_history::update_entry(&pool, &toi, &a.id, sc("Kêu nhỏ"), today).await.unwrap();
    let sau = ds(quan_tri.clone()).await;
    let dong = sau.iter().find(|i| i.id == a.id).unwrap();
    assert_eq!((dong.status.as_str(), dong.entered_by.as_str(), dong.editable), ("Kêu nhỏ", "Tôi", true), "người nhập giữ nguyên");
    let tu_choi = |r: Result<String, RepairError>| matches!(r, Err(RepairError::Invalid(m)) if m == han_sua::HET_HAN);
    assert!(tu_choi(repair_history::update_entry(&pool, &toi, &b.id, sc("Đổi"), today).await));
    lui(&pool, "repair_log_entries").await;
    assert!(tu_choi(repair_history::update_entry(&pool, &toi, &a.id, sc("Đổi"), today).await));

    // Thiết bị cũng hết hạn sau ngày hôm sau
    // Nhật ký chỉ cho thêm: tắt khóa trong database thử để giả lập thời gian trôi qua
    sqlx::query("ALTER TABLE maintenance_history DISABLE TRIGGER USER").execute(&pool).await.unwrap();
    lui(&pool, "maintenance_history").await;
    assert_eq!(sua_duoc(toi).await, "");
}
