//! Cửa sổ Cách tính tồn: chọn cho từng loại, từng nhóm; mỗi dòng có đề xuất.

use leptos::prelude::*;

use super::chung::{CauLoi, NUT_NHO, NUT_PHU};
use crate::components::format::fmt_int;
use crate::components::toast::Toasts;
use crate::components::ui::{err_text, Dialog, DialogActions, CHON};
use crate::vat_tu::api::*;

/// Ba cách tính kèm giải thích một dòng.
#[component]
pub fn GiaiThichCach() -> impl IntoView {
    view! {
        <dl class="m-0 rounded-lg bg-ui-chip-soft px-3 py-2 text-sm">
            {CACH.map(|(_, ten, chu)| view! { <div class="border-t border-ui-line-soft py-1.5 first:border-t-0"><dt class="font-semibold">{ten}</dt><dd class="m-0 text-xs text-ui-ink-2">{chu}</dd></div> }).collect_view()}
        </dl>
    }
}

#[component]
pub fn CachTinh(on_dong: Callback<()>, on_doi: Callback<()>) -> impl IntoView {
    let toasts = expect_context::<Toasts>();
    let loi = RwSignal::new(None::<String>);
    let moi = RwSignal::new(0u32);
    let ds = LocalResource::new(move || {
        moi.track();
        vattu_cach_tinh()
    });
    let luu = Action::new(|(l, n, c): &(String, String, String)| vattu_luu_cach(l.clone(), n.clone(), c.clone()));
    let ban = luu.pending();
    Effect::new(move |_| match luu.value().get() {
        Some(Ok(r)) => {
            if r.ok {
                toasts.push(true, r.message);
                on_doi.run(());
            } else {
                loi.set(Some(r.message));
            }
            moi.update(|n| *n += 1);
        }
        Some(Err(e)) => {
            loi.set(Some(err_text(&e)));
            moi.update(|n| *n += 1);
        }
        None => {}
    });
    let dong = move |d: DongCach| {
        let ca_loai = d.nhom.is_empty();
        let ten = if ca_loai { format!("{} (cả loại)", ten_loai(&d.loai)) } else { format!("Nhóm {}", d.nhom) };
        let (loai, nhom, dang) = (d.loai.clone(), d.nhom.clone(), d.cach.clone());
        let trong = if ca_loai { format!("Mặc định: {}", ten_cach(&d.dung)) } else { format!("Như cả loại: {}", ten_cach(&d.dung)) };
        let khac = (d.dung != d.de_xuat).then(|| {
            let (l, n, c) = (d.loai.clone(), d.nhom.clone(), d.de_xuat.clone());
            view! { <button type="button" class=NUT_NHO disabled=move || ban.get() on:click=move |_| { loi.set(None); luu.dispatch((l.clone(), n.clone(), c.clone())); }>"Dùng đề xuất"</button> }
        });
        let co_rieng = !d.cach.is_empty();
        view! {
            <li class=format!("flex flex-col gap-1.5 border-t border-ui-line-soft py-2.5 {}", if ca_loai { "" } else { "pl-4" }) data-testid="dong-cach">
                <div class="flex flex-wrap items-center gap-2 text-sm">
                    <span class="mr-auto min-w-0 [overflow-wrap:anywhere]"><b>{ten.clone()}</b><span class="text-xs text-ui-muted">{format!(" · {} vật tư", fmt_int(d.so_vat_tu))}</span></span>
                    <select class=format!("{CHON} max-md:w-full max-md:max-w-none") aria-label=format!("Cách tính của {ten}") disabled=move || ban.get() on:change=move |e| { loi.set(None); luu.dispatch((loai.clone(), nhom.clone(), event_target_value(&e))); }>
                        <option value="" selected=!co_rieng>{if co_rieng { if ca_loai { "Mặc định".to_string() } else { "Như cả loại".to_string() } } else { trong }}</option>
                        {CACH.map(|(k, t, _)| view! { <option value=k selected=dang == k>{t}</option> }).collect_view()}
                    </select>
                </div>
                <div class="flex items-center justify-between gap-2 text-xs text-ui-ink-2"><span>{format!("Đề xuất: {}. {}.", ten_cach(&d.de_xuat), d.ly_do)}</span>{khac}</div>
            </li>
        }
    };
    view! {
        <Dialog title="Cách tính tồn" on_close=on_dong>
            <div class="flex flex-col gap-3 p-3 md:p-5" data-testid="cach-tinh">
                <GiaiThichCach />
                {move || match ds.get() {
                    None => view! { <p class="m-0 text-sm text-ui-muted">"Đang tải…"</p> }.into_any(),
                    Some(Err(e)) => view! { <CauLoi loi=Some(err_text(&e)) /> }.into_any(),
                    Some(Ok(l)) => view! { <ul class="m-0 list-none p-0">{l.into_iter().map(dong).collect_view()}</ul> }.into_any(),
                }}
                <p class="m-0 text-xs text-ui-muted">"Áp dụng từ lần kiểm kê sau, số đang có giữ nguyên. Chọn riêng cho một vật tư ở nút Sửa của vật tư đó."</p>
                <CauLoi loi />
                <DialogActions><button type="button" class=NUT_PHU on:click=move |_| on_dong.run(())>"Đóng"</button></DialogActions>
            </div>
        </Dialog>
    }
}
