//! Khung Google Drive trong Tài khoản của tôi: hiện với admin gốc (tài khoản chung), người dùng tài khoản riêng, và người còn kết nối cũ.

use leptos::prelude::*;
use leptos_router::hooks::use_location;

use crate::api::gui_drive::{cau_ket_qua, gui_drive_cua_toi, gui_drive_ngat, DriveCuaToi};
use crate::components::toast::Toasts;
use crate::components::ui::err_text;

const NUT: &str = "inline-flex h-10 items-center whitespace-nowrap rounded-[10px] bg-ui-accent-2 px-4 text-sm font-semibold text-ui-surface";
const NUT_PHU: &str = "h-10 whitespace-nowrap rounded-[10px] border border-ui-line-strong bg-ui-surface px-4 text-sm text-ui-ink hover:bg-ui-chip-soft disabled:opacity-60";

#[component]
pub fn NoiDrive() -> impl IntoView {
    let toasts = expect_context::<Toasts>();
    let cua_toi = Resource::new(|| (), |_| gui_drive_cua_toi());
    let bao = use_location().search.with_untracked(|s| s.trim_start_matches('?').split('&').find_map(|p| p.strip_prefix("drive=")).and_then(cau_ket_qua));
    let ngat = Action::new(move |_: &()| async move {
        match gui_drive_ngat().await {
            Ok(()) => {
                toasts.push(true, "Đã ngắt kết nối Google Drive.");
                cua_toi.refetch();
            }
            Err(e) => toasts.push(false, err_text(&e)),
        }
    });
    view! {
        <Transition fallback=|| ()>
            {move || cua_toi.get().map(|r| {
                let khung = match &r {
                    Err(_) => return ().into_any(),
                    // Đi theo tài khoản chung và chưa từng kết nối: không phải làm gì
                    Ok(d) if !d.goc && !d.rieng && d.email.is_empty() && bao.is_none() => return ().into_any(),
                    Ok(d) => d.clone(),
                };
                let cau = if khung.rieng {
                    "Ảnh, hồ sơ bạn gửi được lưu bằng tài khoản Google của bạn."
                } else if khung.goc {
                    "Tài khoản chung: ảnh, hồ sơ mọi người gửi được lưu bằng tài khoản Google này."
                } else {
                    "Ảnh, hồ sơ bạn gửi đang dùng tài khoản chung của app."
                };
                view! {
                    <section class="rounded-[14px] border border-ui-line bg-ui-surface px-4 py-4 md:px-[1.125rem]" data-testid="noi-drive">
                        <h2 class="m-0 text-[1.0625rem] font-bold">"Google Drive"</h2>
                        <p class="mb-0 mt-1 text-[0.8125rem] text-ui-muted">{cau}</p>
                        {bao.map(|(ok, cau)| view! {
                            <p role="status" class=if ok { "mb-0 mt-2 text-sm font-semibold text-ui-accent" } else { "mb-0 mt-2 text-sm font-semibold text-ui-danger" }>{cau}</p>
                        })}
                        {ruot(khung, ngat)}
                    </section>
                }
                .into_any()
            })}
        </Transition>
    }
}

fn ruot(d: DriveCuaToi, ngat: Action<(), ()>) -> AnyView {
    let can = d.goc || d.rieng;
    if !d.co_ma {
        return view! { <p class="mb-0 mt-3 text-sm text-ui-ink-3">"Admin gốc chưa cài mã kết nối Google Drive."</p> }.into_any();
    }
    if d.email.is_empty() {
        return can.then(|| view! { <a href="/google-drive/ket-noi" rel="external" class=format!("mt-3 {NUT}")>"Kết nối Google Drive"</a> }).into_any();
    }
    let hong = !d.loi.is_empty();
    view! {
        <p class="mb-0 mt-3 break-all text-sm">
            <span class=if hong { "text-ui-danger" } else { "text-ui-accent" }>{if hong { "● Cần kết nối lại: " } else { "● Đã kết nối: " }}</span>
            <b>{d.email}</b>
        </p>
        <div class="mt-3 flex flex-wrap gap-2">
            {can.then(|| view! {
                <a href="/google-drive/ket-noi" rel="external" class=if hong { NUT.to_string() } else { format!("inline-flex items-center {NUT_PHU}") }>
                    {if hong { "Kết nối lại" } else { "Đổi tài khoản" }}
                </a>
            })}
            <button type="button" class=NUT_PHU disabled=move || ngat.pending().get() on:click=move |_| { ngat.dispatch(()); }>"Ngắt kết nối"</button>
        </div>
    }
    .into_any()
}
