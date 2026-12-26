//! Mẫu và gợi ý viết sẵn khi thêm thẻ: việc hay theo dõi, ô nên có thêm, phép tính hợp với các ô đã tạo.
//! Gợi ý theo quy tắc cố định, không phải AI.

use super::{Cach, Khi, Ky, LoaiO, TheTuTao, TinhDong, TinhSo, TrangKhac, O};

pub struct Mau {
    pub ten: &'static str,
    pub mo_ta: &'static str,
    pub tao: fn() -> TheTuTao,
}

pub const MAU: [Mau; 5] = [
    Mau { ten: "Công việc hằng ngày", mo_ta: "Ai làm gì, mấy giờ, xong chưa", tao: cong_viec },
    Mau { ten: "Nhập – xuất kho", mo_ta: "Vật tư vào, ra, số tiền", tao: kho },
    Mau { ten: "Kiểm tra theo danh mục", mo_ta: "Mục cần kiểm, đạt hay không", tao: kiem_tra },
    Mau { ten: "Chi phí", mo_ta: "Khoản chi, số tiền, theo tháng", tao: chi_phi },
    Mau { ten: "Chỉ số đo", mo_ta: "Ghi số mỗi ngày, xem trung bình, cao nhất", tao: chi_so },
];

fn o(ten: &str, loai: LoaiO, bat_buoc: bool) -> O {
    O { ten: ten.into(), loai, bat_buoc, ..Default::default() }
}

fn chon(ten: &str, muc: &[&str]) -> O {
    O { chon: muc.iter().map(|m| m.to_string()).collect(), ..o(ten, LoaiO::Chon, true) }
}

fn the(ten: &str, goi: &str, cac_o: Vec<O>) -> TheTuTao {
    let mut t = TheTuTao { ten: ten.into(), goi: goi.into(), ..Default::default() };
    cac_o.into_iter().for_each(|o| t.them_o(o));
    t
}

fn ma(t: &TheTuTao, ten: &str) -> String {
    t.o.iter().find(|o| o.ten == ten).map(|o| o.ma.clone()).unwrap_or_default()
}

fn khi(t: &TheTuTao, ten: &str, la: &str) -> Option<Khi> {
    Some(Khi { o: ma(t, ten), la: la.into() })
}

fn so(ten: &str, cach: Cach, o: String, khi: Option<Khi>, ky: Ky) -> TinhSo {
    TinhSo { ten: ten.into(), cach, o, khi, ky, trang_khac: None, trang_chu: true }
}

fn cong_viec() -> TheTuTao {
    let mut t = the(
        "Báo cáo công việc hằng ngày",
        "báo cáo",
        vec![
            o("Ngày", LoaiO::Ngay, true),
            o("Người làm", LoaiO::Nguoi, true),
            o("Công việc", LoaiO::Chu, true),
            o("Bắt đầu", LoaiO::Gio, false),
            o("Kết thúc", LoaiO::Gio, false),
            chon("Tình trạng", &["Xong", "Chưa xong"]),
            o("Ảnh", LoaiO::Anh, false),
        ],
    );
    t.tinh_dong = vec![TinhDong { ma: "t1".into(), ten: "Số giờ".into(), a: ma(&t, "Kết thúc"), b: ma(&t, "Bắt đầu"), ..Default::default() }];
    t.so = vec![
        so("Tổng giờ làm", Cach::Cong, "t1".into(), None, Ky::Thang),
        so("Số việc", Cach::Dem, String::new(), None, Ky::Thang),
        so("Việc dở dang", Cach::Dem, String::new(), khi(&t, "Tình trạng", "Chưa xong"), Ky::TatCa),
    ];
    t.gom = ma(&t, "Người làm");
    t
}

fn kho() -> TheTuTao {
    let mut t = the(
        "Nhập xuất kho",
        "phiếu kho",
        vec![
            o("Ngày", LoaiO::Ngay, true),
            chon("Loại", &["Nhập", "Xuất"]),
            o("Vật tư", LoaiO::Chu, true),
            o("Số lượng", LoaiO::So, true),
            o("Đơn giá", LoaiO::So, false),
            o("Người nhập", LoaiO::Nguoi, true),
        ],
    );
    t.tinh_dong = vec![TinhDong { ma: "t1".into(), ten: "Thành tiền".into(), a: ma(&t, "Số lượng"), phep: super::Phep::Nhan, b: ma(&t, "Đơn giá") }];
    t.so = vec![
        so("Số lượng nhập", Cach::Cong, ma(&t, "Số lượng"), khi(&t, "Loại", "Nhập"), Ky::Thang),
        so("Số lượng xuất", Cach::Cong, ma(&t, "Số lượng"), khi(&t, "Loại", "Xuất"), Ky::Thang),
        so("Tiền nhập", Cach::Cong, "t1".into(), khi(&t, "Loại", "Nhập"), Ky::Thang),
    ];
    t
}

fn kiem_tra() -> TheTuTao {
    let mut t = the(
        "Kiểm tra theo danh mục",
        "lần kiểm",
        vec![
            o("Ngày", LoaiO::Ngay, true),
            o("Người kiểm", LoaiO::Nguoi, true),
            o("Mục kiểm", LoaiO::Chu, true),
            chon("Kết quả", &["Đạt", "Không đạt"]),
            o("Ảnh", LoaiO::Anh, false),
        ],
    );
    t.o.push(O { ma: "o6".into(), khi: khi(&t, "Kết quả", "Không đạt"), ..o("Lý do không đạt", LoaiO::Chu, true) });
    t.so = vec![
        so("Số lần kiểm", Cach::Dem, String::new(), None, Ky::Thang),
        so("Không đạt", Cach::Dem, String::new(), khi(&t, "Kết quả", "Không đạt"), Ky::Thang),
        so("Tỷ lệ đạt", Cach::TyLe, String::new(), khi(&t, "Kết quả", "Đạt"), Ky::Thang),
    ];
    t.gom = ma(&t, "Người kiểm");
    t
}

fn chi_phi() -> TheTuTao {
    let mut t = the(
        "Chi phí",
        "khoản chi",
        vec![
            o("Ngày", LoaiO::Ngay, true),
            o("Khoản chi", LoaiO::Chu, true),
            chon("Nhóm", &["Vật tư", "Nhân công", "Khác"]),
            o("Số tiền", LoaiO::So, true),
            o("Người chi", LoaiO::Nguoi, true),
            o("Hóa đơn", LoaiO::Anh, false),
        ],
    );
    let tien = ma(&t, "Số tiền");
    t.so = vec![
        so("Tổng chi", Cach::Cong, tien.clone(), None, Ky::Thang),
        so("Số khoản", Cach::Dem, String::new(), None, Ky::Thang),
        so("Khoản lớn nhất", Cach::LonNhat, tien, None, Ky::Thang),
    ];
    t.gom = ma(&t, "Nhóm");
    t
}

fn chi_so() -> TheTuTao {
    let mut t = the("Chỉ số đo", "chỉ số", vec![o("Ngày", LoaiO::Ngay, true), o("Giờ đo", LoaiO::Gio, false), o("Chỉ số", LoaiO::So, true), o("Người ghi", LoaiO::Nguoi, true)]);
    let s = ma(&t, "Chỉ số");
    t.so = vec![
        so("Trung bình", Cach::TrungBinh, s.clone(), None, Ky::Thang),
        so("Cao nhất", Cach::LonNhat, s.clone(), None, Ky::Thang),
        so("Thấp nhất", Cach::NhoNhat, s, None, Ky::Thang),
    ];
    t
}

/// Ô nên có thêm.
pub struct GoiYO {
    pub o: O,
    pub vi_sao: String,
}

pub fn goi_y_o(t: &TheTuTao) -> Vec<GoiYO> {
    let co = |l: LoaiO| t.o.iter().any(|o| o.loai == l);
    let co_ten = |ten: &str| t.o.iter().any(|o| o.ten.to_lowercase() == ten.to_lowercase());
    let mut ra = Vec::new();
    let mut them = |o: O, vi_sao: String| {
        if !co_ten(&o.ten) {
            ra.push(GoiYO { o, vi_sao });
        }
    };
    if !co(LoaiO::Ngay) {
        them(o("Ngày", LoaiO::Ngay, true), "Để lọc và cộng theo tháng. Không có thì app tính theo lúc nhập".into());
    }
    if !co(LoaiO::Nguoi) {
        them(o("Người nhập", LoaiO::Nguoi, true), "Để biết ai nhập, cộng số theo từng người. App tự điền tên".into());
    }
    them(O { bat_buoc: false, ..chon("Khu vực", &["Sảnh A", "Bếp"]) }, "Để biết khu nào nhiều nhất. Ví dụ: Sảnh A, Bếp".into());
    if !co(LoaiO::ThietBi) {
        them(o("Thiết bị", LoaiO::ThietBi, false), "Chọn từ Danh sách thiết bị của Bảo trì, không phải gõ tay".into());
    }
    // Mục cuối của danh sách thường là trường hợp xấu: "Chưa xong", "Không đạt"
    for c in t.o.iter().filter(|o| o.loai == LoaiO::Chon) {
        if let Some(xau) = c.chon.iter().find(|m| m.starts_with("Chưa") || m.starts_with("Không")) {
            let ten = format!("Lý do {}", xau.to_lowercase());
            them(O { khi: Some(Khi { o: c.ma.clone(), la: xau.clone() }), ..o(&ten, LoaiO::Chu, false) }, format!("Chỉ hiện khi {} = {xau}", c.ten));
        }
    }
    if !co(LoaiO::Anh) {
        them(o("Ảnh", LoaiO::Anh, false), "Chụp bằng điện thoại, bấm vào để xem lớn".into());
    }
    if !co(LoaiO::Tep) {
        them(o("File đính kèm", LoaiO::Tep, false), "PDF, Word, Excel".into());
    }
    them(o("Ghi chú", LoaiO::Chu, false), "Nội dung thêm, không bắt buộc".into());
    ra
}

/// Phép tính nên thêm.
pub struct GoiYTinh {
    pub ten: String,
    pub cach: String,
    viec: Viec,
}

enum Viec {
    Dong(TinhDong),
    So(TinhSo),
    Gom(String),
}

impl GoiYTinh {
    pub fn them(&self, t: &mut TheTuTao) {
        match &self.viec {
            Viec::Dong(d) => {
                let ma = t.ma_moi("t", &[]);
                t.tinh_dong.push(TinhDong { ma, ..d.clone() });
            }
            Viec::So(s) => t.so.push(s.clone()),
            Viec::Gom(o) => t.gom = o.clone(),
        }
    }
}

/// Gợi ý theo các ô đã tạo; cái đã có thì không gợi ý lại.
pub fn goi_y_tinh(t: &TheTuTao) -> Vec<GoiYTinh> {
    let mut ra = Vec::new();
    let cua = |l: LoaiO| t.o.iter().filter(move |o| o.loai == l).collect::<Vec<_>>();
    for (loai, ten, vi_du) in [(LoaiO::Gio, "Số giờ", "Ví dụ 08:00 → 11:30 = 3,5 giờ"), (LoaiO::Ngay, "Số ngày", "Ví dụ 20/12 → 25/12 = 5 ngày")] {
        if let [a, b, ..] = cua(loai)[..] {
            if !t.tinh_dong.iter().any(|d| (d.a == b.ma && d.b == a.ma) || d.ten == ten) && !t.o.iter().any(|o| o.ten == ten) {
                let viec = Viec::Dong(TinhDong { ten: ten.into(), a: b.ma.clone(), b: a.ma.clone(), ..Default::default() });
                ra.push(GoiYTinh { ten: ten.into(), cach: format!("{} − {}. {vi_du}", b.ten, a.ten), viec });
            }
        }
    }
    let mut them = |s: TinhSo, cach: String| {
        if !t.so.iter().any(|c| c.trang_khac.is_none() && (c.cach, &c.o, &c.khi) == (s.cach, &s.o, &s.khi)) {
            ra.push(GoiYTinh { ten: s.ten.clone(), cach, viec: Viec::So(s) });
        }
    };
    let moi = |ten: String, cach, o: &str, khi| TinhSo { ten: ten.chars().take(super::TEN_DAI).collect(), cach, o: o.into(), khi, ..Default::default() };
    them(moi("Số dòng".into(), Cach::Dem, "", None), "Đếm số lần nhập trong tháng".into());
    for (ma, ten) in t.o_so() {
        them(moi(format!("Tổng {ten}"), Cach::Cong, &ma, None), format!("Cộng {ten} trong tháng"));
        them(moi(format!("Trung bình {ten}"), Cach::TrungBinh, &ma, None), format!("{ten} chia cho số lần nhập"));
    }
    for o in cua(LoaiO::Chon) {
        let dk = |m: &String| Some(Khi { o: o.ma.clone(), la: m.clone() });
        if let Some(tot) = o.chon.first() {
            them(moi(format!("Tỷ lệ {tot}"), Cach::TyLe, "", dk(tot)), format!("Số dòng {} = {tot} ÷ tổng số dòng. Ví dụ 45 ÷ 48 = 94%", o.ten));
        }
        for m in o.chon.iter().take(4) {
            them(moi(m.clone(), Cach::Dem, "", dk(m)), format!("Đếm dòng có {} = {m}", o.ten));
        }
    }
    if t.gom.is_empty() {
        if let Some(o) = t.o.iter().find(|o| matches!(o.loai, LoaiO::Nguoi | LoaiO::Chon | LoaiO::ThietBi)) {
            ra.push(GoiYTinh { ten: format!("Bảng theo {}", o.ten), cach: format!("Mỗi {} một dòng, có đủ các số trên", o.ten.to_lowercase()), viec: Viec::Gom(o.ma.clone()) });
        }
    }
    ra
}

/// Số lấy từ thẻ khác, chưa có trong `t`.
pub fn goi_y_trang_khac(t: &TheTuTao) -> Vec<TrangKhac> {
    TrangKhac::HET.into_iter().filter(|k| !t.so.iter().any(|s| s.trang_khac == Some(*k))).collect()
}

/// Vài dòng ví dụ theo các ô của thẻ, để xem trước bảng và phép tính khi chưa có dữ liệu.
pub fn dong_mau(t: &TheTuTao) -> Vec<super::Dong> {
    const CHU: [&str; 3] = ["Kiểm tra máy lạnh sảnh A", "Thay bóng đèn hành lang", "Vệ sinh tủ điện"];
    const GIO: [[&str; 2]; 3] = [["08:00", "11:30"], ["13:00", "14:00"], ["09:00", "11:00"]];
    (0..3)
        .map(|i| {
            let (mut gio, mut ngay) = (0, 0);
            t.o.iter()
                .filter(|o| o.khi.as_ref().is_none_or(|k| t.o(&k.o).and_then(|c| c.chon.get(i % c.chon.len().max(1))).is_some_and(|v| *v == k.la)))
                .map(|o| {
                    let v = match o.loai {
                        LoaiO::Chu if o.bat_buoc => CHU[i].to_string(),
                        LoaiO::Chu => format!("Nội dung {}", i + 1),
                        LoaiO::So => ["12.5", "8", "20"][i].to_string(),
                        LoaiO::Ngay => {
                            ngay += 1;
                            format!("2026-12-{:02}", [20, 20, 19][i] + 5 * (ngay - 1))
                        }
                        LoaiO::Gio => {
                            gio += 1;
                            GIO[i][(gio + 1) % 2].to_string()
                        }
                        LoaiO::Chon => o.chon.get(i % o.chon.len().max(1)).cloned().unwrap_or_default(),
                        LoaiO::Tick => "1".to_string(),
                        LoaiO::Nguoi => ["Người Dùng B", "Người Dùng C", "Người Dùng B"][i].to_string(),
                        LoaiO::ThietBi => ["DEN-01 · Đèn hành lang", "ML-02 · Máy lạnh sảnh A", "TD-01 · Tủ điện"][i].to_string(),
                        LoaiO::Anh | LoaiO::Tep => ["a,b", "a", "a"][i].to_string(),
                    };
                    (o.ma.clone(), v)
                })
                .filter(|(_, v)| !v.is_empty())
                .collect()
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dong_mau_hop_le_va_tinh_duoc() {
        for m in MAU {
            let t = (m.tao)();
            for d in dong_mau(&t) {
                let sach = t.doc_dong(&d).unwrap_or_else(|e| panic!("{}: {e}", m.ten));
                for x in &t.tinh_dong {
                    assert!(super::super::tinh::tinh_dong(&t, x, &sach).is_some_and(|v| v >= 0.0), "{}: {}", m.ten, x.ten);
                }
            }
        }
    }
}
