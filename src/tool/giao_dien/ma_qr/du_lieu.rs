//! Dữ liệu người quét đã gửi qua một form: lọc, xem ảnh, xuất Excel / CSV.

use leptos::prelude::*;

use super::*;
use crate::components::anh::{AnhMuc, DaiAnh};
use crate::components::format::fmt_int;
use crate::components::ui::{DateInput, NutAnHien, PhanTrang};

#[component]
pub(super) fn DaGui(form: String) -> impl IntoView {
    let loc = RwSignal::new(LocGui { form, trang: 1, ..Default::default() });
    let (tu, den, mo) = (RwSignal::new(String::new()), RwSignal::new(String::new()), RwSignal::new(false));
    Effect::new(move |truoc: Option<(String, String)>| {
        let nay = (tu.get(), den.get());
        if truoc.is_some_and(|t| t != nay) {
            loc.update(|l| (l.tu, l.den, l.trang) = (nay.0.clone(), nay.1.clone(), 1));
        }
        nay
    });
    let kq = Resource::new(move || loc.get(), tool_qrf_da_gui);
    let xuat = move |f: &'static str, ten: &'static str| view! {
        <a class=format!("{NUT_PHU} {NUT_LINK}") rel="external" download data-testid=format!("xuat-{f}")
            href=move || loc.with(|l| format!("{HREF}/du-lieu/xuat?{}", build(&[("form", l.form.clone()), ("tim", l.tim.clone()), ("tu", l.tu.clone()), ("den", l.den.clone()), ("format", f.to_string())])))>{ten}</a>
    };
    view! {
        <section class=KHUNG data-testid="da-gui">
            <div class="flex flex-wrap items-center gap-1.5">
                <input type="search" class=O_NHAP placeholder="Mã, tên, người gửi" aria-label="Tìm" on:change=move |ev| loc.update(|l| (l.tim, l.trang) = (event_target_value(&ev), 1)) />
                <label class="flex items-center gap-1.5 text-[0.8125rem]">"Từ" <DateInput value=tu id="gui-tu" /></label>
                <label class="flex items-center gap-1.5 text-[0.8125rem]">"đến" <DateInput value=den id="gui-den" /></label>
                <span class="ml-auto flex gap-1.5">{xuat("xlsx", "Xuất Excel")} {xuat("csv", "Xuất CSV")}</span>
            </div>
            <Transition fallback=|| view! { <TableSkeleton /> }>{move || Suspend::new(async move {
                match kq.await {
                    Ok(Some(t)) => bang(t, loc, mo).into_any(),
                    Ok(None) => view! { <p class="m-0 text-sm text-ui-muted">"Không tìm thấy form này."</p> }.into_any(),
                    Err(e) => view! { <ErrorNotice title="Không tải được dữ liệu." message=err_text(&e) /> }.into_any(),
                }
            })}</Transition>
        </section>
    }
}

fn bang(t: TrangGui, loc: RwSignal<LocGui>, mo: RwSignal<bool>) -> impl IntoView {
    let tong = t.tong;
    let dau = StoredValue::new(["Thời gian gửi", "Người gửi", "Mã", "Tên"].into_iter().map(String::from).chain(t.cot).collect::<Vec<_>>());
    let dong = StoredValue::new(t.dong);
    let o = |i: usize, v: String, d: &DongGui| match d.anh.iter().find(|a| a.0 == i) {
        Some((_, ids)) if !ids.is_empty() => {
            let anh = ids.iter().enumerate().map(|(n, id)| AnhMuc { url: format!("{HREF}/anh-form/{id}"), ten: format!("{} · ảnh {}", d.ma, n + 1), nhan: None }).collect();
            view! { <DaiAnh anh=anh co="size-12" /> {v.starts_with("nhận").then(|| v)} }.into_any()
        }
        _ => v.into_any(),
    };
    view! {
        <h2 class=format!("{H2} break-words")>{t.form.ten}<span class="ml-2 text-xs font-normal text-ui-muted">{t.mau}</span></h2>
        <div class="flex items-center gap-2 text-[0.8125rem]">
            <span class="font-semibold" data-testid="dem-gui">{if tong == 0 { "Chưa có gì.".to_string() } else { format!("{} lần gửi", fmt_int(tong)) }}</span>
            {(tong > 0).then(|| view! { <NutAnHien mo=mo /> })}
        </div>
        <Show when=move || mo.get() && (tong > 0)>
            <div class="bang-cuon overflow-x-auto"><table class=BANG data-testid="bang-gui">
                {dau_bang(dau.get_value())}
                <tbody>{dong.get_value().into_iter().map(|d| {
                    let gt = d.gia_tri.iter().cloned().enumerate().map(|(i, v)| view! { <td class=format!("{TD} whitespace-pre-line break-words")>{o(i, v, &d)}</td> }).collect_view();
                    view! { <tr><td class=format!("{TD} whitespace-nowrap")>{d.luc}</td><td class=TD>{d.nguoi}</td><td class=format!("{TD} break-all font-semibold")>{d.ma}</td><td class=TD>{d.ten}</td>{gt}</tr> }
                }).collect_view()}</tbody>
            </table></div>
            <PhanTrang trang=loc.with_untracked(|l| l.trang.max(1)) tong=(tong as usize).div_ceil(MOI_TRANG) as i64 on_toi=Callback::new(move |t: i64| loc.update(|l| l.trang = t.max(1))) />
        </Show>
    }
}
