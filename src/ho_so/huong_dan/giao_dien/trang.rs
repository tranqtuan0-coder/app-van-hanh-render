//! Trang `/ho-so/huong-dan`: hàng tiêu đề (tìm, Thiết bị, + Thêm hướng dẫn), nút lọc theo Nhóm thiết bị, bảng / thẻ.

use leptos::prelude::*;
use leptos_router::components::A;
use crate::ho_so::api::*;
use crate::ho_so::giao_dien::cho_ghi::DaiChoGhi;
use crate::ho_so::giao_dien::khung::{err_text, Protected};
use crate::components::ui::{giu_loc, loc_dau};
use crate::ho_so::huong_dan::logic::{filter, OTHER};
use crate::state::{feature_visible, FeaturesContext};
use super::hang::row_view;
use super::them::{Mo, ThemHuongDan};

/// Bảng màu của nút nhóm (nhóm lấy từ Danh sách thiết bị nên tô xoay vòng theo thứ tự).
const TONES: usize = 6;

#[component]
pub fn HuongDanPage() -> impl IntoView {
    view! { <Protected><Inner /></Protected> }
}

#[component]
fn Inner() -> impl IntoView {
    let version = RwSignal::new(0u32);
    let list = Resource::new(move || version.get(), |_| hoso_hd_list());
    let open = RwSignal::new(None::<Mo>);
    let da_luu = RwSignal::new(0u32);
    // Bộ lọc nằm ngoài danh sách để đọc lại danh sách không mất
    let loc = Loc { group: RwSignal::new(loc_dau("nhom")), device: RwSignal::new(loc_dau("thiet-bi")), q: RwSignal::new(loc_dau("tim")) };
    giu_loc(vec![("nhom", loc.group.into()), ("thiet-bi", loc.device.into()), ("tim", loc.q.into())]);
    view! {
        <div class="hd">
            <DaiChoGhi huong_dan=true moi=da_luu on_xong=Callback::new(move |_| version.update(|n| *n += 1)) />
            <Transition fallback=|| view! { <h1 class="hd-h1">{crate::giao_dien::ten_muc("/ho-so/huong-dan", "Hướng dẫn vận hành")}</h1><p class="hs-loading">"Đang tải…"</p> }>
                {move || list.get().map(|r| match r {
                    Ok(v) => view! { <Body v=v open=open loc=loc /> }.into_any(),
                    Err(e) => view! { <h1 class="hd-h1">{crate::giao_dien::ten_muc("/ho-so/huong-dan", "Hướng dẫn vận hành")}</h1><p class="hs-note err" role="alert">{err_text(&e)}</p> }.into_any(),
                })}
            </Transition>
            {move || open.get().map(|m| view! {
                <ThemHuongDan
                    mo=m
                    on_close=Callback::new(move |_| open.set(None))
                    on_saved=Callback::new(move |_| da_luu.update(|n| *n += 1))
                />
            })}
        </div>
    }
}

#[derive(Clone, Copy)]
struct Loc {
    group: RwSignal<String>,
    device: RwSignal<String>,
    q: RwSignal<String>,
}

#[component]
fn Body(v: HdView, open: RwSignal<Option<Mo>>, loc: Loc) -> impl IntoView {
    let features = expect_context::<FeaturesContext>();
    let can_add = v.can_add;
    let nhom_co = StoredValue::new(v.co_nhom.then(|| v.groups.iter().map(|g| g.0.clone()).collect::<Vec<_>>()));
    let show_add = move || can_add && feature_visible(features, Some("hoso.guide_add"));
    let Loc { group, device, q } = loc;
    let rows = StoredValue::new(v.rows.clone());
    let co_nhom = v.co_nhom;
    // Bộ lọc có điều kiện (chốt 17/12/2026): mỗi ô chỉ còn giá trị có hướng dẫn theo các ô kia
    let devices = StoredValue::new(v.devices.clone());
    let devices = move || {
        let (g, d, s) = (group.get(), device.get(), q.get());
        devices.with_value(|ds| ds.iter().filter(|x| x.0 == d || rows.with_value(|rs| !filter(rs, &g, &x.0, &s).is_empty())).cloned().collect::<Vec<_>>())
    };
    let dem = move |g: &str| rows.with_value(|rs| filter(rs, g, &device.get(), &q.get()).len());

    let head = view! {
        <div class="hd-head">
            <h1 class="hd-h1">{crate::giao_dien::ten_muc("/ho-so/huong-dan", "Hướng dẫn vận hành")}</h1>
            <input
                class="hd-in hd-q"
                type="search"
                placeholder="Tìm theo tên hướng dẫn…"
                prop:value=move || q.get()
                on:input=move |ev| q.set(event_target_value(&ev))
            />
            <select class="hd-in hd-dev" aria-label=crate::giao_dien::ten_cot(crate::giao_dien::THIET_BI_HUONG_DAN, "Thiết bị") on:change=move |ev| device.set(event_target_value(&ev))>
                <option value="">{crate::giao_dien::tat_ca(crate::giao_dien::THIET_BI_HUONG_DAN, "Tất cả thiết bị")}</option>
                {move || devices().into_iter().map(|(c, l)| view! { <option value=c.clone() selected=device.get_untracked() == c>{l}</option> }).collect_view()}
            </select>
            {move || show_add().then(|| view! {
                <button type="button" class="hd-add" on:click=move |_| open.set(Some(Mo::Moi(nhom_co.get_value())))>
                    <span class="hd-wide">"+ Thêm hướng dẫn"</span>
                    <span class="hd-narrow">"+ Thêm"</span>
                </button>
            })}
        </div>
    };

    if !v.configured {
        return view! {
            {head}
            <div class="hs-note info">
                "Chưa chọn nguồn cho Hướng dẫn vận hành. Admin vào "
                <A href="/settings?tab=sources">"Cài đặt → Cài đặt dữ liệu → Hồ sơ kỹ thuật"</A>
                "."
            </div>
        }
        .into_any();
    }
    if let Some(p) = v.problem.clone() {
        return view! { {head}<p class="hs-note err" role="alert">{p}</p> }.into_any();
    }

    let chip = move |label: String, key: String, tone: String| {
        let n = dem(&key);
        if n == 0 && !key.is_empty() && group.get() != key {
            return None;
        }
        let k2 = key.clone();
        let k3 = key.clone();
        Some(view! {
            <button
                type="button"
                class=move || format!("hd-g {tone}{}", if group.get() == k2 { " on" } else { "" })
                aria-pressed=move || if group.get() == k3 { "true" } else { "false" }
                on:click=move |_| group.set(key.clone())
            >
                <span>{label}</span>
                <b>{n}</b>
            </button>
        })
    };
    let nhom = StoredValue::new(v.groups.iter().map(|g| g.0.clone()).collect::<Vec<_>>());
    let chips = move || {
        let ds = nhom.get_value().into_iter().enumerate().map(|(i, g)| (g.clone(), g, format!("t{}", i % TONES)));
        ds.chain([("Chưa ghi".into(), OTHER.into(), "tx".into()), ("Tất cả".into(), String::new(), "all".into())]).filter_map(|(l, k, t)| chip(l, k, t)).collect_view()
    };

    view! {
        {head}
        {co_nhom.then(|| view! { <div class="hd-groups" role="group" aria-label=crate::giao_dien::ten_cot(crate::giao_dien::NHOM_HUONG_DAN, "Nhóm")><b class="hd-nhan">{crate::giao_dien::ten_cot(crate::giao_dien::NHOM_HUONG_DAN, "Nhóm")}</b>{chips}</div> })}
        <div class="hd-list">
            <div class="hd-cols">
                <span>"STT"</span><span>{crate::giao_dien::cot_hd("Tên hướng dẫn", "Tên hướng dẫn")}</span><span>{crate::giao_dien::ten_cot(crate::giao_dien::NHOM_HUONG_DAN, "Nhóm")}</span><span>{crate::giao_dien::ten_cot(crate::giao_dien::THIET_BI_HUONG_DAN, "Thiết bị")}</span><span>{crate::giao_dien::cot_hd("Phiên bản", "Phiên bản")}</span><span>{crate::giao_dien::cot_hd("Ngày cập nhật", "Cập nhật")}</span><span></span>
            </div>
            {move || {
                let (g, d, s) = (group.get(), device.get(), q.get());
                let add = v.them_file && show_add();
                rows.with_value(|rs| {
                    let shown = filter(rs, &g, &d, &s);
                    if shown.is_empty() {
                        view! { <p class="hs-empty">"Không có hướng dẫn nào khớp bộ lọc."</p> }.into_any()
                    } else {
                        // STT 1, 2, 3… theo danh sách đang hiển thị
                        shown.into_iter().enumerate().map(|(i, r)| row_view(i + 1, r.clone(), add, open)).collect_view().into_any()
                    }
                })
            }}
        </div>
    }
    .into_any()
}
