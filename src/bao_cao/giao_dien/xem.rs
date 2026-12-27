//! Xem một báo cáo (`/bao-cao/:id`).

use leptos::prelude::*;
use leptos_router::components::A;
use leptos_router::hooks::{use_navigate, use_params_map};

use super::chung::*;
use super::trinh_chieu::TrinhChieu;
use crate::bao_cao::api::{baocao_cap_nhat, baocao_mo, BaoCao};
use crate::components::toast::Toasts;
use crate::components::ui::{err_text, errors_visible, LoadError, TheoQuyen};
use crate::state::UserContext;

#[component]
pub fn XemPage() -> impl IntoView {
    let user = expect_context::<UserContext>();
    let p = use_params_map();
    let id = Memo::new(move |_| p.with(|m| m.get("id")).unwrap_or_default());
    let moi = RwSignal::new(0u32);
    let data = Resource::new(move || (id.get(), moi.get()), |(id, _)| baocao_mo(id));
    view! {
        <div class="flex flex-col gap-3 px-1 pt-2 text-ui-ink md:gap-4 md:px-0 md:pt-3.5">
            <Transition fallback=|| view! { <div class="h-[20rem] rounded-xl border border-ui-line bg-ui-surface" aria-busy="true"></div> }>
                {move || Suspend::new(async move {
                    match data.await {
                        Ok(Some(b)) => view! { <Xem b moi /> }.into_any(),
                        Ok(None) => view! { <p class=TRONG>"Báo cáo này đã bị xóa. " <A href="/bao-cao">"Danh sách báo cáo"</A></p> }.into_any(),
                        Err(e) => {
                            let show = errors_visible(user).await;
                            view! { <LoadError show=show title="Không mở được báo cáo." message=err_text(&e) /> }.into_any()
                        }
                    }
                })}
            </Transition>
        </div>
    }
}

#[component]
fn Xem(b: BaoCao, moi: RwSignal<u32>) -> impl IntoView {
    let toasts = expect_context::<Toasts>();
    let (doi, xoa) = (RwSignal::new(false), RwSignal::new(false));
    let di = StoredValue::new(use_navigate());
    let id = StoredValue::new(b.id.clone());
    let cap_nhat = Action::new(move |_: &()| baocao_cap_nhat(id.get_value()));
    Effect::new(move |_| match cap_nhat.value().get() {
        Some(Ok(_)) => {
            toasts.push(true, "Đã cập nhật số liệu");
            moi.update(|m| *m += 1);
        }
        Some(Err(e)) => toasts.push(false, err_text(&e)),
        None => {}
    });
    let slide: Vec<(String, String, bool, bool)> = b.noi.slide.iter().zip(&b.kq).enumerate().map(|(i, (s, k))| (format!("Slide {}: {}", i + 1, s.tieu_de), anh(&b.noi, s, k, i + 1), s.xem_lai, s.an)).collect();
    let hien = StoredValue::new(slide.iter().filter(|s| !s.3).map(|s| s.1.clone()).collect::<Vec<_>>());
    let chieu = RwSignal::new(false);
    let (ten, ky, so_voi, du_quyen) = (StoredValue::new(b.noi.ten.clone()), b.noi.ky, b.noi.so_voi, b.du_quyen);
    let so_slide = slide.len();
    view! {
        <header class="flex flex-wrap items-center gap-2">
            <div class="mr-auto min-w-0">
                <h1 class="m-0 text-xl font-bold [overflow-wrap:anywhere] md:text-[1.75rem]">{b.noi.ten.clone()}</h1>
                <p class="m-0 text-xs text-ui-ink-3">{format!("{} · {so_slide} slide · Số liệu lấy lúc {}", ky.ten(), b.so_luc)}</p>
            </div>
            {du_quyen.then(|| view! {
                <TheoQuyen feature="baocao.sua">
                    <button type="button" class=NUT_XOA on:click=move |_| xoa.set(true)>"Xóa"</button>
                    <button type="button" class=NUT_DAU disabled=move || cap_nhat.pending().get() on:click=move |_| { cap_nhat.dispatch(()); }>{move || if cap_nhat.pending().get() { "Đang cập nhật…" } else { "Cập nhật số liệu" }}</button>
                    <button type="button" class=NUT_DAU on:click=move |_| doi.set(true)>"Đổi kỳ"</button>
                    <a class=format!("{NUT_DAU} hidden items-center no-underline md:inline-flex") href=move || format!("/bao-cao/tao?id={}", id.get_value())>"Sửa"</a>
                </TheoQuyen>
            })}
            <button type="button" class=NUT_DAU data-testid="chieu" on:click=move |_| chieu.set(true)>"Trình chiếu"</button>
            <TheoQuyen feature="baocao.tai">
                <a class=format!("{NUT_CHINH} inline-flex items-center no-underline") href=move || format!("/bao-cao/xuat?id={}", id.get_value()) download="" rel="external">"Tải PowerPoint"</a>
            </TheoQuyen>
        </header>
        <div class="grid grid-cols-1 gap-3 md:gap-4 lg:grid-cols-2">
            {slide.into_iter().map(|(t, a, xem_lai, an)| view! {
                <figure class="relative m-0 overflow-hidden rounded-xl border border-ui-line bg-ui-surface">
                    <div role="img" class=if an { "opacity-40" } else { "" } aria-label=t inner_html=a></div>
                    {an.then(|| view! { <span class="absolute left-2 top-2 rounded-full border border-ui-line-strong bg-ui-surface px-2.5 py-1 text-xs font-semibold">"Đang ẩn"</span> })}
                    {xem_lai.then(|| view! { <span class="absolute right-2 top-2 rounded-full bg-ui-warn-bg px-2.5 py-1 text-xs font-semibold text-ui-warn-ink">"Cần xem lại"</span> })}
                </figure>
            }).collect_view()}
        </div>
        {move || chieu.get().then(|| view! { <TrinhChieu slide=hien.get_value() on_dong=Callback::new(move |_| chieu.set(false)) /> })}
        {move || doi.get().then(|| view! { <DoiKy id=id.get_value() ten=ten.get_value() ky so_voi on_dong=Callback::new(move |_| doi.set(false)) /> })}
        {move || xoa.get().then(|| view! { <XoaBaoCao id=vec![id.get_value()] cau=format!("Xóa báo cáo “{}” ({so_slide} slide)? Xóa rồi không lấy lại được.", ten.get_value()) on_dong=Callback::new(move |_| xoa.set(false)) on_xong=Callback::new(move |_| {
            toasts.push(true, "Đã xóa 1 báo cáo");
            di.with_value(|d| d("/bao-cao", Default::default()));
        }) /> })}
    }
}
