//! File sinh ra: đủ phần, XML đúng, không có mục thư mục. Đặt `BAO_CAO_THU=<thư mục>` để ghi file mẫu ra xem bằng PowerPoint, LibreOffice.

use super::*;
use crate::bao_cao::kieu::*;
use crate::bao_cao::ve;

fn mau_so() -> (NoiDung, Vec<KetQua>) {
    let ngay: Vec<Option<f64>> = (0..31).map(|i| (i != 6).then(|| 1700.0 + ((i * 37) % 11) as f64 * 90.0 + if i == 23 { 1400.0 } else { 0.0 })).collect();
    let tb = ngay.iter().flatten().sum::<f64>() / 30.0;
    let ky = KyBaoCao::tu_ma("t12", 2026).unwrap();
    let nx = |s: &[&str]| s.iter().map(|x| x.to_string()).collect::<Vec<_>>();
    let slide = |id, hien, ten: &str| Slide { id, hien, tieu_de: ten.into(), ba_muc: id == 3, ..Default::default() };
    // Số của biểu đồ con lấy theo vị trí: 2 = ngày, 4 = tròn, 6 = thanh ngang, 7 = đường hai kỳ, 5 = bảng, 3 = so quý
    let nhieu = |id: u32, n: usize| Slide {
        con: [(2, Hien::Cot, "Điện theo ngày"), (4, Hien::Tron, "Phiếu theo hạng mục"), (6, Hien::ThanhNgang, "Vật tư xuất nhiều nhất"), (7, Hien::Duong, "Nước thủy cục, hai kỳ"), (5, Hien::Bang, "Thiết bị trễ hạn"), (3, Hien::Cot, "So cùng kỳ")].into_iter().take(n).enumerate().map(|(i, (so, h, t))| Slide { ba_muc: so == 2, ..slide(id * 10 * (i as u32 + 1) + so, h, t) }).collect(),
        ..slide(id, Hien::Nhieu, "Trang tổng hợp")
    };
    let ds = vec![
        (Slide { phu: "Tổ Kỹ Thuật  ·  Tháng 12/2026".into(), ..slide(1, Hien::Bia, "Báo cáo vận hành") }, KetQua::default()),
        (
            slide(2, Hien::OSo, "Tổng quan tháng"),
            KetQua {
                o: [("Điện", "64.120 Kw", "+4,1% so với Tháng 11/2026"), ("Nước thủy cục", "1.204 m³", "-2,3% so với Tháng 11/2026"), ("Bảo trì trễ hạn", "9 thiết bị", ""), ("Phiếu <mới> & cũ", "38 phiếu", "+12% so với Tháng 11/2026")].map(|(t, s, p)| OKetQua { ten: t.into(), so: s.into(), phu: p.into() }).to_vec(),
                nhan_xet: nx(&["Điện: 64.120 Kw, +4,1% so với Tháng 11/2026"]),
                ..Default::default()
            },
        ),
        (
            slide(3, Hien::CotNhanXet, "Điện tiêu thụ theo ngày"),
            KetQua { nhan: (1..=31).map(|i| i.to_string()).collect(), chuoi: vec![Chuoi { ten: ky.ten(), so: ngay.clone() }], don_vi: "Kw".into(), trung_binh: Some(tb), nhan_xet: nx(&["Tổng 64.120 Kw, +4,1% so với Tháng 11/2026", "Trung bình 2.137 Kw mỗi ngày (tính trên 30 ngày có số liệu)", "Cao nhất ngày 24: 3.710 Kw, gấp 1,7 lần trung bình", "1 ngày từ 1,5 lần trung bình trở lên"]), ..Default::default() },
        ),
        (
            slide(4, Hien::BangBieuDo, "So sánh cùng kỳ năm trước"),
            KetQua {
                nhan: vec!["Tháng 10".into(), "Tháng 11".into(), "Tháng 12".into()],
                chuoi: vec![Chuoi { ten: "Quý 4/2025".into(), so: vec![Some(57200.0), Some(58800.0), Some(61400.0)] }, Chuoi { ten: "Quý 4/2026".into(), so: vec![Some(58900.0), Some(60350.0), Some(64120.0)] }],
                dau: [("Tháng", false), ("Quý 4/2026", true), ("Quý 4/2025", true), ("Chênh lệch", true)].map(|(a, b)| (a.to_string(), b)).to_vec(),
                dong: [["Tháng 10", "58.900", "57.200", "+3%"], ["Tháng 11", "60.350", "58.800", "+2,6%"], ["Tháng 12", "64.120", "61.400", "+4,4%"], ["Tổng", "183.370", "177.400", "+3,4%"]].map(|r| r.map(String::from).to_vec()).to_vec(),
                tong_dong: 4,
                nhan_xet: nx(&["Tổng 183.370 Kw, +3,4% so với Quý 4/2025"]),
                don_vi: "Kw".into(),
                ..Default::default()
            },
        ),
        (
            slide(5, Hien::Tron, "Phiếu sửa chữa theo hạng mục"),
            KetQua { nhan: ["Điện", "Nước", "Điều hòa", "Nội thất", "Khác (3 mục)"].map(String::from).to_vec(), chuoi: vec![Chuoi { ten: ky.ten(), so: [14.0, 9.0, 8.0, 4.0, 3.0].map(Some).to_vec() }], don_vi: "phiếu".into(), ..Default::default() },
        ),
        (
            slide(6, Hien::Bang, "Thiết bị trễ hạn bảo trì"),
            KetQua {
                dau: [("ID thiết bị", false), ("Tên thiết bị", false), ("Nhóm", false), ("Hạn", false), ("Trễ (ngày)", true)].map(|(a, b)| (a.to_string(), b)).to_vec(),
                dong: (0..24).map(|i| vec![format!("TB-{:03}", i + 1), ["Bơm nước cấp số 1 khu tầng hầm phía sau nhà để xe", "Quạt hút bếp 2", "Điều hòa Sảnh A"][i % 3].into(), "Cơ điện".into(), format!("{:02}/12/2026", i + 1), (30 - i).to_string()]).collect(),
                tong_dong: 24,
                nhan_xet: nx(&["24 dòng", "Trễ (ngày) cao nhất 30 ngày: Bơm nước cấp số 1 khu tầng hầm phía sau nhà để xe"]),
                ..Default::default()
            },
        ),
        (
            slide(7, Hien::ThanhNgang, "Vật tư xuất nhiều nhất"),
            KetQua { nhan: ["Bóng đèn LED", "Băng keo điện", "Dây rút", "Van nước 21"].map(String::from).to_vec(), chuoi: vec![Chuoi { ten: ky.ten(), so: [42.0, 30.5, 22.0, 9.0].map(Some).to_vec() }], don_vi: "cái".into(), ..Default::default() },
        ),
        (
            slide(8, Hien::Duong, "Nước thủy cục, hai kỳ"),
            KetQua { nhan: (1..=31).map(|i| i.to_string()).collect(), chuoi: vec![Chuoi { ten: "Tháng 11/2026".into(), so: ngay.iter().map(|v| v.map(|v| v * 0.9)).collect() }, Chuoi { ten: ky.ten(), so: ngay.clone() }], don_vi: "m³".into(), trung_binh: Some(tb), ..Default::default() },
        ),
        (nhieu(10, 4), KetQua::default()),
        (nhieu(20, 6), KetQua::default()),
        (slide(9, Hien::Cot, "Chưa có số liệu"), KetQua { trong: "Kỳ này chưa có số liệu".into(), ..Default::default() }),
    ];
    let (slide, mut kq): (Vec<Slide>, Vec<KetQua>) = ds.into_iter().unzip();
    let slide: Vec<Slide> = slide;
    // Slide nhiều biểu đồ dùng lại số của các slide trên
    for i in 0..slide.len() {
        if slide[i].hien == Hien::Nhieu {
            let mau: Vec<KetQua> = slide[i].con.iter().map(|c| kq[c.id as usize % 10].clone()).collect();
            (kq[i].o, kq[i].con) = (kq[1].o.clone(), mau);
        }
    }
    (NoiDung { ten: "Báo cáo vận hành".into(), ky, so_voi: SoVoi::KyTruoc, nguon: vec![], ket_hop: Default::default(), kieu: 1, mau: None, kieu_loai: Default::default(), slide }, kq)
}

fn trang(n: &NoiDung, kq: &[KetQua]) -> Vec<Trang> {
    n.slide.iter().zip(kq).enumerate().map(|(i, (s, k))| ve::ve(n, s, k, i + 1)).collect()
}

#[test]
fn moi_kieu_ghi_duoc_file_dung() {
    let (mut n, kq) = mau_so();
    let ra = std::env::var("BAO_CAO_THU").ok();
    let mau = [("goc", None), ("do", Some(BangMau::tu(["7B1E3A", "D98E73", "C9A0AC", "EBD9DE", "4A0F22"]))), ("duong", Some(BangMau::tu(ve::kieu_slide::BANG_MAU[1].1)))];
    for so in 1..=SO_KIEU {
        for (ten, m) in &mau {
            (n.kieu, n.mau) = (so, m.clone());
            let f = ghi(&n.ten, &trang(&n, &kq), &Default::default(), "2026-12-27T00:00:00Z").unwrap();
            let mut z = zip::ZipArchive::new(std::io::Cursor::new(&f)).unwrap();
            let muc: Vec<String> = (0..z.len()).map(|i| z.by_index(i).unwrap().name().unwrap().to_string()).collect();
            assert!(muc.iter().all(|m| !m.ends_with('/')), "có mục thư mục");
            assert_eq!(muc.iter().filter(|m| m.starts_with("ppt/slides/slide")).count(), n.slide.len());
            assert_eq!(muc.iter().filter(|m| m.ends_with(".xlsx")).count(), 5 + 4 + 5 + if so == 21 { 2 } else { 0 });
            let mut x = String::new();
            std::io::Read::read_to_string(&mut z.by_name("ppt/slides/slide2.xml").unwrap(), &mut x).unwrap();
            assert!(x.contains("&lt;mới&gt; &amp; cũ"));
            if let Some(d) = &ra {
                std::fs::write(format!("{d}/k{so:02}-{ten}.pptx"), f).unwrap();
            }
        }
    }
}

/// Chữ nằm trong slide và đọc rõ trên nền ngay dưới nó, ở mọi kiểu, mọi bảng màu.
#[test]
fn chu_doc_ro_va_khong_ra_ngoai() {
    use crate::bao_cao::ve::hinh::*;
    let (mut n, kq) = mau_so();
    let mut bang_mau: Vec<Option<BangMau>> = ve::kieu_slide::BANG_MAU.iter().map(|b| Some(BangMau::tu(b.1))).collect();
    bang_mau.extend([None, Some(BangMau::tu(["7B1E3A", "D98E73", "C9A0AC", "EBD9DE", "4A0F22"])), Some(BangMau::tu(["FFFFFF", "FFFF00", "EEEEEE", "FFFFFF", "DDDDDD"]))]);
    let n_goc = n.clone();
    for (so, co_anh) in (1..=SO_KIEU).flat_map(|s| [(s, false), (s, true)]) {
        n = n_goc.clone();
        if co_anh {
            n.slide.iter_mut().filter(|s| s.hien.anh_toi_da() > 0).for_each(|s| s.anh = vec![AnhChen { id: "a".repeat(36), rong: 900, cao: 1200, chu: String::new() }]);
        }
        for m in &bang_mau {
            (n.kieu, n.mau) = (so, m.clone());
            for (i, t) in trang(&n, &kq).iter().enumerate() {
                let tat: Vec<&Hinh> = t.bo_cuc.iter().chain(&t.hinh).collect();
                for (j, h) in tat.iter().enumerate() {
                    let Hinh::Chu(c) = h else { continue };
                    let o = c.o;
                    assert!(o.x >= 0.0 && o.y >= 0.0 && o.x + o.w <= RONG + 0.01 && o.y + o.h <= CAO + 0.01, "kiểu {so} slide {} ra ngoài: {:?}", i + 1, c);
                    let (cx, cy) = (o.x + 0.05, o.y + o.h / 2.0);
                    let trong = |k: &Khung| cx >= k.x && cx <= k.x + k.w && cy >= k.y && cy <= k.y + k.h;
                    let nen = tat[..j].iter().rev().find_map(|h| match h {
                        Hinh::O { o, nen: Some(Nen::Mau(m)), .. } if trong(o) => Some(m.clone()),
                        Hinh::Elip { o, nen: Some(m), .. } if trong(o) => Some(m.clone()),
                        _ => None,
                    });
                    let nen = nen.unwrap_or_else(|| t.nen.clone());
                    for d in c.doan.iter().filter(|d| !d.chu.is_empty()) {
                        assert!(tuong_phan(&d.mau, &nen) >= 3.0, "kiểu {so} màu {m:?} slide {}: \"{}\" {} trên {nen}", i + 1, d.chu, d.mau);
                    }
                }
            }
        }
    }
}

/// Bìa có ảnh ở mọi kiểu: chữ không nằm trên ảnh; ảnh, bố cục ghi đúng vào file. Slide trước / sau hiện đủ ảnh.
#[test]
fn anh_bia_va_anh_truoc_sau() {
    use crate::bao_cao::ve::hinh::*;
    let (mut n, kq) = mau_so();
    let anh = |c: char, rong, cao, chu: &str| AnhChen { id: std::iter::repeat_n(c, 36).collect(), rong, cao, chu: chu.into() };
    n.slide[0].anh = vec![anh('a', 1600, 900, "")];
    n.slide[1] = Slide { id: 2, hien: Hien::TruocSau, tieu_de: "Cửa phòng kho tầng hầm".into(), anh: vec![anh('b', 900, 1600, "Trước · 02/12 08:15"), anh('c', 1600, 1200, "Sau · 03/12 16:40")], nhan_xet: Some(vec!["Phiếu SC-1".into(), "Vị trí: Tầng hầm · kho".into(), "Bản lề gãy, cửa không đóng được".into()]), ..Default::default() };
    n.slide.truncate(2);
    let mut kq: Vec<KetQua> = kq.into_iter().take(2).collect();
    kq[1] = KetQua::default();
    n.kiem().unwrap();
    // Ảnh JPEG nhỏ thật để mở được bằng PowerPoint
    let d = std::env::var("BAO_CAO_THU").ok().and_then(|d| std::fs::read(format!("{d}/anh.jpg")).ok()).unwrap_or_else(|| vec![0xFF, 0xD8, 0xFF]);
    let cac: super::CacAnh = n.slide.iter().flat_map(|s| s.anh.iter().map(|a| (a.id.clone(), (d.clone(), "jpeg")))).collect();
    // Kế hoạch: mọi việc đều hiện, kể cả câu dài
    let viec = (0..VIEC_MOT_SLIDE).map(|i| ViecKH { viec: format!("Bảo trì hệ thống lạnh trung tâm và quạt hút khu bếp tầng {i}, thay lọc gió, vệ sinh dàn"), luc: "05/01 – 20/01".into(), ai: "Tổ Kỹ Thuật".into(), ghi: "Phối hợp nhà thầu, báo trước hai ngày".into(), bo: String::new() }).collect();
    n.slide.push(Slide { id: 3, hien: Hien::KeHoach, tieu_de: "Kế hoạch Tháng 1/2027".into(), viec, ..Default::default() });
    kq.push(KetQua::default());
    for so in 1..=SO_KIEU {
        n.kieu = so;
        let t = trang(&n, &kq);
        assert!(t[2].hinh.iter().any(|h| matches!(h, Hinh::Bang(b) if b.dong.len() == VIEC_MOT_SLIDE + 1 && b.o.y + b.o.h <= 7.0)), "kiểu {so}: thiếu việc");
        let a = t[0].hinh.iter().find_map(|h| if let Hinh::Anh(a) = h { Some(a) } else { None }).unwrap();
        for h in &t[0].hinh {
            let Hinh::Chu(c) = h else { continue };
            assert!(c.o.w >= 5.0, "kiểu {so}: chữ hẹp {:?}", c.o);
            let ngoai = c.o.x + c.o.w <= a.o.x || c.o.x >= a.o.x + a.o.w || c.o.y + c.o.h <= a.o.y || c.o.y >= a.o.y + a.o.h;
            assert!(ngoai || so == 10, "kiểu {so}: chữ {:?} nằm trên ảnh {:?}", c.o, a.o);
        }
        for h in &t[1].hinh {
            let Hinh::Anh(a) = h else { continue };
            assert!((a.o.w / a.o.h - a.rong as f64 / a.cao as f64).abs() < 0.01 && a.o.x >= 0.0 && a.o.y + a.o.h <= CAO, "kiểu {so}: {:?}", a.o);
        }
        let f = ghi(&n.ten, &t, &cac, "2026-12-27T00:00:00Z").unwrap();
        let mut z = zip::ZipArchive::new(std::io::Cursor::new(&f)).unwrap();
        assert_eq!((0..z.len()).filter(|i| z.by_index(*i).unwrap().name().unwrap().starts_with("ppt/media/")).count(), 3);
        if let Ok(d) = std::env::var("BAO_CAO_THU") {
            std::fs::write(format!("{d}/a{so:02}.pptx"), f).unwrap();
        }
    }
}
