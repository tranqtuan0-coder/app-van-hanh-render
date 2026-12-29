//! Test với Postgres thật (TEST_DATABASE_URL; database thử, bị xóa sạch). Chạy `--test-threads=1`.

use sqlx::postgres::PgPoolOptions;
use sqlx::types::Uuid;
use sqlx::PgPool;

use super::kho::{self, So};
use super::viec::{che, KHONG_QUYEN};
use crate::bao_cao::diem::dat_diem;
use crate::bao_cao::kieu::*;

async fn dung() -> Option<(PgPool, Uuid)> {
    let Ok(url) = std::env::var("TEST_DATABASE_URL") else {
        eprintln!("Bỏ qua: chưa đặt TEST_DATABASE_URL");
        return None;
    };
    let p = PgPoolOptions::new().max_connections(4).connect(&url).await.expect("kết nối database thử");
    sqlx::raw_sql("DROP SCHEMA public CASCADE; CREATE SCHEMA public;").execute(&p).await.unwrap();
    crate::server::db::run_migrations(&p).await.expect("chạy migration");
    crate::server::databases::group_migrations::run_bundled_on(&p, crate::server::du_lieu_chung::NHOM).await.expect("cập nhật nhóm");
    let id = sqlx::query_scalar("INSERT INTO users (username, full_name, password_hash, role) VALUES ('thu', 'Người Thử', 'x', 'EDITOR') RETURNING id").fetch_one(&p).await.unwrap();
    Some((p, id))
}

fn noi() -> NoiDung {
    let s = |id, hien, bo: &str| Slide { id, hien, tieu_de: format!("Slide {id}"), bo: bo.into(), ..Default::default() };
    let o = |bo: &str| OChon { ten: bo.into(), bo: bo.into(), ..Default::default() };
    NoiDung {
        ten: "Báo cáo Tháng 12/2026".into(),
        ky: KyBaoCao::tu_ma("t12", 2026).unwrap(),
        so_voi: SoVoi::KyTruoc,
        nguon: vec!["nangluong.dien".into(), "suachua.phieu".into()],
        ket_hop: Default::default(),
        kieu: 1,
        mau: None,
        kieu_loai: Default::default(),
        slide: vec![s(1, Hien::Bia, ""), Slide { o: vec![o("nangluong.dien"), o("suachua.phieu")], ..s(2, Hien::OSo, "") }, s(3, Hien::CotNhanXet, "nangluong.dien"), Slide { nhan_xet: Some(vec!["Có 38 phiếu".into()]), ..s(4, Hien::Tron, "suachua.phieu") }],
    }
}

fn so_cua(n: &NoiDung) -> Vec<KetQua> {
    let nx = |c: &str| KetQua { nhan_xet: vec![c.into()], nhan: vec!["A".into()], ..Default::default() };
    let o = |t: &str, s: &str| OKetQua { ten: t.into(), so: s.into(), ..Default::default() };
    let mut k = vec![KetQua::default(), KetQua { o: vec![o("Điện", "100"), o("Phiếu", "38")], ..Default::default() }, nx("Tổng 100 kWh"), nx("Tổng 38 phiếu")];
    dat_diem(n, &mut k);
    k
}

#[test]
fn khong_co_quyen_thi_khong_thay_so_o_dau_ca() {
    let mut n = noi();
    let mut k = so_cua(&n);
    assert_eq!(k[1].nhan_xet.len(), 2);
    n.slide[1].nhan_xet = Some(vec!["Sửa tay: 38 phiếu".into()]);
    n.slide[3].loc = Some(LocDong { cot: "ĐỐI TƯỢNG".into(), gia_tri: vec!["38".into()] });
    che(&mut n, &mut k, &["nangluong.dien".to_string()]);
    assert_eq!((k[1].o.len(), n.slide[1].o.len(), k[1].nhan_xet.len()), (1, 1, 1));
    assert_eq!(k[3].trong, KHONG_QUYEN);
    let het = format!("{k:?}{:?}", n.slide);
    assert!(!het.contains("38"), "còn sót số bị che: {het}");
    // Slide nhiều biểu đồ: biểu đồ, ô nào không được xem thì che, còn lại giữ
    let mut n = noi();
    n.slide = vec![Slide { id: 1, hien: Hien::Nhieu, o: n.slide[1].o.clone(), con: vec![Slide { id: 2, ..n.slide[2].clone() }, Slide { id: 3, loc: Some(LocDong { cot: "ĐỐI TƯỢNG".into(), gia_tri: vec!["38".into()] }), ..n.slide[3].clone() }], ..Default::default() }];
    let cu = so_cua(&noi());
    let mut k = vec![KetQua { o: cu[1].o.clone(), con: vec![cu[2].clone(), cu[3].clone()], ..Default::default() }];
    che(&mut n, &mut k, &["nangluong.dien".to_string()]);
    assert_eq!((k[0].o.len(), k[0].con[0].nhan_xet.len(), k[0].con[1].trong.as_str()), (1, 1, KHONG_QUYEN));
    assert!(!format!("{k:?}{:?}", n.slide[0].con[1].loc).contains("38"));
    // Phần tự thêm: biểu đồ không được xem thì che; chữ, ghi chú của slide đó bỏ; slide khác giữ
    let mut n = noi();
    n.slide.truncate(3);
    let phieu = Slide { loc: Some(LocDong { cot: "ĐỐI TƯỢNG".into(), gia_tri: vec!["38".into()] }), ..noi().slide[3].thanh_con() };
    for i in [0, 2] {
        n.slide[i].them_phan(PhanThem { chu: "Có 38 phiếu".into(), ..Default::default() });
        n.slide[i].them_phan(PhanThem { so: Some(Box::new(phieu.clone())), ..Default::default() });
        n.slide[i].ghi_chu = "Nhắc 38 phiếu".into();
    }
    n.danh_so();
    let cu = so_cua(&noi());
    let co_phan = |k: &KetQua| KetQua { phan: vec![cu[3].clone()], ..k.clone() };
    let mut k = vec![co_phan(&cu[0]), KetQua::default(), co_phan(&cu[2])];
    n.slide[1] = Slide { id: 90, hien: Hien::Trong, ghi_chu: "Giữ".into(), ..Default::default() };
    che(&mut n, &mut k, &["nangluong.dien".to_string()]);
    assert_eq!((k[0].phan[0].trong.as_str(), k[2].phan[0].trong.as_str(), k[2].trong.as_str(), k[2].nhan_xet.len(), n.slide[1].ghi_chu.as_str()), (KHONG_QUYEN, KHONG_QUYEN, "", 1, "Giữ"));
    assert!(!format!("{k:?}{:?}", n.slide).contains("38"));
    // Đủ quyền thì không đụng gì
    let mut n = noi();
    for s in &mut n.slide {
        s.them_phan(PhanThem { chu: "Chữ".into(), ..Default::default() });
        s.ghi_chu = "Ghi chú".into();
    }
    let mut k = so_cua(&n);
    let cu = (n.clone(), k.clone());
    che(&mut n, &mut k, &["nangluong.dien".to_string(), "suachua.phieu".to_string()]);
    assert_eq!((n, k), cu);
}

#[tokio::test]
async fn luu_sua_xoa() {
    let Some((p, ai)) = dung().await else { return };
    let n = noi();
    let so: So = n.slide.iter().map(|s| s.id).zip(so_cua(&n)).collect();
    let id = kho::them(&p, ai, &n, &so).await.unwrap();
    let m = kho::mot(&p, id).await.unwrap().unwrap();
    assert_eq!((&m.noi, &m.so, m.ban), (&n, &so, 1));
    let d = kho::ds(&p).await.unwrap();
    assert_eq!((d.len(), d[0].so_slide, d[0].bia.slide.len(), d[0].nguoi.as_str()), (1, 4, 1, "Người Thử"));
    // Hai người cùng sửa: người lưu sau bị từ chối
    assert!(kho::sua(&p, ai, id, 1, &n, &so, false).await.unwrap().is_some());
    assert!(kho::sua(&p, ai, id, 1, &n, &so, false).await.unwrap().is_none());
    assert_eq!(kho::mot(&p, id).await.unwrap().unwrap().so_luc, m.so_luc, "không tính lại thì giữ giờ lấy số");
    assert_eq!(kho::xoa(&p, ai, &[id, Uuid::from_u128(9)]).await.unwrap(), 1);
    assert!(kho::mot(&p, id).await.unwrap().is_none());
    let nhat_ky: i64 = sqlx::query_scalar("SELECT count(*) FROM maintenance_history WHERE entity_type = 'bao_cao'").fetch_one(&p).await.unwrap();
    assert_eq!(nhat_ky, 3);

    kho::luu_mau(&p, ai, "Mẫu tháng", &n).await.unwrap();
    let v = kho::mau(&p).await.unwrap();
    assert_eq!((v[0].ten.as_str(), &v[0].noi), ("Mẫu tháng", &n));
    kho::xoa_mau(&p, v[0].id.parse().unwrap()).await.unwrap();
    let b = BangMau::tu(["0F5F63", "E0A526", "8CC0BE", "D3E7E6", "083A3D"]);
    kho::luu_bang_mau(&p, ai, "Riêng", &b).await.unwrap();
    assert_eq!((kho::mau(&p).await.unwrap().len(), &kho::bang_mau(&p).await.unwrap()[0].mau), (0, &b));

    // Nhật ký tải nhận định dạng PowerPoint
    crate::server::export::audit::record(&p, ai, "baocao", "pptx", 4, &Default::default()).await.unwrap();
}

#[tokio::test]
async fn nguon_ngoai_giu_cung_bao_cao() {
    use super::ngoai;
    use crate::api::nhieu_bang::{TabChon, TabXem};
    use crate::bao_cao::ket_hop::*;
    let Some((p, ai)) = dung().await else { return };
    let luoi: Vec<Vec<String>> = [["Ngày", "Khách"], ["01/12/2026", "1.234"], ["05/11/2026", "7"]].map(|r| r.map(String::from).to_vec()).to_vec();
    let id = kho::giu_tep(&p, ai, "khach.xlsx", "T12", &luoi).await.unwrap();
    let n = NguonNgoai { id: 1, ten: "Khách".into(), link: format!("{DAU_TEP}{id}"), tab: "T12".into(), ..Default::default() };
    let b = ngoai::doc(&p, &n, true).await.unwrap().0;
    assert_eq!((b.dong.len(), b.cot[0].1), (2, LoaiCot::Ngay));
    // Báo cáo đang dùng thì file còn, không ai dùng thì dọn sau một ngày
    let bc = NoiDung { ket_hop: KetHop { ngoai: vec![n.clone()], ..Default::default() }, ..noi() };
    let so: So = bc.slide.iter().map(|s| s.id).zip(so_cua(&bc)).collect();
    let bao_cao = kho::them(&p, ai, &bc, &so).await.unwrap();
    let cu = || async { sqlx::query("UPDATE bao_cao_tep SET luc = now() - interval '2 days'").execute(&p).await.unwrap() };
    cu().await;
    let moi = kho::giu_tep(&p, ai, "b.csv", "CSV", &luoi).await.unwrap();
    assert!(kho::tep(&p, id).await.unwrap().is_some());
    kho::xoa(&p, ai, &[bao_cao]).await.unwrap();
    cu().await;
    kho::giu_tep(&p, ai, "c.csv", "CSV", &luoi).await.unwrap();
    assert!(kho::tep(&p, id).await.unwrap().is_none() && kho::tep(&p, moi).await.unwrap().is_none());
    assert!(ngoai::doc(&p, &n, true).await.unwrap_err().contains("Chọn lại file"));
    // Mã file tạm của người khác hoặc đã hết hạn thì không lấy được
    let u = crate::server::auth::users::AuthUser { id: ai, username: "thu".into(), full_name: String::new(), role: crate::server::auth::users::Role::Editor, must_change_password: false, department_id: None, xem_thu: false };
    let t = TabChon { link: format!("tam:{moi}"), tep: "x".into(), tab: TabXem { ten: "CSV".into(), ..Default::default() } };
    assert!(ngoai::them(&p, &u, &t).await.is_err());
}

#[tokio::test]
async fn nguon_google_sheet_doc_trong_database() {
    use super::ngoai;
    use crate::bao_cao::ket_hop::NguonNgoai;
    use crate::server::ban_sao::{self, BanSao};
    use serde_json::json;
    let Some((p, _)) = dung().await else { return };
    let id = "r12345678901234567890123456789012345678901";
    let luoi = [["Ngày", "Khách"], ["01/12/2026", "1.234"]].map(|r| r.map(String::from).to_vec()).to_vec();
    let that = Some(vec![vec![json!("Ngày"), json!("Khách")], vec![json!(46357), json!(1234)]]);
    ban_sao::luu(&p, id, "T12", &Ok(BanSao { ten_tab: "T12".into(), luoi, that, ..Default::default() })).await.unwrap();
    let n = NguonNgoai { id: 1, ten: "Khách".into(), link: id.into(), tab: "T12".into(), ..Default::default() };
    let (b, luc) = ngoai::doc(&p, &n, true).await.unwrap();
    assert_eq!((b.dong.len(), b.dong[0][1].as_str(), luc.len()), (1, "1234", 16));
}
