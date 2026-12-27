//! Gợi ý slide theo quy tắc: số theo ngày → cột + nhận xét; hai kỳ → bảng + biểu đồ; theo nhóm → tròn; danh sách có hạn → bảng.

use super::ket_hop::{Ben, Cheo};
use super::kieu::*;
use super::tinh::Bang;

/// Slide và ô số gợi ý cho một bộ số.
pub struct GoiYBo {
    pub slide: Vec<Slide>,
    pub o: Vec<OChon>,
    /// Người dùng đã chọn đúng các slide này: bộ gợi ý nào cũng lấy đủ
    pub du: bool,
}

struct Tao<'a> {
    b: &'a BoSo,
    thang: bool,
    ra: GoiYBo,
}

impl Tao<'_> {
    fn co(&self, cot: &str) -> bool {
        self.b.cot.iter().any(|c| c.0 == cot)
    }
    fn slide(&mut self, hien: Hien, ten: impl Into<String>, f: impl FnOnce(&mut Slide)) {
        let mut s = Slide { hien, tieu_de: ten.into(), bo: self.b.khoa.clone(), gop: if self.thang { Gop::Ngay } else { Gop::Thang }, ..Default::default() };
        f(&mut s);
        self.ra.slide.push(s);
    }
    fn o(&mut self, ten: impl Into<String>, so: &str, tinh: Tinh, don_vi: &str, loc: Option<LocDong>) {
        self.ra.o.push(OChon { ten: ten.into(), bo: self.b.khoa.clone(), so: so.into(), tinh, loc, don_vi: don_vi.into(), ..Default::default() });
    }
    /// Số cộng được theo ngày: cột + nhận xét, rồi so hai kỳ.
    fn theo_ngay(&mut self, ten: &str, so: &str, don_vi: &str) {
        let (s, d) = (so.to_string(), don_vi.to_string());
        let duoi = if self.thang { "theo ngày" } else { "theo tháng" };
        let tinh = if so.is_empty() { Tinh::Dem } else { Tinh::Tong };
        self.slide(Hien::CotNhanXet, format!("{ten} {duoi}"), |x| (x.so, x.tinh, x.don_vi, x.ba_muc) = (s.clone(), tinh, d.clone(), true));
        if self.b.so_dong_truoc > 0 {
            let hien = if self.thang { Hien::Duong } else { Hien::BangBieuDo };
            self.slide(hien, format!("{ten}: so hai kỳ"), |x| (x.so, x.tinh, x.don_vi, x.so_sanh) = (s, tinh, d, true));
        }
    }
    fn theo_nhom(&mut self, hien: Hien, ten: impl Into<String>, cot: &str, don_vi: &str) {
        if self.co(cot) {
            let so_sanh = hien == Hien::BangBieuDo;
            self.slide(hien, ten, |x| (x.gop, x.don_vi, x.so_sanh) = (Gop::Cot(cot.into()), don_vi.into(), so_sanh));
        }
    }
}

fn loc(cot: &str, gt: &[&str]) -> Option<LocDong> {
    Some(LocDong { cot: cot.into(), gia_tri: gt.iter().map(|g| g.to_string()).collect() })
}

/// `don_vi`: đơn vị của cột tổng (Năng Lượng); `tong`: tên cột tổng.
pub fn cho_bo(b: &BoSo, bang: &Bang, ky: KyBaoCao, tong: Option<(&str, &str)>) -> GoiYBo {
    let mut t = Tao { b, thang: ky.la_thang(), ra: GoiYBo { slide: vec![], o: vec![], du: false } };
    if b.so_dong == 0 {
        return t.ra;
    }
    if let Some((cot, dv)) = tong {
        t.o(&b.ten, cot, Tinh::Tong, dv, None);
        t.theo_ngay(&b.ten, cot, dv);
        return t.ra;
    }
    match b.khoa.as_str() {
        "baotri.viec" => {
            t.o("Bảo trì đã làm", "", Tinh::Dem, "lượt", loc("Tình trạng", &["Đã làm"]));
            t.o("Bảo trì trễ hạn", "", Tinh::Dem, "lượt", loc("Tình trạng", &["Trễ hạn"]));
            t.theo_nhom(Hien::Tron, "Tình trạng bảo trì", "Tình trạng", "lượt");
            let l = loc("Tình trạng", &["Trễ hạn"]);
            if bang.dong.iter().any(|d| d.iter().any(|x| x == "Trễ hạn")) {
                t.slide(Hien::ThanhNgang, "Trễ hạn theo nhóm thiết bị", |x| (x.gop, x.loc, x.don_vi) = (Gop::Cot("Nhóm".into()), l.clone(), "lượt".into()));
                t.slide(Hien::Bang, "Thiết bị trễ hạn bảo trì", |x| {
                    x.cot = ["ID thiết bị", "Tên thiết bị", "Nhóm", "Ngày", "Trễ (ngày)"].map(String::from).to_vec();
                    (x.xep, x.giam, x.loc, x.don_vi) = ("Trễ (ngày)".into(), true, l, "ngày".into());
                });
            }
        }
        "suachua.phieu" => {
            t.o("Phiếu sửa chữa", "", Tinh::Dem, "phiếu", None);
            t.theo_nhom(Hien::Tron, "Phiếu sửa chữa theo hạng mục", "HẠNG MỤC", "phiếu");
            t.theo_nhom(Hien::ThanhNgang, "Phiếu sửa chữa theo trạng thái", "TRẠNG THÁI", "phiếu");
            t.theo_nhom(Hien::ThanhNgang, "Báo sửa nhiều nhất", "ĐỐI TƯỢNG", "phiếu");
            if b.so_dong_truoc > 0 {
                t.theo_nhom(Hien::BangBieuDo, "Phiếu sửa chữa: so hai kỳ", "HẠNG MỤC", "phiếu");
            }
        }
        "events.tiec" => {
            t.o("Tiệc", "", Tinh::Dem, "tiệc", None);
            t.o("Khách", "SỐ KHÁCH", Tinh::Tong, "khách", None);
            t.theo_ngay("Số tiệc", "", "tiệc");
            t.theo_nhom(Hien::Tron, "Tiệc theo sảnh", "SẢNH", "tiệc");
        }
        "vattu.nhap_xuat" => {
            t.o("Lượt xuất vật tư", "", Tinh::Dem, "lượt", loc("Việc", &["Xuất"]));
            if bang.dong.iter().any(|d| d.iter().any(|x| x == "Xuất")) {
                // Mỗi vật tư một đơn vị tính nên đếm lượt, không cộng số lượng
                t.slide(Hien::ThanhNgang, "Vật tư xuất nhiều lượt nhất", |x| (x.gop, x.loc, x.don_vi) = (Gop::Cot("Tên vật tư".into()), loc("Việc", &["Xuất"]), "lượt".into()));
            }
            t.theo_nhom(Hien::Tron, "Nhập, xuất, chuyển kho", "Việc", "lượt");
        }
        "vattu.ton" => {
            t.o("Vật tư đã hết", "", Tinh::Dem, "loại", loc("Tình trạng", &["Hết"]));
            t.theo_nhom(Hien::Tron, "Tình trạng vật tư", "Tình trạng", "loại");
            if bang.dong.iter().any(|d| d.iter().any(|x| x == "Hết" || x == "Sắp hết")) {
                t.slide(Hien::Bang, "Vật tư đã hết, sắp hết", |x| {
                    x.cot = ["Mã", "Tên vật tư", "Đơn vị tính", "Còn", "Mức tối thiểu", "Tình trạng"].map(String::from).to_vec();
                    (x.xep, x.loc) = ("Còn".into(), loc("Tình trạng", &["Hết", "Sắp hết"]));
                });
            }
        }
        "hoso.danh_sach" => {
            t.o("Hồ sơ hết hạn", "", Tinh::Dem, "hồ sơ", loc("NHÓM HẠN", &["Hết hạn"]));
            t.theo_nhom(Hien::Tron, "Tình trạng hồ sơ", "NHÓM HẠN", "hồ sơ");
            if bang.dong.iter().any(|d| d.iter().any(|x| x == "Hết hạn" || x == "Sắp hết hạn")) {
                t.slide(Hien::Bang, "Hồ sơ hết hạn, sắp hết hạn", |x| {
                    x.cot = ["DANH MỤC", "LOẠI", "HIỆU LỰC ĐẾN", "TÌNH TRẠNG"].map(String::from).to_vec();
                    (x.xep, x.loc) = ("HIỆU LỰC ĐẾN".into(), loc("NHÓM HẠN", &["Hết hạn", "Sắp hết hạn"]));
                });
            }
        }
        _ => chung(&mut t, bang),
    }
    t.ra
}

/// So sánh chéo: các cách so sánh đã chọn, mỗi bên một ô số.
pub fn cho_so_sanh(c: &Cheo, ky: KyBaoCao) -> GoiYBo {
    let [_, a, b, _] = c.ten_cot();
    let o = |ten: String, x: &Ben| OChon { so: ten.clone(), ten, bo: c.khoa(), tinh: if x.tinh == Tinh::TrungBinh { Tinh::TrungBinh } else { Tinh::Tong }, don_vi: x.don_vi.clone(), ..Default::default() };
    GoiYBo { slide: c.slide(ky), o: vec![o(a, &c.a), o(b, &c.b)], du: true }
}

/// Thẻ tự tạo, bảng bất kỳ: nhìn loại cột.
fn chung(t: &mut Tao, bang: &Bang) {
    let ten = t.b.ten.clone();
    t.o(&ten, "", Tinh::Dem, "dòng", None);
    let so = bang.cot.iter().find(|c| c.1 == LoaiCot::So).map(|c| c.0.clone());
    if bang.cot_ngay().is_some() {
        match &so {
            Some(s) => {
                t.o(format!("{ten}: {}", s.to_lowercase()), s, Tinh::Tong, "", None);
                t.theo_ngay(&format!("{ten}: {}", s.to_lowercase()), s, "");
            }
            None => t.theo_ngay(&format!("{ten}: số dòng"), "", "dòng"),
        }
    }
    // Cột chữ lặp lại vài giá trị thì gộp được thành nhóm
    let nhom = bang.cot.iter().enumerate().filter(|(_, c)| c.1 == LoaiCot::Chu).find(|(i, _)| {
        let mut gt: Vec<&str> = bang.dong.iter().filter_map(|d| d.get(*i)).map(|s| s.trim()).filter(|s| !s.is_empty()).collect();
        let n = gt.len();
        gt.sort_unstable();
        gt.dedup();
        (2..=12).contains(&gt.len()) && n >= gt.len() * 2
    });
    if let Some((_, c)) = nhom {
        t.theo_nhom(Hien::Tron, format!("{ten} theo {}", c.0.to_lowercase()), &c.0, "dòng");
    }
    if t.ra.slide.is_empty() {
        let cot = bang.cot.iter().take(6).map(|c| c.0.clone()).collect();
        t.slide(Hien::Bang, ten, |x| x.cot = cot);
    }
}

/// Bìa, ô số, rồi các slide của từng bộ số.
pub fn bao_cao(ky: KyBaoCao, bo: &[GoiYBo], moi_bo: usize) -> Vec<Slide> {
    let mut ra = vec![Slide { hien: Hien::Bia, tieu_de: "Báo cáo vận hành".into(), phu: ky.ten(), ..Default::default() }];
    // Mỗi bộ một ô trước, còn chỗ mới lấy ô thứ hai
    let nhieu = bo.iter().map(|b| b.o.len()).max().unwrap_or(0);
    let o: Vec<OChon> = (0..nhieu).flat_map(|i| bo.iter().filter_map(move |b| b.o.get(i).cloned())).take(8).collect();
    if !o.is_empty() {
        ra.push(Slide { hien: Hien::OSo, tieu_de: "Tổng quan".into(), o, ..Default::default() });
    }
    ra.extend(bo.iter().flat_map(|b| b.slide.iter().take(if b.du { SLIDE_TOI_DA } else { moi_bo }).cloned()));
    ra.truncate(SLIDE_TOI_DA);
    danh_so(&mut ra);
    ra
}

/// Bìa rồi các trang, mỗi trang nhiều biểu đồ.
pub fn tong_hop(ky: KyBaoCao, bo: &[GoiYBo]) -> Vec<Slide> {
    let het: Vec<Slide> = bo.iter().flat_map(|b| b.slide.iter().cloned()).collect();
    let o: Vec<OChon> = bo.iter().filter_map(|b| b.o.first().cloned()).collect();
    let mut ra = vec![Slide { hien: Hien::Bia, tieu_de: "Báo cáo vận hành".into(), phu: ky.ten(), ..Default::default() }];
    for (i, con) in super::kieu::con_tu(&het, 12).chunks(4).enumerate() {
        let o = o.chunks(5).nth(i).unwrap_or_default().to_vec();
        ra.push(Slide { hien: Hien::Nhieu, tieu_de: if i == 0 { "Trang tổng hợp".into() } else { format!("Trang tổng hợp ({})", i + 1) }, o, con: con.to_vec(), ..Default::default() });
    }
    danh_so(&mut ra);
    ra
}

/// Bìa rồi các slide có điểm cần chú ý: ngày từ 1,5 lần trung bình, danh sách trễ hạn, hết hạn, hết hàng.
pub fn bat_thuong(ky: KyBaoCao, bo: &[GoiYBo], can_chu_y: impl Fn(&Slide) -> bool) -> Vec<Slide> {
    let mut ra = vec![Slide { hien: Hien::Bia, tieu_de: "Điểm bất thường".into(), phu: ky.ten(), ..Default::default() }];
    ra.extend(bo.iter().flat_map(|b| &b.slide).filter(|s| can_chu_y(s)).take(SLIDE_TOI_DA - 1).cloned());
    danh_so(&mut ra);
    ra
}

/// Thêm slide kế hoạch kỳ tiếp vào cuối, mỗi nhóm việc lấy lần lượt cho đều tới `toi_da` việc. Không có việc thì thôi.
pub fn them_ke_hoach(mut ra: Vec<Slide>, ky: KyBaoCao, nhom: &[Vec<ViecKH>], toi_da: usize) -> Vec<Slide> {
    let dai = nhom.iter().map(Vec::len).max().unwrap_or(0);
    let mut lay: Vec<(usize, usize)> = (0..dai).flat_map(|i| (0..nhom.len()).filter(move |j| i < nhom[*j].len()).map(move |j| (j, i))).take(toi_da).collect();
    if lay.is_empty() {
        return ra;
    }
    lay.sort_unstable();
    let nen = Slide { tieu_de: ten_ke_hoach(ky), ..Default::default() };
    let moi = slide_ke_hoach(&nen, lay.into_iter().map(|(j, i)| nhom[j][i].clone()).collect());
    ra.truncate(SLIDE_TOI_DA - moi.len());
    ra.extend(moi);
    danh_so(&mut ra);
    ra
}

fn danh_so(s: &mut [Slide]) {
    for (i, s) in s.iter_mut().flat_map(|s| {
        let Slide { id, con, .. } = s;
        std::iter::once(id).chain(con.iter_mut().map(|c| &mut c.id))
    }).enumerate() {
        *s = i as u32 + 1;
    }
}
