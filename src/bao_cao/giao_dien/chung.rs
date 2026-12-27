//! Phần dùng chung: chọn kỳ, ô chọn, ảnh slide, đổi kỳ, xóa.

use leptos::prelude::*;
use leptos_router::hooks::use_navigate;

use crate::bao_cao::api::{baocao_ky_moi, baocao_xoa};
use crate::bao_cao::kieu::*;
use crate::bao_cao::ve;
pub use crate::components::ui::form_chung::*;
use crate::components::ui::{err_text, Dialog, DialogActions, CHON};

pub const KHOI: &str = "rounded-xl border border-ui-line bg-ui-surface p-3 md:p-4";
/// Nút trên đầu trang, gọn để cả hàng vừa một dòng.
pub const NUT_DAU: &str = "h-10 whitespace-nowrap rounded-lg border border-ui-line-strong bg-ui-surface px-2.5 text-[0.8125rem] text-ui-ink hover:bg-ui-chip-soft disabled:opacity-40";
pub const TEN_KHOI: &str = "m-0 text-base font-bold";

pub fn anh(n: &NoiDung, s: &Slide, k: &KetQua, so_trang: usize) -> String {
    ve::svg::svg(&ve::ve(n, s, k, so_trang))
}

/// Nút trong nhóm chọn một: đang chọn thì đậm màu.
pub fn lop_chon(chon: bool) -> &'static str {
    if chon {
        "h-9 whitespace-nowrap rounded-lg border border-ui-accent-2 bg-ui-accent-2 px-3 text-[0.8125rem] font-semibold text-ui-surface"
    } else {
        "h-9 whitespace-nowrap rounded-lg border border-ui-line-strong bg-ui-surface px-3 text-[0.8125rem] text-ui-ink hover:bg-ui-chip-soft"
    }
}

/// Ô chọn có danh sách thay đổi được. `ds` = (giá trị, chữ hiện).
#[component]
pub fn OChonTen(#[prop(into)] nhan: String, #[prop(into)] gia: Signal<String>, #[prop(into)] ds: Signal<Vec<(String, String)>>, on: Callback<String>) -> impl IntoView {
    view! {
        <label class="block min-w-0">
            <span class=NHAN>{nhan}</span>
            <select class=format!("{CHON} w-full max-w-none") on:change=move |e| on.run(event_target_value(&e))>
                {move || {
                    let g = gia.get();
                    ds.get().into_iter().map(|(k, t)| view! { <option value=k.clone() selected=k == g>{t}</option> }).collect_view()
                }}
            </select>
        </label>
    }
}

#[component]
pub fn ChonKy(ky: RwSignal<KyBaoCao>, so_voi: RwSignal<SoVoi>) -> impl IntoView {
    let nam = ky.get_untracked().nam;
    let loai = move |l: &'static str| match ky.get().loai {
        LoaiKy::Thang(_) => l == "t",
        LoaiKy::Quy(_) => l == "q",
        LoaiKy::Nam => l == "n",
    };
    // Đổi loại kỳ thì lấy kỳ chứa kỳ đang chọn
    let doi = move |l: &'static str| {
        ky.update(|k| {
            let cuoi = *k.thang().end();
            k.loai = match l {
                "t" => LoaiKy::Thang(cuoi),
                "q" => LoaiKy::Quy(cuoi.div_ceil(3)),
                _ => LoaiKy::Nam,
            }
        })
    };
    let nut = move |l: &'static str, t: &'static str| view! { <button type="button" class=move || lop_chon(loai(l)) aria-pressed=move || loai(l).to_string() on:click=move |_| doi(l)>{t}</button> };
    let ds_ky = Signal::derive(move || match ky.get().loai {
        LoaiKy::Thang(_) => (1..=12).map(|m| (format!("t{m}"), format!("Tháng {m}"))).collect(),
        LoaiKy::Quy(_) => (1..=4).map(|q| (format!("q{q}"), format!("Quý {q}"))).collect(),
        LoaiKy::Nam => vec![],
    });
    view! {
        <div class="flex flex-wrap items-end gap-2 md:gap-3">
            <div class="flex gap-1">{nut("t", "Tháng")}{nut("q", "Quý")}{nut("n", "Năm")}</div>
            {move || (ky.get().loai != LoaiKy::Nam).then(|| view! {
                <div class="w-28"><OChonTen nhan="Kỳ" gia=Signal::derive(move || ky.get().ma()) ds=ds_ky on=Callback::new(move |v: String| ky.update(|k| *k = KyBaoCao::tu_ma(&v, k.nam).unwrap_or(*k))) /></div>
            })}
            <div class="w-24">
                <OChonTen nhan="Năm" gia=Signal::derive(move || ky.get().nam.to_string()) ds=Signal::derive(move || (nam - 5..=nam + 2).map(|n| (n.to_string(), n.to_string())).collect()) on=Callback::new(move |v: String| ky.update(|k| k.nam = v.parse().unwrap_or(k.nam))) />
            </div>
            <div class="w-44">
                <OChonTen
                    nhan="So sánh với"
                    gia=Signal::derive(move || SO_VOI.iter().position(|s| s.0 == so_voi.get()).unwrap_or(0).to_string())
                    ds=Signal::derive(|| SO_VOI.iter().enumerate().map(|(i, s)| (i.to_string(), s.1.to_string())).collect())
                    on=Callback::new(move |v: String| so_voi.set(v.parse::<usize>().ok().and_then(|i| SO_VOI.get(i)).map_or(SoVoi::KyTruoc, |s| s.0)))
                />
            </div>
        </div>
    }
}

/// Năm, tháng hiện tại theo máy người dùng.
fn thang_nay() -> (i32, u32) {
    #[cfg(feature = "hydrate")]
    {
        let d = web_sys::js_sys::Date::new_0();
        (d.get_full_year() as i32, d.get_month() + 1)
    }
    #[cfg(not(feature = "hydrate"))]
    (crate::components::ui::period::YEAR_MAX, 12)
}

/// Tạo báo cáo kỳ khác từ báo cáo có sẵn.
#[component]
pub fn DoiKy(id: String, ten: String, ky: KyBaoCao, so_voi: SoVoi, on_dong: Callback<()>) -> impl IntoView {
    // Thường là làm tiếp kỳ sau
    let sau = match ky.loai {
        LoaiKy::Thang(12) => KyBaoCao { loai: LoaiKy::Thang(1), nam: ky.nam + 1 },
        LoaiKy::Thang(m) => KyBaoCao { loai: LoaiKy::Thang(m + 1), ..ky },
        LoaiKy::Quy(4) => KyBaoCao { loai: LoaiKy::Quy(1), nam: ky.nam + 1 },
        LoaiKy::Quy(q) => KyBaoCao { loai: LoaiKy::Quy(q + 1), ..ky },
        LoaiKy::Nam => KyBaoCao { nam: ky.nam + 1, ..ky },
    };
    // Hộp này chỉ mở ở trình duyệt; máy chủ kiểm lại khi tạo
    let (nam, thang) = thang_nay();
    let (moi, so) = (RwSignal::new(if sau.chua_bat_dau(nam, thang) { ky.truoc() } else { sau }), RwSignal::new(so_voi));
    let chua = Memo::new(move |_| moi.get().chua_bat_dau(nam, thang));
    let di = use_navigate();
    let tao = Action::new(move |_: &()| baocao_ky_moi(id.clone(), moi.get_untracked(), so.get_untracked()));
    Effect::new(move |_| {
        if let Some(Ok(id)) = tao.value().get() {
            on_dong.run(());
            di(&format!("/bao-cao/{id}"), Default::default());
        }
    });
    let loi = Signal::derive(move || tao.value().get().and_then(Result::err).map(|e| err_text(&e)));
    view! {
        <Dialog title="Đổi kỳ" on_close=on_dong>
            <div class="flex flex-col gap-4 p-4 md:p-5">
                <p class="m-0 text-sm [overflow-wrap:anywhere]">{format!("Từ “{ten}”. Báo cáo {} vẫn giữ nguyên.", ky.ten())}</p>
                <ChonKy ky=moi so_voi=so />
                {move || chua.get().then(|| view! { <p class="m-0 rounded-lg bg-ui-warn-bg px-3 py-2 text-sm text-ui-warn-ink">{format!("{} chưa bắt đầu.", moi.get().ten())}</p> })}
                <CauLoi loi />
                <DialogActions>
                    <button type="button" class=NUT_PHU on:click=move |_| on_dong.run(())>"Hủy"</button>
                    <button type="button" data-main="" class=NUT_CHINH disabled=move || tao.pending().get() || chua.get() on:click=move |_| { tao.dispatch(()); }>
                        {move || if tao.pending().get() { "Đang tính số liệu…".to_string() } else { format!("Tạo báo cáo {}", moi.get().ten()) }}
                    </button>
                </DialogActions>
            </div>
        </Dialog>
    }
}

/// Hỏi rồi xóa thật các báo cáo.
#[component]
pub fn XoaBaoCao(id: Vec<String>, cau: String, on_dong: Callback<()>, on_xong: Callback<()>) -> impl IntoView {
    let xoa = Action::new(move |_: &()| baocao_xoa(id.clone()));
    Effect::new(move |_| {
        if let Some(Ok(_)) = xoa.value().get() {
            on_xong.run(());
        }
    });
    let loi = Signal::derive(move || xoa.value().get().and_then(Result::err).map(|e| err_text(&e)));
    view! { <HoiXoa tieu_de="Xóa báo cáo" noi_dung=cau ban=xoa.pending() loi on_dong on_xoa=Callback::new(move |_| { xoa.dispatch(()); }) /> }
}
