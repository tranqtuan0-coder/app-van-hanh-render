//! Cửa sổ "Xóa nhật ký cũ": khoảng ngày, loại nhật ký, số dòng sẽ xóa, tải Excel trước khi xóa, tự xóa theo tháng.

use leptos::prelude::*;

use crate::api::nhat_ky::{nhat_ky_dem, nhat_ky_luu_thang, nhat_ky_thang, nhat_ky_xoa, LOAI, THANG};
use crate::components::modal::Modal;
use crate::components::toast::Toasts;
use crate::components::ui::date_input::DateInput;
use crate::components::ui::err_text;

const NUT: &str = "h-10 whitespace-nowrap rounded-[10px] border border-ui-line-strong bg-ui-surface px-3.5 text-sm font-semibold text-ui-ink";

/// "8.412"
fn so(n: i64) -> String {
    let s = n.to_string();
    let mut ra = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 {
            ra.push('.');
        }
        ra.push(c);
    }
    ra
}

fn dung_luong(b: i64) -> String {
    if b >= 1024 * 1024 { format!("{} MB", so((b + 512 * 1024) / (1024 * 1024))) } else { format!("{} KB", so((b + 1023) / 1024)) }
}

#[component]
pub(super) fn XoaNhatKy(dong: Callback<()>, xong: Callback<()>) -> impl IntoView {
    let toasts = expect_context::<Toasts>();
    let tu = RwSignal::new(String::new());
    let den = RwSignal::new(String::new());
    let chon = RwSignal::new(LOAI.map(|l| l.0).to_vec());
    let loai = move || LOAI.iter().map(|l| l.0).filter(|k| chon.with(|c| c.contains(k))).collect::<Vec<_>>().join(",");
    let du = move || !den.get().is_empty() && !chon.with(|c| c.is_empty());

    let dem = LocalResource::new(move || {
        let (t, d, l, du) = (tu.get(), den.get(), loai(), du());
        async move { if du { Some(nhat_ky_dem(t, d, l).await) } else { None } }
    });
    let co = move || matches!(dem.get(), Some(Some(Ok(s))) if s.dong > 0);
    let xoa = Action::new(move |_: &()| nhat_ky_xoa(tu.get_untracked(), den.get_untracked(), untrack(loai)));
    let dang = xoa.pending();
    Effect::new(move |_| match xoa.value().get() {
        Some(Ok(r)) if r.ok => {
            toasts.push(true, r.message);
            xong.run(());
            dong.run(());
        }
        Some(Ok(r)) => toasts.push(false, r.message),
        Some(Err(e)) => toasts.push(false, err_text(&e)),
        None => {}
    });

    let thang = LocalResource::new(nhat_ky_thang);
    let luu = Action::new(move |n: &i32| nhat_ky_luu_thang(*n));
    Effect::new(move |_| match luu.value().get() {
        Some(Ok(r)) => toasts.push(r.ok, r.message),
        Some(Err(e)) => toasts.push(false, err_text(&e)),
        None => {}
    });

    view! {
        <Modal title="Xóa nhật ký cũ" on_close=dong>
            <div class="flex flex-col gap-3.5 text-sm text-ui-ink">
                <div class="grid grid-cols-2 gap-2">
                    <label class="flex flex-col gap-1">"Từ ngày" <DateInput value=tu id="xoa-nk-tu" /></label>
                    <label class="flex flex-col gap-1">"Đến ngày" <DateInput value=den id="xoa-nk-den" /></label>
                </div>
                <div class="flex flex-wrap gap-x-4 gap-y-2">
                    {LOAI.map(|(khoa, ten)| view! {
                        <label class="inline-flex min-h-8 items-center gap-1.5">
                            <input type="checkbox" class="size-4" prop:checked=move || chon.with(|c| c.contains(&khoa))
                                on:change=move |_| {
                                    chon.update(|c| if c.contains(&khoa) { c.retain(|k| *k != khoa) } else { c.push(khoa) });
                                } />
                            {ten}
                        </label>
                    }).collect_view()}
                </div>
                <p class="m-0 min-h-5" data-testid="se-xoa">
                    {move || match dem.get() {
                        _ if !du() => "Chọn ngày kết thúc và loại nhật ký.".into_any(),
                        Some(Some(Ok(s))) if s.dong == 0 => "Không có dòng nào trong khoảng này.".into_any(),
                        Some(Some(Ok(s))) => view! {
                            "Sẽ xóa " <b>{so(s.dong)} " dòng"</b> ", khoảng " <b>{dung_luong(s.byte)}</b> ". Không lấy lại được."
                        }.into_any(),
                        Some(Some(Err(e))) => view! { <span class="text-ui-danger">{err_text(&e)}</span> }.into_any(),
                        _ => "Đang đếm…".into_any(),
                    }}
                </p>
                <div class="flex flex-wrap items-center gap-2">
                    <a
                        class=format!("{NUT} inline-flex items-center no-underline")
                        class:hidden=move || !co()
                        rel="external"
                        href=move || format!("/nhat-ky/tai?tu={}&den={}&loai={}", tu.get(), den.get(), loai())
                    >
                        "Tải Excel trước khi xóa"
                    </a>
                    <span class="flex-1"></span>
                    <button type="button" class=NUT on:click=move |_| dong.run(())>"Hủy"</button>
                    <button
                        type="button"
                        data-testid="xoa-nhat-ky"
                        class="h-10 rounded-[10px] bg-ui-danger px-4 text-sm font-semibold text-ui-surface disabled:opacity-50"
                        disabled=move || !co() || dang.get()
                        on:click=move |_| { xoa.dispatch(()); }
                    >
                        {move || if dang.get() { "Đang xóa…" } else { "Xóa" }}
                    </button>
                </div>
                <label class="flex items-center gap-2 border-t border-ui-line-soft pt-3">
                    "Tự xóa nhật ký cũ hơn"
                    <select
                        class="h-10 rounded-lg border border-ui-line-strong bg-ui-surface px-2.5 text-sm text-ui-ink"
                        data-testid="thang-tu-xoa"
                        disabled=move || !matches!(thang.get(), Some(Ok(_)))
                        prop:value=move || thang.get().and_then(|r| r.ok()).map(|n| n.to_string()).unwrap_or_default()
                        on:change=move |ev| {
                            if let Ok(n) = event_target_value(&ev).parse::<i32>() {
                                luu.dispatch(n);
                            }
                        }
                    >
                        {THANG.map(|n| view! {
                            <option value=n.to_string() selected=move || matches!(thang.get(), Some(Ok(m)) if m == n)>
                                {if n == 0 { "Không tự xóa".to_string() } else { format!("{n} tháng") }}
                            </option>
                        }).collect_view()}
                    </select>
                </label>
            </div>
        </Modal>
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn viet_so() {
        assert_eq!((super::so(8412), super::so(999), super::so(1_234_567)), ("8.412".into(), "999".into(), "1.234.567".into()));
        assert_eq!((super::dung_luong(500), super::dung_luong(6 * 1024 * 1024)), ("1 KB".into(), "6 MB".into()));
    }
}
