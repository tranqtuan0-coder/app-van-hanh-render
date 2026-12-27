//! Tạo, sửa báo cáo (`/bao-cao/tao[?id=…]`): Nguồn → Gợi ý → Nội dung slide → Kiểu và màu.

use leptos::prelude::*;
use leptos_router::components::A;
use leptos_router::hooks::{use_navigate, use_query_map};

use super::chung::*;
use super::goi_y::BuocGoiY;
use super::kieu_mau::BuocKieuMau;
use super::nguon::BuocNguon;
use super::noi_dung::BuocNoiDung;
use super::trang_thai::Soan;
use crate::bao_cao::api::{baocao_luu, baocao_luu_mau, baocao_mo_dau, baocao_nguon, MoDau};
use crate::bao_cao::ket_hop::KetHop;
use crate::bao_cao::kieu::{KyBaoCao, SoVoi};
use crate::components::toast::Toasts;
use crate::components::ui::{err_text, errors_visible, Dialog, DialogActions, LoadError};
use crate::state::UserContext;

const BUOC: [&str; 4] = ["Nguồn", "Gợi ý", "Nội dung slide", "Kiểu và màu"];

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

#[component]
fn KhungSoan(d: MoDau) -> impl IntoView {
    let toasts = expect_context::<Toasts>();
    let (soan, hom_nay) = (Soan::moi(&d), d.hom_nay);
    let (id, ban) = d.bao_cao.as_ref().map(|b| (b.id.clone(), b.ban)).unwrap_or_default();
    let sua_cu = !id.is_empty();
    // Các nguồn của kỳ đang chọn
    let ky = Memo::new(move |_| soan.noi.with(|n| (n.ky, n.so_voi, n.ket_hop.clone())));
    let nguon = Action::new(|k: &(KyBaoCao, SoVoi, KetHop)| baocao_nguon(k.0, k.1, k.2.clone()));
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
    let di = use_navigate();
    let luu = Action::new(move |_: &()| baocao_luu(id.clone(), ban, soan.noi.get_untracked()));
    Effect::new(move |_| match luu.value().get() {
        Some(Ok(id)) => {
            toasts.push(true, "Đã lưu báo cáo");
            di(&format!("/bao-cao/{id}"), Default::default());
        }
        Some(Err(e)) => toasts.push(false, err_text(&e)),
        None => {}
    });
    let co_slide = move || soan.noi.with(|n| !n.slide.is_empty());
    let hoi_mau = RwSignal::new(false);
    let chuyen = move |i: u8| {
        soan.buoc.set(i);
        window().scroll_to_with_x_and_y(0.0, 0.0);
    };
    let toi_duoc = move |i: u8| i < 2 && (i == 0 || soan.noi.with(|n| !n.nguon.is_empty()) || co_slide()) || co_slide();
    view! {
        <header class="flex flex-wrap items-center gap-2">
            <input class=format!("{O} mr-auto max-w-[28rem] font-semibold") aria-label="Tên báo cáo" maxlength="120" prop:value=move || soan.noi.with(|n| n.ten.clone()) on:input=move |e| soan.noi.update(|n| n.ten = event_target_value(&e)) />
            {move || soan.dang_tinh.get().then(|| view! { <span class="text-sm text-ui-ink-3" role="status">"Đang tính số liệu…"</span> })}
            {move || co_slide().then(|| view! {
                <button type="button" class=NUT_PHU on:click=move |_| hoi_mau.set(true)>"Lưu thành mẫu"</button>
                <button type="button" class=NUT_CHINH data-testid="luu-bao-cao" disabled=move || luu.pending().get() on:click=move |_| { luu.dispatch(()); }>{move || if luu.pending().get() { "Đang lưu…" } else { "Lưu báo cáo" }}</button>
            })}
        </header>
        <nav class="grid grid-cols-4 gap-2" aria-label="Các bước">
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
            _ => view! { <BuocKieuMau soan /> }.into_any(),
        }}
        <footer class="flex justify-between gap-2 pb-6">
            {move || (soan.buoc.get() > 0).then(|| view! { <button type="button" class=NUT_PHU on:click=move |_| chuyen(soan.buoc.get_untracked() - 1)>"Quay lại"</button> })}
            {move || {
                let b = soan.buoc.get();
                (b < 3).then(|| view! { <button type="button" class=format!("{NUT_CHINH} ml-auto") data-testid="buoc-tiep" disabled=move || !toi_duoc(b + 1) on:click=move |_| chuyen(b + 1)>{format!("Tiếp: {}", BUOC[b as usize + 1])}</button> })
            }}
        </footer>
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
