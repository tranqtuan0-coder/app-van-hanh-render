//! Mục F: mã kết nối để mỗi người dùng Google Drive của mình khi gửi ảnh, hồ sơ, và danh sách người đã kết nối.

use leptos::prelude::*;

use crate::api::gui_drive::{gui_drive_cai_dat, gui_drive_luu_ma};
use crate::browser::{copy_text, read_picked_file, PickError};
use crate::components::equipment_table::TableSkeleton;
use crate::components::toast::Toasts;
use crate::components::ui::err_text;

const BUOC: &[&str] = &[
    "Mở console.cloud.google.com, chọn dự án đang dùng cho khóa Google. Vào APIs & Services › Library, bật Google Drive API.",
    "Vào Google Auth Platform (OAuth consent screen): chọn External, điền tên app và email, rồi vào Branding điền trang chủ (địa chỉ app trên mạng, thêm /login), Privacy policy (địa chỉ đó, thêm /quyen-rieng-tu), Authorized domains (tên miền của app). Lưu, sang Audience bấm Publish app để chuyển sang In production. Để Testing thì mỗi người phải kết nối lại sau 7 ngày.",
    "Vào Clients › Create client, loại Web application. Ô Authorized JavaScript origins (phía trên) để trống. Ở ô Authorized redirect URIs (phía dưới) bấm Add URI, dán địa chỉ bên dưới. Dùng app ở nhiều địa chỉ (máy local, Render) thì thêm mỗi địa chỉ một dòng.",
    "Bấm Create, rồi bấm Download JSON ngay trong bảng vừa hiện ra và chọn file đó ở đây.",
    "Trên Drive, chia sẻ thư mục lưu ảnh, hồ sơ cho email Google của từng người gửi với quyền Người chỉnh sửa.",
    "Mỗi người vào Cài đặt › Tài khoản của tôi, bấm Kết nối Google Drive và tick ô quyền Google Drive.",
];

#[component]
pub(super) fn DriveNguoiGui() -> impl IntoView {
    let toasts = expect_context::<Toasts>();
    let d = Resource::new(|| (), |_| gui_drive_cai_dat());
    let dang = RwSignal::new(false);
    let chon = move |ev: leptos::ev::Event| {
        read_picked_file(ev, ".json", 65_536.0, move |r| {
            let f = match r {
                Ok(Some(f)) => f,
                Ok(None) => return,
                Err(e) => {
                    toasts.push(false, match e {
                        PickError::WrongType => "Sai loại file: chọn file .json tải từ Google Cloud.",
                        PickError::TooLarge => "File quá lớn, không phải file mã kết nối.",
                        PickError::Unreadable => "Không đọc được file này. Thử chọn lại.",
                    });
                    return;
                }
            };
            dang.set(true);
            leptos::task::spawn_local(async move {
                match gui_drive_luu_ma(f.text).await {
                    Ok(0) => toasts.push(true, "Đã lưu mã kết nối."),
                    Ok(n) => toasts.push(true, format!("Đã lưu mã kết nối mới. {n} người phải kết nối lại.")),
                    Err(e) => toasts.push(false, err_text(&e)),
                }
                let _ = dang.try_set(false);
                d.refetch();
            });
        });
    };
    view! {
        <Transition fallback=|| view! { <TableSkeleton /> }>
            {move || d.get().map(|r| match r {
                Err(e) => view! { <p class="m-0 text-sm text-ui-danger">{err_text(&e)}</p> }.into_any(),
                Ok(c) => {
                    let dc = c.tra_ve.clone();
                    let trong = c.nguoi.is_empty();
                    view! {
                        <div class="flex flex-col gap-3 text-sm" data-testid="drive-nguoi-gui">
                            <div class="flex flex-wrap items-center gap-3">
                                <span class=if c.co_ma { "font-semibold text-ui-accent" } else { "font-semibold text-ui-warn-ink" }>
                                    {if c.co_ma { "● Đã có mã kết nối" } else { "● Chưa có mã kết nối" }}
                                </span>
                                <label class="inline-flex min-h-9 cursor-pointer items-center rounded-lg bg-ui-accent-2 px-3 text-[0.8125rem] font-semibold text-ui-surface">
                                    {move || if dang.get() { "Đang lưu…" } else if c.co_ma { "Thay file .json" } else { "Chọn file .json" }}
                                    <input type="file" accept=".json" class="sr-only" disabled=move || dang.get() on:change=chon />
                                </label>
                            </div>
                            <div class="flex flex-wrap items-center gap-2">
                                <span class="text-ui-muted">"Authorized redirect URI:"</span>
                                <code class="break-all">{c.tra_ve}</code>
                                <button
                                    type="button"
                                    class="min-h-8 rounded-lg border border-ui-line-strong bg-ui-surface px-2 text-xs text-ui-accent hover:bg-ui-chip-soft"
                                    on:click=move |_| copy_text(&dc, move |ok| toasts.push(ok, if ok { "Đã chép địa chỉ" } else { "Không chép được. Hãy chọn rồi chép bằng tay." }))
                                >
                                    "Chép"
                                </button>
                            </div>
                            <details open=!c.co_ma>
                                <summary class="cursor-pointer text-ui-accent">"Cách lấy mã kết nối"</summary>
                                <ol class="mb-0 mt-2 flex list-decimal flex-col gap-1.5 pl-5">{BUOC.iter().map(|b| view! { <li>{*b}</li> }).collect_view()}</ol>
                            </details>
                            <div class="border-t border-ui-line-soft pt-2.5">
                                <b>"Người đã kết nối"</b>
                                {trong.then(|| view! { <p class="mb-0 mt-1 text-ui-muted">"Chưa có ai."</p> })}
                                <ul class="m-0 mt-1 list-none p-0">
                                    {c.nguoi.into_iter().map(|n| view! {
                                        <li class="flex flex-wrap gap-x-4 gap-y-0.5 border-b border-ui-line-soft py-2 last:border-0">
                                            <span class="min-w-40 font-semibold">{n.ten}</span>
                                            <span class="break-all">{n.email}</span>
                                            {if n.loi.is_empty() {
                                                view! { <span class="text-ui-muted">{n.luc}</span> }.into_any()
                                            } else {
                                                view! { <span class="text-ui-danger">"Cần kết nối lại"</span> }.into_any()
                                            }}
                                        </li>
                                    }).collect_view()}
                                </ul>
                            </div>
                        </div>
                    }
                    .into_any()
                }
            })}
        </Transition>
    }
}
