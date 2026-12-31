//! Mục G, phần "Nội dung bot trả lời và gửi": bật tắt từng nội dung, chọn từng chi tiết, hỏi thử ngay trong app.

use leptos::prelude::*;

use super::bao_cao_zalo::{CHON, O_CHON};
use super::bot_zalo::DONG;
use super::chung::FGCtx;
use crate::api::zalo::{zalo_hoi_thu, zalo_noi_dung_luu, BotCo, ZaloNoiDung, BOT_CO, NOI_DUNG};
use crate::components::toast::Toasts;
use crate::components::ui::form_chung::{CauLoi, NHAN, NUT_CHINH, NUT_NHO, NUT_PHU, O};
use crate::components::ui::{da_doi, err_text, CongTac, Dialog, DialogActions};

#[component]
pub(super) fn NoiDungZalo(luu: Vec<ZaloNoiDung>, mo: RwSignal<bool>) -> impl IntoView {
    let d = expect_context::<FGCtx>().zalo;
    let toasts = expect_context::<Toasts>();
    let ban = RwSignal::new(false);
    let sua = RwSignal::new(None::<(&'static BotCo, ZaloNoiDung)>);
    let bat_tat = move |mut n: ZaloNoiDung| {
        if ban.get_untracked() {
            return;
        }
        ban.set(true);
        n.bat = !n.bat;
        leptos::task::spawn_local(async move {
            let bat = n.bat;
            match zalo_noi_dung_luu(n).await {
                Ok(()) => toasts.push(true, if bat { "Đã bật." } else { "Đã tắt." }),
                Err(e) => toasts.push(false, err_text(&e)),
            }
            let _ = ban.try_set(false);
            d.refetch();
        });
    };
    view! {
        <div class="flex flex-col gap-2 border-t border-ui-line-soft pt-3" data-testid="zalo-noi-dung">
            <b>"Nội dung bot trả lời và gửi"</b>
            <HoiThu />
            <details open=mo.get_untracked()>
                <summary class="cursor-pointer text-ui-accent" on:click=move |_| mo.update(|m| *m = !*m)>{format!("Chọn nội dung và chi tiết ({})", BOT_CO.len())}</summary>
                <p class="mb-1 mt-2">"Bot đọc số đang có trong app ngay lúc được hỏi hoặc lúc gửi. Muốn bot có số mới: nhập trong app, hoặc đồng bộ app từ Sheet."</p>
                <ul class="m-0 list-none p-0">
                    {BOT_CO.iter().map(|b| {
                        let n = luu.iter().find(|n| n.ma == b.ma).cloned().unwrap_or(ZaloNoiDung { ma: b.ma.into(), bat: true, tat: Vec::new() });
                        let gui = b.chi_tiet.iter().filter(|c| !n.tat.iter().any(|t| t == c.0)).map(|c| c.1).collect::<Vec<_>>().join(", ");
                        let (n1, n2) = (n.clone(), n.clone());
                        view! {
                            <li class=DONG data-ma=b.ma>
                                <CongTac on=n.bat busy=ban label=format!("Trả lời: {}", b.ten) on_click=Callback::new(move |()| bat_tat(n1.clone())) />
                                <span class="flex min-w-56 flex-1 flex-col gap-0.5">
                                    <b>{b.ten}</b>
                                    <span>"Hỏi: "{b.cau.join(" · ")}</span>
                                    {(!gui.is_empty()).then(|| view! { <span class="text-xs text-ui-muted">"Gửi: "{gui}</span> })}
                                    <span class="text-xs text-ui-muted">
                                        "Lấy từ "{b.nguon}{if NOI_DUNG.iter().any(|x| x.0 == b.ma) { " · có trong Báo cáo tự gửi" } else { " · chỉ trả lời khi hỏi" }}
                                    </span>
                                </span>
                                {(!b.chi_tiet.is_empty()).then(|| view! { <button type="button" class=NUT_NHO on:click=move |_| sua.set(Some((b, n2.clone())))>"Chọn chi tiết"</button> })}
                            </li>
                        }
                    }).collect_view()}
                </ul>
            </details>
            {move || sua.get().map(|(b, n)| view! { <FormChiTiet b n dong=Callback::new(move |()| sua.set(None)) xong=Callback::new(move |()| { sua.set(None); mo.set(true); d.refetch() }) /> })}
        </div>
    }
}

#[component]
fn FormChiTiet(b: &'static BotCo, n: ZaloNoiDung, dong: Callback<()>, xong: Callback<()>) -> impl IntoView {
    let toasts = expect_context::<Toasts>();
    let f = RwSignal::new(n);
    let doi = da_doi(move || f.get());
    let ban = RwSignal::new(false);
    let loi = RwSignal::new(None::<String>);
    let het = move || f.with(|n| b.chi_tiet.iter().all(|c| n.tat.iter().any(|t| t == c.0)));
    let luu = move || {
        if ban.get_untracked() {
            return;
        }
        ban.set(true);
        loi.set(None);
        leptos::task::spawn_local(async move {
            match zalo_noi_dung_luu(f.get_untracked()).await {
                Ok(()) => {
                    toasts.push(true, "Đã lưu.");
                    xong.run(());
                }
                Err(e) => {
                    let _ = loi.try_set(Some(err_text(&e)));
                    let _ = ban.try_set(false);
                }
            }
        });
    };
    // Giữ thứ tự của `chi_tiet` để so được với lúc mở
    let dat = move |ma: &str, co: bool| {
        f.update(|n| {
            let tat: Vec<String> = b.chi_tiet.iter().map(|c| c.0).filter(|c| if *c == ma { !co } else { n.tat.iter().any(|t| t == c) }).map(String::from).collect();
            n.tat = tat;
        })
    };
    view! {
        <Dialog title=b.ten on_close=dong>
            <form
                class="flex flex-col gap-4 p-4 text-sm md:p-5"
                on:submit=move |ev| {
                    ev.prevent_default();
                    luu();
                }
            >
                <fieldset class="m-0 border-0 p-0">
                    <legend class=NHAN>"Bot gửi"</legend>
                    <div class="grid grid-cols-1 gap-x-4 md:grid-cols-2">
                        {b.chi_tiet.iter().map(|(ma, ten)| view! {
                            <label class=CHON>
                                <input type="checkbox" class=O_CHON prop:checked=move || f.with(|n| !n.tat.iter().any(|t| t == ma)) on:change=move |ev| dat(ma, event_target_checked(&ev)) />
                                {*ten}
                            </label>
                        }).collect_view()}
                    </div>
                </fieldset>
                {move || het().then(|| view! { <p class="m-0 text-ui-warn-ink">"Chọn ít nhất một chi tiết. Không muốn bot trả lời thì tắt cả nội dung ở danh sách."</p> })}
                <CauLoi loi />
                <DialogActions>
                    <button type="button" class=NUT_PHU on:click=move |_| dong.run(())>"Hủy"</button>
                    <button type="submit" data-main="" class=NUT_CHINH disabled=move || ban.get() || het() || !doi.get()>"Lưu"</button>
                </DialogActions>
            </form>
        </Dialog>
    }
}

/// Gõ câu hỏi, xem đúng các tin bot sẽ trả lời; không gửi vào Zalo.
#[component]
fn HoiThu() -> impl IntoView {
    let cau = RwSignal::new(String::new());
    let ban = RwSignal::new(false);
    let tin = RwSignal::new(None::<Result<Vec<String>, String>>);
    let hoi = move || {
        if ban.get_untracked() || cau.with_untracked(|c| c.trim().is_empty()) {
            return;
        }
        ban.set(true);
        leptos::task::spawn_local(async move {
            let r = zalo_hoi_thu(cau.get_untracked()).await.map_err(|e| err_text(&e));
            let _ = tin.try_set(Some(r));
            let _ = ban.try_set(false);
        });
    };
    view! {
        <form
            class="flex flex-wrap items-center gap-2"
            on:submit=move |ev| {
                ev.prevent_default();
                hoi();
            }
        >
            <input class=format!("{O} min-w-0 flex-1 basis-60 md:max-w-md") aria-label="Hỏi thử bot" placeholder="Hỏi thử: beo ngày mai" maxlength="300" prop:value=cau on:input=move |ev| cau.set(event_target_value(&ev)) />
            <button type="submit" class=NUT_PHU disabled=move || ban.get() || cau.with(|c| c.trim().is_empty())>{move || if ban.get() { "Đang hỏi…" } else { "Hỏi thử" }}</button>
        </form>
        {move || tin.get().map(|r| match r {
            Err(e) => view! { <p class="m-0 text-ui-danger">{e}</p> }.into_any(),
            Ok(ds) => view! {
                <div class="flex max-h-96 flex-col gap-2 overflow-y-auto" data-testid="zalo-tra-loi">
                    {ds.into_iter().map(|t| view! { <p class="m-0 whitespace-pre-wrap rounded-xl bg-ui-chip-soft px-3.5 py-3 text-sm [overflow-wrap:anywhere]">{t}</p> }).collect_view()}
                </div>
            }.into_any(),
        })}
    }
}
