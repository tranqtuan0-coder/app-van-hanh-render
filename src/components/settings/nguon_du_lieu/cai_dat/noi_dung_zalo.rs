//! Mục G, phần "Nội dung bot trả lời và gửi": bật tắt từng nội dung, chọn từng chi tiết, hỏi thử ngay trong app.

use leptos::prelude::*;

use super::bao_cao_zalo::{CHON, O_CHON};
use super::bot_zalo::DONG;
use super::chung::FGCtx;
use crate::api::zalo::{zalo_cot, zalo_hoi_thu, zalo_noi_dung_luu, ZaloCo, ZaloNoiDung, NOI_DUNG};
use crate::components::toast::Toasts;
use crate::components::ui::form_chung::{CauLoi, NHAN, NUT_CHINH, NUT_NHO, NUT_PHU, O};
use crate::components::ui::{da_doi, err_text, CongTac, Dialog, DialogActions};

#[component]
pub(super) fn NoiDungZalo(co: Vec<ZaloCo>, luu: Vec<ZaloNoiDung>, mo: RwSignal<bool>) -> impl IntoView {
    let d = expect_context::<FGCtx>().zalo;
    let toasts = expect_context::<Toasts>();
    let ban = RwSignal::new(false);
    let sua = RwSignal::new(None::<(ZaloCo, ZaloNoiDung)>);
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
                <summary class="cursor-pointer text-ui-accent" on:click=move |_| mo.update(|m| *m = !*m)>{format!("Chọn nội dung và chi tiết ({})", co.len())}</summary>
                <p class="mb-1 mt-2">"Bot đọc số đang có trong app ngay lúc được hỏi hoặc lúc gửi. Muốn bot có số mới: nhập trong app, hoặc đồng bộ app từ Sheet."</p>
                <ul class="m-0 list-none p-0">
                    {co.into_iter().map(|b| {
                        let n = luu.iter().find(|n| n.ma == b.ma).cloned().unwrap_or(ZaloNoiDung { ma: b.ma.clone(), bat: true, tat: Vec::new() });
                        let gui = match (b.bang, n.tat.is_empty()) {
                            (false, _) => b.chi_tiet.iter().filter(|c| !n.tat.contains(&c.0)).map(|c| c.1.as_str()).collect::<Vec<_>>().join(", "),
                            (true, true) => "mọi cột của bảng".to_string(),
                            (true, false) => format!("mọi cột, trừ {}", n.tat.join(", ")),
                        };
                        let (n1, n2, b2) = (n.clone(), n.clone(), b.clone());
                        view! {
                            <li class=DONG data-ma=b.ma.clone()>
                                <CongTac on=n.bat busy=ban label=format!("Trả lời: {}", b.ten) on_click=Callback::new(move |()| bat_tat(n1.clone())) />
                                <span class="flex min-w-56 flex-1 flex-col gap-0.5">
                                    <b>{b.ten.clone()}</b>
                                    <span>"Hỏi: "{b.cau.join(" · ")}</span>
                                    {(!gui.is_empty()).then(|| view! { <span class="text-xs text-ui-muted">"Gửi: "{gui}</span> })}
                                    <span class="text-xs text-ui-muted">
                                        "Lấy từ "{b.nguon.clone()}{if NOI_DUNG.iter().any(|x| x.0 == b.ma) { " · có trong Báo cáo tự gửi" } else { " · chỉ trả lời khi hỏi" }}
                                    </span>
                                </span>
                                {(b.bang || !b.chi_tiet.is_empty()).then(|| view! { <button type="button" class=NUT_NHO on:click=move |_| sua.set(Some((b2.clone(), n2.clone())))>"Chọn chi tiết"</button> })}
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
fn FormChiTiet(b: ZaloCo, n: ZaloNoiDung, dong: Callback<()>, xong: Callback<()>) -> impl IntoView {
    // Bảng tra cứu: các cột đọc lúc mở, vì đọc hết mọi bảng thì mục G mở chậm
    let co = RwSignal::new(if b.bang { None } else { Some(Ok(b.chi_tiet.clone())) });
    if b.bang {
        let ma = b.ma.clone();
        leptos::task::spawn_local(async move {
            let r = zalo_cot(ma).await.map(|ds| ds.into_iter().map(|c| (c.clone(), c)).collect::<Vec<_>>()).map_err(|e| err_text(&e));
            let _ = co.try_set(Some(r));
        });
    }
    view! {
        <Dialog title=b.ten.clone() on_close=dong>
            {move || match co.get() {
                None => view! { <p class="m-0 p-4 text-sm md:p-5">"Đang đọc các cột…"</p> }.into_any(),
                Some(Err(e)) => view! { <p class="m-0 p-4 text-sm text-ui-danger md:p-5">{e}</p> }.into_any(),
                Some(Ok(ct)) => view! { <ChonChiTiet ct n=n.clone() dong xong /> }.into_any(),
            }}
        </Dialog>
    }
}

#[component]
fn ChonChiTiet(ct: Vec<(String, String)>, n: ZaloNoiDung, dong: Callback<()>, xong: Callback<()>) -> impl IntoView {
    let toasts = expect_context::<Toasts>();
    let ma_ct = StoredValue::new(ct.iter().map(|c| c.0.clone()).collect::<Vec<_>>());
    let f = RwSignal::new(n);
    let doi = da_doi(move || f.get());
    let ban = RwSignal::new(false);
    let loi = RwSignal::new(None::<String>);
    let het = move || f.with(|n| ma_ct.with_value(|m| !m.is_empty() && m.iter().all(|c| n.tat.contains(c))));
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
    // Giữ thứ tự của các chi tiết để so được với lúc mở
    let dat = move |ma: &str, co: bool| f.update(|n| n.tat = ma_ct.with_value(|m| m.iter().filter(|c| if *c == ma { !co } else { n.tat.contains(c) }).cloned().collect()));
    view! {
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
                    {ct.into_iter().map(|(ma, ten)| {
                        let m2 = ma.clone();
                        view! {
                            <label class=CHON>
                                <input type="checkbox" class=O_CHON prop:checked=move || f.with(|n| !n.tat.contains(&ma)) on:change=move |ev| dat(&m2, event_target_checked(&ev)) />
                                {ten}
                            </label>
                        }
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
        tin.set(None);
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
