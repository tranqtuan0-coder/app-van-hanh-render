//! Trang `/ho-so`: danh sách hạng mục theo hạn.

use leptos::prelude::*;
use leptos_router::components::A;
use crate::ho_so::api::*;
use crate::components::ui::{giu_loc, loc_dau, ExportButtons};
use crate::state::{feature_visible, FeaturesContext};
use super::khung::{Protected, err_text};
use super::hang::row_view;
use super::cho_ghi::DaiChoGhi;
use super::them_file::AddDialog;

#[component]
pub fn HoSoListPage() -> impl IntoView {
    view! { <Protected><ListInner /></Protected> }
}

#[component]
fn ListInner() -> impl IntoView {
    let version = RwSignal::new(0u32);
    let list = Resource::new(move || version.get(), |_| hoso_list());
    // Some(khóa) = đang mở cửa sổ thêm file (khóa rỗng = chưa chọn hạng mục)
    let add = RwSignal::new(None::<String>);
    let da_luu = RwSignal::new(0u32);
    // Bộ lọc nằm ngoài danh sách để đọc lại danh sách không mất
    let dau = loc_dau("muc");
    let loc = Loc { filter: RwSignal::new(if matches!(dau.as_str(), "r" | "a" | "g" | "n") { dau } else { "all".to_string() }), kind: RwSignal::new(loc_dau("loai")), q: RwSignal::new(loc_dau("tim")) };
    giu_loc(vec![("muc", Signal::derive(move || loc.filter.get().replace("all", ""))), ("loai", loc.kind.into()), ("tim", loc.q.into())]);
    view! {
        <DaiChoGhi huong_dan=false moi=da_luu on_xong=Callback::new(move |_| version.update(|n| *n += 1)) />
        <Transition fallback=|| view! { {plain_head()} <p class="hs-loading">"Đang tải danh sách…"</p> }>
            {move || list.get().map(|r| match r {
                Ok(v) => view! { <ListBody v=v add=add loc=loc /> }.into_any(),
                Err(e) => view! { {plain_head()} <p class="hs-note err" role="alert">{err_text(&e)}</p> }.into_any(),
            })}
        </Transition>
        {move || add.get().map(|k| view! {
            <AddDialog
                init=k
                on_close=Callback::new(move |_| add.set(None))
                on_saved=Callback::new(move |_| da_luu.update(|n| *n += 1))
            />
        })}
    }
}

/// Hàng tiêu đề khi chưa có danh sách (đang tải, lỗi, chưa khai báo nguồn).
fn plain_head() -> impl IntoView {
    view! { <div class="hs-head"><h1>{crate::giao_dien::ten_muc("/ho-so", "Danh sách hồ sơ")}</h1></div> }
}

#[derive(Clone, Copy)]
struct Loc {
    filter: RwSignal<String>,
    kind: RwSignal<String>,
    q: RwSignal<String>,
}

#[component]
fn ListBody(v: ListView, add: RwSignal<Option<String>>, loc: Loc) -> impl IntoView {
    let features = expect_context::<FeaturesContext>();
    if !v.configured {
        return view! {
            {plain_head()}
            <div class="hs-note info">
                "Chưa khai báo nguồn dữ liệu cho Hồ sơ kỹ thuật. Admin vào "
                <A href="/settings?tab=sources">"Cài đặt → Cài đặt dữ liệu → Hồ sơ kỹ thuật"</A>
                " để nhập link Google Sheet và thư mục Drive."
            </div>
        }
        .into_any();
    }
    if let Some(p) = v.problem.clone() {
        return view! { {plain_head()} <p class="hs-note err" role="alert">{p}</p> }.into_any();
    }
    let Loc { filter, kind, q } = loc;
    let rows = StoredValue::new(v.rows.clone());
    let can_add = v.can_add;
    let c = v.counts.clone();
    let soon_days = v.soon_days;
    let kinds = StoredValue::new(v.kinds.clone());
    // Bộ lọc có điều kiện (chốt 17/12/2026): chỉ hiện loại còn hồ sơ theo tình trạng và ô tìm đang chọn
    let kinds = move || {
        let (f, k, needle) = (filter.get(), kind.get(), q.get());
        kinds.with_value(|ks| ks.iter().filter(|x| **x == k || rows.with_value(|rs| rs.iter().any(|r| r.matches(&f, x, &needle)))).cloned().collect::<Vec<_>>())
    };

    let shown = move || {
        let f = filter.get();
        let k = kind.get();
        let needle = q.get();
        rows.with_value(|rs| {
            rs.iter()
                .filter(|r| r.matches(&f, &k, &needle))
                .cloned()
                .collect::<Vec<_>>()
        })
    };

    let sum = move |label: String, n: usize, key: &'static str, cls: &'static str| {
        view! {
            <button
                type="button"
                class=move || format!("hs-sumbtn {cls}{}", if filter.get() == key { " on" } else { "" })
                on:click=move |_| filter.set(key.to_string())
            >
                <small>{label}</small>
                {n}
            </button>
        }
    };
    // "+ File" ở từng dòng là gia hạn; nút trên đầu trang mở cửa sổ có tab của quyền nào thì hiện tab đó
    let renew = move || can_add && feature_visible(features, Some("hoso.add"));
    let show_add = move || renew() || (can_add && feature_visible(features, Some("hoso.add_new")));
    let can_view = move || feature_visible(features, Some("hoso.detail"));
    let export = Signal::derive(move || export_query(&filter.get(), &kind.get(), &q.get()));

    view! {
        <div class="hs-head">
            <h1>{crate::giao_dien::ten_muc("/ho-so", "Danh sách hồ sơ")}</h1>
            <input
                class="hs-in"
                type="search"
                aria-label="Tìm hồ sơ"
                placeholder="Tìm theo tên hồ sơ…"
                prop:value=move || q.get()
                on:input=move |ev| q.set(event_target_value(&ev))
            />
            <select class="hs-sel" aria-label=crate::giao_dien::ten_cot(crate::giao_dien::LOAI_HO_SO, "Loại hồ sơ") on:change=move |ev| kind.set(event_target_value(&ev))>
                <option value="">{format!("{}: Tất cả", crate::giao_dien::ten_cot(crate::giao_dien::LOAI_HO_SO, "Loại hồ sơ"))}</option>
                {move || kinds().into_iter().map(|k| view! { <option value=k.clone() selected=kind.get_untracked() == k>{k.clone()}</option> }).collect_view()}
            </select>
            <div class="hs-xuat"><ExportButtons query=export feature="hoso.export" path="/ho-so/xuat" /></div>
            {move || show_add().then(|| view! {
                <button type="button" class="hs-btn fill" on:click=move |_| add.set(Some(String::new()))>
                    "+ Thêm file / hồ sơ"
                </button>
            })}
        </div>
        <div class="hs-sum">
            {sum("Đã hết hạn".to_string(), c.expired, "r", "r")}
            {sum(format!("Sắp hết hạn (≤ {soon_days} ngày)"), c.soon, "a", "a")}
            {sum("Còn hiệu lực".to_string(), c.valid, "g", "g")}
            {sum("Chưa có hạn".to_string(), c.no_date, "n", "t")}
            {sum("Tổng hồ sơ".to_string(), c.total, "all", "t")}
        </div>
        <div class="hs-list">
            <div class="hs-cols">
                <span>"STT"</span><span>{crate::giao_dien::cot_hs("Danh mục", "Danh mục")}</span><span>{crate::giao_dien::ten_cot(crate::giao_dien::LOAI_HO_SO, "Loại")}</span><span>{crate::giao_dien::cot_hs("Tần suất", "Tần suất")}</span><span>{crate::giao_dien::cot_hs("Ngày kết thúc", "Ngày kết thúc")}</span><span>"Tình trạng"</span><span></span>
            </div>
            {move || {
                let items = shown();
                if items.is_empty() {
                    view! { <p class="hs-empty">"Không có hồ sơ nào khớp bộ lọc."</p> }.into_any()
                } else {
                    // STT đánh 1, 2, 3… theo danh sách đang hiển thị (đổi bộ lọc thì đánh lại), không lấy STT của Sheet
                    items.into_iter().enumerate().map(|(i, r)| row_view(i + 1, r, can_view(), renew(), add)).collect_view().into_any()
                }
            }}
        </div>
    }
    .into_any()
}
