//! Test với Postgres thật (TEST_DATABASE_URL; database thử, bị xóa sạch). Chạy `--test-threads=1`. Dữ liệu giả, không gọi Google.

use sqlx::postgres::PgPoolOptions;
use sqlx::types::Uuid;
use sqlx::PgPool;

use super::ghi::{ghi_phieu, doi_phieu, luu_cach, luu_kho, luu_vat_tu, xoa_vat_tu, Loi};
use super::{anh, doc, nhap_sheet, NHOM};
use crate::components::ui::day::Day;
use crate::components::ui::period::PeriodQuery;
use crate::server::databases::group_migrations::run_bundled_on;
use crate::vat_tu::api::*;

async fn dung() -> Option<(PgPool, Uuid)> {
    let Ok(url) = std::env::var("TEST_DATABASE_URL") else {
        eprintln!("Bỏ qua: chưa đặt TEST_DATABASE_URL");
        return None;
    };
    let p = PgPoolOptions::new().max_connections(6).connect(&url).await.expect("kết nối database thử");
    sqlx::raw_sql("DROP SCHEMA public CASCADE; CREATE SCHEMA public;").execute(&p).await.unwrap();
    crate::server::db::run_migrations(&p).await.expect("chạy migration");
    run_bundled_on(&p, NHOM).await.expect("cập nhật nhóm");
    Some((p, Uuid::from_u128(7)))
}

fn cau<T: std::fmt::Debug>(r: Result<T, Loi>) -> String {
    match r {
        Err(Loi::Bao(s) | Loi::Chot(_, s)) => s,
        Err(Loi::Db(e)) => panic!("lỗi database: {e}"),
        Ok(v) => panic!("phải bị từ chối: {v:?}"),
    }
}

impl std::fmt::Debug for Loi {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Loi::Bao(s) | Loi::Chot(_, s) => f.write_str(s),
            Loi::Db(e) => write!(f, "{e}"),
        }
    }
}

async fn kho(p: &PgPool, ten: &str) -> String {
    luu_kho(p, "", ten).await.unwrap();
    sqlx::query_scalar::<_, Uuid>("SELECT id FROM vat_tu_kho WHERE ten = $1").bind(ten).fetch_one(p).await.unwrap().to_string()
}

async fn them(p: &PgPool, ten: &str, min: &str, co: &str, kho: &str) -> String {
    let v = LuuVatTu { ten: ten.into(), loai: "VT".into(), dvt: "Cái".into(), toi_thieu: min.into(), so_dang_co: co.into(), kho: kho.into(), ..Default::default() };
    luu_vat_tu(p, Uuid::from_u128(7), "Thử", &v).await.unwrap().1.to_string()
}

fn ph(viec: &str, vat_tu: &str, so: &str, kho: &str, den: &str) -> LuuPhieu {
    LuuPhieu { viec: viec.into(), vat_tu: vat_tu.into(), so_luong: so.into(), kho: kho.into(), kho_den: den.into(), ..Default::default() }
}

async fn con(p: &PgPool, id: &str) -> (Option<f64>, Vec<(String, f64)>) {
    let v = doc::tat_ca(p, Some(id.parse().unwrap())).await.unwrap().pop().unwrap();
    (v.con, v.kho.into_iter().map(|k| (k.kho, k.con)).collect())
}

#[tokio::test]
async fn so_con_theo_kiem_ke_nhap_xuat_chuyen() {
    let Some((p, me)) = dung().await else { return };
    let (a, b) = (kho(&p, "Kho A").await, kho(&p, "Kho B").await);
    assert_eq!(cau(luu_kho(&p, "", "kho a").await), "Kho kho a đã có.");
    let ghi = |x: LuuPhieu| { let p = p.clone(); async move { ghi_phieu(&p, me, "Thử", &x).await } };

    // Chưa kiểm kê: xuất nhập vẫn ghi được, số còn không phải 0 mà là chưa biết
    let v = them(&p, "Ổ cắm", "5", "", "").await;
    assert_eq!(con(&p, &v).await.0, None);
    ghi(ph("XUAT", &v, "2", &a, "")).await.unwrap();
    assert_eq!(con(&p, &v).await.0, None);
    // Kiểm kê: số cũ không tính nữa; lần đầu không có số theo sổ để so
    assert_eq!(ghi(ph("KIEM", &v, "10", &a, "")).await.unwrap().2, None);
    assert_eq!(con(&p, &v).await, (Some(10.0), vec![("Kho A".into(), 10.0)]));
    ghi(ph("NHAP", &v, "2,5", &a, "")).await.unwrap();
    ghi(ph("CHUYEN", &v, "4", &a, &b)).await.unwrap();
    ghi(ph("XUAT", &v, "1", &b, "")).await.unwrap();
    assert_eq!(con(&p, &v).await, (Some(11.5), vec![("Kho A".into(), 8.5), ("Kho B".into(), 3.0)]));
    // Quá số còn của kho
    assert!(cau(ghi(ph("XUAT", &v, "3,5", &b, "")).await).starts_with("Kho B chỉ còn 3 Cái theo sổ."));
    assert!(cau(ghi(ph("CHUYEN", &v, "9", &a, &b)).await).starts_with("Kho A chỉ còn 8,5"));
    assert_eq!(cau(ghi(ph("CHUYEN", &v, "1", &a, &a)).await), "Kho chuyển đến phải khác kho lấy ra.");
    assert_eq!(cau(ghi(ph("XUAT", &v, "0", &a, "")).await), "Số lượng phải lớn hơn 0.");
    assert_eq!(cau(ghi(ph("XUAT", &v, "1", "", "")).await), "Chọn kho.");
    // Đếm lại kho B: chỉ kho B đổi, có số theo sổ để tính lệch
    assert_eq!(ghi(ph("KIEM", &v, "0", &b, "")).await.unwrap().2, Some(3.0));
    assert_eq!(con(&p, &v).await.0, Some(8.5));

    // Hai người cùng xuất: chỉ một người được
    let (x, y) = tokio::join!(ghi(ph("XUAT", &v, "5", &a, "")), ghi(ph("XUAT", &v, "5", &a, "")));
    assert_eq!([x.is_ok(), y.is_ok()].iter().filter(|x| **x).count(), 1);
    assert_eq!(con(&p, &v).await.0, Some(3.5));

    // Tổng quan
    let het = them(&p, "Đèn", "", "0", &a).await;
    let t = doc::tong_quan_cua(&p, PeriodQuery::from_raw(None, None).resolve(Day::from(crate::server::auto_plan::today_vn()))).await.unwrap();
    assert_eq!((t.so_vat_tu, t.het, t.sap_het, t.chua_kiem, t.so_xuat), (2, 1, 1, 0, 3));
    assert_eq!(t.can_mua.iter().map(|v| v.id.clone()).collect::<Vec<_>>(), [het, v.clone()]);
    assert_eq!(t.dung_nhieu[0].3, 8.0);

    // Danh sách phiếu: mặc định không có kiểm kê; tìm không dấu
    let tat = LocPhieu { trang: 1, ..Default::default() };
    assert_eq!(doc::cac_phieu(&p, &tat, 0, 50).await.unwrap().1, 5);
    assert_eq!(doc::cac_phieu(&p, &LocPhieu { tim: "o cam".into(), viec: "KIEM".into(), ..tat.clone() }, 0, 50).await.unwrap().1, 2);
    assert_eq!(doc::cac_phieu(&p, &LocPhieu { tim: "%".into(), ..tat.clone() }, 0, 50).await.unwrap().1, 0);
    assert_eq!(doc::cac_phieu(&p, &LocPhieu { kho: b.clone(), ..tat }, 0, 50).await.unwrap().1, 2);

    // Kho đã có phiếu thì không xóa được
    assert_eq!(cau(luu_kho(&p, &a, "").await), "Kho này đã có phiếu, không xóa được.");
    let c = kho(&p, "Kho C").await;
    assert_eq!(luu_kho(&p, &c, "").await.unwrap(), "Đã xóa kho Kho C.");
}

#[tokio::test]
async fn them_sua_xoa_va_anh() {
    let Some((p, me)) = dung().await else { return };
    let a = kho(&p, "Kho A").await;
    let v = them(&p, "Một", "", "3", &a).await;
    them(&p, "Hai", "", "", "").await;
    let ds = doc::tat_ca(&p, None).await.unwrap();
    assert_eq!(ds.iter().map(|v| v.ma.as_str()).collect::<Vec<_>>(), ["VT-0002", "VT-0001"], "xếp theo tên");
    let sua = LuuVatTu { id: v.clone(), ban: 1, ma: "vt-0002".into(), ten: "Một".into(), loai: "DC".into(), ..Default::default() };
    assert_eq!(cau(luu_vat_tu(&p, me, "Thử", &sua).await), "Mã vt-0002 đã có trong danh sách.");
    let sua = LuuVatTu { ma: "OC-1".into(), ..sua };
    luu_vat_tu(&p, me, "Thử", &sua).await.unwrap();
    assert!(cau(luu_vat_tu(&p, me, "Thử", &sua).await).starts_with("Có người vừa sửa"));

    let jpg = [0xFF, 0xD8, 0xFF, 1];
    let id: Uuid = v.parse().unwrap();
    anh::dat(&p, id, Some(&jpg)).await.unwrap();
    anh::dat(&p, id, Some(&jpg)).await.unwrap();
    let so = |p: PgPool| async move { sqlx::query_scalar::<_, i64>("SELECT count(*) FROM vat_tu_anh").fetch_one(&p).await.unwrap() };
    assert_eq!(so(p.clone()).await, 1, "đổi ảnh là xóa thật ảnh cũ");
    let f = ghi_phieu(&p, me, "Thử", &ph("XUAT", &v, "1", &a, "")).await.unwrap().1;
    // Gửi lại cùng mã lần gửi không lưu hai lần; tối đa 4 ảnh
    for lan in ["1", "1", "2", "3", "4"] {
        assert!(anh::them_vao_phieu(&p, f, lan, &jpg).await.unwrap());
    }
    assert!(!anh::them_vao_phieu(&p, f, "5", &jpg).await.unwrap());
    assert_eq!(so(p.clone()).await, 5);

    let (_, chu, _) = xoa_vat_tu(&p, &v).await.unwrap();
    assert_eq!(chu, "OC-1 · Một (kèm 2 lần nhập, xuất, kiểm kê và 5 ảnh)");
    assert_eq!(so(p.clone()).await, 0);
    assert_eq!(cau(xoa_vat_tu(&p, &v).await), "Vật tư này đã được xóa.");
}

#[tokio::test]
async fn dua_tu_sheet_vao_khong_ghi_trung() {
    let Some((p, me)) = dung().await else { return };
    let luoi: Vec<Vec<String>> = [
        ["ID HANG", "TÊN THIẾT BỊ", "DVT", "NGÀY KIỂM KÊ", "SL KIỂM KÊ", "VỊ TRÍ KHO", "USER NHẬP"],
        ["T1", "Loa", "Cái", "10/03/2026", "4", "Nora", "a@x.vn"],
        ["T1", "Loa", "Cái", "10/04/2026 09:00:00", "6", "NORA", ""],
        ["T1", "Loa", "Cái", "10/04/2026 09:00:00", "6", "NORA", ""],
        ["T1", "Loa", "Cái", "01/04/2026", "2", "BOH 6", ""],
        ["T2", "Đèn", "Cái", "01/04/2026", "", "BOH 6", ""],
    ]
    .iter()
    .map(|d| d.iter().map(|s| s.to_string()).collect())
    .collect();
    let bang = || nhap_sheet::phan_tich("KK", "DC", &luoi, crate::server::auto_plan::today_vn()).unwrap();
    let xem = nhap_sheet::chay(&p, bang(), &[], false).await.unwrap();
    assert_eq!((xem.them, xem.kiem, xem.bo.len(), xem.da_ghi), (1, 3, 1, false));
    assert_eq!(doc::tat_ca(&p, None).await.unwrap().len(), 0, "xem trước không ghi gì");
    nhap_sheet::chay(&p, bang(), &[], true).await.unwrap();
    let v = doc::tat_ca(&p, None).await.unwrap().pop().unwrap();
    assert_eq!((v.ma.as_str(), v.loai.as_str(), v.con), ("T1", "DC", Some(8.0)));
    assert_eq!(v.kho.iter().map(|k| (k.kho.as_str(), k.con, k.kiem.as_str())).collect::<Vec<_>>(), [("NORA", 6.0, "10/04/2026"), ("BOH 6", 2.0, "01/04/2026")]);
    // Đưa lại: không trùng, không mất phần nhập xuất ghi trong app
    ghi_phieu(&p, me, "Thử", &ph("XUAT", &v.id, "1", &v.kho[0].kho_id, "")).await.unwrap();
    let lai = nhap_sheet::chay(&p, bang(), &[], true).await.unwrap();
    assert_eq!((lai.them, lai.da_co, lai.kiem, lai.luot_da_co), (0, 1, 0, 3));
    assert_eq!(con(&p, &v.id).await.0, Some(7.0));
    // Nguồn cho Tạo mẫu QR
    let t = crate::server::export::data::vat_tu(&p).await.unwrap();
    assert_eq!(t.rows, [["T1", "Loa", "", "Thiết bị, dụng cụ", "", "Cái"].map(String::from).to_vec()]);
}

#[tokio::test]
async fn ba_cach_tinh_ton() {
    let Some((p, me)) = dung().await else { return };
    let a = kho(&p, "Kho A").await;
    let b = kho(&p, "Kho B").await;
    let ghi = |x: LuuPhieu| { let p = p.clone(); async move { ghi_phieu(&p, me, "Thử", &x).await } };
    let v = them(&p, "Ổ cắm", "", "10", &a).await;
    let cach = |id: String| { let p = p.clone(); async move { doc::tat_ca(&p, Some(id.parse().unwrap())).await.unwrap().pop().unwrap().cach_dung } };
    assert_eq!(cach(v.clone()).await, "KIEM");
    // 1. Theo kiểm kê: số đếm là số thật
    ghi(ph("KIEM", &v, "9", &a, "")).await.unwrap();
    assert_eq!(con(&p, &v).await.0, Some(9.0));

    // 2. Theo sổ: lệch thì phải chọn số để chốt
    luu_cach(&p, "VT", "", "SO").await.unwrap();
    ghi(ph("NHAP", &v, "5", &a, "")).await.unwrap();
    ghi(ph("XUAT", &v, "2", &a, "")).await.unwrap();
    let dem = ph("KIEM", &v, "11", &a, "");
    assert_eq!(cau(ghi(dem.clone()).await), "Đếm được 11, sổ ghi 12. Chọn số để chốt.");
    assert_eq!(ghi(LuuPhieu { chot: "SO".into(), ..dem.clone() }).await.unwrap().3, "SO");
    assert_eq!(con(&p, &v).await.0, Some(12.0));
    ghi(ph("XUAT", &v, "1", &a, "")).await.unwrap();
    assert_eq!(con(&p, &v).await.0, Some(11.0), "tính tiếp từ số sổ đã chốt");
    ghi(LuuPhieu { chot: "DEM".into(), so_luong: "8".into(), ..dem.clone() }).await.unwrap();
    assert_eq!(con(&p, &v).await.0, Some(8.0));
    assert_eq!(ghi(LuuPhieu { so_luong: "8".into(), ..dem }).await.unwrap().3, "DEM", "khớp thì không hỏi");

    // 3. Theo số ban đầu: giữ số sổ, báo lệch tới khi đếm lại khớp
    luu_cach(&p, "VT", "", "CHUAN").await.unwrap();
    ghi(ph("KIEM", &v, "6", &a, "")).await.unwrap();
    let lay = |id: String| { let p = p.clone(); async move { doc::tat_ca(&p, Some(id.parse().unwrap())).await.unwrap().pop().unwrap() } };
    let x = lay(v.clone()).await;
    assert_eq!((x.con, x.kho[0].lech), (Some(8.0), -2.0));
    let thieu = doc::loc(vec![x], &Loc { muc: "lech".into(), ..Default::default() });
    assert_eq!(thieu.len(), 1);
    // Lần đếm đầu ở kho khác là số ban đầu của kho đó
    ghi(ph("KIEM", &v, "3", &b, "")).await.unwrap();
    assert_eq!(con(&p, &v).await.0, Some(11.0));
    ghi(ph("KIEM", &v, "8", &a, "")).await.unwrap();
    assert!(!doc::co_lech(&lay(v.clone()).await));

    // Riêng vật tư > nhóm > loại
    let sua = |cach: &str, ban: i32| LuuVatTu { id: v.clone(), ban, ma: "VT-0001".into(), ten: "Ổ cắm".into(), loai: "VT".into(), nhom: "D".into(), cach: cach.into(), ..Default::default() };
    luu_vat_tu(&p, me, "Thử", &sua("", 1)).await.unwrap();
    luu_cach(&p, "VT", "D", "SO").await.unwrap();
    assert_eq!(cach(v.clone()).await, "SO");
    luu_vat_tu(&p, me, "Thử", &sua("KIEM", 2)).await.unwrap();
    assert_eq!(cach(v.clone()).await, "KIEM");
    luu_cach(&p, "VT", "D", "").await.unwrap();
    let ds = doc::cach_tinh_cua(&p).await.unwrap();
    assert_eq!(ds.iter().map(|d| (d.loai.as_str(), d.nhom.as_str(), d.cach.as_str(), d.dung.as_str(), d.de_xuat.as_str())).collect::<Vec<_>>(),
        [("VT", "", "CHUAN", "CHUAN", "SO"), ("VT", "D", "", "CHUAN", "SO"), ("DC", "", "", "CHUAN", "CHUAN")]);
}

#[tokio::test]
async fn bang_kiem_theo_thang() {
    let Some((p, _)) = dung().await else { return };
    let a = kho(&p, "Kho A").await;
    let v = them(&p, "Ổ cắm", "", "", "").await;
    let (vi, ai): (Uuid, Uuid) = (v.parse().unwrap(), a.parse().unwrap());
    for (viec, so, luc) in [("KIEM", 10.0, "2026-09-10"), ("NHAP", 5.0, "2026-10-03"), ("XUAT", 2.0, "2026-10-20"), ("KIEM", 12.0, "2026-12-05")] {
        sqlx::query("INSERT INTO vat_tu_phieu (vat_tu_id, viec, so_luong, kho_id, luc) VALUES ($1, $2, $3::float8::numeric, $4, $5::timestamptz)").bind(vi).bind(viec).bind(so).bind(ai).bind(format!("{luc}T09:00:00+07:00").parse::<chrono::DateTime<chrono::FixedOffset>>().unwrap()).execute(&p).await.unwrap();
    }
    let thang = |m: u32| { let p = p.clone(); async move { doc::bang_kiem(&p, ai, chrono::NaiveDate::from_ymd_opt(2026, m, 1).unwrap()).await.unwrap().1.pop() } };
    assert!(thang(8).await.is_some_and(|d| d.lay_ky == Some((10.0, "10/09/2026".into()))), "chưa đếm thì lấy kỳ kế tiếp");
    let t10 = thang(10).await.unwrap();
    assert_eq!((t10.truoc, t10.nhap, t10.xuat, t10.theo_so, t10.dem), (Some(10.0), 5.0, 2.0, Some(13.0), None));
    assert_eq!(t10.lay_ky, Some((12.0, "05/12/2026".into())));
    assert_eq!(thang(12).await.unwrap().dem, Some(12.0));
    luu_cach(&p, "VT", "", "SO").await.unwrap();
    assert_eq!(thang(11).await.map(|d| (d.truoc, d.theo_so, d.lay_ky)), Some((Some(13.0), Some(13.0), None)));
}

#[tokio::test]
async fn gop_nhieu_tab() {
    let Some((p, _)) = dung().await else { return };
    let tab = |ten: &str, loai: &str, d: &[&[&str]]| {
        let l: Vec<Vec<String>> = d.iter().map(|r| r.iter().map(|c| c.to_string()).collect()).collect();
        nhap_sheet::phan_tich(ten, loai, &l, crate::server::auto_plan::today_vn()).unwrap()
    };
    let bang = || nhap_sheet::gop(vec![
        tab("DM", "VT", &[&["MÃ", "TÊN VẬT TƯ", "ĐVT"], &["T1", "Ổ cắm", ""], &["T2", "Đèn", "Cái"]]),
        tab("KIỂM KÊ", "VT", &[&["MÃ", "TÊN VẬT TƯ", "ĐVT", "SL KIỂM KÊ", "NGÀY KIỂM KÊ", "KHO"], &["T1", "Ổ cắm", "Cái", "10", "05/12/2026", "A"], &["T1", "Ổ cắm", "Cái", "4", "05/12/2026", "B"]]),
        tab("NHẬP", "VT", &[&["MÃ", "NGÀY", "SỐ LƯỢNG", "KHO"], &["T1", "01/12/2026", "50", "A"], &["T1", "05/12/2026", "7", "A"], &["T1", "10/12/2026", "6", "A"]]),
        tab("XUẤT", "VT", &[&["MÃ", "NGÀY", "SỐ LƯỢNG", "KHO", "DÙNG CHO"], &["T1", "11/12/2026", "2", "A", "Sảnh"], &["T1", "11/12/2026", "2", "A", "Sảnh"]]),
    ]);
    let k = nhap_sheet::chay(&p, bang(), &[], true).await.unwrap();
    assert_eq!((k.them, k.kiem, k.nhap, k.xuat, k.bo.len()), (2, 2, 3, 2, 0));
    let v = doc::tat_ca(&p, None).await.unwrap().into_iter().find(|v| v.ma == "T1").unwrap();
    // Kho A: đếm 10 ngày 05/12 (nhập cùng ngày đã nằm trong số đếm) + 6 - 2 - 2; kho B: 4
    assert_eq!((v.dvt.as_str(), v.con), ("Cái", Some(16.0)));
    let k = nhap_sheet::chay(&p, bang(), &[], true).await.unwrap();
    assert_eq!((k.them, k.kiem, k.nhap, k.xuat, k.luot_da_co), (0, 0, 0, 0, 7));
}

#[tokio::test]
async fn sua_lan_nhap_xuat_kiem() {
    let Some((p, me)) = dung().await else { return };
    use crate::server::auth::users::{AuthUser, Role};
    let u = |id: Uuid, role| AuthUser { id, username: "x".into(), full_name: "x".into(), role, must_change_password: false, department_id: None, xem_thu: false };
    let (toi, khac, sep) = (u(me, Role::Viewer), u(Uuid::from_u128(8), Role::Viewer), u(Uuid::from_u128(9), Role::Editor));
    let (a, b) = (kho(&p, "Kho A").await, kho(&p, "Kho B").await);
    let v = them(&p, "Bóng đèn", "", "10", &a).await;
    let nhap = ghi_phieu(&p, me, "Thử", &ph("NHAP", &v, "5", &a, "")).await.unwrap().1.to_string();
    let xuat = ghi_phieu(&p, me, "Thử", &ph("XUAT", &v, "12", &a, "")).await.unwrap().1.to_string();
    assert_eq!(con(&p, &v).await.0, Some(3.0));

    // Sửa tại chỗ, số còn tính lại; sửa làm kho âm thì từ chối
    doi_phieu(&p, &toi, &xuat, &ph("XUAT", &v, "2", &a, "")).await.unwrap();
    assert_eq!(con(&p, &v).await.0, Some(13.0));
    assert!(cau(doi_phieu(&p, &toi, &xuat, &ph("XUAT", &v, "20", &a, "")).await).contains("không đủ"));
    doi_phieu(&p, &toi, &nhap, &ph("NHAP", &v, "5", &b, "")).await.unwrap();
    assert_eq!(con(&p, &v).await.1, [("Kho A".to_string(), 8.0), ("Kho B".to_string(), 5.0)]);

    // Người khác, hoặc quá 24h ngày hôm sau: chỉ Người quản trị sửa được
    assert_eq!(cau(doi_phieu(&p, &khac, &nhap, &ph("NHAP", &v, "6", &b, "")).await), crate::server::han_sua::HET_HAN);
    sqlx::query("UPDATE vat_tu_phieu SET tao_luc = tao_luc - interval '2 days'").execute(&p).await.unwrap();
    assert_eq!(cau(doi_phieu(&p, &toi, &nhap, &ph("NHAP", &v, "6", &b, "")).await), crate::server::han_sua::HET_HAN);
    doi_phieu(&p, &sep, &nhap, &ph("NHAP", &v, "6", &b, "")).await.unwrap();
    assert_eq!(con(&p, &v).await.0, Some(14.0));
}

/// Nguồn đồng bộ: giống hệt Sheet cho lượt của nguồn, không đụng lượt nhập trong app và lượt của nguồn khác.
#[tokio::test]
async fn nguon_dong_bo_theo_lich() {
    use super::dong_bo::chay_bang;
    let Some((p, me)) = dung().await else { return };
    let nay = "2026-12-26".parse().unwrap();
    let bang = |dong: &[[&str; 6]]| {
        let l: Vec<Vec<String>> = std::iter::once(&["MÃ", "TÊN VẬT TƯ", "ĐVT", "NGÀY", "SL NHẬP", "KHO"]).chain(dong).map(|r| r.map(String::from).to_vec()).collect();
        nhap_sheet::phan_tich("NHẬP", "VT", &l, nay).unwrap()
    };
    let dem = || async { sqlx::query_scalar::<_, i64>("SELECT count(*) FROM vat_tu_phieu").fetch_one(&p).await.unwrap() };
    let (a, b) = (Uuid::from_u128(1), Uuid::from_u128(2));
    let d1 = ["V1", "Ổ cắm", "", "01/12/2026", "5", "Kho A"];
    let d2 = ["V2", "Dây điện", "Mét", "02/12/2026", "10", "Kho A"];

    // Đưa vào một lần trước, sau đó đặt làm nguồn: nhận lại, không ra hai lần
    nhap_sheet::chay(&p, bang(&[d1]), &[], true).await.unwrap();
    let xem = chay_bang(&p, a, bang(&[d1, d2]), false, false).await.unwrap();
    assert_eq!((xem.new_rows, dem().await), (2, 1), "một vật tư mới, một lượt mới; xem trước không ghi");
    let k = chay_bang(&p, a, bang(&[d1, d2]), true, false).await.unwrap();
    assert!(k.committed);
    assert_eq!(dem().await, 2);
    assert_eq!(chay_bang(&p, a, bang(&[d1, d2]), true, false).await.unwrap().new_rows, 0);

    // Tab khác có một lượt y hệt là lượt thứ hai, đồng bộ lại nhiều lần vẫn vậy
    for _ in 0..2 {
        chay_bang(&p, b, bang(&[d1]), true, false).await.unwrap();
        chay_bang(&p, a, bang(&[d1, d2]), true, false).await.unwrap();
        assert_eq!(dem().await, 3);
    }

    // Ô trống trong app được điền theo Sheet; ô đã có thì giữ
    let d1b = ["V1", "Ổ cắm", "Cái", "01/12/2026", "5", "Kho A"];
    sqlx::query("UPDATE vat_tu SET dvt = 'Cuộn' WHERE ma = 'V2'").execute(&p).await.unwrap();
    assert_eq!(chay_bang(&p, a, bang(&[d1b, d2]), true, false).await.unwrap().updated_rows, 1);
    let dvt: Vec<String> = sqlx::query_scalar("SELECT dvt FROM vat_tu ORDER BY ma").fetch_all(&p).await.unwrap();
    assert_eq!(dvt, ["Cái", "Cuộn"]);

    // Lượt nhập trong app còn nguyên khi Sheet bớt dòng; vật tư không bị xóa
    let v2: Uuid = sqlx::query_scalar("SELECT id FROM vat_tu WHERE ma = 'V2'").fetch_one(&p).await.unwrap();
    let kho_a: Uuid = sqlx::query_scalar("SELECT id FROM vat_tu_kho").fetch_one(&p).await.unwrap();
    ghi_phieu(&p, me, "Thử", &ph("NHAP", &v2.to_string(), "3", &kho_a.to_string(), "")).await.unwrap();
    let k = chay_bang(&p, a, bang(&[d1b]), true, false).await.unwrap();
    assert_eq!((k.not_in_sheet_total, dem().await), (1, 3));
    assert_eq!(con(&p, &v2.to_string()).await.1, [("KHO A".to_string(), 3.0)]);

    // Vật tư đổi tên trong app: lượt cũ giữ nguyên, lượt mới cùng tên cũ vẫn vào; tên lạ thì không vào, có lý do
    sqlx::query("UPDATE vat_tu SET ten = 'Ổ cắm đôi' WHERE ma = 'V1'").execute(&p).await.unwrap();
    let them = ["V1", "Ổ cắm", "Cái", "03/12/2026", "2", "Kho A"];
    let k = chay_bang(&p, a, bang(&[d1b, them]), true, false).await.unwrap();
    assert_eq!((k.new_rows, k.not_in_sheet_total, k.error_rows), (1, 0, 0));
    let la = ["V1", "Bóng đèn", "Cái", "04/12/2026", "2", "Kho A"];
    let k = chay_bang(&p, a, bang(&[d1b, them, la]), true, false).await.unwrap();
    assert_eq!((k.new_rows, k.not_in_sheet_total), (0, 0));
    assert!(k.issues.iter().any(|i| i.message.contains("hai tên")), "{:?}", k.issues);

    // Mất hơn một nửa của nguồn từ 20 lượt: dừng, chờ xác nhận
    let nhieu: Vec<String> = (1..=30).map(|i| i.to_string()).collect();
    let nhieu: Vec<[&str; 6]> = nhieu.iter().map(|i| ["V9", "Ốc", "Con", "05/12/2026", i.as_str(), "Kho B"]).collect();
    chay_bang(&p, b, bang(&nhieu), true, false).await.unwrap();
    let truoc = dem().await;
    let k = chay_bang(&p, b, bang(&nhieu[..2]), true, false).await.unwrap();
    assert!(!k.ok && !k.confirm_reason.is_empty() && dem().await == truoc);
    assert!(chay_bang(&p, b, bang(&nhieu[..2]), true, true).await.unwrap().committed);
    assert_eq!(dem().await, truoc - 28);
}

/// Chốt 17/12/2026: mỗi ô lọc chỉ hiện giá trị còn dữ liệu theo các ô khác, theo mọi chiều.
#[test]
fn bo_loc_co_dieu_kien() {
    let kho = |id: &str, con: f64| ConKho { kho_id: id.into(), kho: format!("Kho {id}"), con, ..Default::default() };
    let vt = |ma: &str, loai: &str, nhom: &str, kho: Vec<ConKho>| VatTu { ma: ma.into(), ten: ma.into(), loai: loai.into(), nhom: nhom.into(), con: Some(kho.iter().map(|k| k.con).sum()), kho, ..Default::default() };
    let ds = [vt("A1", "VT", "Điện", vec![kho("a", 5.0)]), vt("A2", "VT", "Nước", vec![kho("b", 2.0)]), vt("B1", "DC", "Điện", vec![kho("b", 0.0)]), vt("B2", "DC", "", vec![])];
    let con = |l: Loc| doc::con_loc(&ds, &l);
    let id = |c: &ConLoc| c.kho.iter().map(|k| k.0.clone()).collect::<Vec<_>>();
    let c = con(Loc::default());
    assert_eq!((c.loai.join(","), c.nhom.join(","), id(&c).join(","), c.muc.join(",")), ("DC,VT".into(), "Nước,Điện".into(), "a,b".into(), "du,het".into()));
    let c = con(Loc { nhom: "Nước".into(), ..Default::default() });
    assert_eq!((c.loai.join(","), c.nhom.join(","), id(&c).join(",")), ("VT".into(), "Nước,Điện".into(), "b".into()), "ô đang chọn vẫn đủ giá trị của nó");
    let c = con(Loc { loai: "DC".into(), ..Default::default() });
    assert_eq!((c.nhom.join(","), id(&c).len(), c.muc.join(",")), ("Điện".into(), 0, "het".into()));
    let c = con(Loc { tim: "a1".into(), ..Default::default() });
    assert_eq!((c.loai.join(","), id(&c).join(",")), ("VT".into(), "a".into()));
}

#[tokio::test]
async fn bo_loc_phieu_co_dieu_kien() {
    let Some((p, _)) = dung().await else { return };
    let (a, b) = (kho(&p, "Kho A").await, kho(&p, "Kho B").await);
    kho(&p, "Kho C").await;
    let v: Uuid = them(&p, "Ổ cắm", "", "", "").await.parse().unwrap();
    for (viec, k, den) in [("NHAP", &a, None), ("CHUYEN", &a, Some(&b)), ("KIEM", &b, None)] {
        sqlx::query("INSERT INTO vat_tu_phieu (vat_tu_id, viec, so_luong, kho_id, kho_den, luc) VALUES ($1, $2, 1, $3::uuid, $4::uuid, now())").bind(v).bind(viec).bind(k).bind(den).execute(&p).await.unwrap();
    }
    let con = async |l: LocPhieu| { let mut c = doc::con_loc_phieu(&p, &l).await.unwrap(); c.viec.sort(); (c.viec.join(","), c.kho.into_iter().map(|k| k.1).collect::<Vec<_>>().join(",")) };
    assert_eq!(con(LocPhieu::default()).await, ("CHUYEN,KIEM,NHAP".into(), "Kho A,Kho B".into()));
    assert_eq!(con(LocPhieu { viec: "KIEM".into(), ..Default::default() }).await, ("CHUYEN,KIEM,NHAP".into(), "Kho B".into()));
    assert_eq!(con(LocPhieu { kho: a, ..Default::default() }).await, ("CHUYEN,NHAP".into(), "Kho A,Kho B".into()));
    assert_eq!(con(LocPhieu { tim: "không có".into(), ..Default::default() }).await, (String::new(), String::new()));
}
