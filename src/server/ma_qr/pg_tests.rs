//! Test với Postgres thật (TEST_DATABASE_URL; database thử, bị xóa sạch). Dữ liệu giả; không gọi Google.

use sqlx::postgres::PgPoolOptions;
use sqlx::types::Uuid;
use sqlx::PgPool;

use super::{form, form_gui, lich_su, mau, tai};
use crate::server::auth::users::{AuthUser, Role};
use crate::server::quet_qr::quet;
use crate::tool::kieu::Loai;
use crate::tool::kieu_form::*;
use crate::tool::kieu_qr::*;

const GOC: &str = "https://ky-thuat.example.com";

async fn dung() -> Option<(PgPool, AuthUser)> {
    let Ok(url) = std::env::var("TEST_DATABASE_URL") else {
        eprintln!("Bỏ qua: chưa đặt TEST_DATABASE_URL");
        return None;
    };
    let p = PgPoolOptions::new().max_connections(4).connect(&url).await.expect("kết nối database thử");
    sqlx::raw_sql("DROP SCHEMA public CASCADE; CREATE SCHEMA public;").execute(&p).await.unwrap();
    crate::server::db::run_migrations(&p).await.expect("chạy migration");
    let id: Uuid = sqlx::query_scalar("INSERT INTO users (username, full_name, password_hash, role) VALUES ('quan', 'quan', 'x', 'ADMIN') RETURNING id").fetch_one(&p).await.unwrap();
    let me = AuthUser { id, username: "quan".into(), full_name: "quan".into(), role: Role::Admin, must_change_password: false, department_id: None, xem_thu: false };
    sqlx::raw_sql(
        "INSERT INTO equipment_groups (name) VALUES ('Nhóm thử'); \
         INSERT INTO equipment (code, name, group_id, frequency_label) SELECT 'TB-' || i, 'Thiết bị ' || i, (SELECT id FROM equipment_groups LIMIT 1), '3 tháng' FROM generate_series(1, 3) i; \
         INSERT INTO cd_bang (id, ten, cot) VALUES ('00000000-0000-0000-0000-000000000001', 'Danh mục', '[{\"ten\":\"ID\",\"la_so\":false},{\"ten\":\"Tên\",\"la_so\":false},{\"ten\":\"Khu\",\"la_so\":false}]'); \
         INSERT INTO cd_bang_dong SELECT '00000000-0000-0000-0000-000000000001', i, jsonb_build_array('TB-' || i, 'Thiết bị ' || i, CASE WHEN i % 2 = 0 THEN 'Bếp' ELSE 'Kho' END) FROM generate_series(1, 60) i;",
    )
    .execute(&p)
    .await
    .unwrap();
    Some((p, me))
}

fn cau_hinh() -> CauHinh {
    CauHinh {
        nguon: NguonQr { loai: Loai::Db, bang: "bang:00000000-0000-0000-0000-000000000001".into(), ..Default::default() },
        cot_ma: "ID".into(),
        cot_ten: "Tên".into(),
        form: vec!["bao_sua".into(), "bao_tri".into()],
        form_tt: vec![],
    }
}

async fn luu(p: &PgPool, me: &AuthUser, id: &str, ten: &str, c: &CauHinh, tu: &str) -> crate::tool::kieu::KetQua {
    let k = mau::kiem_mau(p, me, &[], id, ten, c, GOC).await.unwrap();
    mau::luu(p, me, id, ten, k, tu).await.unwrap()
}

#[tokio::test]
async fn mau_qr_kiem_luu_ban_khoi_phuc() {
    let Some((p, a)) = dung().await else { return };
    let n = mau::kiem_nguon(&p, &a, &[], &cau_hinh().nguon).await;
    assert!(n.ok && n.so_dong == 60 && n.goi_y == ("ID".to_string(), "Tên".to_string()), "{n:?}");

    // Chưa đạt thì không lưu
    assert!(!luu(&p, &a, "", " ", &cau_hinh(), "").await.ok, "chưa đặt tên");
    assert!(!luu(&p, &a, "", "Mẫu", &CauHinh { cot_ma: "Mã lạ".into(), ..cau_hinh() }, "").await.ok);
    let r = luu(&p, &a, "", "Mẫu", &CauHinh { cot_ma: "Khu".into(), ..cau_hinh() }, "").await;
    assert!(r.message.contains("2 mã có nhiều tên khác nhau"), "{}", r.message);
    assert!(mau::cac_mau(&p).await.unwrap().is_empty());

    let r = luu(&p, &a, "", "Tem thiết bị", &cau_hinh(), "").await;
    assert!(r.ok, "{}", r.message);
    let id = r.ma;
    assert!(!luu(&p, &a, "", "tem THIẾT bị", &cau_hinh(), "").await.ok, "trùng tên");
    let m = mau::cac_mau(&p).await.unwrap().remove(0);
    assert_eq!((m.so_ma, m.ban, m.nguon.as_str(), m.form.len()), (60, 1, "Danh mục", 2));

    // Danh sách mã: lọc theo cột, theo chữ
    let l = |cot: &str, tim: &str| LocMa { mau: id.clone(), tim: tim.into(), cot: [cot.into(), String::new(), String::new()], trang: 1 };
    let t = mau::trang_ma(&p, &l("", "")).await.unwrap().unwrap();
    assert_eq!((t.tong, t.dong.len(), t.loc[0].ten.as_str(), t.loc[0].gia_tri.join(",")), (60, 50, "Khu", "Bếp,Kho".to_string()));
    assert_eq!(mau::trang_ma(&p, &l("Bếp", "tb-1")).await.unwrap().unwrap().tong, 5);
    assert_eq!(mau::trang_ma(&p, &l("", "tb-60")).await.unwrap().unwrap().loc[0].gia_tri, ["Bếp"], "ô lọc chỉ còn giá trị có trong kết quả");
    assert_eq!(mau::het_ma(&p, &l("Kho", "")).await.unwrap().len(), 30);

    // Sửa, xóa, khôi phục: mỗi lần một bản
    assert!(luu(&p, &a, &id, "Tem mới", &CauHinh { form: vec!["bao_sua".into()], ..cau_hinh() }, "").await.ok);
    assert!(mau::xoa(&p, &a, &id).await.unwrap().ok);
    assert!(!mau::xoa(&p, &a, &id).await.unwrap().ok);
    assert!(mau::trang_ma(&p, &l("", "")).await.unwrap().is_none());
    let cu = mau::mot(&p, &id, Some(1)).await.unwrap().unwrap();
    assert!(cu.da_xoa && cu.ten == "Tem thiết bị" && cu.cau_hinh.form.len() == 2);
    assert!(luu(&p, &a, &id, &cu.ten, &cu.cau_hinh, "bản 1").await.ok);
    let sao = luu(&p, &a, "", "Tem thiết bị (bản sao)", &cu.cau_hinh, "Tem thiết bị, bản 1").await;
    assert!(sao.ok && sao.ma != id);
    let ls = lich_su::cac_ban(&p, &LocQr { mau: id.clone(), ..Default::default() }).await.unwrap();
    assert_eq!(ls.dong.iter().map(|b| (b.ban, b.viec.as_str())).collect::<Vec<_>>(), [(4, "khoi_phuc"), (3, "xoa"), (2, "sua"), (1, "tao")]);
    assert_eq!((ls.mau.len(), ls.nguoi.len()), (2, 1));

    // Đọc lại nguồn
    sqlx::raw_sql("DELETE FROM cd_bang_dong WHERE stt > 58; INSERT INTO cd_bang_dong VALUES ('00000000-0000-0000-0000-000000000001', 61, '[\"TB-61\",\"Mới\",\"Kho\"]')").execute(&p).await.unwrap();
    let r = mau::doc_lai(&p, &a, &[], &id, GOC).await.unwrap();
    assert!(r.ok && r.message.contains("59 mã, thêm 1, bớt 2"), "{}", r.message);
}

#[tokio::test]
async fn quet_va_xem_truoc_khi_in() {
    let Some((p, a)) = dung().await else { return };
    let id = luu(&p, &a, "", "Tem", &cau_hinh(), "").await.ma;
    let ngan: String = sqlx::query_scalar("SELECT ma_ngan FROM qr_mau").fetch_one(&p).await.unwrap();

    // Admin đang xem thử như người này: vẫn mở được, không ghi lịch sử quét
    let xem = AuthUser { xem_thu: true, ..a.clone() };
    assert!(quet(&p, Some(&xem), &ngan, "TB-2", &["bao_sua"]).await.unwrap().loi.is_empty());
    assert_eq!(sqlx::query_scalar::<_, i64>("SELECT count(*) FROM qr_quet").fetch_one(&p).await.unwrap(), 0);
    let q = quet(&p, Some(&a), &ngan, "TB-2", &["bao_sua", "bao_tri"]).await.unwrap();
    assert_eq!((q.loi.as_str(), q.ten.as_str(), q.form.len()), ("", "Thiết bị 2", 2));
    assert!(q.form[0].1.starts_with("/sua-chua?bao-hong=") && q.form[1].1 == "/maintenance/history?them=TB-2");
    // Mở lại trong 1 phút: không ghi thêm. Không có quyền thì không thấy form
    assert_eq!(quet(&p, Some(&a), &ngan, "TB-2", &["bao_tri"]).await.unwrap().form.len(), 1);
    assert!(quet(&p, Some(&a), &ngan, "TB-2", &[]).await.unwrap().form.is_empty());
    let q = quet(&p, Some(&a), &ngan, "TB-50", &["bao_sua"]).await.unwrap();
    assert!(q.loi.contains("Danh sách thiết bị") && q.form.is_empty());
    assert!(!quet(&p, Some(&a), &ngan, "TB-999", &["bao_sua"]).await.unwrap().loi.is_empty());
    assert!(!quet(&p, Some(&a), "XXXXXX", "TB-2", &["bao_sua"]).await.unwrap().loi.is_empty());
    let ls = lich_su::cac_quet(&p, &LocQr::default()).await.unwrap();
    assert_eq!(ls.dong.iter().map(|d| d.ma.as_str()).collect::<Vec<_>>(), ["TB-50", "TB-2"]);

    let y = |ma: &[&str], cach| YeuCauIn { mau: id.clone(), ma: ma.iter().map(|s| s.to_string()).collect(), cach, tem: CaiTem::default() };
    let x = tai::xem(&p, &y(&["TB-1", "TB-2", "MẤT"], Cach::In), GOC).await.unwrap();
    assert_eq!((x.chan.as_str(), x.dat, x.hong.len(), x.so_trang, x.canh_bao.len()), ("", 2, 0, 1, 1), "{x:?}");
    let x = tai::xem(&p, &y(&["TB-1"], Cach::Anh), GOC).await.unwrap();
    assert!(x.dat == 1 && x.trang.starts_with("<svg"));
    assert!(!tai::xem(&p, &y(&[], Cach::In), GOC).await.unwrap().chan.is_empty());
    let mut r = y(&["TB-1"], Cach::In);
    r.tem.cot = 9;
    assert!(tai::xem(&p, &r, GOC).await.unwrap().chan.contains("không vừa"));
    assert_eq!(lich_su::cac_in(&p, &LocQr::default()).await.unwrap().tong, 0, "xem trước không tính là in");

    // Ô Mã QR ở Chi tiết thiết bị: không phân biệt hoa thường, không ghi lịch sử; mẫu đã xóa thì hết
    let qr = |ma: &'static str| super::thiet_bi::cua(&p, ma, GOC);
    let q = qr("tb-2").await.unwrap().unwrap();
    assert!(q.ma == "TB-2" && q.mau == "Tem" && q.mau_id == id && q.svg.starts_with("<svg"));
    assert!(qr("TB-999").await.unwrap().is_none());
    assert_eq!((lich_su::cac_in(&p, &LocQr::default()).await.unwrap().tong, lich_su::cac_quet(&p, &LocQr::default()).await.unwrap().tong), (0, 2));

    mau::xoa(&p, &a, &id).await.unwrap();
    assert!(qr("TB-2").await.unwrap().is_none());
    assert!(quet(&p, Some(&a), &ngan, "TB-2", &["bao_sua"]).await.unwrap().loi.contains("đã bị xóa"));
}

fn o_form(ma: &str, ten: &str, loai: LoaiO, bat_buoc: bool) -> O {
    O { ma: ma.into(), ten: ten.into(), loai, bat_buoc, ..Default::default() }
}

fn cau_hinh_form() -> CauHinhForm {
    CauHinhForm {
        nguon: vec![],
        o: vec![
            O { cot: "Khu".into(), ..o_form("m1", "Khu vực", LoaiO::Hien, false) },
            O { den: "50".into(), ..o_form("m2", "Nhiệt độ", LoaiO::So, true) },
            o_form("m3", "Ghi chú", LoaiO::Chu, false),
            o_form("m4", "Ảnh máy", LoaiO::Anh, false),
        ],
    }
}

async fn luu_form(p: &PgPool, me: &AuthUser, mau: &str, id: &str, ten: &str, c: &CauHinhForm, tu: &str) -> crate::tool::kieu::KetQua {
    let k = form::kiem(p, me, &[], mau, id, ten, c).await.unwrap();
    form::luu(p, me, id, ten, k, tu).await.unwrap()
}

#[tokio::test]
async fn form_tu_tao_tu_luu_den_gui() {
    let Some((p, a)) = dung().await else { return };
    let mau_id = luu(&p, &a, "", "Mẫu", &cau_hinh(), "").await.ma;
    let ngan: String = sqlx::query_scalar("SELECT ma_ngan FROM qr_mau").fetch_one(&p).await.unwrap();

    // Kiểm: cột lạ, thiếu tên, nguồn hỏng thì không lưu; ghi thử không để lại gì
    let mut sai = cau_hinh_form();
    sai.o[0].cot = "Cột lạ".into();
    assert!(!luu_form(&p, &a, &mau_id, "", "Kiểm máy", &sai, "").await.ok);
    assert!(!luu_form(&p, &a, &mau_id, "", " ", &cau_hinh_form(), "").await.ok);
    assert!(!luu_form(&p, &a, "", "", "Kiểm máy", &cau_hinh_form(), "").await.ok);
    let k = form::kiem(&p, &a, &[], &mau_id, "", "Kiểm máy", &cau_hinh_form()).await.unwrap().kq;
    assert!(k.dat, "{:?}", k.muc);
    assert_eq!((k.xem.ma.as_str(), k.xem.o[0].gia_tri.as_str()), ("TB-1", "Kho"));
    assert_eq!(sqlx::query_scalar::<_, i64>("SELECT (SELECT count(*) FROM qr_form) + (SELECT count(*) FROM qr_form_gui)").fetch_one(&p).await.unwrap(), 0);

    let r = luu_form(&p, &a, &mau_id, "", "Kiểm máy", &cau_hinh_form(), "").await;
    assert!(r.ok, "{}", r.message);
    let f = r.ma;
    assert!(!luu_form(&p, &a, &mau_id, "", "kiểm MÁY", &cau_hinh_form(), "").await.ok, "trùng tên");
    let f2 = luu_form(&p, &a, &mau_id, "", "Nội bộ", &cau_hinh_form(), "").await.ma;

    // Gắn vào mẫu: phải tự chọn đăng nhập
    let gan = |dn1: Option<bool>| CauHinh { form: vec![], form_tt: vec![FormGan { id: f.clone(), ten: String::new(), dang_nhap: dn1 }, FormGan { id: f2.clone(), ten: String::new(), dang_nhap: Some(true) }], ..cau_hinh() };
    let r = luu(&p, &a, &mau_id, "Mẫu", &gan(None), "").await;
    assert!(!r.ok && r.message.contains("Chưa chọn đăng nhập"), "{}", r.message);
    assert!(!quet(&p, None, &ngan, "TB-2", &[]).await.unwrap().loi.is_empty(), "chưa có form mở: người ngoài không thấy gì");
    assert!(luu(&p, &a, &mau_id, "Mẫu", &gan(Some(false)), "").await.ok);
    let q = quet(&p, None, &ngan, "TB-2", &[]).await.unwrap();
    assert_eq!((q.loi.as_str(), q.tu_tao.len(), q.can_dang_nhap, q.ten.as_str()), ("", 1, 1, "Thiết bị 2"));
    assert_eq!(quet(&p, Some(&a), &ngan, "TB-2", &[]).await.unwrap().tu_tao.len(), 2);
    assert_eq!(sqlx::query_scalar::<_, i64>("SELECT count(*) FROM qr_quet WHERE nguoi = 'Không đăng nhập'").fetch_one(&p).await.unwrap(), 1);

    // Mở: người ngoài không mở được form nội bộ, không mở được mã lạ
    let m = form_gui::mo(&p, None, &ngan, "TB-2", &f2).await.unwrap();
    assert!(m.can_dang_nhap && m.o.is_empty() && m.ten_form.is_empty());
    assert!(!form_gui::mo(&p, None, &ngan, "TB-999", &f).await.unwrap().loi.is_empty());
    let m = form_gui::mo(&p, None, &ngan, "TB-2", &f).await.unwrap();
    assert_eq!((m.loi.as_str(), m.o[0].gia_tri.as_str(), m.o[0].o.cot.as_str(), m.o[1].o.ma.as_str()), ("", "Bếp", "", "o6"), "mã ô do máy chủ cấp, tên cột nguồn không đưa ra ngoài");
    let ma_o: Vec<String> = m.o.iter().map(|o| o.o.ma.clone()).collect();

    // Gửi: kiểm lại ở máy chủ, bấm hai lần chỉ ghi một dòng
    let gt = |so: &str| std::collections::BTreeMap::from([(ma_o[1].clone(), so.to_string()), (ma_o[3].clone(), "2".to_string())]);
    let gui = |me: Option<AuthUser>, form: String, lan: String, gt| {
        let (p, ngan) = (p.clone(), ngan.clone());
        async move { form_gui::gui(&p, me.as_ref(), &form_gui::Gui { mau: &ngan, ma: "TB-2", form: &form, lan: &lan, gia_tri: &gt, ip: "203.0.113.9" }).await.unwrap() }
    };
    let k = gui(None, f.clone(), m.lan.clone(), gt("51")).await;
    assert!(!k.ok && k.loi_o.contains_key(&ma_o[1]));
    assert!(!gui(None, f2.clone(), m.lan.clone(), gt("5")).await.ok, "form nội bộ");
    for _ in 0..2 {
        assert!(gui(None, f.clone(), m.lan.clone(), gt("12.5")).await.ok);
    }
    let so_gui = || async { sqlx::query_scalar::<_, i64>("SELECT count(*) FROM qr_form_gui").fetch_one(&p).await.unwrap() };
    assert_eq!(so_gui().await, 1);
    assert!(!gui(Some(a.clone()), f.clone(), m.lan.clone(), gt("9")).await.ok, "lần gửi của người khác");

    // Ảnh: đúng số đã khai, đúng ô, đúng người
    let lan = Uuid::parse_str(&m.lan).unwrap();
    let jpg = [0xFF, 0xD8, 0xFF, 0];
    assert!(form_gui::luu_anh(&p, None, lan, &ma_o[3], 0, &jpg).await.unwrap());
    assert!(!form_gui::luu_anh(&p, None, lan, &ma_o[3], 2, &jpg).await.unwrap());
    assert!(!form_gui::luu_anh(&p, None, lan, &ma_o[1], 0, &jpg).await.unwrap());
    assert!(!form_gui::luu_anh(&p, Some(a.id), lan, &ma_o[3], 1, &jpg).await.unwrap());

    // Sửa form (bỏ ô Ghi chú, Ảnh): dữ liệu cũ vẫn xem được, có tài khoản thì ghi tên
    let nay = form::mot(&p, &f, None).await.unwrap().unwrap();
    let mut ch = nay.cau_hinh.clone();
    ch.o.truncate(2);
    assert!(luu_form(&p, &a, &mau_id, &f, "Kiểm máy", &ch, "").await.ok);
    assert!(gui(Some(a.clone()), f.clone(), Uuid::from_u128(7).to_string(), gt("3")).await.ok);
    let t = form_gui::trang(&p, &LocGui { form: f.clone(), ..Default::default() }).await.unwrap().unwrap();
    assert_eq!((t.tong, t.cot.join("|").as_str()), (2, "Nhiệt độ|Ảnh máy (ô đã bỏ)"));
    let cu = t.dong.iter().find(|d| d.nguoi == "Không đăng nhập").unwrap();
    assert_eq!((cu.gia_tri[0].as_str(), cu.gia_tri[1].as_str(), cu.anh[0].1.len()), ("12,5", "nhận 1/2 ảnh", 1));
    let loc = |tim: &str, tu: &str| LocGui { form: f.clone(), tim: tim.into(), tu: tu.into(), ..Default::default() };
    assert_eq!(form_gui::trang(&p, &loc("quan", "")).await.unwrap().unwrap().tong, 1);
    assert_eq!(form_gui::trang(&p, &loc("", "2999-01-01")).await.unwrap().unwrap().tong, 0);

    // Mỗi địa chỉ mạng chỉ gửi được một số lần khi không đăng nhập
    let mut chan = false;
    for i in 0..40u128 {
        chan |= !gui(None, f.clone(), Uuid::from_u128(100 + i).to_string(), gt("1")).await.ok;
    }
    assert!(chan && so_gui().await <= 32);

    // Xóa: quét không thấy, dữ liệu còn; khôi phục bản 1 lấy lại ô cũ đúng mã
    assert!(form::xoa(&p, &a, &f).await.unwrap().ok && !form::xoa(&p, &a, &f).await.unwrap().ok);
    assert_eq!(quet(&p, Some(&a), &ngan, "TB-2", &[]).await.unwrap().tu_tao.len(), 1);
    assert!(form_gui::trang(&p, &loc("", "")).await.unwrap().unwrap().tong > 1);
    assert!(!luu(&p, &a, &mau_id, "Mẫu", &gan(Some(false)), "").await.ok, "form đã xóa không gắn được");
    let b1 = form::mot(&p, &f, Some(1)).await.unwrap().unwrap();
    assert!(luu_form(&p, &a, &mau_id, &f, "Kiểm máy", &b1.cau_hinh, "bản 1").await.ok);
    assert_eq!(form::mot(&p, &f, None).await.unwrap().unwrap().cau_hinh, nay.cau_hinh);
    let ls = lich_su::cac_ban_form(&p, &LocQr::default()).await.unwrap();
    assert_eq!(ls.dong.iter().filter(|b| b.form == f).map(|b| b.viec.as_str()).collect::<Vec<_>>(), ["khoi_phuc", "xoa", "sua", "tao"]);
}
