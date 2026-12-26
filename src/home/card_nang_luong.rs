//! Thẻ Trang chủ "Năng Lượng" (bản vẽ `Main`, `Mobile`): hàng riêng rộng hết bề ngang; Điện, W Cafe, Nước của tháng này và 2 dòng so sánh.

use leptos::prelude::*;

use crate::components::ui::{mau_theo_ten, number_font_size, APP_CELL, APP_CELL_LABEL, errors_visible, CardFrame, CardLoadError, CardLoading, CardNote};
use crate::nang_luong::api::{nangluong_home, OSo, SoSanh, TheTrangChu};
use crate::nang_luong::ui::{so_luong, SoSanhText};
use crate::state::{FeaturesContext, UserContext};

const SCOPE: &str = "Tháng này";

pub type Data = Resource<Result<Option<TheTrangChu>, ServerFnError>>;

pub const FEATURE: &str = "nangluong.overview";

/// Tạo ở thân `HomePage` (quy tắc hydrate, xem `card_ho_so::resource`).
pub fn resource(features: FeaturesContext) -> Data {
    Resource::new(
        || (),
        move |_| async move {
            match features.0.await {
                Ok(list) if list.iter().any(|f| f == FEATURE) => nangluong_home().await,
                Ok(_) => Ok(None),
                Err(e) => Err(e),
            }
        },
    )
}

/// `co`: cỡ chữ chung của ba số, tự nhỏ lại theo bề rộng ô (Trang chủ có 6 thẻ thì thẻ hẹp hơn).
fn so_to(o: &OSo, co: String) -> impl IntoView {
    let so = match o.gia_tri {
        Some(v) => view! {
            <div class="text-xl font-bold leading-[1.1] md:text-[1.75rem]"><span class="whitespace-nowrap" style=co>{so_luong(v.round())}</span>" "<span class="text-xs font-medium text-ui-ink-3 md:text-[0.8125rem]">{o.don_vi.clone()}</span></div>
        }
        .into_any(),
        None => view! { <div class="text-xl font-bold leading-[1.1] text-ui-muted md:text-[1.75rem]">"–"</div> }.into_any(),
    };
    view! { <div class=format!("{APP_CELL} {}", mau_theo_ten(&o.ten))><div class=APP_CELL_LABEL>{o.ten.clone()}</div><div class="[container-type:inline-size]">{so}</div></div> }
}

/// "So với tháng 11/2026: Điện ▲ 3,8% · W Cafe ▲ 6,0% · Nước ▼ 2,5%"
fn dong_so_sanh(so: &[OSo], lay: fn(&OSo) -> &SoSanh) -> impl IntoView {
    let voi = so.first().map(|o| lay(o).voi.clone()).unwrap_or_default();
    let phan = so
        .iter()
        .enumerate()
        .map(|(i, o)| view! { " "<span class="whitespace-nowrap">{(i > 0).then_some("· ")}{o.ten.clone()}" "<SoSanhText phan_tram=lay(o).phan_tram /></span> })
        .collect_view();
    let thieu = so.iter().any(|o| o.gia_tri.is_some() && (o.thieu > 0 || (lay(o).phan_tram.is_some() && lay(o).thieu > 0)));
    view! { <span>{format!("So với {voi}: ")}{phan}{thieu.then(|| view! { <span class="text-xs text-ui-ink-3">" (có ngày thiếu số liệu)"</span> })}</span> }
}

#[component]
pub fn EnergyCard(data: Data) -> impl IntoView {
    let user = expect_context::<UserContext>();
    let href = crate::apps::find("nangluong").map(|a| a.href).unwrap_or("/");
    view! {
        <Suspense fallback=move || view! { <CardFrame title=crate::components::nav::card_name("nangluong") scope=SCOPE href=href app="nangluong"><CardLoading /></CardFrame> }>
            {Suspend::new(async move {
                match data.await {
                    Ok(Some(t)) if t.so.iter().all(|o| o.gia_tri.is_none()) => {
                        let chu = if t.co_nguon { "Tháng này chưa có số liệu" } else { "Chưa có số liệu" };
                        view! { <CardFrame title=crate::components::nav::card_name("nangluong") scope=t.nhan href=href app="nangluong"><CardNote>{chu}</CardNote></CardFrame> }.into_any()
                    }
                    Ok(Some(t)) => {
                        let co = number_font_size(&t.so.iter().filter_map(|o| o.gia_tri).map(|v| so_luong(v.round())).collect::<Vec<_>>());
                        view! {
                        <CardFrame title=crate::components::nav::card_name("nangluong") scope=t.nhan.clone() href=href app="nangluong">
                            <div class="grid flex-1 grid-cols-[repeat(3,minmax(0,1fr))] gap-2 [--card-num:1.25rem] md:gap-2.5 md:[--card-num:1.75rem]">{t.so.iter().map(|o| so_to(o, co.clone())).collect_view()}</div>
                            <div class="flex flex-col gap-1 rounded-lg bg-ui-chip-soft px-2.5 py-2 text-sm text-ui-ink-2">
                                {dong_so_sanh(&t.so, |o| &o.ky_truoc)}
                                {dong_so_sanh(&t.so, |o| &o.nam_truoc)}
                            </div>
                        </CardFrame>
                    }
                    .into_any()
                    }
                    Ok(None) => ().into_any(),
                    Err(_) => {
                        let show = errors_visible(user).await;
                        view! { <CardFrame title=crate::components::nav::card_name("nangluong") scope=SCOPE href=href app="nangluong"><CardLoadError show=show /></CardFrame> }.into_any()
                    }
                }
            })}
        </Suspense>
    }
}
