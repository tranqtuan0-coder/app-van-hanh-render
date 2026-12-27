use leptos::prelude::*;

use super::icons::{Icon, IconKind};
use super::mua::Canh;

/// Khung của trang đăng nhập và đổi mật khẩu: nền sáng, thẻ nổi khối có dải tên màu của app
/// (`docs/giao-dien/tieu-chuan-thiet-ke.md` mục 9).
#[component]
pub fn AuthShell(
    title: &'static str,
    subtitle: &'static str,
    children: Children,
) -> impl IntoView {
    view! {
        <div class="nen-dang-nhap flex min-h-dvh flex-col items-center justify-center gap-5 px-4 py-8 text-ui-ink">
            <Canh kind="canh-dang-nhap" />
            <div class="the-dang-nhap w-full max-w-md animate-fade-up overflow-hidden rounded-2xl bg-ui-surface">
                <div class="dai-dang-nhap flex items-center gap-3 px-6 py-4 text-ui-surface">
                    <div class="flex size-11 shrink-0 items-center justify-center rounded-xl bg-ui-surface text-ui-accent shadow-md">
                        {match crate::giao_dien::dang().logo {
                            0 => view! { <Icon kind=IconKind::Equipment /> }.into_any(),
                            v => view! { <img src=format!("/logo?v={v}") alt="" class="size-9 object-contain" /> }.into_any(),
                        }}
                    </div>
                    <p class="m-0 text-lg font-bold">{crate::giao_dien::ten_app()}</p>
                </div>
                <div class="px-6 pb-7 pt-5">
                    <h1 class="m-0 text-2xl font-bold">{title}</h1>
                    <p class="mb-5 mt-1 text-sm text-ui-muted">{subtitle}</p>
                    {children()}
                </div>
            </div>
        </div>
    }
}
