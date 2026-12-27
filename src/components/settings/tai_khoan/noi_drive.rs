//! "Google Drive của bạn" trong Tài khoản của tôi: ảnh, hồ sơ người này gửi tính vào dung lượng Google của họ.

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
        <section class="rounded-[14px] border border-ui-line bg-ui-surface px-4 py-4 md:px-[1.125rem]" data-testid="noi-drive">
            <h2 class="m-0 text-[1.0625rem] font-bold">"Google Drive của bạn"</h2>
            <p class="mb-0 mt-1 text-[0.8125rem] text-ui-muted">"Ảnh, hồ sơ bạn gửi tính vào dung lượng Google của bạn."</p>
            {bao.map(|(ok, cau)| view! {
                <p role="status" class=if ok { "mb-0 mt-2 text-sm font-semibold text-ui-accent" } else { "mb-0 mt-2 text-sm font-semibold text-ui-danger" }>{cau}</p>
            })}
            <Transition fallback=|| view! { <div class="mt-3 h-10"></div> }>
                {move || cua_toi.get().map(|r| match r {
                    Err(e) => view! { <p class="mb-0 mt-3 text-sm text-ui-danger">{err_text(&e)}</p> }.into_any(),
                    Ok(DriveCuaToi { co_ma: false, .. }) => view! {
                        <p class="mb-0 mt-3 text-sm text-ui-ink-3">"Admin gốc chưa cài mã kết nối Google Drive."</p>
                    }
                    .into_any(),
                    Ok(d) if d.email.is_empty() => view! {
                        <a href="/google-drive/ket-noi" rel="external" class=format!("mt-3 {NUT}")>"Kết nối Google Drive"</a>
                    }
                    .into_any(),
                    Ok(d) => {
                        let hong = !d.loi.is_empty();
                        view! {
                            <p class="mb-0 mt-3 break-all text-sm">
                                <span class=if hong { "text-ui-danger" } else { "text-ui-accent" }>{if hong { "● Cần kết nối lại: " } else { "● Đã kết nối: " }}</span>
                                <b>{d.email}</b>
                            </p>
                            <div class="mt-3 flex flex-wrap gap-2">
                                <a href="/google-drive/ket-noi" rel="external" class=if hong { NUT.to_string() } else { format!("inline-flex items-center {NUT_PHU}") }>
                                    {if hong { "Kết nối lại" } else { "Đổi tài khoản" }}
                                </a>
                                <button type="button" class=NUT_PHU disabled=move || ngat.pending().get() on:click=move |_| { ngat.dispatch(()); }>"Ngắt kết nối"</button>
                            </div>
                        }
                        .into_any()
                    }
                })}
            </Transition>
        </section>
    }
}
