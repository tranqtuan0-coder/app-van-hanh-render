//! Khung của màn Thêm thẻ, Sửa thẻ: sáu bước, Lưu nháp, Quay lại, Tiếp, và lần lưu cuối.

use leptos::prelude::*;
use leptos_router::hooks::use_navigate;

use super::chung::*;
use super::{buoc_cac_o, buoc_cuoi, buoc_dau, buoc_noi, buoc_tep, buoc_tinh, DUONG};
use crate::components::toast::Toasts;
use crate::components::ui::err_text;
use crate::the_moi::api::*;
use crate::the_moi::giao_dien::chung::*;
use crate::the_tu_tao::{khoa, KieuNoi};

const BUOC: [&str; 6] = ["Theo dõi gì", "Các ô", "Nơi lưu", "Tính toán", "File, ảnh", "Trang chủ, quyền"];

#[component]
pub fn TrinhTao(goc: Option<TheQuanLy>) -> impl IntoView {
    let toasts = expect_context::<Toasts>();
    let t = Tao::moi(goc);
    let sua = t.dang_sua();
    let loi = RwSignal::new(None::<String>);
    // Bản nháp chỉ đọc được trên trình duyệt: đợi trang dựng xong mới xem
    let nhap = RwSignal::new(None::<DangTao>);
    Effect::new(move |_| {
        if !sua {
            nhap.set(doc_nhap());
        }
    });
    let hoi = RwSignal::new(None::<String>);
    let xong = RwSignal::new(None::<KetQuaLuu>);
    let luu = Action::new(move |dong_y: &bool| {
        let mut l = t.d.with_untracked(|d| d.l.clone());
        l.dong_y_xoa = *dong_y;
        if l.the.noi.kieu == KieuNoi::DocSheet {
            l.dua_vao.clear();
        }
        the_moi_luu(l)
    });
    let ban = luu.pending();
    Effect::new(move |_| match luu.value().get() {
        Some(Ok(r)) if r.ok => {
            bo_nhap();
            hoi.set(None);
            xong.set(Some(r));
        }
        Some(Ok(r)) => {
            hoi.set(None);
            loi.set(Some(r.message));
        }
        Some(Err(e)) => {
            hoi.set(None);
            loi.set(Some(err_text(&e)));
        }
        None => {}
    });
    let toi = move |b: usize| {
        loi.set(None);
        t.buoc.set(b);
        t.xa.update(|x| *x = (*x).max(b));
        crate::browser::cuon_len_dau("[data-testid=trinh-tao]");
    };
    let tiep = move || {
        let b = t.buoc.get_untracked();
        if let Err(c) = t.kiem(b) {
            loi.set(Some(c));
            return;
        }
        if b < 5 {
            return toi(b + 1);
        }
        loi.set(None);
        match mat_gi(t) {
            Some(c) => hoi.set(Some(c)),
            None => {
                luu.dispatch(false);
            }
        }
    };
    let navigate = StoredValue::new(use_navigate());
    let lui = move || match t.buoc.get_untracked() {
        0 => navigate.with_value(|n| n(&t.goc.with_value(|g| g.as_ref().map_or(DUONG.to_string(), |g| format!("{DUONG}&the={}", khoa(g.so)))), Default::default())),
        b => toi(b - 1),
    };
    // Lùi về thì đi thẳng; nhảy tới thì bước đang đứng phải điền đúng
    let di = move |i: usize| {
        let b = t.buoc.get_untracked();
        match if i > b { t.kiem(b) } else { Ok(()) } {
            Ok(()) => toi(i),
            Err(c) => loi.set(Some(c)),
        }
    };
    let thanh = move || BUOC.iter().enumerate().map(|(i, ten)| {
        let lop = move || match () {
            _ if t.buoc.get() == i => "bg-ui-accent-2 text-ui-surface",
            _ if i < t.xa.get() || (sua && i <= 5) => "bg-ui-beo-ink text-ui-surface",
            _ => "bg-ui-due-bg text-ui-ink-3",
        };
        view! {
            <li>
                <button type="button" class="flex items-center gap-2 text-sm font-semibold text-ui-ink disabled:text-ui-muted" disabled=move || { i > t.xa.get() } aria-current=move || (t.buoc.get() == i).then_some("step")
                    on:click=move |_| di(i)>
                    <span class=move || format!("grid size-7 shrink-0 place-items-center rounded-full text-[0.8125rem] {}", lop())>{move || if t.buoc.get() != i && (i < t.xa.get() || sua) { "✓".to_string() } else { (i + 1).to_string() }}</span>
                    <span class="max-md:sr-only">{*ten}</span>
                </button>
            </li>
        }
    }).collect_view();
    let chinh = view! {
        {move || nhap.get().map(|n| {
            let ten = n.l.the.ten.clone();
            view! {
                <div class="flex flex-wrap items-center gap-2 rounded-xl border border-ui-line bg-ui-surface px-4 py-2.5 text-sm" data-testid="co-nhap">
                    <span class="mr-auto">{format!("Có bản nháp: {}", if ten.is_empty() { "chưa đặt tên".to_string() } else { ten })}</span>
                    <button type="button" class=NUT_NHO on:click=move |_| { t.d.set(n.clone()); t.xa.set(5); nhap.set(None); }>"Làm tiếp"</button>
                    <button type="button" class=NUT_NHO on:click=move |_| { bo_nhap(); nhap.set(None); }>"Xóa nháp"</button>
                </div>
            }
        })}
        <ol class="m-0 flex list-none flex-wrap gap-x-5 gap-y-2 p-0" aria-label="Các bước">{thanh()}</ol>
        <p class="m-0 text-sm font-semibold md:hidden">{move || BUOC[t.buoc.get()]}</p>
        {move || match t.buoc.get() {
            0 => buoc_dau::view(t).into_any(),
            1 => buoc_cac_o::view(t).into_any(),
            2 => buoc_noi::view(t).into_any(),
            3 => buoc_tinh::view(t).into_any(),
            4 => buoc_tep::view(t).into_any(),
            _ => buoc_cuoi::view(t).into_any(),
        }}
        <CauLoi loi />
        <div class="flex flex-wrap items-center gap-2">
            <button type="button" class=NUT_PHU on:click=move |_| lui()>"‹ Quay lại"</button>
            {(!sua).then(|| view! { <button type="button" class=NUT_PHU data-testid="luu-nhap" on:click=move |_| {
                let ok = t.d.with_untracked(luu_nhap);
                toasts.push(ok, if ok { "Đã lưu nháp trên máy này" } else { "Trình duyệt không cho lưu nháp" });
            }>"Lưu nháp"</button> })}
            <button type="button" class=format!("{NUT_CHINH} ml-auto") data-testid="tiep" disabled=move || ban.get() on:click=move |_| tiep()>
                {move || match () {
                    _ if ban.get() => "Đang lưu…",
                    _ if t.buoc.get() < 5 => "Tiếp ›",
                    _ if sua => "Lưu thẻ",
                    _ => "Tạo thẻ",
                }}
            </button>
        </div>
    };
    view! {
        <div class="flex scroll-mt-16 flex-col gap-4 text-ui-ink lg:scroll-mt-4" data-testid="trinh-tao">
            <h2 class="m-0 text-2xl font-bold">{if sua { "Sửa thẻ" } else { "Thêm thẻ" }}</h2>
            {move || xong.get().map(|r| view! {
                    <section class=KHUNG data-testid="tao-xong">
                        <p class="m-0 mb-4 text-sm">{r.message}</p>
                        // Tải lại cả trang: menu, Trang chủ và quyền đọc lúc mở trang
                        <a class=format!("{NUT_CHINH} inline-flex items-center no-underline") rel="external" href=format!("/the/{}/tong-quan", khoa(r.so))>"Mở thẻ"</a>
                    </section>
                })}
            <div class="flex flex-col gap-4" class:hidden=move || xong.with(|x| x.is_some())>{chinh}</div>
        </div>
        {move || hoi.get().map(|c| view! {
            <HoiXoa tieu_de="Dữ liệu sẽ bị xóa" noi_dung=c ban=ban loi=None on_dong=Callback::new(move |_| hoi.set(None)) on_xoa=Callback::new(move |_| { luu.dispatch(true); }) />
        })}
    }
}

/// Lưu lần này làm mất dữ liệu gì: bỏ ô đang có dữ liệu, hoặc chuyển sang đọc từ Sheet.
fn mat_gi(t: Tao) -> Option<String> {
    let moi = t.d.with_untracked(|d| d.l.the.clone());
    t.goc.with_value(|g| {
        let g = g.as_ref()?;
        if g.so_dong > 0 && g.the.noi.kieu != KieuNoi::DocSheet && moi.noi.kieu == KieuNoi::DocSheet {
            return Some(format!("Chuyển sang đọc từ Google Sheet sẽ xóa {} dòng, {} ảnh và file đang có trong app. Xóa thật, không lấy lại được.", g.so_dong, g.so_tep));
        }
        let bo: Vec<&str> = g.co_du_lieu.iter().filter(|m| moi.o(m).is_none()).map(|m| g.the.ten_o(m)).collect();
        (!bo.is_empty()).then(|| format!("Bỏ ô {} sẽ xóa dữ liệu đã nhập ở các ô đó, trong tối đa {} dòng. Xóa thật, không lấy lại được.", bo.join(", "), g.so_dong))
    })
}
