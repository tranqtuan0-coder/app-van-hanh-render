//! Bước 1: chèn vào file nào, trang nào, cột nào.

use super::*;
use crate::browser::copy_text;
use crate::components::gui_tep::{pick, send_fields};

#[derive(Clone, Copy, PartialEq)]
enum Noi {
    Drive,
    May,
    Sheet,
}

/// Gửi một file Excel lên, nhận lại các trang của nó.
pub(super) async fn gui_tep(f: crate::components::gui_tep::Picked, ten: String) -> Result<TepMo, String> {
    match send_fields(TEP, &[("file_name", &ten)], &f, MB_TOI_DA).await? {
        (true, _, Some(k)) => leptos::serde_json::from_str(&k).map_err(|_| "Phản hồi không hợp lệ.".to_string()),
        (_, m, _) => Err(m),
    }
}

#[component]
pub(super) fn NoiChen(ctx: Ctx) -> impl IntoView {
    let (noi, link, loi, ban) = (RwSignal::new(Noi::Drive), RwSignal::new(String::new()), RwSignal::new(String::new()), RwSignal::new(false));
    let bo = move || {
        ctx.tep.set(None);
        ctx.bang.set(None);
        ctx.cot.set(None);
        loi.set(String::new());
    };
    let nhan = move |r: Result<TepMo, String>| async move {
        let r = match r {
            Ok(t) => {
                ctx.trang.set(t.trang.first().cloned().unwrap_or_default());
                ctx.tep.set(Some(t));
                ctx.doc_bang(false).await
            }
            Err(e) => Err(e),
        };
        if let Err(e) = r {
            loi.set(e);
        }
        ban.set(false);
    };
    let mo = move || {
        bo();
        ban.set(true);
        let (l, muon) = (link.get_untracked(), noi.get_untracked());
        leptos::task::spawn_local(async move {
            let r = match tool_ca_mo(l, true).await {
                Ok(Ok(t)) if t.sheet && muon == Noi::Drive => Err("File này là Google Sheet, không có nhãn .XLSX, .XLSM. Chọn mục “Google Sheet” ở trên rồi mở lại.".to_string()),
                Ok(Ok(t)) if !t.sheet && muon == Noi::Sheet => Err("File này là file Excel. Chọn mục “File Excel trên Google Drive” ở trên rồi mở lại.".to_string()),
                Ok(r) => r,
                Err(e) => Err(err_text(&e)),
            };
            nhan(r).await;
        });
    };
    let doi_trang = move |t: String| {
        ctx.trang.set(t);
        ctx.bang.set(None);
        ctx.cot.set(None);
        loi.set(String::new());
        ban.set(true);
        leptos::task::spawn_local(async move {
            if let Err(e) = ctx.doc_bang(false).await {
                loi.set(e);
            }
            ban.set(false);
        });
    };
    let the = move |n: Noi, ten: &'static str, mo_ta: &'static str| the_chon(ten, mo_ta, move || noi.get() == n, move || if noi.get_untracked() != n && !ban.get_untracked() { noi.set(n); bo(); });
    view! {
        <section class=KHUNG data-testid="noi-chen">
            <h2 class=H2>"1. Chèn vào đâu"</h2>
            <div class="grid grid-cols-3 gap-3">
                {the(Noi::Drive, "File Excel trên Google Drive", ".xlsx, .xlsm đang mở bằng Google Sheet. Ảnh ghi thẳng vào file đó, link không đổi")}
                {the(Noi::May, "File Excel trong máy", "Tải file lên, chèn xong tải file mới về")}
                {the(Noi::Sheet, "Google Sheet", "File không có nhãn .XLSX, .XLSM. Link không đổi")}
            </div>
            {move || match noi.get() {
                Noi::May => view! {
                    <input type="file" aria-label="Chọn file Excel" accept=DUOI class="text-[0.8125rem]" disabled=move || ban.get()
                        on:change=move |ev| if let Some((f, t, _)) = pick(ev) { bo(); ban.set(true); leptos::task::spawn_local(async move { nhan(gui_tep(f, t).await).await; }); } />
                }.into_any(),
                n => view! {
                    <ChiaSe />
                    {(n == Noi::Sheet).then(|| view! {
                        <p class="m-0 rounded-lg bg-ui-warn-bg px-3 py-2 text-[0.8125rem] text-ui-warn-ink" role="note" data-testid="canh-bao-sheet">
                            "Google thay toàn bộ nội dung Sheet bằng bản đã chèn ảnh. Apps Script, bộ lọc, ô đã khóa có thể mất. Hãy thử trên một bản sao trước."
                        </p>
                    })}
                    <form class="flex flex-wrap items-center gap-2" on:submit=move |ev| { ev.prevent_default(); mo(); }>
                        <input type="text" class=format!("{O_NHAP} min-w-96 flex-1") aria-label="Link file Google Drive" placeholder="Dán link file Google Drive" prop:value=move || link.get() on:input=move |ev| link.set(event_target_value(&ev)) />
                        <button type="submit" class=format!("{NUT_PHU} h-9!") data-testid="nut-mo-file" disabled=move || ban.get() || link.with(|l| l.trim().is_empty())>"Mở file"</button>
                    </form>
                }.into_any(),
            }}
            {move || ban.get().then(|| view! { <p class="m-0 text-[0.8125rem] text-ui-muted" role="status">"Đang đọc file…"</p> })}
            {loi_view(loi)}
            {move || ctx.tep.get().map(|t| view! {
                <div><span class=format!("{NHAN} {XANH}") data-testid="ten-file">{format!("✓ {}", t.ten)}</span></div>
                <div class="flex flex-wrap items-center gap-x-4 gap-y-2 text-sm font-semibold">
                    <label class="flex items-center gap-2">"Trang"
                        <select class=CHON aria-label="Trang" disabled=move || ban.get() on:change=move |ev| doi_trang(event_target_value(&ev))>
                            {t.trang.iter().map(|x| { let c = ctx.trang.with_untracked(|y| y == x); view! { <option value=x.clone() selected=c>{x.clone()}</option> } }).collect_view()}
                        </select>
                    </label>
                    <Show when=move || ctx.bang.with(Option::is_some)>
                        <label class="flex items-center gap-2">"Dòng tiêu đề"
                            <input type="number" min="1" class=format!("{O_NHAP} w-20") aria-label="Dòng tiêu đề" prop:value=move || (ctx.tieu_de.get() + 1).to_string()
                                on:change=move |ev| { ctx.tieu_de.set(event_target_value(&ev).parse::<usize>().unwrap_or(1).max(1) - 1); ctx.tay.update(|t| t.clear()); ctx.doan(); } />
                        </label>
                        <label class="flex items-center gap-2">"Cột nhận ảnh"
                            {chon_cot(ctx, "Cột nhận ảnh", "Chọn cột", move || ctx.cot.get(), move |c| { ctx.cot.set(c); ctx.tay.update(|t| t.clear()); })}
                        </label>
                    </Show>
                </div>
                {move || ctx.bang.with(|b| b.as_ref().is_some_and(|b| b.cat_bot)).then(|| view! { <p class="m-0 text-[0.8125rem] text-ui-warn-ink">"Trang này rất dài: chỉ ghép được với 3.000 dòng, 80 cột đầu."</p> })}
            })}
        </section>
    }
}

/// Email phải được chia sẻ file.
#[component]
pub(super) fn ChiaSe(#[prop(default = "Người chỉnh sửa")] quyen: &'static str) -> impl IntoView {
    let email = LocalResource::new(tool_ca_email);
    move || email.get().map(|e| match e.ok().flatten() {
        Some(e) => {
            let chep = e.clone();
            view! {
                <div class="flex flex-wrap items-center gap-2 text-[0.8125rem]" data-testid="chia-se">
                    <span>"Chia sẻ cho "<b>{e}</b>" với quyền "<b>{quyen}</b></span>
                    <button type="button" class=NUT_PHU on:click=move |_| copy_text(&chep, move |ok| ctx_bao(ok))>"Chép email"</button>
                </div>
            }.into_any()
        }
        None => view! { <p class="m-0 text-[0.8125rem] font-semibold text-ui-late-ink">"App chưa có khóa Google. Nhờ Admin thêm khóa ở Cài đặt."</p> }.into_any(),
    })
}

fn ctx_bao(ok: bool) {
    if let Some(t) = use_context::<Toasts>() {
        t.push(ok, if ok { "Đã chép email" } else { "Không chép được. Hãy chọn email rồi chép bằng tay." });
    }
}
