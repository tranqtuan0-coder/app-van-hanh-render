//! Trạng thái và mẩu giao diện dùng chung cho sáu bước của màn Thêm thẻ.

use leptos::prelude::*;
use serde::{Deserialize, Serialize};

use crate::components::nhieu_bang::NhieuBang;
use crate::the_moi::api::{LuuThe, TheQuanLy};
use crate::the_moi::giao_dien::chung::{nhan, NUT_NHO};
use crate::the_tu_tao::mau::dong_mau;
use crate::the_tu_tao::tinh::{bang_gom, tinh_so, viet_ket_qua, DongNgay};
use crate::the_tu_tao::{Dong, LoaiO, Noi, TheTuTao};

pub const KHUNG: &str = "rounded-xl border border-ui-line bg-ui-surface p-4 md:p-5";
pub const KHUNG_GOI_Y: &str = "rounded-xl border border-ui-count-2-ink/25 bg-ui-warn-bg/50 p-4 md:p-5";
pub const KHUNG_XANH: &str = "rounded-xl border border-ui-accent/25 bg-ui-accent-bg-soft p-4 md:p-5";
pub const TIEU_DE: &str = "m-0 mb-3 text-base font-bold text-ui-ink";
#[cfg(feature = "hydrate")]
const NHAP: &str = "the-moi-nhap";

/// Dữ liệu của thẻ đang ở đâu trước khi tạo thẻ.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub enum CoSan {
    #[default]
    Chua,
    Sheet,
    Excel,
}

/// Mọi thứ đang điền; cũng là nội dung của "Lưu nháp".
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct DangTao {
    pub l: LuuThe,
    /// Tên mẫu đã chọn ở bước 1
    pub mau: String,
    pub co: CoSan,
    /// Vài dòng thật của file đã đưa vào, để xem trước đúng dữ liệu của người dùng
    pub that: Vec<Dong>,
    /// Các tiêu đề cột của Google Sheet đang ghép
    pub cot: Vec<String>,
}

#[derive(Clone, Copy)]
pub struct Tao {
    pub d: RwSignal<DangTao>,
    /// Thẻ trước khi sửa; `None` = đang thêm mới
    pub goc: StoredValue<Option<TheQuanLy>>,
    pub buoc: RwSignal<usize>,
    /// Bước xa nhất đã tới
    pub xa: RwSignal<usize>,
    /// Khung chọn file ở bước 1 (và để đưa dữ liệu vào), khung chọn tab ở bước Nơi lưu
    pub tep: NhieuBang,
    pub tab: NhieuBang,
}

impl Tao {
    /// Số của thẻ đang sửa; 0 = thêm mới.
    pub fn so(&self) -> i32 {
        self.goc.with_value(|g| g.as_ref().map_or(0, |g| g.so))
    }

    pub fn moi(goc: Option<TheQuanLy>) -> Self {
        let sua = goc.is_some();
        let l = match &goc {
            Some(t) => LuuThe { so: t.so, ban: t.ban, the: t.the.clone(), mau: t.mau.clone(), vi_tri: t.vi_tri, vai_tro: t.vai_tro.clone(), vai_tro_nhap: t.vai_tro_nhap.clone(), ..Default::default() },
            None => {
                let g = crate::giao_dien::dang();
                let da = g.the_moi.len();
                let het = || ["ADMIN", "EDITOR", "VIEWER"].map(String::from).to_vec();
                LuuThe {
                    mau: crate::giao_dien::MAU_THE_MOI[da % crate::giao_dien::MAU_THE_MOI.len()].into(),
                    vi_tri: crate::components::nav::card_order(&[]).len(),
                    vai_tro: het(),
                    vai_tro_nhap: het(),
                    ..Default::default()
                }
            }
        };
        let cot = l.the.noi.ghep.values().cloned().collect();
        Tao {
            d: RwSignal::new(DangTao { co: if l.the.noi.co_sheet() { CoSan::Sheet } else { CoSan::Chua }, l, cot, ..Default::default() }),
            goc: StoredValue::new(goc),
            buoc: RwSignal::new(0),
            xa: RwSignal::new(if sua { 5 } else { 0 }),
            tep: NhieuBang::default(),
            tab: NhieuBang::default(),
        }
    }

    pub fn dang_sua(&self) -> bool {
        self.goc.with_value(|g| g.is_some())
    }

    /// Đọc thẻ đang tạo (theo dõi thay đổi).
    pub fn the<T>(&self, f: impl FnOnce(&TheTuTao) -> T) -> T {
        self.d.with(|d| f(&d.l.the))
    }

    pub fn sua(&self, f: impl FnOnce(&mut TheTuTao)) {
        self.d.update(|d| f(&mut d.l.the));
    }

    /// Thêm ô vào cuối. Mã không trùng ô cũ vừa bỏ: dữ liệu cũ ghi theo mã.
    pub fn them_o(&self, mut o: crate::the_tu_tao::O) {
        let cu: Vec<String> = self.goc.with_value(|g| g.iter().flat_map(|g| g.the.o.iter().map(|o| o.ma.clone()).chain(g.co_du_lieu.clone())).collect());
        self.sua(|t| {
            o.ma = t.ma_moi("o", &cu);
            t.o.push(o);
        });
    }

    /// Kiểm khi bấm Tiếp. Bước chưa tới thì chưa báo lỗi của bước đó.
    pub fn kiem(&self, buoc: usize) -> Result<(), String> {
        let mut t = self.d.with_untracked(|d| d.l.the.clone());
        if buoc == 0 && t.ten.trim().is_empty() {
            return Err("Đặt tên thẻ trước.".into());
        }
        if buoc == 0 && t.o.is_empty() {
            return Err("Chọn một mẫu, hoặc bấm Tự tạo từ đầu.".into());
        }
        if buoc < 2 {
            t.noi = Noi::default();
        }
        if buoc == 0 { Ok(()) } else { t.sach().map(|_| ()) }
    }

    pub fn dong_xem(&self) -> Vec<Dong> {
        self.d.with(|d| if d.that.is_empty() { dong_mau(&d.l.the) } else { d.that.clone() })
    }
}

pub fn luu_nhap(d: &DangTao) -> bool {
    #[cfg(feature = "hydrate")]
    {
        let kho = window().local_storage().ok().flatten();
        leptos::serde_json::to_string(d).ok().zip(kho).is_some_and(|(c, k)| k.set_item(NHAP, &c).is_ok())
    }
    #[cfg(not(feature = "hydrate"))]
    {
        let _ = d;
        false
    }
}

pub fn doc_nhap() -> Option<DangTao> {
    #[cfg(feature = "hydrate")]
    {
        let c = window().local_storage().ok().flatten()?.get_item(NHAP).ok().flatten()?;
        leptos::serde_json::from_str(&c).ok()
    }
    #[cfg(not(feature = "hydrate"))]
    None
}

pub fn bo_nhap() {
    #[cfg(feature = "hydrate")]
    if let Some(k) = window().local_storage().ok().flatten() {
        let _ = k.remove_item(NHAP);
    }
}

/// "Hướng dẫn bước này": các việc cần làm, theo thứ tự.
pub fn huong_dan(viec: &[&'static str]) -> impl IntoView + use<> {
    view! {
        <section class=KHUNG data-testid="huong-dan">
            <h3 class=TIEU_DE>"Hướng dẫn bước này"</h3>
            <ol class="m-0 flex list-decimal flex-col gap-1.5 pl-5 text-sm text-ui-ink-2">{viec.iter().map(|v| view! { <li>{*v}</li> }).collect_view()}</ol>
        </section>
    }
}

/// Một dòng gợi ý: tên, giải thích, nút bên phải.
pub fn dong_goi_y(ten: String, giai_thich: String, nut: impl IntoView) -> impl IntoView {
    view! {
        <li class="flex items-center justify-between gap-3 border-t border-ui-line py-2.5">
            <span class="min-w-0"><b class="block text-sm">{ten}</b><span class="block text-[0.8125rem] text-ui-muted">{giai_thich}</span></span>
            {nut}
        </li>
    }
}

pub fn nut_them(bam: impl Fn() + 'static) -> impl IntoView {
    view! { <button type="button" class=format!("{NUT_NHO} shrink-0") data-testid="them-goi-y" on:click=move |_| bam()>"+ Thêm"</button> }
}

pub fn da_them(bo: impl Fn() + 'static) -> impl IntoView {
    view! {
        <span class="flex shrink-0 items-center gap-2">
            <span class="rounded-full bg-ui-beo-bg px-2 py-0.5 text-xs font-semibold text-ui-beo-ink">"✓ Đã thêm"</span>
            <button type="button" class=NUT_NHO on:click=move |_| bo()>"Bỏ"</button>
        </span>
    }
}

/// Bảng xem trước theo các ô và ô tự tính của thẻ.
pub fn bang_mau(t: &TheTuTao, ds: &[Dong]) -> impl IntoView + use<> {
    let cot: Vec<(String, String, LoaiO)> = t.o.iter().map(|o| (o.ma.clone(), o.ten.clone(), o.loai)).chain(t.tinh_dong.iter().map(|x| (x.ma.clone(), x.ten.clone(), LoaiO::So))).collect();
    let canh = |l: LoaiO| if l == LoaiO::So { "text-right tabular-nums" } else { "text-left" };
    view! {
        <div class="overflow-x-auto" data-testid="bang-mau">
            <table class="w-full border-collapse text-[0.8125rem]">
                <thead class="text-xs text-ui-muted"><tr>{cot.iter().map(|c| view! { <th scope="col" class=format!("whitespace-nowrap border-b border-ui-line px-2.5 py-2 font-semibold {}", canh(c.2))>{c.1.clone()}</th> }).collect_view()}</tr></thead>
                <tbody>{ds.iter().take(3).map(|d| view! {
                    <tr class="border-t border-ui-line-soft">{cot.iter().map(|c| {
                        let v = t.hien(&c.0, d);
                        let v = if c.2 == LoaiO::Chon && !v.is_empty() { nhan(v) } else { v.into_any() };
                        view! { <td class=format!("px-2.5 py-2 {}", canh(c.2))>{v}</td> }
                    }).collect_view()}</tr>
                }).collect_view()}</tbody>
            </table>
        </div>
    }
}

/// (tên, số) của mọi số ở Tổng quan, tính trên các dòng xem trước. Số của thẻ khác chưa có ở đây nên ghi "…".
pub fn so_mau(t: &TheTuTao, ds: &[Dong]) -> Vec<(String, String)> {
    let dn: Vec<DongNgay> = ds.iter().map(|d| DongNgay { ngay: "2026-12-20", d }).collect();
    t.so.iter()
        .map(|s| {
            let v = if s.trang_khac.is_some() { "…".to_string() } else { viet_ket_qua(s, tinh_so(t, s, dn.iter(), ("2026-12-01", "2026-12-31"), "2026-12-20")) };
            (s.ten.clone(), v)
        })
        .collect()
}

/// Bảng gom xem trước: (tiêu đề, các hàng).
pub fn gom_mau(t: &TheTuTao, ds: &[Dong]) -> (Vec<String>, Vec<Vec<String>>) {
    let dn: Vec<DongNgay> = ds.iter().map(|d| DongNgay { ngay: "2026-12-20", d }).collect();
    let so: Vec<_> = t.so.iter().filter(|s| s.trang_khac.is_none()).collect();
    let hang = bang_gom(t, &dn, ("2026-12-01", "2026-12-31"), "2026-12-20");
    (
        std::iter::once(t.ten_o(&t.gom).to_string()).chain(so.iter().map(|s| s.ten.clone())).collect(),
        hang.into_iter().map(|(ten, v)| std::iter::once(ten).chain(so.iter().zip(v).map(|(s, v)| viet_ket_qua(s, v))).collect()).collect(),
    )
}
