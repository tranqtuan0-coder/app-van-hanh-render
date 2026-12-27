//! "+ Slide mẫu": xem từng loại slide theo kiểu đang chọn (số trong hình là số mẫu), bấm là thêm.

use leptos::prelude::*;

use super::chung::*;
use super::trang_thai::Soan;
use crate::bao_cao::kieu::*;
use crate::bao_cao::ve::kieu_slide::KIEU;
use crate::components::ui::{Dialog, DialogSize};

const LOAI: [(Hien, &str); 14] = [
    (Hien::Bia, "Bìa"),
    (Hien::OSo, "Ô số"),
    (Hien::CotNhanXet, "Cột + nhận xét"),
    (Hien::Cot, "Cột"),
    (Hien::Duong, "Đường, so hai kỳ"),
    (Hien::Vung, "Vùng"),
    (Hien::Tron, "Tròn"),
    (Hien::ThanhNgang, "Thanh ngang"),
    (Hien::Bang, "Bảng"),
    (Hien::BangBieuDo, "Bảng + biểu đồ"),
    (Hien::Nhieu, "Nhiều biểu đồ"),
    (Hien::TruocSau, "Ảnh"),
    (Hien::KeHoach, "Kế hoạch kỳ tiếp"),
    (Hien::Trong, "Trống, tự dựng"),
];

/// Slide và số để vẽ hình mẫu.
fn mau(h: Hien) -> (Slide, KetQua) {
    let chu = |v: &[&str]| v.iter().map(|x| x.to_string()).collect::<Vec<_>>();
    let chuoi = |ten: &str, v: &[f64]| Chuoi { ten: ten.into(), so: v.iter().map(|x| Some(*x)).collect() };
    let ngay = [42.0, 55.0, 48.0, 61.0, 70.0, 52.0, 58.0, 66.0, 49.0, 74.0, 63.0, 57.0];
    let nhan: Vec<String> = (1..=12).map(|i| i.to_string()).collect();
    let nx = chu(&["Tổng 695", "Trung bình 58 mỗi ngày", "Cao nhất ngày 10: 74"]);
    let theo_ngay = || KetQua { nhan: nhan.clone(), chuoi: vec![chuoi("Kỳ này", &ngay)], trung_binh: Some(57.9), nhan_xet: nx.clone(), ..Default::default() };
    let theo_nhom = || KetQua { nhan: chu(&["Nhóm A", "Nhóm B", "Nhóm C", "Nhóm D"]), chuoi: vec![chuoi("Kỳ này", &[42.0, 28.0, 18.0, 12.0])], ..Default::default() };
    let s = |ten: &str| Slide { id: 1, hien: h, tieu_de: ten.into(), ..Default::default() };
    match h {
        Hien::Bia => (Slide { phu: "Dòng phụ".into(), ..s("Tên báo cáo") }, KetQua::default()),
        Hien::OSo => (s("Tổng quan"), KetQua { o: [("Số liệu 1", "1.250"), ("Số liệu 2", "86"), ("Số liệu 3", "342"), ("Số liệu 4", "17")].map(|(t, v)| OKetQua { ten: t.into(), so: v.into(), phu: "+4% so với kỳ trước".into() }).to_vec(), nhan_xet: nx, ..Default::default() }),
        Hien::Duong => (s("So hai kỳ"), KetQua { chuoi: vec![chuoi("Kỳ trước", &ngay.map(|x| x * 0.8 + 6.0)), chuoi("Kỳ này", &ngay)], ..theo_ngay() }),
        Hien::Tron => (s("Theo nhóm"), theo_nhom()),
        Hien::ThanhNgang => (s("Theo nhóm"), theo_nhom()),
        Hien::Bang => (s("Danh sách"), KetQua { dau: vec![("Tên".into(), false), ("Ngày".into(), false), ("Số lượng".into(), true)], dong: (1..=6).map(|i| chu(&[&format!("Mục {i}"), &format!("{:02}/12", i * 3), &format!("{}", i * 12)])).collect(), tong_dong: 6, ..Default::default() }),
        Hien::BangBieuDo => {
            let k = theo_nhom();
            let mut dong: Vec<Vec<String>> = k.nhan.iter().zip([42, 28, 18, 12]).zip([36, 30, 15, 14]).map(|((n, a), b)| chu(&[n, &b.to_string(), &a.to_string()])).collect();
            dong.push(chu(&["Tổng", "95", "100"]));
            (s("So hai kỳ theo nhóm"), KetQua { chuoi: vec![chuoi("Kỳ trước", &[36.0, 30.0, 15.0, 14.0]), chuoi("Kỳ này", &[42.0, 28.0, 18.0, 12.0])], dau: vec![("Nhóm".into(), false), ("Kỳ trước".into(), true), ("Kỳ này".into(), true)], tong_dong: dong.len(), dong, ..k })
        }
        Hien::Nhieu => {
            let con = [Hien::Cot, Hien::Tron, Hien::ThanhNgang, Hien::Duong];
            (Slide { con: con.iter().enumerate().map(|(i, h)| Slide { id: i as u32 + 2, hien: *h, tieu_de: format!("Biểu đồ {}", i + 1), ..Default::default() }).collect(), ..s("Trang tổng hợp") }, KetQua { con: vec![theo_ngay(), theo_nhom(), theo_nhom(), theo_ngay()], ..Default::default() })
        }
        Hien::KeHoach => (Slide { viec: (1..=5).map(|i| ViecKH { viec: format!("Việc {i}"), luc: format!("{:02}/01", i * 4), ai: format!("Người {i}"), ..Default::default() }).collect(), ..s("Kế hoạch kỳ tiếp") }, KetQua::default()),
        Hien::Trong => (s("Tiêu đề"), KetQua::default()),
        Hien::TruocSau => (s("Hình ảnh"), KetQua::default()),
        _ => (s("Theo ngày"), theo_ngay()),
    }
}

/// `chon` nhận loại slide và kiểu riêng (`None` = theo báo cáo).
#[component]
pub fn HopMau(soan: Soan, on_dong: Callback<()>, chon: Callback<(Hien, Option<u8>)>) -> impl IntoView {
    let nen = soan.noi.with_untracked(|n| NoiDung { slide: vec![], ..n.clone() });
    let kieu_bc = nen.kieu;
    let nen = StoredValue::new(nen);
    let kieu = RwSignal::new(0u8);
    let ds = Signal::stored(std::iter::once(("0".to_string(), "Theo báo cáo".to_string())).chain(KIEU.iter().map(|k| (k.0.to_string(), format!("{}. {}", k.0, k.1)))).collect::<Vec<_>>());
    let rieng = move || Some(kieu.get()).filter(|k| *k > 0);
    view! {
        <Dialog title="Thêm slide mẫu" on_close=on_dong size=DialogSize::Wide>
            <div class="flex flex-col gap-3 p-4 md:p-5">
                <div class="w-64"><OChonTen nhan="Kiểu" gia=Signal::derive(move || kieu.get().to_string()) ds on=Callback::new(move |v: String| kieu.set(v.parse().unwrap_or(0))) /></div>
                <div class="grid max-h-[62dvh] grid-cols-2 gap-3 overflow-y-auto lg:grid-cols-3" data-testid="slide-mau">
                    {LOAI.into_iter().map(|(h, ten)| {
                        let (s, k) = mau(h);
                        let hinh = move || nen.with_value(|n| {
                            let so = rieng().unwrap_or_else(|| n.kieu_loai.get(&h).copied().unwrap_or(kieu_bc));
                            anh(n, &Slide { kieu: Some(so), ..s.clone() }, &k, 1)
                        });
                        view! {
                            <button type="button" class="cursor-pointer rounded-lg border-2 border-ui-line p-1 text-left hover:border-ui-accent-2" data-hien=format!("{h:?}") on:click=move |_| { on_dong.run(()); chon.run((h, kieu.get_untracked().ne(&0).then(|| kieu.get_untracked()))) }>
                                <div class="overflow-hidden rounded-md" aria-hidden="true" inner_html=hinh></div>
                                <span class="mt-1 block px-1 text-sm font-semibold">{ten}</span>
                            </button>
                        }
                    }).collect_view()}
                </div>
            </div>
        </Dialog>
    }
}
