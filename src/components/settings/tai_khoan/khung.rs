//! Khung trang "Tài khoản của tôi": tiêu đề và hàng nút chọn phần. ADMIN: Của tôi, Người dùng, Bộ phận.
//! Trưởng bộ phận: Của tôi, Bộ phận của tôi. Người khác: không có hàng nút.

use leptos::prelude::*;

use super::TaiKhoanCuaToi;
use crate::api::auth::CurrentUser;
use crate::api::departments::my_department;
use crate::api::settings::dem_tai_khoan;
use crate::components::nav::MY_DEPARTMENT_HREF;
use crate::components::settings::bo_phan::DepartmentsPanel;
use crate::components::settings::nguoi_dung::AccountsPanel;

const HREF_TOI: &str = "/settings?tab=account";
const NUT: &str = "inline-flex h-9 items-center whitespace-nowrap rounded-full px-3.5 text-[0.8125rem] font-semibold no-underline";

/// Tín hiệu tải lại dùng chung của trang: danh sách đổi thì số trên hàng nút đổi theo.
#[derive(Clone, Copy)]
struct TaiLai(RwSignal<u32>);

pub fn tai_lai() -> RwSignal<u32> {
    use_context::<TaiLai>().map_or_else(|| RwSignal::new(0), |t| t.0)
}

#[component]
pub fn TieuDe() -> impl IntoView {
    view! { <h1 class="m-0 mb-3 text-xl font-bold md:text-[1.75rem]">"Tài khoản của tôi"</h1> }
}

fn nut(href: &'static str, ten: AnyView, dang: bool) -> impl IntoView {
    let mau = if dang { "bg-ui-accent-2 text-ui-surface" } else { "bg-ui-chip text-ui-ink" };
    view! { <a href=href class=format!("{NUT} {mau}") aria-current=dang.then_some("page")>{ten}</a> }
}

/// Trang của ADMIN. `phan`: account, users, departments.
#[component]
pub fn TaiKhoanAdmin(phan: &'static str, user: CurrentUser) -> impl IntoView {
    let lai = RwSignal::new(0u32);
    provide_context(TaiLai(lai));
    let dem = Resource::new(move || lai.get(), |_| dem_tai_khoan());
    let so = move |bo_phan: bool| {
        view! {
            <Transition fallback=|| ()>
                {move || dem.get().and_then(|r| r.ok()).map(|(n, b)| format!(" ({})", if bo_phan { b } else { n }))}
            </Transition>
        }
    };
    view! {
        <TieuDe />
        <nav class="mb-3 flex flex-wrap gap-1.5" aria-label="Tài khoản của tôi">
            {nut(HREF_TOI, "Của tôi".into_any(), phan == "account")}
            {nut("/settings?tab=users", view! { <span class="whitespace-pre">"Người dùng"{so(false)}</span> }.into_any(), phan == "users")}
            {nut("/settings?tab=departments", view! { <span class="whitespace-pre">"Bộ phận"{so(true)}</span> }.into_any(), phan == "departments")}
        </nav>
        {match phan {
            "users" => view! { <AccountsPanel /> }.into_any(),
            "departments" => view! { <DepartmentsPanel /> }.into_any(),
            _ => view! { <TaiKhoanCuaToi user=user /> }.into_any(),
        }}
    }
}

pub fn nut_truong(dang_bo_phan: bool) -> impl IntoView {
    view! {
        <nav class="mb-3 flex flex-wrap gap-1.5" aria-label="Tài khoản của tôi">
            {nut(HREF_TOI, "Của tôi".into_any(), !dang_bo_phan)}
            {nut(MY_DEPARTMENT_HREF, "Bộ phận của tôi".into_any(), dang_bo_phan)}
        </nav>
    }
}

/// Hàng nút của trưởng bộ phận; người khác không thấy gì.
#[component]
fn NutTruong() -> impl IntoView {
    let cua_toi = Resource::new(|| (), |_| my_department());
    view! {
        <Suspense fallback=|| ()>
            {move || cua_toi.get().and_then(|r| r.ok()).flatten().filter(|d| d.is_head).map(|_| nut_truong(false))}
        </Suspense>
    }
}

#[component]
pub fn TaiKhoanThuong(user: CurrentUser) -> impl IntoView {
    view! {
        <TieuDe />
        <NutTruong />
        <TaiKhoanCuaToi user=user />
    }
}
