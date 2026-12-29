//! Mục F: mã kết nối để mỗi người dùng Google Drive của mình khi gửi ảnh, hồ sơ, và danh sách người đã kết nối.

use leptos::prelude::*;

use super::chung::FGCtx;
use crate::api::gui_drive::{gui_drive_chon, gui_drive_luu_ma, DriveNguoi, CHUNG, RIENG};
use crate::browser::{copy_text, read_picked_file, PickError};
use crate::components::equipment_table::TableSkeleton;
use crate::components::toast::Toasts;
use crate::components::ui::err_text;

const BUOC: &[&str] = &[
    "Mở console.cloud.google.com, chọn dự án đang dùng cho khóa Google. Vào APIs & Services › Library, bật Google Drive API.",
    "Vào Google Auth Platform (OAuth consent screen): chọn External, điền tên app và email, rồi vào Branding điền trang chủ (địa chỉ app trên mạng, thêm /login), Privacy policy (địa chỉ đó, thêm /quyen-rieng-tu), Authorized domains (tên miền của app). Lưu, sang Audience bấm Publish app để chuyển sang In production. Để Testing thì mỗi người phải kết nối lại sau 7 ngày.",
    "Vào Clients › Create client, loại Web application. Ô Authorized JavaScript origins (phía trên) để trống. Ở ô Authorized redirect URIs (phía dưới) bấm Add URI, dán địa chỉ bên dưới. Dùng app ở nhiều địa chỉ (máy local, Render) thì thêm mỗi địa chỉ một dòng.",
    "Bấm Create, rồi bấm Download JSON ngay trong bảng vừa hiện ra và chọn file đó ở đây.",
    "Bấm Kết nối ở dòng Tài khoản chung, tick ô quyền Google Drive. Thư mục lưu ảnh, hồ sơ phải là của tài khoản đó, hoặc đã chia sẻ cho nó quyền Người chỉnh sửa.",
    "Ai dùng tài khoản riêng thì tự vào Cài đặt › Tài khoản của tôi bấm Kết nối Google Drive, và được chia sẻ thư mục quyền Người chỉnh sửa.",
];

#[component]
pub(super) fn DriveNguoiGui() -> impl IntoView {
    let d = expect_context::<FGCtx>().drive;
    let toasts = expect_context::<Toasts>();
    let dang = RwSignal::new(false);
    // Giữ danh sách đang mở sau mỗi lần đổi (lưu xong là tải lại)
    let mo = RwSignal::new(false);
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
    let chon_cach = Callback::new(move |(nguoi, cach): (String, String)| {
        leptos::task::spawn_local(async move {
            match gui_drive_chon(nguoi, cach).await {
                Ok(()) => toasts.push(true, "Đã lưu cách gửi."),
                Err(e) => toasts.push(false, err_text(&e)),
            }
            d.refetch();
        });
    });
    view! {
        <Transition fallback=|| view! { <TableSkeleton /> }>
            {move || d.get().flatten().map(|r| match r {
                Err(e) => view! { <p class="m-0 text-sm text-ui-danger">{err_text(&e)}</p> }.into_any(),
                Ok(c) => {
                    let dc = c.tra_ve.clone();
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
                            {c.co_ma.then(|| view! { <CachGui cach=c.cach email=c.email loi=c.loi nguoi=c.nguoi chon=chon_cach mo /> })}
                        </div>
                    }
                    .into_any()
                }
            })}
        </Transition>
    }
}

const O_CHON: &str = "h-10 max-w-full rounded-lg border border-ui-line-strong bg-ui-surface px-2 text-sm";

/// Tài khoản chung, cách chung cho mọi người, rồi chọn riêng từng người. Đổi là lưu ngay.
#[component]
fn CachGui(cach: String, email: String, loi: String, nguoi: Vec<DriveNguoi>, chon: Callback<(String, String)>, mo: RwSignal<bool>) -> impl IntoView {
    let rieng_chung = cach == RIENG;
    let khac = nguoi.iter().filter(|n| !n.cach.is_empty()).count();
    let nut = if email.is_empty() { "Kết nối" } else if loi.is_empty() { "Đổi tài khoản" } else { "Kết nối lại" };
    view! {
        <div class="flex flex-col gap-3 border-t border-ui-line-soft pt-3">
            <div class="flex flex-wrap items-center gap-x-3 gap-y-2" data-testid="drive-chung">
                <b>"Tài khoản chung"</b>
                {if email.is_empty() {
                    view! { <span class="text-ui-warn-ink">"● Chưa kết nối"</span> }.into_any()
                } else {
                    let hong = !loi.is_empty();
                    view! { <span class=if hong { "break-all text-ui-danger" } else { "break-all text-ui-accent" }>{if hong { "● Cần kết nối lại: " } else { "● " }}{email}</span> }.into_any()
                }}
                <a href="/google-drive/ket-noi" rel="external" class="inline-flex min-h-9 items-center rounded-lg border border-ui-line-strong bg-ui-surface px-3 text-[0.8125rem] font-semibold text-ui-accent hover:bg-ui-chip-soft">{nut}</a>
            </div>
            <label class="flex flex-wrap items-center gap-x-3 gap-y-2">
                <b>"Mọi người gửi bằng"</b>
                <select class=O_CHON data-testid="drive-cach" on:change=move |ev| chon.run((String::new(), event_target_value(&ev)))>
                    <option value=CHUNG selected=!rieng_chung>"Tài khoản chung"</option>
                    <option value=RIENG selected=rieng_chung>"Tài khoản riêng của từng người"</option>
                </select>
            </label>
            <details data-testid="drive-tung-nguoi" open=mo.get_untracked()>
                <summary class="cursor-pointer text-ui-accent" on:click=move |_| mo.update(|m| *m = !*m)>{if khac == 0 { "Chọn riêng từng người".to_string() } else { format!("Chọn riêng từng người ({khac} người khác cách chung)") }}</summary>
                <ul class="m-0 mt-1 list-none p-0">
                    {nguoi.into_iter().map(|n| {
                        let rieng = n.cach == RIENG || n.cach.is_empty() && rieng_chung;
                        let id = n.id;
                        let (mau, chu) = match (rieng, n.email.is_empty(), n.loi.is_empty()) {
                            (false, ..) => ("text-ui-muted", String::new()),
                            (_, true, _) => ("text-ui-warn-ink", "Chưa kết nối".to_string()),
                            (_, _, true) => ("text-ui-accent", n.email),
                            _ => ("text-ui-danger", format!("Cần kết nối lại: {}", n.email)),
                        };
                        view! {
                            <li class="flex flex-wrap items-center gap-x-4 gap-y-1 border-b border-ui-line-soft py-2 last:border-0">
                                <span class="min-w-40 flex-1 font-semibold">{n.ten.clone()}</span>
                                <span class=format!("break-all {mau}")>{chu}</span>
                                <select class=O_CHON aria-label=format!("Cách gửi của {}", n.ten) on:change=move |ev| chon.run((id.clone(), event_target_value(&ev)))>
                                    <option value="" selected=n.cach.is_empty()>"Theo cách chung"</option>
                                    <option value=CHUNG selected=n.cach == CHUNG>"Tài khoản chung"</option>
                                    <option value=RIENG selected=n.cach == RIENG>"Tài khoản riêng"</option>
                                </select>
                            </li>
                        }
                    }).collect_view()}
                </ul>
            </details>
        </div>
    }
}
