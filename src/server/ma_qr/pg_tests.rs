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
    crate::server::databases::group_migrations::run_bundled_on(&p, crate::server::du_lieu_chung::NHOM).await.expect("cập nhật nhóm");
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
    let r = luu(&p, &a, "", "Mẫu", &CauHinh { cot_ma: "Khu".into(), form: vec![], ..cau_hinh() }, "").await;
    // Cột nào cũng làm mã được: mã lặp lại gộp thành một, lấy tên ở dòng đầu và nói rõ
    assert!(r.ok, "{}", r.message);
    let k = mau::kiem_mau(&p, &a, &[], &r.ma, "Mẫu", &CauHinh { cot_ma: "Khu".into(), cot_ten: String::new(), form: vec![], ..cau_hinh() }, GOC).await.unwrap().kq;
    assert!(k.dat && k.muc.iter().any(|m| m.chi_tiet == "Không in tên"), "{:?}", k.muc);
    let k = mau::kiem_mau(&p, &a, &[], &r.ma, "Mẫu", &CauHinh { cot_ma: "Khu".into(), form: vec![], ..cau_hinh() }, GOC).await.unwrap().kq;
    assert!(k.dat && k.muc.iter().any(|m| m.chi_tiet.contains("2 mã có nhiều tên khác nhau")), "{:?}", k.muc);
    sqlx::query("DELETE FROM qr_mau").execute(&p).await.unwrap();

    let r = luu(&p, &a, "", "Tem thiết bị", &cau_hinh(), "").await;
    assert!(r.ok, "{}", r.message);
    let id = r.ma;
    assert!(!luu(&p, &a, "", "tem THIẾT bị", &cau_hinh(), "").await.ok, "trùng tên");
    let m = mau::cac_mau(&p).await.unwrap().remove(0);
    assert_eq!((m.so_ma, m.ban, m.nguon.as_str(), m.form.len()), (60, 1, "Danh mục", 2));

    // Danh sách mã: lọc theo cột, theo chữ
    let l = |cot: &str, tim: &str| LocMa { mau: id.clone(), tim: tim.into(), cot: [cot.into(), String::new(), String::new()], trang: 1, ..Default::default() };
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
    let q = quet(&p, Some(&a), &ngan, "TB-2", &[]).await.unwrap();
    assert!(q.form.is_empty() && q.loi.contains("chưa có quyền") && q.loi.contains("Báo sửa chữa, Ghi bảo trì"), "{}", q.loi);
    let q = quet(&p, Some(&a), &ngan, "TB-50", &["bao_sua"]).await.unwrap();
    assert!(q.loi.contains("Danh sách thiết bị") && q.form.is_empty());
    assert!(!quet(&p, Some(&a), &ngan, "TB-999", &["bao_sua"]).await.unwrap().loi.is_empty());
    assert!(!quet(&p, Some(&a), "XXXXXX", "TB-2", &["bao_sua"]).await.unwrap().loi.is_empty());
    let ls = lich_su::cac_quet(&p, &LocQr::default()).await.unwrap();
    assert_eq!(ls.dong.iter().map(|d| d.ma.as_str()).collect::<Vec<_>>(), ["TB-50", "TB-2"]);
    // Bộ lọc có điều kiện: mỗi ô chỉ còn giá trị có dữ liệu theo ô kia, ngày đang chọn
    assert_eq!((ls.mau.len(), ls.nguoi.len()), (1, 1));
    let l = lich_su::cac_quet(&p, &LocQr { nguoi: "không ai".into(), ..Default::default() }).await.unwrap();
    assert_eq!((l.mau.len(), l.nguoi.len()), (0, 1));
    let l = lich_su::cac_quet(&p, &LocQr { den: "2020-01-01".into(), ..Default::default() }).await.unwrap();
    assert_eq!((l.mau.len(), l.nguoi.len()), (0, 0));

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
        ..Default::default()
    }
}

async fn luu_form(p: &PgPool, me: &AuthUser, mau: &str, id: &str, ten: &str, c: &CauHinhForm, tu: &str) -> crate::tool::kieu::KetQua {
    let k = form::kiem(p, me, &[], mau, id, ten, c).await.unwrap();
    form::luu(p, me, id, ten, k, tu, id.is_empty().then_some(true)).await.unwrap()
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
    // Lần mở đầu không chờ đọc nguồn; trang hỏi riêng, mở lại thì có sẵn
    assert_eq!((m.o[0].cho, m.o[0].gia_tri.as_str(), m.o[1].cho), (true, "", false));
    assert!(form_gui::du_lieu(&p, None, &ngan, "TB-2", &f2).await.unwrap().is_empty(), "form nội bộ: người ngoài không lấy được dữ liệu");
    let ds = form_gui::du_lieu(&p, None, &ngan, "TB-2", &f).await.unwrap();
    assert_eq!(ds.iter().map(|o| (o.o.ma.as_str(), o.gia_tri.as_str(), o.o.cot.as_str())).collect::<Vec<_>>(), [(m.o[0].o.ma.as_str(), "Bếp", "")]);
    let m = form_gui::mo(&p, None, &ngan, "TB-2", &f).await.unwrap();
    assert!(!m.o[0].cho);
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

#[tokio::test]
async fn tat_ma_roi_bat_lai() {
    let Some((p, a)) = dung().await else { return };
    let id = luu(&p, &a, "", "Mẫu", &cau_hinh(), "").await.ma;
    let f = luu_form(&p, &a, &id, "", "Kiểm máy", &cau_hinh_form(), "").await.ma;
    let gan = CauHinh { form_tt: vec![FormGan { id: f.clone(), ten: String::new(), dang_nhap: Some(false) }], ..cau_hinh() };
    assert!(luu(&p, &a, &id, "Mẫu", &gan, "").await.ok);
    let ngan: String = sqlx::query_scalar("SELECT ma_ngan FROM qr_mau").fetch_one(&p).await.unwrap();
    let ma = |m: &[&str]| m.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    let dat = |m: Vec<String>, tat: bool| { let (p, a, id) = (p.clone(), a.clone(), id.clone()); async move { super::bat_tat::dat(&p, &a, &id, &m, tat).await.unwrap() } };

    assert!(!dat(ma(&["LẠ"]), true).await.ok, "mã không có trong mẫu");
    assert_eq!(dat(ma(&["TB-1", "TB-2", "LẠ"]), true).await.message, "Đã tắt 2 mã.");
    assert!(!dat(ma(&["TB-1"]), true).await.ok, "đang tắt sẵn");
    // Cả hai đường đều chặn: trang chọn việc và mở thẳng form; mã khác vẫn dùng
    for me in [None, Some(&a)] {
        let q = quet(&p, me, &ngan, "TB-2", &["bao_sua"]).await.unwrap();
        assert!(q.tat && q.form.is_empty() && q.tu_tao.is_empty());
        assert_eq!(form_gui::mo(&p, me, &ngan, "TB-2", &f).await.unwrap().loi, super::bat_tat::CAU_TAT);
    }
    assert!(quet(&p, None, &ngan, "TB-3", &[]).await.unwrap().loi.is_empty());
    // Đọc lại nguồn, sửa mẫu: vẫn tắt
    assert!(mau::doc_lai(&p, &a, &[], &id, GOC).await.unwrap().ok);
    let loc = |tt: &str| LocMa { mau: id.clone(), tt: tt.into(), trang: 1, ..Default::default() };
    let t = mau::trang_ma(&p, &loc("tat")).await.unwrap().unwrap();
    assert_eq!((t.tong, t.mau.so_tat, t.dong[0].tat.starts_with("quan · ")), (2, 2, true));
    assert_eq!(mau::het_ma(&p, &loc("dung")).await.unwrap().len(), 58);
    assert!(super::thiet_bi::cua(&p, "TB-1", GOC).await.unwrap().unwrap().tat);
    assert_eq!(dat(ma(&["TB-1", "TB-2"]), false).await.message, "Đã bật lại 2 mã.");
    assert!(form_gui::mo(&p, None, &ngan, "TB-2", &f).await.unwrap().loi.is_empty());

    // Cả mẫu
    assert!(dat(vec![], true).await.ok && !dat(vec![], true).await.ok);
    assert!(quet(&p, None, &ngan, "TB-3", &[]).await.unwrap().tat);
    let lan = Uuid::from_u128(1).to_string();
    let gt = std::collections::BTreeMap::new();
    assert_eq!(form_gui::gui(&p, None, &form_gui::Gui { mau: &ngan, ma: "TB-3", form: &f, lan: &lan, gia_tri: &gt, ip: "unknown" }).await.unwrap().message, super::bat_tat::CAU_TAT);
    assert!(dat(vec![], false).await.ok);
    assert!(quet(&p, None, &ngan, "TB-3", &[]).await.unwrap().loi.is_empty());
    let ls = lich_su::cac_tat(&p, &LocQr::default()).await.unwrap();
    assert_eq!(ls.dong.iter().map(|d| (d.ten.as_str(), d.ma.as_str())).collect::<Vec<_>>(), [("Bật lại", "Cả mẫu"), ("Tắt", "Cả mẫu"), ("Bật lại", "TB-1, TB-2"), ("Tắt", "TB-1, TB-2")]);
}

#[tokio::test]
async fn file_thanh_bang_roi_thanh_ma() {
    let Some((p, a)) = dung().await else { return };
    let r = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    let n = crate::server::chuyen_doi::nguon::tu_luoi("Kho", serde_json::json!({}), vec![r(&["Tên", "Chỗ"]), r(&["Bơm", "A"]), r(&["Bơm", "B"])]).unwrap();
    let k = super::tep::tao_bang(&p, &a, &n, true).await.unwrap();
    assert!(k.ok, "{}", k.message);
    let ch = CauHinh { nguon: NguonQr { loai: Loai::Db, bang: k.ma, ..Default::default() }, cot_ma: "Mã app cấp".into(), cot_ten: "Tên".into(), form: vec![], ..cau_hinh() };
    let id = luu(&p, &a, "", "Kho", &ch, "").await;
    assert!(id.ok, "{}", id.message);
    let t = mau::trang_ma(&p, &LocMa { mau: id.ma, ..Default::default() }).await.unwrap().unwrap();
    assert_eq!(t.dong.iter().map(|d| (d.ma.as_str(), d.ten.as_str())).collect::<Vec<_>>(), [("M00001", "Bơm"), ("M00002", "Bơm")]);
    // Đưa lại cùng file: bảng thứ hai, bảng cũ và tem đã in không đổi
    assert!(super::tep::tao_bang(&p, &a, &n, false).await.unwrap().message.contains("Kho (2)"));
}

#[tokio::test]
async fn form_ghi_ra_bang_co_san() {
    let Some((p, a)) = dung().await else { return };
    let mau_id = luu(&p, &a, "", "Mẫu", &cau_hinh(), "").await.ma;
    let ngan: String = sqlx::query_scalar("SELECT ma_ngan FROM qr_mau").fetch_one(&p).await.unwrap();
    let bang = Uuid::from_u128(2);
    sqlx::query("INSERT INTO cd_bang (id, ten, cot, cho_ghi) VALUES ($1, 'Sổ đo', '[{\"ten\":\"Lúc\",\"la_so\":false},{\"ten\":\"Mã máy\",\"la_so\":false},{\"ten\":\"Độ C\",\"la_so\":true},{\"ten\":\"Để trống\",\"la_so\":false}]', false)").bind(bang).execute(&p).await.unwrap();
    let mut ch = cau_hinh_form();
    ch.luu = Luu { noi: Noi::Bang, nguon: NguonQr { bang: format!("bang:{bang}"), ..Default::default() }, ..Default::default() };
    let g = |v: &[(&str, Option<&str>)]| v.iter().map(|(k, c)| (k.to_string(), c.map(String::from))).collect::<Vec<_>>();
    assert!(luu_form(&p, &a, &mau_id, "", "Đo", &ch, "").await.message.contains("chưa cho phép ghi"));
    sqlx::query("UPDATE cd_bang SET cho_ghi = true WHERE id = $1").bind(bang).execute(&p).await.unwrap();
    assert!(luu_form(&p, &a, &mau_id, "", "Đo", &ch, "").await.message.contains("Chưa ghép cột"));
    ch.luu.ghep.extend(g(&[("luc", Some("Lúc")), ("nguoi", None), ("ma", Some("Mã máy")), ("ten", None), ("m2", Some("Độ C")), ("m3", None), ("m4", None)]));
    let r = luu_form(&p, &a, &mau_id, "", "Đo", &ch, "").await;
    assert!(r.ok, "{}", r.message);
    let f = r.ma;
    let gan = CauHinh { form_tt: vec![FormGan { id: f.clone(), ten: String::new(), dang_nhap: Some(true) }], ..cau_hinh() };
    assert!(luu(&p, &a, &mau_id, "Mẫu", &gan, "").await.ok);
    let o = form_gui::mo(&p, Some(&a), &ngan, "TB-2", &f).await.unwrap().o[1].o.ma.clone();
    let gui = |i: u128, v: &'static str| {
        let (p, a, ngan, f, gt) = (p.clone(), a.clone(), ngan.clone(), f.clone(), std::collections::BTreeMap::from([(o.clone(), v.to_string())]));
        async move { form_gui::gui(&p, Some(&a), &form_gui::Gui { mau: &ngan, ma: "TB-2", form: &f, lan: &Uuid::from_u128(i).to_string(), gia_tri: &gt, ip: "unknown" }).await.unwrap() }
    };
    let so = || async { sqlx::query_scalar::<_, i64>("SELECT count(*) FROM cd_bang_dong WHERE bang_id = $1").bind(bang).fetch_one(&p).await.unwrap() };
    let dong = || async { form::cac_form(&p, &mau_id).await.unwrap().remove(0) };
    assert!(gui(11, "4.5").await.cho_ghi);
    assert_eq!(dong().await.cho, 1);
    super::form_ghi::tick(&p).await;
    assert_eq!((so().await, dong().await.cho), (1, 0));
    let r: Vec<String> = sqlx::query_scalar("SELECT jsonb_array_elements_text(o) FROM cd_bang_dong WHERE bang_id = $1").bind(bang).fetch_all(&p).await.unwrap();
    assert_eq!((r.len(), r[0].len(), &r[1..]), (4, 19, &["TB-2".to_string(), "4,5".to_string(), String::new()][..]));

    // Admin tắt quyền ghi: form vẫn nhận, dòng giữ lại, có lỗi và mã tra cứu; chưa tới giờ thì không thử lại
    sqlx::query("UPDATE cd_bang SET cho_ghi = false WHERE id = $1").bind(bang).execute(&p).await.unwrap();
    assert!(gui(12, "5").await.ok);
    super::form_ghi::tick(&p).await;
    let d = dong().await;
    assert!(d.cho == 1 && d.loi.contains("Cho phép ghi") && d.ma_loi.starts_with("QR-"), "{d:?}");
    assert_eq!(mau::cac_mau(&p).await.unwrap()[0].form_loi, 1);
    let con = super::form_ghi::secs_until_next(&p).await.unwrap();
    assert!((50.0..=60.0).contains(&con), "{con}");
    super::form_ghi::tick(&p).await;
    assert_eq!(dong().await.ma_loi, d.ma_loi);
    sqlx::query("UPDATE cd_bang SET cho_ghi = true WHERE id = $1").bind(bang).execute(&p).await.unwrap();
    assert_eq!(super::form_ghi::thu_lai(&p, &f).await.unwrap().message, "Đã ghi 1 dòng.");
    let d = dong().await;
    assert_eq!((so().await, d.cho, d.loi.as_str()), (2, 0, ""));

    // Đổi về Trong app: dòng đang chờ không ghi ra nữa, bản trong app còn đủ
    gui(13, "6").await;
    let mut nay = form::mot(&p, &f, None).await.unwrap().unwrap().cau_hinh;
    nay.luu = Luu::default();
    assert!(luu_form(&p, &a, &mau_id, &f, "Đo", &nay, "").await.ok);
    super::form_ghi::tick(&p).await;
    let d = dong().await;
    assert_eq!((so().await, d.cho, d.so_gui, d.noi.as_str()), (2, 0, 3, ""));
}

/// Danh sách thiết bị nằm ở database khác, database chính không còn bảng `equipment`: vẫn kiểm tra và tạo được mẫu.
#[tokio::test]
async fn thiet_bi_o_database_khac() {
    use crate::server::databases::{lookup::THIET_BI, routing};
    let Ok(dich) = std::env::var("TEST_TARGET_DATABASE_URL") else { return };
    let Some((p, a)) = dung().await else { return };
    let k = PgPoolOptions::new().max_connections(2).connect(&dich).await.unwrap();
    sqlx::raw_sql("DROP SCHEMA public CASCADE; CREATE SCHEMA public;").execute(&k).await.unwrap();
    crate::server::db::run_migrations(&k).await.unwrap();
    sqlx::raw_sql("INSERT INTO equipment_groups (name) VALUES ('Nhóm thử'); INSERT INTO equipment (code, name, group_id, frequency_label) SELECT 'TB-' || i, 'Thiết bị ' || i, (SELECT id FROM equipment_groups LIMIT 1), '3 tháng' FROM generate_series(1, 5) i").execute(&k).await.unwrap();
    sqlx::raw_sql("DROP TABLE equipment CASCADE").execute(&p).await.unwrap();
    sqlx::query("WITH d AS (INSERT INTO data_databases (name, url, host, db_name, provider) VALUES ('Đích', $1, 'x', 'x', 'x') RETURNING id) INSERT INTO data_group_locations (code, database_id) SELECT $2, id FROM d").bind(&dich).bind(THIET_BI).execute(&p).await.unwrap();
    routing::load(&p).await.unwrap();
    let k = mau::kiem_mau(&p, &a, &[], "", "Mẫu", &cau_hinh(), GOC).await.map(|k| k.kq);
    routing::set(THIET_BI, None);
    let k = k.unwrap();
    assert!(k.dat && k.muc.iter().any(|m| m.chi_tiet.starts_with("5 trên 60 mã")), "{:?}", k.muc);
}

/// Người dùng 28/12: Admin quét mã thấy "chưa có quyền dùng form", thật ra form tạo xong chưa được gắn vào mẫu.
#[tokio::test]
async fn form_tao_xong_quet_la_dung_duoc() {
    let Some((p, a)) = dung().await else { return };
    let mau_id = luu(&p, &a, "", "Mẫu", &CauHinh { form: vec![], ..cau_hinh() }, "").await.ma;
    let ngan: String = sqlx::query_scalar("SELECT ma_ngan FROM qr_mau").fetch_one(&p).await.unwrap();
    let q = quet(&p, Some(&a), &ngan, "TB-2", &["bao_sua"]).await.unwrap();
    assert!(q.loi.contains("chưa có form nào") && !q.loi.contains("quyền"), "{}", q.loi);

    // Người tạo phải tự chọn đăng nhập (chốt 17/12, 24/12); chưa chọn thì không lưu
    let luu_dn = |ten: &'static str, dn| { let (p, a, mau_id) = (p.clone(), a.clone(), mau_id.clone()); async move {
        let k = form::kiem(&p, &a, &[], &mau_id, "", ten, &cau_hinh_form()).await.unwrap();
        form::luu(&p, &a, "", ten, k, "", dn).await.unwrap()
    } };
    let r = luu_dn("Báo hỏng", None).await;
    assert!(!r.ok && r.message.contains("Chưa chọn đăng nhập"), "{}", r.message);
    assert_eq!(sqlx::query_scalar::<_, i64>("SELECT count(*) FROM qr_form").fetch_one(&p).await.unwrap(), 0);

    // Lưu form là gắn luôn. Bắt buộc đăng nhập thì tài khoản nào cũng mở được
    let f = luu_form(&p, &a, &mau_id, "", "Kiểm máy", &cau_hinh_form(), "").await.ma;
    let b = AuthUser { role: Role::Viewer, ..a.clone() };
    for ai in [&a, &b] {
        let q = quet(&p, Some(ai), &ngan, "TB-2", &[]).await.unwrap();
        assert_eq!((q.loi.as_str(), q.tu_tao.len()), ("", 1));
        assert_eq!(form_gui::mo(&p, Some(ai), &ngan, "TB-2", &f).await.unwrap().loi, "");
    }
    assert!(form_gui::mo(&p, None, &ngan, "TB-2", &f).await.unwrap().can_dang_nhap);
    assert!(quet(&p, None, &ngan, "TB-2", &[]).await.unwrap().tu_tao.is_empty());
    assert!(mau::doc_lai(&p, &a, &[], &mau_id, GOC).await.unwrap().ok, "vẫn đọc lại nguồn được");
    // Sửa form không gắn thêm lần nữa
    assert!(luu_form(&p, &a, &mau_id, &f, "Kiểm máy", &cau_hinh_form(), "").await.ok);
    assert_eq!(quet(&p, Some(&a), &ngan, "TB-2", &[]).await.unwrap().tu_tao.len(), 1);

    // Form tạo trước bản này, chưa gắn lần nào: migration gắn. Chạy lại không gắn đôi
    const SUA: &str = include_str!("../../../migrations/0089_gan_form_qr.sql");
    sqlx::raw_sql("DELETE FROM qr_ban WHERE ban > 1; UPDATE qr_mau SET ban = 1, cau_hinh = cau_hinh - 'form_tt'").execute(&p).await.unwrap();
    assert!(!quet(&p, Some(&a), &ngan, "TB-2", &[]).await.unwrap().loi.is_empty());
    for _ in 0..2 {
        sqlx::raw_sql(SUA).execute(&p).await.unwrap();
        assert_eq!(quet(&p, Some(&a), &ngan, "TB-2", &[]).await.unwrap().tu_tao.len(), 1);
    }
    assert_eq!(sqlx::query_scalar::<_, i64>("SELECT count(*) FROM qr_ban").fetch_one(&p).await.unwrap(), 2);

    // Đã bỏ tick thì để yên
    assert!(luu(&p, &a, &mau_id, "Mẫu", &CauHinh { form: vec![], ..cau_hinh() }, "").await.ok);
    sqlx::raw_sql(SUA).execute(&p).await.unwrap();
    assert!(quet(&p, Some(&a), &ngan, "TB-2", &[]).await.unwrap().tu_tao.is_empty());

    assert!(luu_dn("Báo hỏng", Some(false)).await.ok);
    assert_eq!(quet(&p, None, &ngan, "TB-2", &[]).await.unwrap().tu_tao.len(), 1);
}

/// Người dùng 29/12/2026: "Đã có database. Sao lại hỏi google sheet". Máy thử không có khóa Google: đọc được là đọc từ database.
#[tokio::test]
async fn nguon_google_sheet_doc_trong_database() {
    use crate::server::ban_sao::{self, BanSao};
    let Some((p, a)) = dung().await else { return };
    let r = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    let sheet = "q12345678901234567890123456789012345678901";
    let ban = |khu: &str| BanSao { ten_file: "Kho".into(), ten_tab: "Máy".into(), luoi: vec![r(&["ID", "Tên", "Khu"]), r(&["TB-1", "Quạt", khu])], ..Default::default() };
    ban_sao::luu(&p, sheet, "Máy", &Ok(ban("Bếp"))).await.unwrap();
    let nguon = NguonQr { loai: Loai::Sheet, link: format!("https://docs.google.com/spreadsheets/d/{sheet}/edit"), tab: "Máy".into(), ..Default::default() };
    let ch = CauHinh { nguon, cot_ma: "ID".into(), cot_ten: "Tên".into(), form: vec![], ..cau_hinh() };
    let id = luu(&p, &a, "", "Sheet", &ch, "").await;
    assert!(id.ok, "{}", id.message);
    let ngan: String = sqlx::query_scalar("SELECT ma_ngan FROM qr_mau").fetch_one(&p).await.unwrap();
    let hien = CauHinhForm { o: vec![O { ten: "Khu".into(), loai: LoaiO::Hien, cot: "Khu".into(), ..Default::default() }, O { ten: "Ghi chú".into(), loai: LoaiO::Chu, ..Default::default() }], ..Default::default() };
    let f = luu_form(&p, &a, &id.ma, "", "Xem", &hien, "").await;
    assert!(f.ok, "{}", f.message);
    let khu = || async { form_gui::du_lieu(&p, Some(&a), &ngan, "TB-1", &f.ma).await.unwrap()[0].gia_tri.clone() };
    assert_eq!(khu().await, "Bếp");

    // Không mở được Sheet: giữ bản cũ, ghi lý do; Đọc lại nguồn cũng giữ danh sách cũ
    assert!(ban_sao::dong_bo(&p, sheet, "Máy", false).await.is_err());
    let d = ban_sao::ds(&p).await.unwrap().remove(0);
    assert!(!d.loi.is_empty() && !d.luc.is_empty());
    assert_eq!((d.ten.as_str(), d.so_dong, d.dung_o), ("Kho › Máy", 1, vec!["Mã QR: Sheet".to_string()]));
    let k = mau::doc_lai(&p, &a, &[], &id.ma, GOC).await.unwrap();
    assert!(!k.ok && k.message.contains("Giữ danh sách cũ"), "{}", k.message);
    // Có bản mới thì lần quét sau thấy
    ban_sao::luu(&p, sheet, "Máy", &Ok(ban("Kho"))).await.unwrap();
    super::form_doc::quen();
    assert_eq!(khu().await, "Kho");

    // Tab chưa đồng bộ lần nào mà đọc hỏng thì không giữ dòng nào; bản không còn ai dùng thì bỏ sau một ngày
    assert!(ban_sao::dong_bo(&p, sheet, "Khác", false).await.is_err());
    sqlx::query("UPDATE ban_sao_sheet SET dau_luc = now() - interval '2 days'").execute(&p).await.unwrap();
    assert_eq!((ban_sao::ds(&p).await.unwrap().len(), ban_sao::bo_thua(&p).await.unwrap().len()), (1, 0));
    assert!(mau::xoa(&p, &a, &id.ma).await.unwrap().ok);
    sqlx::query("UPDATE qr_form SET da_xoa = true").execute(&p).await.unwrap();
    assert_eq!(ban_sao::bo_thua(&p).await.unwrap(), [sheet]);
    assert!(ban_sao::ds(&p).await.unwrap().is_empty());
}

/// Người dùng 29/12/2026: "Nguồn database có nhiều nguồn. Chọn đúng nguồn cho từng loại".
#[tokio::test]
async fn ban_sao_sheet_o_database_cua_nhom() {
    use crate::server::{ban_sao::{self, BanSao}, databases::routing, du_lieu_chung::NHOM};
    let Ok(dich) = std::env::var("TEST_TARGET_DATABASE_URL") else { return };
    let Some((p, _)) = dung().await else { return };
    let k = PgPoolOptions::new().max_connections(2).connect(&dich).await.unwrap();
    sqlx::raw_sql("DROP SCHEMA public CASCADE; CREATE SCHEMA public;").execute(&k).await.unwrap();
    crate::server::db::run_migrations(&k).await.unwrap();
    crate::server::databases::group_migrations::run_bundled_on(&k, crate::server::du_lieu_chung::NHOM).await.expect("cập nhật nhóm");
    // Database chính không còn bảng này: đọc, ghi nhầm chỗ là lỗi ngay
    sqlx::raw_sql("DROP TABLE ban_sao_sheet").execute(&p).await.unwrap();
    sqlx::query("WITH d AS (INSERT INTO data_databases (name, url, host, db_name, provider) VALUES ('Đích', $1, 'x', 'x', 'x') RETURNING id) INSERT INTO data_group_locations (code, database_id) SELECT $2, id FROM d").bind(&dich).bind(NHOM).execute(&p).await.unwrap();
    routing::load(&p).await.unwrap();
    let id = "s12345678901234567890123456789012345678901";
    let b = BanSao { ten_tab: "Máy".into(), luoi: vec![vec!["ID".into()], vec!["A".into()]], ..Default::default() };
    let kq = async {
        ban_sao::luu(&p, id, "Máy", &Ok(b)).await?;
        ban_sao::dat_chu_ky(&p, id, "Máy", None).await?;
        let doc = ban_sao::lay(&p, id, "Máy", false).await?.map(|b| b.luoi.len());
        let ds = ban_sao::ds(&p).await.map_err(|e| e.to_string())?;
        Ok::<_, String>((doc, ds.len(), ds[0].chu_ky, ban_sao::bo_thua(&p).await?.len()))
    }
    .await;
    routing::set(NHOM, None);
    assert_eq!(kq.unwrap(), (Some(2), 1, None, 0));
}

/// Người dùng 29/12/2026: thiết bị có trong danh sách, kỹ thuật quét thì mở "Sửa chữa thiết bị"; bộ phận khác mới mở "Báo sửa chữa".
#[tokio::test]
async fn ky_thuat_quet_mo_sua_chua_thiet_bi() {
    let Some((p, a)) = dung().await else { return };
    let r = luu(&p, &a, "", "Tem", &CauHinh { form: vec!["bao_sua".into()], ..cau_hinh() }, "").await;
    assert!(r.ok, "{}", r.message);
    let ngan: String = sqlx::query_scalar("SELECT ma_ngan FROM qr_mau").fetch_one(&p).await.unwrap();
    let bp = |ten: &'static str, ma: &'static str| {
        let p = p.clone();
        async move { sqlx::query_scalar::<_, Uuid>("INSERT INTO departments (name, code) VALUES ($1, $2) RETURNING id").bind(ten).bind(ma).fetch_one(&p).await.unwrap() }
    };
    let (kt, bep) = (bp("Phòng Kỹ thuật thử", "KTT").await, bp("Bếp thử", "BTT").await);
    let nguoi = |b, role| AuthUser { department_id: b, role, ..a.clone() };
    let mo = |u: AuthUser, duoc: &'static [&'static str]| {
        let (p, ngan) = (p.clone(), ngan.clone());
        async move { quet(&p, Some(&u), &ngan, "TB-2", duoc).await.unwrap() }
    };
    let ca_hai: &[&str] = &["bao_sua", "sua_tb"];
    let sua = vec![("Sửa chữa thiết bị".to_string(), "/maintenance/repairs?them=TB-2".to_string())];
    for lan in ["chưa chọn Bộ phận kỹ thuật: lấy bộ phận có tên kỹ thuật", "đã chọn"] {
        for vai in [Role::Viewer, Role::Editor] {
            assert_eq!(mo(nguoi(Some(kt), vai), ca_hai).await.form, sua, "{lan}");
            let f = mo(nguoi(Some(bep), vai), ca_hai).await.form;
            assert!(f.len() == 1 && f[0].0 == "Báo sửa chữa" && f[0].1.starts_with("/sua-chua?bao-hong="), "{lan}: {f:?}");
            assert_eq!(mo(nguoi(None, vai), ca_hai).await.form[0].0, "Báo sửa chữa", "{lan}");
        }
        assert_eq!(mo(nguoi(None, Role::Admin), ca_hai).await.form, sua, "Admin là kỹ thuật, như ở MAINTENANCE REQUIRED");
        sqlx::query("UPDATE facility_repair_settings SET technical_department_id = $1").bind(kt).execute(&p).await.unwrap();
    }
    // Kỹ thuật chỉ có một trong hai quyền: mở form đang có quyền, không để ngõ cụt
    assert_eq!(mo(nguoi(Some(kt), Role::Viewer), &["bao_sua"]).await.form[0].0, "Báo sửa chữa");
    assert_eq!(mo(nguoi(Some(kt), Role::Viewer), &["sua_tb"]).await.form, sua);
    assert!(mo(nguoi(Some(bep), Role::Viewer), &["sua_tb"]).await.form.is_empty());
}
