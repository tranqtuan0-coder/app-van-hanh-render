//! Trang "Tài khoản của tôi", một trang liền, không có tab con (người dùng chốt 25/12/2026). ADMIN: thông tin của mình,
//! Người dùng, Bộ phận. Trưởng bộ phận: thông tin của mình, người trong bộ phận. Người khác: thông tin của mình.

use leptos::prelude::*;

use super::TaiKhoanCuaToi;
use crate::api::auth::CurrentUser;
use crate::components::settings::bo_phan::DepartmentsPanel;
use crate::components::settings::nguoi_dung::AccountsPanel;
use crate::components::ui::NutAnHien;
use crate::pages::my_department::BoPhanCuaToi;

/// Tín hiệu tải lại dùng chung của trang: đổi ở phần này thì phần kia đọc lại.
#[derive(Clone, Copy)]
struct TaiLai(RwSignal<u32>);

pub fn tai_lai() -> RwSignal<u32> {
    use_context::<TaiLai>().map_or_else(|| RwSignal::new(0), |t| t.0)
}

#[component]
fn TieuDe() -> impl IntoView {
    view! { <h1 class="m-0 mb-3 text-xl font-bold md:text-[1.75rem]">"Tài khoản của tôi"</h1> }
}

/// Trang của ADMIN. `mo_bo_phan`: mở sẵn phần Bộ phận (đường dẫn `?tab=departments`).
#[component]
pub fn TaiKhoanAdmin(mo_bo_phan: bool, user: CurrentUser) -> impl IntoView {
    provide_context(TaiLai(RwSignal::new(0u32)));
    let mo = RwSignal::new(mo_bo_phan);
    view! {
        <TieuDe />
        <TaiKhoanCuaToi user=user />
        <section class="mt-6">
            <AccountsPanel />
        </section>
        <section class="mt-6" data-testid="phan-bo-phan">
            <div class="mb-2 flex items-center gap-3">
                <h2 class="m-0 text-lg font-bold">"Bộ phận"</h2>
                <NutAnHien mo=mo />
            </div>
            {move || mo.get().then(|| view! { <DepartmentsPanel /> })}
        </section>
    }
}

#[component]
pub fn TaiKhoanThuong(user: CurrentUser) -> impl IntoView {
    view! {
        <TieuDe />
        <TaiKhoanCuaToi user=user />
        <BoPhanCuaToi />
    }
}
