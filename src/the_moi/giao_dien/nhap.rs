//! Trang Nhập (`/the/<khóa>/nhap`): lưu xong form trống lại để nhập dòng tiếp.

use leptos::prelude::*;
use leptos_router::components::A;

use super::chung::*;
use super::form::FormDong;
use crate::components::ui::{err_text, errors_visible, LoadError};
use crate::state::UserContext;
use crate::the_moi::api::the_moi_mau_nhap;

#[component]
pub fn NhapPage() -> impl IntoView {
    theo_the(trang)
}

fn trang(m: DangMo) -> impl IntoView {
    let user = expect_context::<UserContext>();
    let data = Resource::new(|| (), move |_| the_moi_mau_nhap(m.so));
    let luot = RwSignal::new(0u32);
    // Form giữ ảnh đang chọn, chỉ trình duyệt giữ được: máy chủ không dựng form, dựng thì treo trang
    let co_form = RwSignal::new(false);
    Effect::new(move |_| co_form.set(true));
    let duong = crate::giao_dien::giu(&m.duong("/nhap"));
    let ten = crate::giao_dien::ten_muc(duong, crate::components::nav::muc_goc(duong).unwrap_or("Nhập"));
    view! {
        <div class=format!("mau-{} mx-auto flex max-w-[46rem] flex-col gap-3 px-1 pt-2 text-ui-ink md:gap-4 md:px-0 md:pt-3.5", m.khoa())>
            <header class="flex items-center gap-3">
                <h1 class="m-0 mr-auto text-2xl font-bold first-letter:uppercase md:text-[1.75rem]">{ten}</h1>
                <A href=m.duong("") attr:class=format!("{NUT_PHU} inline-flex items-center no-underline")>"Xem danh sách"</A>
            </header>
            <Suspense fallback=|| view! { <div class="h-[20rem] rounded-xl border border-ui-line bg-ui-surface" aria-busy="true"></div> }>
                {move || Suspend::new(async move {
                    match data.await {
                        Ok(Some(x)) => {
                            let x = StoredValue::new(x);
                            view! {
                                <div class="rounded-xl border border-ui-line bg-ui-surface p-4 md:p-5">
                                    {move || { luot.get(); co_form.get().then(|| view! { <FormDong m mau=x.get_value() dong=None on_xong=Callback::new(move |_| luot.update(|n| *n += 1)) /> }) }}
                                </div>
                            }.into_any()
                        }
                        Ok(None) => view! { <p class=TRONG>"Thẻ này không nhận nhập trong app, hoặc bạn chưa có quyền nhập."</p> }.into_any(),
                        Err(e) => {
                            let show = errors_visible(user).await;
                            view! { <LoadError show=show title="Không mở được trang nhập." message=err_text(&e) /> }.into_any()
                        }
                    }
                })}
            </Suspense>
        </div>
    }
}
