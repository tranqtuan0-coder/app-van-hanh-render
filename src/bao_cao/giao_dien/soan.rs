//! Tạo, sửa báo cáo (`/bao-cao/tao[?id=…]`): Nguồn → Gợi ý → Nội dung slide → Kiểu và màu → Tinh chỉnh.

use leptos::prelude::*;
use leptos_router::components::A;
use leptos_router::hooks::use_query_map;

use super::chung::*;
use super::goi_y::BuocGoiY;
use super::kieu_mau::BuocKieuMau;
use super::nguon::BuocNguon;
use super::noi_dung::BuocNoiDung;
use super::tinh_chinh::BuocTinhChinh;
use super::trinh_chieu::TrinhChieu;
use super::trang_thai::Soan;
use crate::bao_cao::api::{baocao_cap_nhat, baocao_luu, baocao_luu_mau, baocao_mo_dau, baocao_nguon, MoDau};
use crate::bao_cao::ket_hop::KetHop;
use crate::bao_cao::kieu::{KyBaoCao, SoVoi};
use crate::components::toast::Toasts;
use crate::components::ui::{err_text, errors_visible, Dialog, DialogActions, LoadError};
use crate::state::UserContext;

const BUOC: [&str; 5] = ["Nguồn", "Gợi ý", "Nội dung slide", "Kiểu và màu", "Tinh chỉnh"];
const CUOI: u8 = BUOC.len() as u8 - 1;

/// Việc làm tiếp sau khi lưu xong.
#[derive(Clone, Copy, PartialEq)]
enum Sau {
    O,
    CapNhat,
    Tai,
}

/// Giờ lưu, và ghi mã báo cáo vào thanh địa chỉ để tải lại trang vẫn mở đúng báo cáo.
fn da_luu_luc(id: &str) -> String {
    #[cfg(feature = "hydrate")]
    {
        // Đã sang trang khác trong lúc lưu thì để nguyên địa chỉ
        let con_day = window().location().pathname().is_ok_and(|p| p == "/bao-cao/tao");
        if let Some(h) = window().history().ok().filter(|_| con_day) {
            let _ = h.replace_state_with_url(&leptos::wasm_bindgen::JsValue::NULL, "", Some(&format!("/bao-cao/tao?id={id}")));
        }
        let d = web_sys::js_sys::Date::new_0();
        format!("{:02}:{:02}", d.get_hours(), d.get_minutes())
    }
    #[cfg(not(feature = "hydrate"))]
    {
        let _ = id;
        String::new()
    }
}

#[component]
pub fn SoanPage() -> impl IntoView {
    let user = expect_context::<UserContext>();
    let q = use_query_map();
    let id = Memo::new(move |_| q.with(|m| m.get("id")).unwrap_or_default());
    let data = Resource::new(move || id.get(), baocao_mo_dau);
    view! {
        <p class="m-1 rounded-xl border border-ui-line bg-ui-surface p-6 text-center text-sm md:hidden">"Mở app trên máy tính để tạo, sửa báo cáo. " <A href="/bao-cao">"Danh sách báo cáo"</A></p>
        <div class="hidden flex-col gap-4 pt-3.5 text-ui-ink md:flex">
            <Suspense fallback=|| view! { <div class="h-[20rem] rounded-xl border border-ui-line bg-ui-surface" aria-busy="true"></div> }>
                {move || Suspend::new(async move {
                    match data.await {
                        Ok(d) => view! { <KhungSoan d /> }.into_any(),
                        Err(e) => {
                            let show = errors_visible(user).await;
                            view! { <LoadError show=show title="Không mở được trang tạo báo cáo." message=err_text(&e) /> }.into_any()
                        }
                    }
                })}
            </Suspense>
        </div>
    }
}

/// Còn thay đổi chưa lưu mà bấm sang trang khác, tải lại hoặc đóng trang thì hỏi trước.
fn hoi_khi_roi(chua_luu: Signal<bool>) {
    #[cfg(feature = "hydrate")]
    Effect::new(move |_| {
        use leptos::wasm_bindgen::{closure::Closure, JsCast};
        let con = move || chua_luu.try_get_untracked().unwrap_or(false);
        let dong = window_event_listener(leptos::ev::beforeunload, move |e| {
            if con() {
                e.prevent_default();
            }
        });
        // Nghe trước bộ chuyển trang của app
        let bam = Closure::<dyn Fn(web_sys::Event)>::new(move |e: web_sys::Event| {
            let link = e.target().and_then(|t| t.dyn_into::<web_sys::Element>().ok()).and_then(|t| t.closest("a[href]").ok().flatten()).filter(|a| !a.has_attribute("download") && a.get_attribute("target").is_none());
            if link.is_some() && con() && !window().confirm_with_message("Báo cáo có thay đổi chưa lưu. Rời trang và bỏ các thay đổi đó?").unwrap_or(true) {
                e.prevent_default();
                e.stop_propagation();
            }
        });
        let _ = document().add_event_listener_with_callback_and_bool("click", bam.as_ref().unchecked_ref(), true);
        let bam = StoredValue::new_local(bam);
        on_cleanup(move || {
            dong.remove();
            bam.try_with_value(|b| document().remove_event_listener_with_callback_and_bool("click", b.as_ref().unchecked_ref(), true));
        });
    });
    #[cfg(not(feature = "hydrate"))]
    let _ = chua_luu;
}

#[component]
fn KhungSoan(d: MoDau) -> impl IntoView {
    let toasts = expect_context::<Toasts>();
    let (soan, hom_nay) = (Soan::moi(&d), d.hom_nay);
    let (id, ban) = d.bao_cao.as_ref().map(|b| (b.id.clone(), b.ban)).unwrap_or_default();
    let sua_cu = !id.is_empty();
    // Mã và bản đang sửa; báo cáo mới lưu lần đầu thì có mã
    let ma = RwSignal::new((id, ban));
    // Các nguồn của kỳ đang chọn
    let ky = Memo::new(move |_| soan.noi.with(|n| (n.ky, n.ket_hop.clone())));
    let nguon = Action::new(|k: &(KyBaoCao, KetHop)| baocao_nguon(k.0, k.1.clone()));
    Effect::new(move |_| {
        nguon.dispatch(ky.get());
    });
    Effect::new(move |lan: Option<bool>| {
        let da = lan.unwrap_or(sua_cu);
        let Some(Ok(b)) = nguon.value().get() else { return da };
        // Báo cáo mới: chọn sẵn các nguồn có số trong kỳ
        if !da {
            soan.noi.update(|n| n.nguon = b.iter().filter(|b| b.so_dong > 0).map(|b| b.khoa.clone()).collect());
        }
        soan.bo.set(b);
        true
    });
    let loi_nguon = Signal::derive(move || nguon.value().get().and_then(Result::err).map(|e| err_text(&e)));
    let co_doi = Memo::new(move |_| soan.da_luu.with(|d| soan.noi.with(|n| d.as_ref().map_or(true, |d| d.0 != *n))));
    let luu = Action::new(move |sau: &Sau| {
        let sau = *sau;
        async move {
            let noi = soan.noi.get_untracked();
            if untrack(move || co_doi.get()) {
                let (id, ban) = ma.get_untracked();
                let moi = id.is_empty();
                let id = baocao_luu(id, ban, noi.clone()).await?;
                let _ = ma.try_set((id.clone(), if moi { 1 } else { ban + 1 }));
                let _ = soan.da_luu.try_set(Some((noi, da_luu_luc(&id))));
            }
            if sau == Sau::CapNhat {
                let (id, _) = ma.get_untracked();
                let b = baocao_cap_nhat(id.clone()).await?;
                let _ = ma.try_set((id, b.ban));
                soan.nhan_so(&b.noi, &b.kq);
            }
            Ok::<_, ServerFnError>(sau)
        }
    });
    Effect::new(move |_| match luu.value().get() {
        Some(Ok(Sau::O)) => toasts.push(true, "Đã lưu báo cáo"),
        Some(Ok(Sau::CapNhat)) => toasts.push(true, "Đã cập nhật số liệu"),
        Some(Ok(Sau::Tai)) => {
            #[cfg(feature = "hydrate")]
            let _ = window().location().set_href(&format!("/bao-cao/xuat?id={}", ma.get_untracked().0));
        }
        Some(Err(e)) => toasts.push(false, err_text(&e)),
        None => {}
    });
    let chieu = RwSignal::new(None::<(Vec<String>, usize)>);
    let mo_chieu = move |_| {
        let chon = soan.chon.get_untracked();
        chieu.set(Some(soan.noi.with_untracked(|n| {
            soan.kq.with_untracked(|kq| {
                let hien: Vec<_> = n.slide.iter().zip(kq).enumerate().filter(|(_, (s, _))| !s.an).collect();
                (hien.iter().map(|(i, (s, k))| anh(n, s, k, i + 1)).collect(), hien.iter().position(|(_, (s, _))| s.id == chon).unwrap_or(0))
            })
        })));
    };
    let hien_buoc = RwSignal::new(false);
    let co_slide = move || soan.noi.with(|n| !n.slide.is_empty());
    hoi_khi_roi(Signal::derive(move || co_doi.get() && co_slide()));
    let hoi_mau = RwSignal::new(false);
    let chuyen = move |i: u8| {
        soan.buoc.set(i);
        window().scroll_to_with_x_and_y(0.0, 0.0);
    };
    let toi_duoc = move |i: u8| i < 2 && (i == 0 || soan.noi.with(|n| !n.nguon.is_empty()) || co_slide()) || co_slide();
    view! {
        <header class="flex flex-wrap items-center gap-1.5">
            <input class=format!("{O} mr-auto min-w-[10rem] max-w-[28rem] flex-1 basis-0 font-semibold") aria-label="Tên báo cáo" maxlength="120" prop:value=move || soan.noi.with(|n| n.ten.clone()) on:input=move |e| soan.noi.update(|n| n.ten = event_target_value(&e)) />
            {move || soan.dang_tinh.get().then(|| view! { <span class="text-sm text-ui-ink-3" role="status">"Đang tính số liệu…"</span> })}
            {move || co_slide().then(|| view! {
                <span class="text-xs text-ui-ink-3" data-testid="tinh-trang-luu">{move || if co_doi.get() { "Chưa lưu".to_string() } else { soan.da_luu.with(|d| d.as_ref().map(|d| format!("Đã lưu {}", d.1)).unwrap_or_default()) }}</span>
                <button type="button" class=NUT_DAU aria-label="Hoàn tác" title="Hoàn tác" data-testid="lui" disabled=move || !soan.di_duoc(false) on:click=move |_| soan.di(false)>"↶"</button>
                <button type="button" class=NUT_DAU aria-label="Làm lại" title="Làm lại" data-testid="toi" disabled=move || !soan.di_duoc(true) on:click=move |_| soan.di(true)>"↷"</button>
                {move || (soan.buoc.get() == CUOI).then(|| view! { <button type="button" class=NUT_DAU aria-expanded=move || hien_buoc.get().to_string() data-testid="cac-buoc" on:click=move |_| hien_buoc.update(|h| *h = !*h)>{move || if hien_buoc.get() { "Các bước ▴" } else { "Các bước ▾" }}</button> })}
                <button type="button" class=NUT_DAU on:click=move |_| hoi_mau.set(true)>"Lưu thành mẫu"</button>
                {move || (!ma.with(|m| m.0.is_empty())).then(|| view! { <button type="button" class=NUT_DAU data-testid="cap-nhat-so" disabled=move || luu.pending().get() on:click=move |_| { luu.dispatch(Sau::CapNhat); }>"Cập nhật số liệu"</button> })}
                <button type="button" class=NUT_DAU data-testid="chieu" on:click=mo_chieu>"Trình chiếu"</button>
                <button type="button" class=NUT_DAU data-testid="tai-pptx" disabled=move || luu.pending().get() || soan.dang_tinh.get() on:click=move |_| { luu.dispatch(Sau::Tai); }>"Tải PowerPoint"</button>
                <button type="button" class=NUT_CHINH data-testid="luu-bao-cao" disabled=move || luu.pending().get() || !co_doi.get() on:click=move |_| { luu.dispatch(Sau::O); }>{move || if luu.pending().get() { "Đang lưu…" } else { "Lưu báo cáo" }}</button>
            })}
        </header>
        <nav class=move || if soan.buoc.get() == CUOI && !hien_buoc.get() { "hidden" } else { "grid grid-cols-5 gap-2" } aria-label="Các bước">
            {BUOC.into_iter().enumerate().map(|(i, t)| {
                let i = i as u8;
                view! {
                    <button type="button" class=move || format!("flex h-11 items-center justify-center gap-2 rounded-xl border text-sm font-semibold disabled:opacity-50 {}", if soan.buoc.get() == i { "border-ui-accent-2 bg-ui-accent-2 text-ui-surface" } else { "border-ui-line-strong bg-ui-surface text-ui-ink" }) aria-current=move || (soan.buoc.get() == i).then_some("step") disabled=move || !toi_duoc(i) on:click=move |_| chuyen(i)>
                        <span>{i + 1}</span>{t}
                    </button>
                }
            }).collect_view()}
        </nav>
        {move || match soan.buoc.get() {
            0 => view! { <BuocNguon soan hom_nay dang=nguon.pending() loi=loi_nguon /> }.into_any(),
            1 => view! { <BuocGoiY soan /> }.into_any(),
            2 => view! { <BuocNoiDung soan /> }.into_any(),
            3 => view! { <BuocKieuMau soan /> }.into_any(),
            _ => view! { <BuocTinhChinh soan /> }.into_any(),
        }}
        <footer class="flex justify-between gap-2 pb-6">
            {move || (soan.buoc.get() > 0).then(|| view! { <button type="button" class=NUT_PHU on:click=move |_| chuyen(soan.buoc.get_untracked() - 1)>"Quay lại"</button> })}
            {move || {
                let b = soan.buoc.get();
                (b < CUOI).then(|| view! { <button type="button" class=format!("{NUT_CHINH} ml-auto") data-testid="buoc-tiep" disabled=move || !toi_duoc(b + 1) on:click=move |_| chuyen(b + 1)>{format!("Tiếp: {}", BUOC[b as usize + 1])}</button> })
            }}
        </footer>
        {move || chieu.get().map(|(slide, dau)| view! { <TrinhChieu slide dau on_dong=Callback::new(move |_| chieu.set(None)) /> })}
        {move || hoi_mau.get().then(|| view! { <LuuMau soan on_dong=Callback::new(move |_| hoi_mau.set(false)) /> })}
    }
}

#[component]
fn LuuMau(soan: Soan, on_dong: Callback<()>) -> impl IntoView {
    let toasts = expect_context::<Toasts>();
    let ten = RwSignal::new(soan.noi.with_untracked(|n| n.ten.replace(&n.ky.ten(), "").trim().to_string()));
    let luu = Action::new(move |_: &()| baocao_luu_mau(ten.get_untracked(), soan.noi.get_untracked()));
    Effect::new(move |_| {
        if let Some(Ok(m)) = luu.value().get() {
            soan.mau.set(m);
            toasts.push(true, "Đã lưu mẫu");
            on_dong.run(());
        }
    });
    let loi = Signal::derive(move || luu.value().get().and_then(Result::err).map(|e| err_text(&e)));
    view! {
        <Dialog title="Lưu thành mẫu" on_close=on_dong narrow=true>
            <div class="flex flex-col gap-3 p-4 md:p-5">
                <label class="block"><span class=NHAN>"Tên mẫu"</span><input class=O maxlength="80" prop:value=ten on:input=move |e| ten.set(event_target_value(&e)) /></label>
                <CauLoi loi />
                <DialogActions>
                    <button type="button" class=NUT_PHU on:click=move |_| on_dong.run(())>"Hủy"</button>
                    <button type="button" data-main="" class=NUT_CHINH disabled=move || luu.pending().get() on:click=move |_| { luu.dispatch(()); }>"Lưu mẫu"</button>
                </DialogActions>
            </div>
        </Dialog>
    }
}
