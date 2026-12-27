//! Danh sách báo cáo (`/bao-cao`).

use leptos::prelude::*;
use leptos_router::components::A;

use super::chung::*;
use crate::bao_cao::api::{baocao_ds, TomTat};
use crate::bao_cao::kieu::KetQua;
use crate::components::toast::Toasts;
use crate::components::ui::{err_text, errors_visible, LoadError, PhanTrang};
use crate::state::UserContext;

const MOI_TRANG: usize = 12;

#[component]
pub fn DanhSachPage() -> impl IntoView {
    let user = expect_context::<UserContext>();
    let toasts = expect_context::<Toasts>();
    let moi = RwSignal::new(0u32);
    let data = Resource::new(move || moi.get(), |_| baocao_ds());
    let tim = RwSignal::new(String::new());
    let trang = RwSignal::new(1i64);
    let chon = RwSignal::new(Vec::<String>::new());
    let doi_ky = RwSignal::new(None::<TomTat>);
    let xoa = RwSignal::new(None::<Vec<TomTat>>);
    view! {
        <div class="flex flex-col gap-3 px-1 pt-2 text-ui-ink md:gap-4 md:px-0 md:pt-3.5">
            <Transition fallback=|| view! { <div class="h-[20rem] rounded-xl border border-ui-line bg-ui-surface" aria-busy="true"></div> }>
                {move || Suspend::new(async move {
                    let d = match data.await {
                        Ok(d) => d,
                        Err(e) => {
                            let show = errors_visible(user).await;
                            return view! { <LoadError show=show title="Không tải được danh sách báo cáo." message=err_text(&e) /> }.into_any();
                        }
                    };
                    let (sua, tai) = (d.sua, d.tai);
                    let trong = d.ds.is_empty();
                    let ds = StoredValue::new(d.ds);
                    let loc = Memo::new(move |_| {
                        let t = tim.get().trim().to_lowercase();
                        ds.with_value(|v| v.iter().enumerate().filter(|(_, r)| t.is_empty() || r.ten.to_lowercase().contains(&t) || r.ky.ten().to_lowercase().contains(&t)).map(|(i, _)| i).collect::<Vec<_>>())
                    });
                    view! {
                        <header class="flex flex-wrap items-center gap-2 md:gap-3">
                            <h1 class="m-0 mr-auto text-2xl font-bold md:text-[1.75rem]">{crate::giao_dien::ten_muc("/bao-cao", "Danh sách báo cáo")}</h1>
                            {(!trong).then(|| view! { <input type="search" class="h-10 min-w-0 rounded-lg border border-ui-line-strong bg-ui-surface px-3 text-sm text-ui-ink md:w-64" aria-label="Tìm báo cáo" placeholder="Tìm tên, kỳ" prop:value=tim on:input=move |e| { tim.set(event_target_value(&e)); trang.set(1); } /> })}
                            {sua.then(|| view! {
                                {move || (!chon.with(Vec::is_empty)).then(|| view! {
                                    <button type="button" class=NUT_XOA on:click=move |_| xoa.set(Some(ds.with_value(|v| v.iter().filter(|r| chon.with(|c| c.contains(&r.id))).cloned().collect())))>{move || format!("Xóa {} báo cáo", chon.with(Vec::len))}</button>
                                })}
                                <A href="/bao-cao/tao" attr:class="hidden h-10 items-center rounded-lg bg-ui-accent-2 px-4 text-sm font-semibold text-ui-surface md:inline-flex">"+ Tạo báo cáo"</A>
                            })}
                        </header>
                        {move || {
                            let v = loc.get();
                            if v.is_empty() {
                                return view! { <p class=TRONG>{if trong { "Chưa có báo cáo nào" } else { "Không có báo cáo phù hợp" }}</p> }.into_any();
                            }
                            let tong = v.len().div_ceil(MOI_TRANG);
                            let t = (trang.get().max(1) as usize).min(tong);
                            view! {
                                <div class="grid grid-cols-1 gap-3 sm:grid-cols-2 xl:grid-cols-3 md:gap-4">
                                    {v.into_iter().skip((t - 1) * MOI_TRANG).take(MOI_TRANG).map(|i| view! { <The r=ds.with_value(|d| d[i].clone()) sua tai chon doi_ky xoa /> }).collect_view()}
                                </div>
                                <PhanTrang trang=t as i64 tong=tong as i64 on_toi=Callback::new(move |n| trang.set(n)) />
                            }.into_any()
                        }}
                    }.into_any()
                })}
            </Transition>
            {move || doi_ky.get().map(|r| view! { <DoiKy id=r.id ten=r.ten ky=r.ky so_voi=r.so_voi on_dong=Callback::new(move |_| doi_ky.set(None)) /> })}
            {move || xoa.get().map(|v| {
                let n = v.len();
                let cau = match v.as_slice() {
                    [r] => format!("Xóa báo cáo “{}” ({} slide)? Xóa rồi không lấy lại được.", r.ten, r.so_slide),
                    _ => format!("Xóa {n} báo cáo: {}? Xóa rồi không lấy lại được.", v.iter().map(|r| format!("“{}”", r.ten)).collect::<Vec<_>>().join(", ")),
                };
                view! { <XoaBaoCao id=v.into_iter().map(|r| r.id).collect() cau on_dong=Callback::new(move |_| xoa.set(None)) on_xong=Callback::new(move |_| {
                    xoa.set(None);
                    chon.set(vec![]);
                    moi.update(|m| *m += 1);
                    toasts.push(true, format!("Đã xóa {n} báo cáo"));
                }) /> }
            })}
        </div>
    }
}

#[component]
fn The(r: TomTat, sua: bool, tai: bool, chon: RwSignal<Vec<String>>, doi_ky: RwSignal<Option<TomTat>>, xoa: RwSignal<Option<Vec<TomTat>>>) -> impl IntoView {
    let (id, id2) = (r.id.clone(), r.id.clone());
    let (r1, r2) = (r.clone(), r.clone());
    let bia = r.bia.slide.first().map(|s| anh(&r.bia, s, &KetQua::default(), 1)).unwrap_or_default();
    view! {
        <article class="the-noi relative flex flex-col overflow-hidden rounded-xl border border-ui-line bg-ui-surface" data-testid="the-bao-cao">
            <a href=format!("/bao-cao/{}", r.id) class="flex flex-col text-ui-ink no-underline">
                <div class="border-b border-ui-line" aria-hidden="true" inner_html=bia></div>
                <div class="flex flex-col gap-0.5 px-3 pt-2.5">
                    <b class="text-[0.9375rem] [overflow-wrap:anywhere]">{r.ten.clone()}</b>
                    <span class="text-xs text-ui-ink-3">{format!("{} · {} slide", r.ky.ten(), r.so_slide)}</span>
                    <span class="text-xs text-ui-ink-3">{format!("{}{}", if r.nguoi.is_empty() { String::new() } else { format!("{} · ", r.nguoi) }, r.luc)}</span>
                </div>
            </a>
            {sua.then(|| view! {
                <label class="absolute left-2 top-2 flex size-8 cursor-pointer items-center justify-center rounded-lg border border-ui-line bg-ui-surface">
                    <input type="checkbox" class="size-4" aria-label=format!("Chọn {}", r.ten) prop:checked=move || chon.with(|c| c.contains(&id)) on:change=move |_| chon.update(|c| if c.contains(&id2) { c.retain(|x| *x != id2) } else { c.push(id2.clone()) }) />
                </label>
            })}
            <div class="mt-auto flex flex-wrap gap-1.5 p-3">
                {tai.then(|| view! { <a class=format!("{NUT_NHO} inline-flex items-center no-underline") href=format!("/bao-cao/xuat?id={}", r.id) download="" rel="external">"Tải .pptx"</a> })}
                {sua.then(|| view! {
                    <button type="button" class=NUT_NHO on:click=move |_| doi_ky.set(Some(r1.clone()))>"Đổi kỳ"</button>
                    <a class=format!("{NUT_NHO} hidden items-center no-underline md:inline-flex") href=format!("/bao-cao/tao?id={}", r.id)>"Sửa"</a>
                    <button type="button" class=format!("{NUT_NHO} ml-auto text-ui-count-3-ink") on:click=move |_| xoa.set(Some(vec![r2.clone()]))>"Xóa"</button>
                })}
            </div>
        </article>
    }
}
