//! Test với Postgres thật (TEST_DATABASE_URL; database thử, bị xóa sạch). Chạy `--test-threads=1`. Dữ liệu giả, không gọi Google.

use sqlx::postgres::PgPoolOptions;
use sqlx::types::Uuid;
use sqlx::PgPool;

use super::ghi::{ghi_phieu, luu_kho, luu_vat_tu, xoa_vat_tu, Loi};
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
        Err(Loi::Bao(s)) => s,
        Err(Loi::Db(e)) => panic!("lỗi database: {e}"),
        Ok(v) => panic!("phải bị từ chối: {v:?}"),
    }
}

impl std::fmt::Debug for Loi {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Loi::Bao(s) => f.write_str(s),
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
    let bang = || nhap_sheet::phan_tich(&luoi, crate::server::auto_plan::today_vn()).unwrap();
    let xem = nhap_sheet::chay(&p, bang(), "DC", &[], false).await.unwrap();
    assert_eq!((xem.them, xem.luot, xem.bo.len(), xem.da_ghi), (1, 3, 1, false));
    assert_eq!(doc::tat_ca(&p, None).await.unwrap().len(), 0, "xem trước không ghi gì");
    nhap_sheet::chay(&p, bang(), "DC", &[], true).await.unwrap();
    let v = doc::tat_ca(&p, None).await.unwrap().pop().unwrap();
    assert_eq!((v.ma.as_str(), v.loai.as_str(), v.con), ("T1", "DC", Some(8.0)));
    assert_eq!(v.kho.iter().map(|k| (k.kho.as_str(), k.con, k.kiem.as_str())).collect::<Vec<_>>(), [("NORA", 6.0, "10/04/2026"), ("BOH 6", 2.0, "01/04/2026")]);
    // Đưa lại: không trùng, không mất phần nhập xuất ghi trong app
    ghi_phieu(&p, me, "Thử", &ph("XUAT", &v.id, "1", &v.kho[0].kho_id, "")).await.unwrap();
    let lai = nhap_sheet::chay(&p, bang(), "DC", &[], true).await.unwrap();
    assert_eq!((lai.them, lai.da_co, lai.luot, lai.luot_da_co), (0, 1, 0, 3));
    assert_eq!(con(&p, &v.id).await.0, Some(7.0));
    // Nguồn cho Tạo mẫu QR
    let t = crate::server::export::data::vat_tu(&p).await.unwrap();
    assert_eq!(t.rows, [["T1", "Loa", "", "Thiết bị, dụng cụ", "", "Cái"].map(String::from).to_vec()]);
}
