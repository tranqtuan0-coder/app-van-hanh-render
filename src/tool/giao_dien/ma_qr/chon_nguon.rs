//! Chọn một nguồn dữ liệu (bảng trong app, Google Sheet, file Excel hoặc CSV) và nút Kiểm tra nguồn. Dùng ở Tạo mẫu QR và Tạo form.

use leptos::prelude::*;

use super::*;
use super::super::chuyen_doi::ChonTab;
use crate::browser::copy_text;
use crate::components::gui_tep::{pick, send_fields, Picked};
use crate::components::format::fmt_int;
use crate::tool::kieu::Loai;

pub(super) const NHAN_O: &str = "flex flex-col gap-1 text-[0.8125rem] text-ui-ink-3";
pub(super) const CHON_RONG: &str = "h-9 w-full rounded-lg border border-ui-line-strong bg-ui-surface px-2 text-[0.8125rem] text-ui-ink";

pub(super) type CacBang = Resource<Result<(Vec<crate::tool::kieu::BangDb>, Option<String>), ServerFnError>>;

pub(super) fn loi_view(m: String) -> impl IntoView {
    view! { <p class="m-0 rounded-lg bg-ui-late-bg px-3 py-2 text-[0.8125rem] text-ui-late-ink" role="alert">{m}</p> }
}

pub(super) async fn doc_nguon(n: NguonQr) -> KiemNguon {
    tool_qr_nguon(n).await.unwrap_or_else(|e| KiemNguon { message: err_text(&e), ..Default::default() })
}

/// Danh sách kết quả kiểm tra trước khi lưu.
pub(super) fn cac_muc(muc: Vec<MucKiem>) -> impl IntoView {
    view! {
        <ul class="m-0 flex min-w-[20rem] flex-1 list-none flex-col gap-1.5 p-0 text-[0.8125rem]">
            {muc.into_iter().map(|m| view! {
                <li class="flex gap-2">
                    <span class=if m.ok { "font-bold text-ui-beo-ink" } else { "font-bold text-ui-late-ink" } aria-label=if m.ok { "Đạt" } else { "Chưa đạt" }>{if m.ok { "✓" } else { "✗" }}</span>
                    <span class="min-w-0 break-words"><b class="font-semibold">{m.ten}</b>": "{m.chi_tiet}</span>
                </li>
            }).collect_view()}
        </ul>
    }
}

/// Email của khóa Google mà người dùng phải chia sẻ Sheet cho.
pub(super) fn email_chia_se(bang: CacBang, nhan: &'static str) -> impl IntoView {
    let toasts = expect_context::<Toasts>();
    view! {
        <Suspense fallback=|| ()>{move || Suspend::new(async move {
            match bang.await.ok().and_then(|b| b.1) {
                Some(e) => {
                    let chep = e.clone();
                    view! {
                        <div class="flex flex-wrap items-center gap-2 text-[0.8125rem]">{nhan}
                            <span class="break-all rounded-md border border-ui-line-strong px-2 py-1 font-mono text-xs">{e}</span>
                            <button type="button" class=NUT_PHU on:click=move |_| copy_text(&chep, move |ok| toasts.push(ok, if ok { "Đã chép email" } else { "Không chép được. Hãy chọn email rồi chép bằng tay." }))>"Chép email"</button>
                        </div>
                    }.into_any()
                }
                None => loi_view("App chưa có khóa Google cho mục này nên chưa đọc được Google Sheet. Nhờ Admin thêm ở Quản trị.".into()).into_any(),
            }
        })}</Suspense>
    }
}

/// Đưa file vào app thành một bảng, rồi dùng như bảng có sẵn. `xong` nhận mã bảng.
#[component]
fn TuFile(xong: Callback<String>) -> impl IntoView {
    let toasts = expect_context::<Toasts>();
    let file: StoredValue<Option<(Picked, String)>, LocalStorage> = StoredValue::new_local(None);
    let (loi, tab, ban, danh_so) = (RwSignal::new(String::new()), RwSignal::new(Vec::<String>::new()), RwSignal::new(false), RwSignal::new(false));
    let gui = move |t: String| {
        let Some((f, ten)) = file.get_value() else { return };
        loi.set(String::new());
        ban.set(true);
        leptos::task::spawn_local(async move {
            let so = if danh_so.get_untracked() { "1" } else { "" };
            let r = send_fields("/tool/ma-qr/tep", &[("file_name", &ten), ("tab", &t), ("danh_so", so)], &f, 10).await;
            ban.set(false);
            match r {
                Ok((true, m, Some(ma))) => {
                    toasts.push(true, m);
                    xong.run(ma);
                }
                Ok((false, _, Some(k))) if !k.is_empty() => tab.set(k.lines().map(String::from).collect()),
                Ok((_, m, _)) => loi.set(m),
                Err(m) => loi.set(m),
            }
        });
    };
    view! {
        <div class="flex min-w-[18rem] flex-1 flex-col gap-2" data-testid="tu-file">
            <label class="flex items-center gap-2 text-[0.8125rem]">
                <input type="checkbox" class="size-4" data-testid="danh-so" prop:checked=move || danh_so.get() on:change=move |ev| danh_so.set(event_target_checked(&ev)) />
                "File chưa có cột mã, app tự đánh số từng dòng"
            </label>
            <label class=NHAN_O>"Chọn file (.xlsx, .xls, .ods, .csv, tối đa 10 MB)"
                <input type="file" accept=".xlsx,.xlsm,.xls,.ods,.csv,.txt" class="text-[0.8125rem]" data-testid="tep-nguon" disabled=move || ban.get()
                    on:change=move |ev| if let Some((f, t, _)) = pick(ev) { file.set_value(Some((f, t))); tab.set(vec![]); gui(String::new()); } />
            </label>
            {move || ban.get().then(|| view! { <p class="m-0 text-[0.8125rem] text-ui-muted" role="status">"Đang đọc file…"</p> })}
            <ChonTab tab=tab ban=ban.into() on_chon=Callback::new(gui) />
            {move || loi.with(|l| !l.is_empty()).then(|| loi_view(loi.get()))}
        </div>
    }
}

/// `doi` nhận nguồn mới mỗi khi người dùng đổi; `doc` đọc thử nguồn đang chọn.
#[component]
pub(super) fn ChonNguon(#[prop(into)] nguon: Signal<NguonQr>, doi: Callback<NguonQr>, kq: Signal<Option<KiemNguon>>, dang: Signal<bool>, doc: Callback<()>, bang: CacBang) -> impl IntoView {
    let loai = Memo::new(move |_| nguon.with(|n| n.loai));
    let sua = move |f: &dyn Fn(&mut NguonQr)| {
        let mut n = nguon.get_untracked();
        f(&mut n);
        doi.run(n);
    };
    let nut_loai = move |l: Loai| view! {
        <button type="button" aria-pressed=move || (loai.get() == l).to_string()
            class=move || format!("{NUT_LOC} {}", if loai.get() == l { "border-ui-accent-2 bg-ui-accent-2 text-ui-surface" } else { "border-ui-line-strong bg-ui-surface text-ui-ink" })
            on:click=move |_| if loai.get_untracked() != l { doi.run(NguonQr { loai: l, ..Default::default() }) }>{if l == Loai::Excel { "File Excel, CSV" } else { l.ten() }}</button>
    };
    let o_nguon = move || match loai.get() {
        Loai::Db => view! {
            <label class=format!("{NHAN_O} min-w-[18rem] flex-1")>"Bảng"
                <Suspense fallback=|| view! { <span class="h-9 text-ui-muted">"Đang tải…"</span> }>
                    {move || Suspend::new(async move {
                        let ds = bang.await.map(|b| b.0).unwrap_or_default();
                        let dang = nguon.with_untracked(|n| n.bang.clone());
                        view! {
                            <select class=CHON_RONG data-testid="chon-bang" on:change=move |ev| { let v = event_target_value(&ev); sua(&|n| n.bang = v.clone()) }>
                                <option value="">"— Chọn —"</option>
                                {ds.into_iter().map(|b| { let c = b.ma == dang; view! { <option value=b.ma selected=c>{b.ten}</option> } }).collect_view()}
                            </select>
                        }
                    })}
                </Suspense>
            </label>
        }.into_any(),
        Loai::Excel => view! {
            <TuFile xong=Callback::new(move |ma: String| { bang.refetch(); doi.run(NguonQr { loai: Loai::Db, bang: ma, ..Default::default() }); doc.run(()); }) />
        }.into_any(),
        Loai::Sheet => view! {
            <label class=format!("{NHAN_O} min-w-[18rem] flex-1")>"Link Google Sheet"
                <input type="text" class=O_NHAP data-testid="link-sheet" prop:value=move || nguon.with(|n| n.link.clone())
                    on:change=move |ev| { let v = event_target_value(&ev); sua(&|n| { n.link = v.clone(); n.tab.clear(); }) } />
            </label>
        }.into_any(),
    };
    let email = move || (loai.get() == Loai::Sheet).then(|| email_chia_se(bang, "Chia sẻ Sheet cho:"));
    let ket = move || kq.get().map(|k| {
        if !k.tab.is_empty() {
            return view! {
                <div class="flex flex-col gap-1.5" data-testid="chon-tab">
                    <span class="text-[0.8125rem] font-semibold">"File có nhiều tab, chọn một tab:"</span>
                    <div class="flex flex-wrap gap-1.5">{k.tab.into_iter().map(|t| { let g = t.clone(); view! {
                        <button type="button" class=NUT_PHU on:click=move |_| { sua(&|n| n.tab = g.clone()); doc.run(()); }>{t}</button>
                    } }).collect_view()}</div>
                </div>
            }.into_any();
        }
        if !k.ok {
            return loi_view(k.message).into_any();
        }
        view! { <p class="m-0 text-[0.8125rem] font-semibold text-ui-beo-ink" data-testid="nguon-dat">{format!("✓ Đọc được {}: {} dòng, {} cột", k.ten, fmt_int(k.so_dong as i64), k.cot.len())}</p> }.into_any()
    });
    view! {
        <div class="flex flex-wrap gap-1.5">{nut_loai(Loai::Db)} {nut_loai(Loai::Sheet)} {nut_loai(Loai::Excel)}</div>
        {email}
        <div class="flex flex-wrap items-end gap-2">
            {o_nguon}
            <button type="button" class=NUT_CHINH hidden=move || loai.get() == Loai::Excel data-testid="kiem-nguon" disabled=move || dang.get() on:click=move |_| doc.run(())>
                {move || if dang.get() { "Đang đọc…" } else { "Kiểm tra nguồn" }}
            </button>
        </div>
        {ket}
    }
}
