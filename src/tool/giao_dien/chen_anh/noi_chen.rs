//! Bước 1: chèn vào file nào, trang nào, cột nào.

use super::*;
use crate::browser::copy_text;
use crate::components::gui_tep::{pick_nhieu, send_fields};
use crate::api::nhieu_bang::TEP_TOI_DA;

#[derive(Clone, Copy, PartialEq)]
enum Dang {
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
pub(super) fn NoiChen(ctx: Chung) -> impl IntoView {
    let (noi, link, loi, ban) = (RwSignal::new(Dang::Drive), RwSignal::new(String::new()), RwSignal::new(Vec::<String>::new()), RwSignal::new(String::new()));
    let dang_doc = move || ban.with(|b| !b.is_empty());
    let doc = move |c: Ctx, giu: bool| async move {
        if let Err(e) = c.doc_bang(giu).await {
            loi.update(|l| l.push(format!("{}: {e}", untrack(|| c.ten_du()))));
        }
    };
    let nhan = move |t: TepMo| async move {
        // File trên Drive mở lại: thay bản cũ, giữ các sheet, cột đã chọn
        let cu = ctx.tep.with_untracked(|v| v.iter().find(|x| !t.link.is_empty() && x.link == t.link).map(|x| x.id.clone()));
        if let Some(cu) = cu {
            for x in t.trang.iter().fold(ctx.tep.with_untracked(|v| v.iter().find(|x| x.id == cu).map(|x| x.trang.clone())).unwrap_or_default(), |mut v, x| { v.retain(|y| y != x); v }) {
                ctx.bo_noi(&cu, Some(&x));
            }
            let noi: Vec<Ctx> = ctx.cac.with_untracked(|v| v.iter().filter(|c| c.tep.with_untracked(|x| x.id == cu)).copied().collect());
            ctx.tep.update(|v| for x in v.iter_mut().filter(|x| x.id == cu) { *x = t.clone(); });
            for c in noi {
                c.bo_tay();
                c.bang.set(None);
                c.tep.set(t.clone());
                doc(c, true).await;
            }
            return;
        }
        ctx.tep.update(|v| v.push(t.clone()));
        let dau = sheet_dau(&t.trang);
        if !dau.is_empty() {
            doc(ctx.them_noi(&t, &dau), false).await;
        }
    };
    let day = move |ten: &str| {
        let day = ctx.tep.with_untracked(|v| v.len() >= TEP_TOI_DA);
        if day {
            loi.update(|l| l.push(format!("{ten}: mỗi lượt mở tối đa {TEP_TOI_DA} file.")));
        }
        day
    };
    let mo = move || {
        let mut ds: Vec<String> = Vec::new();
        for l in link.get_untracked().split_whitespace() {
            if !ds.iter().any(|x| x == l) { ds.push(l.to_string()); }
        }
        if ds.is_empty() || !untrack(|| ban.with(String::is_empty)) {
            return;
        }
        let muon = noi.get_untracked();
        loi.set(vec![]);
        ban.set("Đang mở file…".into());
        leptos::task::spawn_local(async move {
            let (tong, mut hong) = (ds.len(), Vec::new());
            for (i, l) in ds.into_iter().enumerate() {
                if tong > 1 { ban.set(format!("Đang mở file {}/{tong}…", i + 1)); }
                let co_roi = l.split('/').max_by_key(|x| x.len()).is_some_and(|id| ctx.tep.with_untracked(|v| v.iter().any(|t| t.link.contains(id))));
                if !co_roi && day(&l) { hong.push(l); continue; }
                let r = match tool_ca_mo(l.clone(), true).await {
                    Ok(Ok(t)) if t.sheet && muon == Dang::Drive => Err(format!("{}: đây là Google Sheet, không có nhãn .XLSX, .XLSM. Chọn mục “Google Sheet” ở trên rồi mở lại.", t.ten)),
                    Ok(Ok(t)) if !t.sheet && muon == Dang::Sheet => Err(format!("{}: đây là file Excel. Chọn mục “File Excel trên Google Drive” ở trên rồi mở lại.", t.ten)),
                    Ok(Ok(t)) => { nhan(t).await; Ok(()) }
                    Ok(Err(e)) => Err(if tong > 1 { format!("{l}: {e}") } else { e }),
                    Err(e) => Err(err_text(&e)),
                };
                if let Err(e) = r {
                    loi.update(|v| v.push(e));
                    hong.push(l);
                }
            }
            // Ô link chỉ còn các link chưa mở được
            link.set(hong.join("\n"));
            ban.set(String::new());
        });
    };
    let gui = move |ev| {
        let ds = pick_nhieu(ev);
        if ds.is_empty() { return; }
        loi.set(vec![]);
        ban.set("Đang đọc file…".into());
        leptos::task::spawn_local(async move {
            let tong = ds.len();
            for (i, (f, ten)) in ds.into_iter().enumerate() {
                if tong > 1 { ban.set(format!("Đang đọc file {}/{tong}: {ten}", i + 1)); }
                if day(&ten) { continue; }
                match gui_tep(f, ten.clone()).await {
                    Ok(t) => nhan(t).await,
                    Err(e) => loi.update(|v| v.push(format!("{ten}: {e}"))),
                }
            }
            ban.set(String::new());
        });
    };
    let bam_sheet = move |t: TepMo, ds: Vec<String>, bat: bool| {
        loi.set(vec![]);
        if !bat {
            for x in ds { ctx.bo_noi(&t.id, Some(&x)); }
            return;
        }
        ban.set("Đang đọc sheet…".into());
        leptos::task::spawn_local(async move {
            for x in ds {
                ban.set(format!("Đang đọc sheet “{x}”…"));
                doc(ctx.them_noi(&t, &x), false).await;
            }
            ban.set(String::new());
        });
    };
    let the = move |n: Dang, ten: &'static str, mo_ta: &'static str| the_chon(ten, mo_ta, move || noi.get() == n, move || { noi.set(n); loi.set(vec![]); });
    let mot_tep = move |t: TepMo| {
        let (id, n) = (StoredValue::new(t.id.clone()), t.trang.len());
        let co = move |x: &str| id.with_value(|id| ctx.cac.with(|v| v.iter().any(|c| c.tep.with(|t| t.id == *id) && c.trang.with_value(|y| y == x))));
        let ds = StoredValue::new(t.clone());
        let het = Memo::new(move |_| ds.with_value(|t| t.trang.iter().all(|x| co(x))));
        view! {
            <section class="flex flex-col gap-2 rounded-xl border border-ui-line px-3 py-2.5" data-testid="mot-file">
                <div class="flex flex-wrap items-center gap-2">
                    <span class=format!("{NHAN} {XANH}") data-testid="ten-file">{format!("✓ {}", t.ten)}</span>
                    <span class="flex-1"></span>
                    {(n > 1).then(|| view! { <button type="button" class=NUT_PHU disabled=dang_doc data-testid="chon-het-sheet" on:click=move |_| {
                        let t = ds.get_value();
                        let bat = !het.get_untracked();
                        let sheet = t.trang.iter().filter(|x| !bat || !untrack(|| co(x))).cloned().collect();
                        bam_sheet(t, sheet, bat);
                    }>{move || if het.get() { "Bỏ hết sheet" } else { "Chọn hết sheet" }}</button> })}
                    <button type="button" class=NUT_PHU disabled=dang_doc on:click=move |_| ctx.bo_tep(&id.get_value())>"Bỏ file"</button>
                </div>
                <div class="flex flex-col gap-2" role="group" aria-label="Chọn sheet" data-testid="chon-sheet">
                    {(n > 1).then(|| view! { <span class="text-sm font-semibold">{format!("File có {n} sheet. Chọn một hay nhiều sheet:")}</span> })}
                    <div class="flex flex-wrap gap-2">
                        {t.trang.iter().cloned().map(|x| {
                            let x = StoredValue::new(x);
                            let bat = Memo::new(move |_| x.with_value(|x| co(x)));
                            view! {
                                <button type="button" disabled=dang_doc aria-pressed=move || bat.get().to_string()
                                    class=move || format!("min-h-10 rounded-lg border px-4 py-2 text-sm font-semibold disabled:opacity-60 {}", if bat.get() { "border-2 border-ui-accent-2 bg-ui-accent-bg text-ui-accent" } else { "border-ui-line-strong bg-ui-surface text-ui-ink" })
                                    on:click=move |_| bam_sheet(ds.get_value(), vec![x.get_value()], !bat.get_untracked())>{x.get_value()}</button>
                            }
                        }).collect_view()}
                    </div>
                </div>
                <For each=move || ctx.cac.with(|v| v.iter().filter(|c| c.tep.with(|t| id.with_value(|i| t.id == *i))).copied().collect::<Vec<_>>()) key=|c| c.trang.get_value() children=move |c| view! {
                    <Show when=move || c.bang.with(Option::is_some)>
                        <div class="flex flex-wrap items-center gap-x-4 gap-y-2 text-sm font-semibold" data-testid="cot-nhan">
                            {(n > 1).then(|| view! { <span class="min-w-40 text-ui-accent">{c.trang.get_value()}</span> })}
                            <label class="flex items-center gap-2">"Dòng tiêu đề"
                                <input type="number" min="1" class=format!("{O_NHAP} w-20") aria-label="Dòng tiêu đề" prop:value=move || (c.tieu_de.get() + 1).to_string()
                                    on:change=move |ev| { c.tieu_de.set(event_target_value(&ev).parse::<usize>().unwrap_or(1).max(1) - 1); c.bo_tay(); c.doan(); } />
                            </label>
                            <label class="flex items-center gap-2">"Cột nhận ảnh"
                                {chon_cot(c, "Cột nhận ảnh", "Chọn cột", move || c.cot.get(), move |x| { c.cot.set(x); c.bo_tay(); })}
                            </label>
                            {move || c.bang.with(|b| b.as_ref().is_some_and(|b| b.cat_bot)).then(|| view! { <span class="text-[0.8125rem] font-normal text-ui-warn-ink">"Sheet này rất dài: chỉ ghép được với 3.000 dòng, 80 cột đầu."</span> })}
                        </div>
                    </Show>
                } />
            </section>
        }
    };
    view! {
        <section class=KHUNG data-testid="noi-chen">
            <h2 class=H2>"1. Chèn vào đâu"</h2>
            <div class="grid grid-cols-3 gap-3">
                {the(Dang::Drive, "File Excel trên Google Drive", ".xlsx, .xlsm đang mở bằng Google Sheet. Ảnh ghi thẳng vào file đó, link không đổi")}
                {the(Dang::May, "File Excel trong máy", "Tải file lên, chèn xong tải file mới về")}
                {the(Dang::Sheet, "Google Sheet", "File không có nhãn .XLSX, .XLSM. Link không đổi")}
            </div>
            {move || match noi.get() {
                Dang::May => view! {
                    <input type="file" multiple aria-label="Chọn file Excel" accept=DUOI class="text-[0.8125rem]" disabled=dang_doc on:change=gui />
                }.into_any(),
                n => view! {
                    <ChiaSe />
                    {(n == Dang::Sheet).then(|| view! {
                        <p class="m-0 rounded-lg bg-ui-warn-bg px-3 py-2 text-[0.8125rem] text-ui-warn-ink" role="note" data-testid="canh-bao-sheet">
                            "Google thay toàn bộ nội dung Sheet bằng bản đã chèn ảnh. Apps Script, bộ lọc, ô đã khóa có thể mất. Hãy thử trên một bản sao trước."
                        </p>
                    })}
                    <form class="flex flex-wrap items-center gap-2" on:submit=move |ev| { ev.prevent_default(); mo(); }>
                        <textarea rows="2" class="min-w-96 flex-1 rounded-lg border border-ui-line-strong bg-ui-surface px-3 py-2 text-sm text-ui-ink" aria-label="Link file Google Drive" placeholder="Dán link file Google Drive. Nhiều file thì mỗi link một dòng" prop:value=move || link.get() on:input=move |ev| link.set(event_target_value(&ev))></textarea>
                        <button type="submit" class=format!("{NUT_PHU} h-9!") data-testid="nut-mo-file" disabled=move || dang_doc() || link.with(|l| l.trim().is_empty())>"Mở file"</button>
                    </form>
                }.into_any(),
            }}
            {move || Some(ban.get()).filter(|b| !b.is_empty()).map(|b| view! { <p class="m-0 text-[0.8125rem] text-ui-muted" role="status">{b}</p> })}
            {move || loi.with(|l| !l.is_empty()).then(|| view! { <ul class="m-0 list-none rounded-lg bg-ui-late-bg px-3 py-2 text-[0.8125rem] text-ui-late-ink [overflow-wrap:anywhere]" role="alert">{loi.get().into_iter().map(|l| view! { <li>{l}</li> }).collect_view()}</ul> })}
            <For each=move || ctx.tep.get() key=|t| t.id.clone() children=mot_tep />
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
