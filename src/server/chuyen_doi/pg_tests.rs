//! Test với Postgres thật (TEST_DATABASE_URL; database thử, bị xóa sạch). Dữ liệu giả; không gọi Google.

use serde_json::json;
use sqlx::postgres::PgPoolOptions;
use sqlx::types::Uuid;
use sqlx::PgPool;

use super::{chay, lich_su, nguon, phien};
use super::tinh::Nguon;
use crate::server::auth::users::{AuthUser, Role};
use crate::tool::kieu::*;

async fn dung() -> Option<(PgPool, AuthUser, AuthUser)> {
    let Ok(url) = std::env::var("TEST_DATABASE_URL") else {
        eprintln!("Bỏ qua: chưa đặt TEST_DATABASE_URL");
        return None;
    };
    let p = PgPoolOptions::new().max_connections(4).connect(&url).await.expect("kết nối database thử");
    sqlx::raw_sql("DROP SCHEMA public CASCADE; CREATE SCHEMA public;").execute(&p).await.unwrap();
    crate::server::db::run_migrations(&p).await.expect("chạy migration");
    crate::server::databases::group_migrations::run_bundled_on(&p, crate::server::du_lieu_chung::NHOM).await.expect("cập nhật nhóm");
    let a = nguoi(&p, "quan", "ADMIN").await;
    let b = nguoi(&p, "sua", "EDITOR").await;
    Some((p, a, b))
}

async fn nguoi(p: &PgPool, ten: &str, vai: &str) -> AuthUser {
    let id: Uuid = sqlx::query_scalar("INSERT INTO users (username, full_name, password_hash, role) VALUES ($1, $1, 'x', $2) RETURNING id").bind(ten).bind(vai).fetch_one(p).await.unwrap();
    AuthUser { id, username: ten.into(), full_name: ten.into(), role: Role::parse(vai).unwrap(), must_change_password: false, department_id: None, xem_thu: false }
}

fn bang(loai: Loai, ten: &str, r: &[[&str; 3]]) -> Nguon {
    let luoi = r.iter().map(|x| x.iter().map(|s| s.to_string()).collect()).collect();
    Nguon { id: nguon::ma_moi(), loai, ten: ten.into(), dia_chi: json!({ "file": "x.xlsx" }), tieu_de: 0, luoi, ..Default::default() }
}

const CHINH: [[&str; 3]; 5] = [["TÊN THIẾT BỊ", "QUY CÁCH", "SL"], ["Quạt hút mái", "380V", "2"], ["Máy bơm nước", "KT-15", "4"], ["Tủ điện tổng", "", "1"], ["Đèn pha sân khấu", "LED 200W", "8"]];
const PHU: [[&str; 3]; 5] = [["Hạng mục", "Quy cách", "Số lượng"], ["Quạt hút mái", "380V", "3"], ["Máy bơm nước", "KT-15", "4"], ["Tủ điện tổng", "400A", "1"], ["Loa kéo di động", "JBL", "6"]];

fn cap(cach: Cach) -> Vec<Cap> {
    (0..3).map(|i| Cap { chinh: i, phu: i, nhan_dang: i < 2, cach }).collect()
}

/// Tạo bảng tự sinh từ CHINH, trả mã bảng.
async fn tao_bang(p: &PgPool, me: &AuthUser, ten: &str) -> String {
    let ph = phien::dang_lam(p, me.id, true).await.unwrap();
    let n = bang(Loai::Excel, "nguồn gốc", &CHINH);
    let id = n.id.to_string();
    assert!(phien::them_nguon(p, me.id, &ph.id, n).await.unwrap().ok);
    let lam = |l| phien::lam(p, me.id, &ph.id, l);
    assert!(lam(Lenh::Chinh(id)).await.unwrap().ok);
    assert!(lam(Lenh::Dich(Dich::BangMoi)).await.unwrap().ok);
    let k = phien::ke(p, me.id, &ph.id, true, 1).await.unwrap().unwrap();
    assert!(!k.chan.is_empty(), "chưa đặt tên bảng");
    assert_eq!(k.cot_moi.iter().map(|c| (c.ten.as_str(), c.la_so)).collect::<Vec<_>>(), [("TÊN THIẾT BỊ", false), ("QUY CÁCH", false), ("SL", true)]);
    assert!(lam(Lenh::BangMoi(ten.into(), k.cot_moi)).await.unwrap().ok);
    let k = phien::ke(p, me.id, &ph.id, true, 1).await.unwrap().unwrap();
    assert_eq!(k.chan, "");
    let r = chay::chay(p, me, &ph.id, k.phien_ban, true).await.unwrap();
    assert!(r.ok, "{}", r.message);
    let b = nguon::cac_bang(p, &[]).await.unwrap().into_iter().find(|b| b.ten == ten).unwrap();
    assert_eq!((b.so_dong, b.tu_tao, b.cho_ghi), (4, true, me.role.is_admin()));
    b.ma
}

async fn noi_dung(p: &PgPool, ma: &str) -> Vec<Vec<String>> {
    let me = AuthUser { id: Uuid::nil(), username: String::new(), full_name: String::new(), role: Role::Admin, must_change_password: false, department_id: None, xem_thu: false };
    nguon::doc_db(p, ma, &me, &[]).await.unwrap().luoi
}

/// Phiên có bảng cần điền kết quả là bảng `ma`, bảng dữ liệu là file PHU, đã khớp cột và tích thêm dòng mới.
async fn chuan_bi(p: &PgPool, me: &AuthUser, ma: &str) -> (String, String) {
    let ph = phien::dang_lam(p, me.id, true).await.unwrap().id;
    let c = nguon::doc_db(p, ma, me, &[]).await.unwrap();
    let (ci, f) = (c.id.to_string(), bang(Loai::Excel, "kiểm kê", &PHU));
    let fi = f.id.to_string();
    for n in [c, f] {
        assert!(phien::them_nguon(p, me.id, &ph, n).await.unwrap().ok);
    }
    for l in [Lenh::Chinh(ci), Lenh::Cap(fi.clone(), cap(Cach::LayPhu)), Lenh::QuyetHet(fi.clone(), String::new()), Lenh::Them(fi.clone(), None, true)] {
        let r = phien::lam(p, me.id, &ph, l).await.unwrap();
        assert!(r.ok, "{}", r.message);
    }
    (ph, fi)
}

#[tokio::test]
async fn dien_vao_bang_roi_tra_lai() {
    let Some((p, a, b)) = dung().await else { return };
    let ma = tao_bang(&p, &a, "Danh mục").await;
    let goc = noi_dung(&p, &ma).await;

    let (ph, _) = chuan_bi(&p, &a, &ma).await;
    // Người khác không mở, không sửa, không chạy được bản nháp này
    assert!(phien::ke(&p, b.id, &ph, true, 1).await.unwrap().is_none());
    assert!(!phien::lam(&p, b.id, &ph, Lenh::Dich(Dich::File)).await.unwrap().ok);
    assert!(!chay::chay(&p, &b, &ph, 0, true).await.unwrap().ok);

    let k = phien::ke(&p, a.id, &ph, true, 1).await.unwrap().unwrap();
    assert_eq!((k.chan.as_str(), k.them, k.sua_chinh), ("", 1, 2), "{k:?}");
    assert!(!chay::chay(&p, &a, &ph, k.phien_ban, false).await.unwrap().ok, "không có quyền ghi");
    assert!(!chay::chay(&p, &a, &ph, k.phien_ban - 1, true).await.unwrap().ok, "mẫu đã cũ");
    assert_eq!(noi_dung(&p, &ma).await, goc);
    let r = chay::chay(&p, &a, &ph, k.phien_ban, true).await.unwrap();
    assert!(r.ok && r.message == "Đã ghi xong.", "{}", r.message);
    assert!(!chay::chay(&p, &a, &ph, k.phien_ban, true).await.unwrap().ok, "chạy hai lần");
    let nay = noi_dung(&p, &ma).await;
    assert_eq!((nay[1][2].as_str(), nay[3][1].as_str(), nay[5].join("|").as_str()), ("3", "400A", "Loa kéo di động|JBL|6"));

    // Ô đã có người sửa sau khi chạy thì giữ nguyên
    sqlx::query("UPDATE cd_bang_dong SET o = jsonb_set(o, '{2}', '\"9\"') WHERE stt = 1").execute(&p).await.unwrap();
    assert!(!chay::tra_lai(&p, &b, &r.ma).await.unwrap().ok, "không phải lần của mình");
    let t = chay::tra_lai(&p, &a, &r.ma).await.unwrap();
    assert!(t.ok && t.message.contains("còn 1 chỗ"), "{}", t.message);
    let mut mong = goc;
    mong[1][2] = "9".into();
    assert_eq!(noi_dung(&p, &ma).await, mong);
    assert!(!chay::tra_lai(&p, &a, &r.ma).await.unwrap().ok, "trả lại hai lần");
    let m = lich_su::mot_lan(&p, &a, &t.ma, 1, 50).await.unwrap().unwrap();
    assert!(m.doi.iter().any(|d| d.ket_qua.contains("đang là: 9")));
}

#[tokio::test]
async fn admin_xem_het_lich_su_nguoi_khac_chi_xem_cua_minh() {
    let Some((p, a, b)) = dung().await else { return };
    tao_bang(&p, &a, "Của Admin").await;
    tao_bang(&p, &b, "Của B").await;
    let xem = async |u: &AuthUser| lich_su::cac_lan(&p, u, &LocLichSu::default(), 50).await.unwrap();
    let (la, lb) = (xem(&a).await, xem(&b).await);
    assert_eq!((la.tong, la.nguoi.len(), lb.tong, lb.nguoi), (2, 2, 1, vec!["sua".to_string()]));
    let cua_a = la.lan.iter().find(|l| l.nguoi == "quan").unwrap();
    assert!(lich_su::mot_lan(&p, &b, &cua_a.id, 1, 50).await.unwrap().is_none());
    assert!(lich_su::mot_lan(&p, &a, &lb.lan[0].id, 1, 50).await.unwrap().is_some());
    let loc = LocLichSu { bang: "của b".into(), viec: "bang_moi".into(), ..Default::default() };
    assert_eq!(lich_su::cac_lan(&p, &a, &loc, 50).await.unwrap().tong, 1);
    // Bộ lọc có điều kiện: mỗi ô chỉ còn giá trị có dữ liệu theo ô kia
    let l = lich_su::cac_lan(&p, &a, &LocLichSu { nguoi: "sua".into(), ..Default::default() }, 50).await.unwrap();
    assert_eq!((l.nguoi.len(), l.viec), (2, vec!["bang_moi".to_string()]));
    let l = lich_su::cac_lan(&p, &a, &LocLichSu { viec: "file".into(), ..Default::default() }, 50).await.unwrap();
    assert_eq!((l.nguoi.len(), l.viec.len()), (0, 1));
}

#[tokio::test]
async fn chi_xuat_file_khong_doi_gi_va_bang_chua_cho_ghi_thi_chan() {
    let Some((p, a, b)) = dung().await else { return };
    let ma = tao_bang(&p, &b, "Của B").await;
    let goc = noi_dung(&p, &ma).await;
    let (ph, _) = chuan_bi(&p, &b, &ma).await;
    let k = phien::ke(&p, b.id, &ph, true, 1).await.unwrap().unwrap();
    assert!(k.chan.contains("Admin chưa cho phép"), "{}", k.chan);
    assert!(!chay::chay(&p, &b, &ph, k.phien_ban, true).await.unwrap().ok);
    phien::lam(&p, b.id, &ph, Lenh::Dich(Dich::File)).await.unwrap();
    let k = phien::ke(&p, b.id, &ph, true, 1).await.unwrap().unwrap();
    let r = chay::chay(&p, &b, &ph, k.phien_ban, false).await.unwrap();
    assert!(r.ok, "{}", r.message);
    assert_eq!(noi_dung(&p, &ma).await, goc);
    assert!(!chay::tra_lai(&p, &a, &r.ma).await.unwrap().ok);
    let doi = lich_su::doi_cua(&p, Uuid::parse_str(&r.ma).unwrap()).await.unwrap();
    assert_eq!(doi.len(), 3);
    // Bảng của app và tài khoản: không có quyền hoặc không có trong danh sách thì không đọc được
    assert!(nguon::doc_db(&p, "app:thiet_bi", &b, &[]).await.is_err());
    assert!(nguon::doc_db(&p, "users", &a, &[]).await.is_err());
}

#[tokio::test]
async fn sua_tay_va_mau_khop_cot() {
    let Some((p, a, _)) = dung().await else { return };
    let ma = tao_bang(&p, &a, "Danh mục").await;
    let (ph, phu) = chuan_bi(&p, &a, &ma).await;
    let lam = |l| phien::lam(&p, a.id, &ph, l);
    assert!(lam(Lenh::LuuMau(phu.clone(), "Kiểm kê".into())).await.unwrap().ok);
    assert!(!lam(Lenh::LuuMau(phu.clone(), "kiểm kê".into())).await.unwrap().ok, "trùng tên mẫu");
    assert!(lam(Lenh::Cap(phu.clone(), vec![])).await.unwrap().ok);
    let mau = phien::dang_lam(&p, a.id, false).await.unwrap().mau[0].0.clone();
    assert!(lam(Lenh::DungMau(phu.clone(), mau)).await.unwrap().message.contains("3 trên 3"));
    assert!(!lam(Lenh::Cap(phu.clone(), vec![Cap { chinh: 9, ..Default::default() }])).await.unwrap().ok);
    assert!(lam(Lenh::SuaTay(1, 2, Some("5".into()))).await.unwrap().ok);
    let k = phien::ke(&p, a.id, &ph, true, 1).await.unwrap().unwrap();
    assert!(k.o.iter().any(|o| (o.dong, o.cot, o.se_thanh.as_str(), o.sua_tay) == (1, 2, "5", true)), "{:?}", k.o);
}

/// Chọn loại bảng rồi duyệt: đổi loại thì phần đã duyệt làm lại; dòng tổng không thêm thành món; ID cũ vẫn so được.
#[tokio::test]
async fn bang_tong_so_luong_va_bang_chi_tiet() {
    let Some((p, a, _)) = dung().await else { return };
    let ph = phien::dang_lam(&p, a.id, true).await.unwrap().id;
    let ds = bang(Loai::Excel, "Danh sách", &[["ID", "Tên thiết bị", "Mã tài sản"], ["KT-01", "Quạt hút mái", ""], ["KT-02", "Quạt hút mái lớn", ""], ["KT-03", "Máy bơm nước", ""]]);
    let ts = bang(Loai::Excel, "Tài sản", &[["Tên tài sản", "Số lượng", "Mã"], ["Quạt hút mái", "2", "TS-A"], ["Máy bơm nước", "3", "TS-B"], ["Tủ điện tổng", "1", "TS-C"]]);
    let (di, ti) = (ds.id.to_string(), ts.id.to_string());
    for n in [ds, ts] {
        assert!(phien::them_nguon(&p, a.id, &ph, n).await.unwrap().ok);
    }
    let lam = |l| phien::lam(&p, a.id, &ph, l);
    let cap = vec![Cap { chinh: 1, phu: 0, nhan_dang: true, cach: Cach::GiuChinh }, Cap { chinh: 2, phu: 2, nhan_dang: false, cach: Cach::OTrong }, Cap { chinh: 0, phu: 1, nhan_dang: true, cach: Cach::GiuChinh }];
    for l in [Lenh::Chinh(di.clone()), Lenh::Cap(ti.clone(), cap), Lenh::Quyet(ti.clone(), 3, Some(Quyet::Khac)), Lenh::LoaiBang(ti.clone(), Some(1))] {
        let r = lam(l).await.unwrap();
        assert!(r.ok, "{}", r.message);
    }
    let x = phien::xem(&p, a.id).await.unwrap();
    assert_eq!((x.loai_bang.get(&ti), x.nguon.iter().find(|n| n.id == ti).unwrap().cot_sl), (Some(&1), 1), "đoán đúng cột Số lượng");
    assert_eq!(phien::khop(&p, a.id, &ph, ti.clone()).await.unwrap().unwrap().cap.iter().map(|c| c.cap.phu).collect::<Vec<_>>(), [0, 2], "bỏ cặp ID với Số lượng");
    assert!(!lam(Lenh::LoaiBang(ti.clone(), Some(9))).await.unwrap().ok, "cột không có");
    assert!(!lam(Lenh::Them(ti.clone(), None, true)).await.unwrap().ok);
    let xem = || async { phien::so(&p, a.id, LocSo { phien: ph.clone(), phu: ti.clone(), ..Default::default() }).await.unwrap().unwrap() };
    let s = xem().await;
    assert_eq!((s.dem, s.chua_duyet), ([2, 1, 1, 0], 1), "quyết định cũ đã bỏ");
    assert_eq!(s.sl.as_ref().unwrap().dem, [0, 3, 0, 0]);
    assert_eq!(s.dong[0].dong_phu, Some(2), "dòng đang duyệt là món trong danh sách");
    assert!(lam(Lenh::Quyet(ti.clone(), 2, s.dong[0].dong_chinh.map(Quyet::Cung))).await.unwrap().ok);
    let l = xem().await.sl.unwrap();
    assert_eq!((l.dem, l.dong[0].mon.clone()), ([1, 2, 0, 0], vec!["KT-01".to_string(), "KT-02".into()]));
    let k = phien::ke(&p, a.id, &ph, true, 1).await.unwrap().unwrap();
    assert_eq!((k.sua_chinh, k.them, k.o.iter().map(|o| o.se_thanh.as_str()).collect::<Vec<_>>()), (3, 0, vec!["TS-A", "TS-A", "TS-B"]));
    // Đổi ID xong: bảng còn ghi ID cũ vẫn về đúng món
    sqlx::query("INSERT INTO ma_thiet_bi (ma, thiet_bi_id, nay, goc) VALUES ('CU-1', gen_random_uuid(), 'KT-01', 'CU-1')").execute(&p).await.unwrap();
    let cu = bang(Loai::Excel, "Bảng cũ", &[["Mã máy", "Vị trí", ""], ["cu-1", "Kho", ""], ["CU-9", "Sảnh", ""]]);
    let ci = cu.id.to_string();
    assert!(phien::them_nguon(&p, a.id, &ph, cu).await.unwrap().ok);
    assert!(lam(Lenh::Cap(ci.clone(), vec![Cap { chinh: 0, phu: 0, nhan_dang: true, cach: Cach::GiuChinh }])).await.unwrap().ok);
    let s = phien::so(&p, a.id, LocSo { phien: ph.clone(), phu: ci, nhom: NhomXem::Giong, ..Default::default() }).await.unwrap().unwrap();
    assert_eq!((s.dem[0], s.dong[0].dong_chinh), (1, Some(1)));
}
