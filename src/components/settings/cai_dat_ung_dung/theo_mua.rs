//! Khung "Giao diện theo mùa" ở Cài đặt giao diện (chỉ Admin): công tắc cho cả app, từng ngày lễ, thêm ngày lễ mới.
//! Mở trang thì thu gọn, riêng hàng chọn loại ("Tất cả", từng loại) luôn hiện. Công tắc và ô chọn lưu ngay; sửa một dòng thì bấm Lưu của dòng đó (chỉ sáng khi có thay đổi).

use leptos::prelude::*;

use crate::api::mua::{auto_range, clean, md_from_text, md_to_text, mua_bat_chung, mua_bat_loai, mua_cai_dat, mua_luu, mua_xoa, SeasonSetting, SeasonSettings, SHAPES, TEXT_MAX};
use crate::api::{am_lich, mua_canh::SCENES};
use crate::components::mua::SeasonContext;
use crate::components::toast::Toasts;
use crate::components::ui::{err_text, CongTac, NutAnHien};

const FIELD: &str = "h-11 w-full min-w-0 rounded-lg border border-ui-line-strong bg-ui-surface px-2 text-base text-ui-ink md:h-9 md:text-sm";
const LABEL: &str = "flex min-w-0 flex-col gap-1 text-xs text-ui-ink-3";
pub(super) const BTN: &str = "h-11 cursor-pointer whitespace-nowrap rounded-lg px-3 text-sm font-semibold disabled:cursor-not-allowed md:h-9";
pub(super) const BTN_MAIN: &str = "border-0 bg-ui-accent-2 text-ui-surface disabled:bg-ui-chip disabled:text-ui-faint";
const BTN_PLAIN: &str = "border border-ui-line-strong bg-ui-surface text-ui-ink";
const PREVIEW_SECS: u64 = 8;

#[component]
pub(super) fn TheoMua() -> impl IntoView {
    let version = RwSignal::new(0u32);
    let data = Resource::new(move || version.get(), |_| mua_cai_dat());
    let open = RwSignal::new(false);
    view! {
        <section class="rounded-xl border border-ui-line bg-ui-surface px-4 py-3" data-testid="theo-mua">
            <Transition fallback=|| view! { <p class="m-0 text-sm text-ui-muted">"Đang tải…"</p> }>
                {move || Suspend::new(async move {
                    match data.await {
                        Ok(s) => view! { <Khung s=s open=open version=version /> }.into_any(),
                        Err(e) => view! { <p class="m-0 text-sm text-ui-danger">{format!("Không tải được giao diện theo mùa. {}", err_text(&e))}</p> }.into_any(),
                    }
                })}
            </Transition>
        </section>
    }
}

#[component]
fn Khung(s: SeasonSettings, open: RwSignal<bool>, version: RwSignal<u32>) -> impl IntoView {
    let toasts = expect_context::<Toasts>();
    let ctx = expect_context::<SeasonContext>();
    let on = RwSignal::new(s.on);
    let busy = RwSignal::new(false);
    let adding = RwSignal::new(false);
    let changed = Callback::new(move |_: ()| {
        version.update(|v| *v += 1);
        ctx.now.refetch();
    });
    let flip = Callback::new(move |_: ()| {
        let next = !on.get_untracked();
        busy.set(true);
        leptos::task::spawn_local(async move {
            match mua_bat_chung(next).await {
                Ok(()) => {
                    toasts.push(true, if next { "Đã bật giao diện theo mùa cho mọi người." } else { "Đã tắt giao diện theo mùa cho mọi người." });
                    let _ = on.try_set(next);
                    ctx.now.refetch();
                }
                Err(e) => toasts.push(false, err_text(&e)),
            }
            let _ = busy.try_set(false);
        });
    });
    // Bật tắt từng loại: dùng chung giữa hàng ô chọn và các dòng, đổi xong không dựng lại khung (dòng đang sửa dở còn nguyên)
    let rows = StoredValue::new(s.list.into_iter().map(|r| (RwSignal::new(r.on), r)).collect::<Vec<_>>());
    let bat_loai = move |chon: Vec<usize>, bat: bool| {
        let ds = rows.with_value(|v| chon.into_iter().map(|i| (v[i].0, v[i].1.key.clone())).filter(|x| x.0.get_untracked() != bat).collect::<Vec<_>>());
        ds.iter().for_each(|x| x.0.set(bat));
        busy.set(true);
        leptos::task::spawn_local(async move {
            match mua_bat_loai(ds.iter().map(|x| x.1.clone()).collect(), bat).await {
                Ok(()) => {
                    ctx.now.refetch();
                }
                Err(e) => {
                    ds.iter().for_each(|x| { let _ = x.0.try_set(!bat); });
                    toasts.push(false, err_text(&e));
                }
            }
            let _ = busy.try_set(false);
        });
    };
    let tat_ca = Memo::new(move |_| rows.with_value(|v| v.iter().all(|r| r.0.get())));
    let o_chon = move |ten: String, dam: bool, co: Signal<bool>, bam: Callback<bool>| view! {
        <label class=format!("inline-flex min-h-9 cursor-pointer items-center gap-2 rounded-full border border-ui-line-strong bg-ui-surface px-3 text-[0.8125rem] text-ui-ink {}", if dam { "font-bold" } else { "" })>
            <input type="checkbox" class="m-0 size-4 accent-ui-accent-2" checked=co.get_untracked() prop:checked=move || co.get() disabled=move || busy.get() on:change=move |ev| bam.run(event_target_checked(&ev)) />
            {ten}
        </label>
    };
    let blank = SeasonSetting { key: String::new(), name: String::new(), yearly: true, shape: "sao".into(), on: true, from: String::new(), to: String::new(), text: String::new(), scene: String::new() };
    view! {
        <div class="flex flex-wrap items-center justify-between gap-x-3 gap-y-2">
            <div class="min-w-0">
                <h2 class="m-0 text-base font-bold">"Giao diện theo mùa"</h2>
                <p class="m-0 mt-0.5 text-[0.8125rem] text-ui-muted">"Ảnh nền, hiệu ứng 3D và câu chúc ở trang đăng nhập, Trang chủ, Tổng quan"</p>
            </div>
            <div class="flex items-center gap-3">
                <span class="text-[0.8125rem] text-ui-ink-3">{move || if on.get() { "Đang bật" } else { "Đang tắt" }}</span>
                <CongTac on=on busy=busy on_click=flip label="Giao diện theo mùa cho cả app" />
                <NutAnHien mo=open />
            </div>
        </div>
        <div class="mt-3 flex flex-wrap gap-2" class:opacity-50=move || !on.get() data-testid="chon-loai">
            {o_chon("Tất cả".into(), true, tat_ca.into(), Callback::new(move |b| bat_loai((0..rows.with_value(Vec::len)).collect(), b)))}
            {rows.with_value(|v| v.iter().enumerate().map(|(i, (co, r))| o_chon(r.name.clone(), false, (*co).into(), Callback::new(move |b| bat_loai(vec![i], b)))).collect_view())}
        </div>
        {move || open.get().then(|| view! {
            <div class="mt-3 flex flex-col gap-2 border-t border-ui-line-soft pt-3">
                {rows.get_value().into_iter().map(|(on, r)| view! { <Dong saved=r on changed=changed on_cancel=None /> }).collect_view()}
                {
                    let blank = blank.clone();
                    move || if adding.get() {
                        view! { <Dong saved=blank.clone() on=RwSignal::new(true) changed=changed on_cancel=Some(Callback::new(move |_| adding.set(false))) /> }.into_any()
                    } else {
                        view! {
                            <button type="button" class=format!("{BTN} {BTN_PLAIN} w-full md:w-fit") on:click=move |_| adding.set(true)>"+ Thêm ngày lễ"</button>
                        }
                        .into_any()
                    }
                }
            </div>
        })}
    }
}

/// Hôm nay theo giờ Việt Nam, "YYYY-MM-DD" (chỉ chạy trên trình duyệt).
fn hom_nay() -> String {
    #[cfg(feature = "hydrate")]
    let ms = web_sys::js_sys::Date::now();
    #[cfg(not(feature = "hydrate"))]
    let ms = 0.0;
    // 2440588 = ngày Julius của 1/1/1970
    am_lich::ymd(2440588 + ((ms / 3_600_000.0 + 7.0) / 24.0) as i64)
}

/// Mùng 1 Tết sắp tới: lễ Tết app tự tính kết thúc vào mùng 7.
fn ngay_mung_1(today: &str) -> Option<String> {
    Some(am_lich::ymd(am_lich::parse(&auto_range("tet", today)?.1)? - 6))
}

/// Một ngày lễ. `on_cancel` có giá trị = đang thêm ngày mới.
#[component]
fn Dong(saved: SeasonSetting, on: RwSignal<bool>, changed: Callback<()>, on_cancel: Option<Callback<()>>) -> impl IntoView {
    let toasts = expect_context::<Toasts>();
    let ctx = expect_context::<SeasonContext>();
    let is_new = on_cancel.is_some();
    let own = is_new || saved.is_own();
    let show = |yearly: bool, d: &str| if yearly { md_to_text(d) } else { d.to_string() };
    let name = RwSignal::new(saved.name.clone());
    let yearly = RwSignal::new(saved.yearly);
    let from = RwSignal::new(show(saved.yearly, &saved.from));
    let to = RwSignal::new(show(saved.yearly, &saved.to));
    let shape = RwSignal::new(saved.shape.clone());
    let text = RwSignal::new(saved.text.clone());
    let scene = RwSignal::new(saved.scene.clone());
    let busy = RwSignal::new(false);
    let asking = RwSignal::new(false);
    let saved = RwSignal::new(saved);
    // Ngày gõ sai thì để rỗng: `clean` báo lỗi
    let current = move || {
        let day = |s: RwSignal<String>| if yearly.get() { md_from_text(&s.get()).unwrap_or_default() } else { s.get() };
        SeasonSetting { key: saved.with(|s| s.key.clone()), name: name.get(), yearly: yearly.get(), shape: shape.get(), on: on.get(), from: day(from), to: day(to), text: text.get(), scene: scene.get() }
    };
    let dirty = move || {
        let c = current();
        is_new || saved.with(|s| c != SeasonSetting { on: c.on, ..s.clone() })
    };
    let done = move |ok: Result<(), ServerFnError>, msg: String| {
        match ok {
            Ok(()) => {
                toasts.push(true, msg);
                changed.run(());
                if let Some(cb) = on_cancel {
                    cb.run(());
                }
            }
            Err(e) => toasts.push(false, err_text(&e)),
        }
        let _ = busy.try_set(false);
    };
    let save = move |_| match clean(&untrack(current)) {
        Err(m) => toasts.push(false, m),
        Ok(row) => {
            busy.set(true);
            leptos::task::spawn_local(async move {
                let msg = format!("Đã lưu: {}.", row.name);
                let r = mua_luu(row.clone()).await;
                if is_new || r.is_err() {
                    return done(r, msg);
                }
                // Dòng có sẵn: giữ nguyên danh sách, các dòng khác đang sửa dở không mất
                let _ = name.try_set(row.name.clone());
                let _ = text.try_set(row.text.clone());
                let _ = saved.try_set(row);
                toasts.push(true, msg);
                ctx.now.refetch();
                let _ = busy.try_set(false);
            });
        }
    };
    let remove = move |_| {
        busy.set(true);
        leptos::task::spawn_local(async move {
            let (key, name) = saved.with_untracked(|s| (s.key.clone(), s.name.clone()));
            done(mua_xoa(key).await, format!("Đã xóa: {name}."));
        });
    };
    let try_it = move |_| {
        // Tết thì xem thử cảnh mùng 1
        let row = untrack(current);
        let today = hom_nay();
        let day = if row.key == "tet" { ngay_mung_1(&today).unwrap_or(today) } else { today };
        ctx.preview.set(Some(row.now(&day)));
        set_timeout(move || ctx.preview.set(None), std::time::Duration::from_secs(PREVIEW_SECS));
    };
    let date = move |label: &'static str, value: RwSignal<String>| {
        view! {
            <label class=LABEL>
                {label}
                {move || {
                    let every = yearly.get();
                    view! {
                        <input
                            type=if every { "text" } else { "date" }
                            placeholder=if every { "ngày/tháng" } else { "" }
                            class=FIELD
                            prop:value=move || value.get()
                            on:input=move |ev| value.set(event_target_value(&ev))
                        />
                    }
                }}
            </label>
        }
    };
    view! {
        <div
            class="grid grid-cols-2 items-end gap-2 rounded-[10px] border border-ui-line px-3 py-2.5 lg:grid-cols-[minmax(0,1.4fr)_minmax(0,1fr)_minmax(0,1fr)_minmax(0,1.1fr)_minmax(0,1.4fr)_minmax(0,1.2fr)_auto]"
            data-testid="dong-mua"
        >
            <div class="col-span-2 flex min-w-0 flex-col gap-1 lg:col-span-1">
                <div class="flex items-center gap-2">
                    {if own {
                        view! { <input type="text" aria-label="Tên ngày lễ" placeholder="Tên ngày lễ" maxlength=TEXT_MAX class=FIELD prop:value=move || name.get() on:input=move |ev| name.set(event_target_value(&ev)) /> }.into_any()
                    } else {
                        view! { <b class="min-w-0 text-sm">{name.get_untracked()}</b> }.into_any()
                    }}
                </div>
                {if own {
                    view! {
                        <label class="inline-flex min-h-8 items-center gap-1.5 text-xs text-ui-ink-3 lg:min-h-0">
                            <input
                                type="checkbox"
                                class="m-0 size-4 accent-ui-accent-2"
                                checked=yearly.get_untracked()
                                prop:checked=move || yearly.get()
                                on:change=move |ev| {
                                    // Hai kiểu ghi ngày khác nhau nên phải nhập lại
                                    from.set(String::new());
                                    to.set(String::new());
                                    yearly.set(event_target_checked(&ev));
                                }
                            />
                            "Lặp hằng năm"
                        </label>
                    }
                    .into_any()
                } else {
                    let note = move || if yearly.get() { "Lặp hằng năm" } else if from.with(|f| f.is_empty()) { "Theo âm lịch: app tự tính ngày" } else { "Đang dùng ngày nhập riêng" };
                    view! { <span class="text-xs text-ui-muted">{note}</span> }.into_any()
                }}
            </div>
            {date("Từ ngày", from)}
            {date("Đến ngày", to)}
            <label class=format!("{LABEL} col-span-2 lg:col-span-1")>
                "Hiệu ứng"
                <select class=FIELD on:change=move |ev| shape.set(event_target_value(&ev))>
                    {SHAPES.iter().map(|&(key, label)| view! { <option value=key selected=move || shape.with(|s| s == key)>{label}</option> }).collect_view()}
                </select>
            </label>
            <label class=format!("{LABEL} col-span-2 lg:col-span-1")>
                "Câu chúc"
                <input type="text" maxlength=TEXT_MAX class=FIELD prop:value=move || text.get() on:input=move |ev| text.set(event_target_value(&ev)) />
            </label>
            <label class=format!("{LABEL} col-span-2 lg:col-span-1")>
                "Ảnh nền"
                <select class=FIELD on:change=move |ev| scene.set(event_target_value(&ev))>
                    <option value="" selected=move || scene.with(|s| s.is_empty())>"Theo ngày"</option>
                    {SCENES.iter().map(|c| view! { <option value=c.key selected=move || scene.with(|s| s == c.key)>{c.name()}</option> }).collect_view()}
                </select>
            </label>
            <div class="col-span-2 flex flex-wrap justify-end gap-1.5 lg:col-span-1 lg:flex-nowrap">
                <button type="button" class=format!("{BTN} {BTN_PLAIN}") on:click=try_it>"Xem thử"</button>
                {match on_cancel {
                    Some(cb) => view! { <button type="button" class=format!("{BTN} {BTN_PLAIN}") on:click=move |_| cb.run(())>"Hủy"</button> }.into_any(),
                    None if own => view! {
                        {move || if asking.get() {
                            view! { <button type="button" class=format!("{BTN} border-0 bg-[#c62828] text-white") disabled=move || busy.get() on:click=remove>"Xóa thật?"</button> }.into_any()
                        } else {
                            view! { <button type="button" class=format!("{BTN} border border-ui-line-strong bg-ui-surface text-[#c62828]") on:click=move |_| asking.set(true)>"Xóa"</button> }.into_any()
                        }}
                    }
                    .into_any(),
                    None => ().into_any(),
                }}
                <button type="button" class=format!("{BTN} {BTN_MAIN}") disabled=move || busy.get() || !dirty() on:click=save>"Lưu"</button>
            </div>
        </div>
    }
}
