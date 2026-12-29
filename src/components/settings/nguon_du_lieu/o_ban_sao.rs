//! Google Sheet mà mã QR, form, báo cáo dùng (cuối ô Dữ liệu chung): lần đồng bộ gần nhất, đồng bộ tay, chu kỳ.
//! Form và báo cáo chỉ đọc bản trong database (người dùng 29/12/2026).

use leptos::prelude::*;

use super::chung::{interval_label, INTERVAL_CHOICES, NETWORK_ERROR, SMALL_BTN_CLASS};
use crate::api::ban_sao::{ban_sao_chu_ky, ban_sao_dong_bo, ban_sao_ds, ban_sao_kiem_tra, BanSaoDong, CO_MOI};
use crate::components::format::fmt_int;
use crate::components::toast::Toasts;
use crate::components::ui::NutAnHien;

#[component]
pub(super) fn OBanSao() -> impl IntoView {
    // Chỉ Admin mở trang này; đọc sau khi trang hiện để không giữ chân các nguồn khác
    let ds = RwSignal::new(Vec::<BanSaoDong>::new());
    let mo = RwSignal::new(false);
    let nap = Callback::new(move |_: ()| {
        leptos::task::spawn_local(async move {
            if let Ok(v) = ban_sao_ds().await {
                ds.try_set(v);
            }
        });
    });
    Effect::new(move |_| nap.run(()));
    let loi = move || ds.with(|d| d.iter().filter(|b| !b.loi.is_empty()).count());
    view! {
        <Show when=move || ds.with(|d| !d.is_empty())>
            <section class="mt-6" data-testid="o-ban-sao">
                <div class="flex flex-wrap items-center gap-3 border-b border-white/10 pb-2">
                    <h3 class="text-sm font-semibold text-white">"Google Sheet dùng cho mã QR, báo cáo"</h3>
                    <span class="text-xs text-slate-400">{move || ds.with(Vec::len)}" bảng"</span>
                    {move || (loi() > 0).then(|| view! { <span class="text-xs text-ui-danger">{loi()}" bảng lỗi"</span> })}
                    <NutAnHien mo />
                </div>
                <Show when=move || mo.get()>
                    <For each=move || ds.get() key=|b| format!("{b:?}") let:b><Hang b nap /></For>
                </Show>
            </section>
        </Show>
    }
}

#[component]
fn Hang(b: BanSaoDong, nap: Callback<()>) -> impl IntoView {
    let toasts = expect_context::<Toasts>();
    let khoa = StoredValue::new((b.sheet_id.clone(), b.tab.clone()));
    let bao = move |r: Result<crate::api::equipment::MutationResult, ServerFnError>| {
        match r {
            Ok(k) => toasts.push(k.ok, k.message),
            Err(_) => toasts.push(false, NETWORK_ERROR),
        }
        nap.run(());
    };
    let dong_bo = Action::new_local(move |_: &()| async move {
        let (id, tab) = khoa.get_value();
        bao(ban_sao_dong_bo(id, tab).await)
    });
    // Chốt 21/12/2026: "Đồng bộ app" chỉ sáng sau khi Kiểm tra dữ liệu thấy có nội dung mới
    let kiem = Action::new_local(move |_: &()| async move {
        let (id, tab) = khoa.get_value();
        ban_sao_kiem_tra(id, tab).await.unwrap_or_else(|_| crate::api::equipment::MutationResult::failure(NETWORK_ERROR))
    });
    let co_moi = move || kiem.value().with(|k| k.as_ref().is_some_and(|k| k.code == CO_MOI));
    let chu_ky = Action::new_local(move |m: &i32| {
        let m = *m;
        async move {
            let (id, tab) = khoa.get_value();
            bao(ban_sao_chu_ky(id, tab, (m > 0).then_some(m)).await)
        }
    });
    let ban = move || dong_bo.pending().get() || kiem.pending().get() || chu_ky.pending().get();
    view! {
        <div class="grid items-start gap-x-4 gap-y-2 border-b border-white/10 py-3 text-xs text-slate-300 md:grid-cols-[minmax(0,2fr)_minmax(0,1fr)_minmax(0,1.4fr)_auto]" data-testid="ban-sao">
            <div class="min-w-0">
                <p class="break-words text-sm font-semibold text-white">{b.ten}</p>
                <p class="mt-1 text-slate-400">{fmt_int(b.so_dong as i64)}" dòng trên Sheet"</p>
                {b.dung_o.into_iter().map(|d| view! { <p class="break-words text-slate-400">{d}</p> }).collect_view()}
            </div>
            <select
                aria-label="Tự đồng bộ"
                class="w-full min-w-0 rounded-lg border border-white/10 bg-slate-950/60 px-2.5 py-1.5 text-xs text-white disabled:opacity-60"
                disabled=ban
                on:change=move |ev| { chu_ky.dispatch(event_target_value(&ev).parse().unwrap_or(0)); }
            >
                <option value="0" selected=b.chu_ky.is_none()>"Tắt (chỉ khi bấm Đồng bộ app)"</option>
                {INTERVAL_CHOICES.iter().map(|m| view! { <option value=m.to_string() selected=b.chu_ky == Some(*m)>{interval_label(*m)}</option> }).collect_view()}
            </select>
            <div class="min-w-0">
                <p>"Đồng bộ "{b.luc}</p>
                {(!b.loi.is_empty()).then(|| view! { <p class="mt-1 break-words text-ui-danger">"✖ "{b.loi}</p> })}
                {move || kiem.value().get().map(|k| view! { <p class=if k.ok { "mt-1 break-words" } else { "mt-1 break-words text-ui-danger" } data-testid="kq-kiem">{k.message}</p> })}
            </div>
            <div class="flex flex-wrap gap-2">
                <button type="button" class=SMALL_BTN_CLASS data-testid="kiem-tra-du-lieu" disabled=ban on:click=move |_| { kiem.dispatch(()); }>
                    {move || if kiem.pending().get() { "Đang kiểm tra…" } else { "Kiểm tra dữ liệu" }}
                </button>
                <button type="button" class=SMALL_BTN_CLASS data-testid="dong-bo-app" disabled=move || ban() || !co_moi() on:click=move |_| { kiem.clear(); dong_bo.dispatch(()); }>
                    {move || if dong_bo.pending().get() { "Đang đồng bộ…" } else { "Đồng bộ app" }}
                </button>
            </div>
        </div>
    }
}
