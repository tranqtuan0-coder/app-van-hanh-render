//! Chọn một nguồn dữ liệu (bảng trong app, Google Sheet, file Excel hoặc CSV) và nút Kiểm tra nguồn. Dùng ở Tạo mẫu QR và Tạo form.

use leptos::prelude::*;

use super::*;
use crate::browser::copy_text;
use crate::components::nhieu_bang::{ChonNhieuBang, DangDoc, NhieuBang};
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

/// Đưa các tab đã tick vào app thành một bảng, rồi dùng như bảng có sẵn. `xong` nhận mã bảng.
#[component]
fn TuFile(xong: Callback<String>) -> impl IntoView {
    let toasts = expect_context::<Toasts>();
    let n = NhieuBang::default();
    let (loi, danh_so) = (RwSignal::new(String::new()), RwSignal::new(false));
    let gui = move |_| {
        loi.set(String::new());
        n.ban.set(true);
        leptos::task::spawn_local(async move {
            let chon = untrack(|| n.da_chon()).into_iter().map(|t| (t.link, t.tab.ten)).collect();
            let r = tool_qr_tu_file(chon, danh_so.get_untracked()).await;
            n.ban.set(false);
            match r {
                Ok(k) if k.ok => {
                    toasts.push(true, k.message);
                    xong.run(k.ma);
                }
                Ok(k) => loi.set(k.message),
                Err(e) => loi.set(err_text(&e)),
            }
        });
    };
    view! {
        <div class="flex min-w-[18rem] flex-1 flex-col gap-2" data-testid="tu-file">
            <ChonNhieuBang n=n sheet=false doc=Callback::new(|l| Box::pin(tool_qr_xem_tab(l)) as DangDoc) khi_doi=Callback::new(move |()| loi.set(String::new())) />
            <label class="flex items-center gap-2 text-[0.8125rem]">
                <input type="checkbox" class="size-4" data-testid="danh-so" prop:checked=move || danh_so.get() on:change=move |ev| danh_so.set(event_target_checked(&ev)) />
                "File chưa có cột mã, app tự đánh số từng dòng"
            </label>
            {move || loi.with(|l| !l.is_empty()).then(|| loi_view(loi.get()))}
            <Show when=move || n.tep.with(|t| !t.is_empty())>
                <div><button type="button" class=NUT_CHINH data-testid="dua-vao" disabled=move || n.ban.get() || n.so_chon() == 0 on:click=gui>{move || nhan_noi(n, "Đưa vào app")}</button></div>
            </Show>
        </div>
    }
}

/// Nút ghi rõ số tab khi nhiều tab được nối thành một bảng.
fn nhan_noi(n: NhieuBang, mot: &str) -> String {
    match n.so_chon() {
        _ if n.ban.get() => "Đang đọc…".into(),
        0 | 1 => mot.into(),
        so => format!("Nối {so} tab, {}", mot.to_lowercase()),
    }
}

/// `doi` nhận nguồn mới mỗi khi người dùng đổi; `doc` đọc thử nguồn đang chọn.
#[component]
pub(super) fn ChonNguon(#[prop(into)] nguon: Signal<NguonQr>, doi: Callback<NguonQr>, kq: Signal<Option<KiemNguon>>, dang: Signal<bool>, doc: Callback<()>, bang: CacBang) -> impl IntoView {
    let loai = Memo::new(move |_| nguon.with(|n| n.loai));
    let n_bang = StoredValue::new(NhieuBang::default());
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
            <div class="flex min-w-[18rem] flex-1 flex-col gap-2">
                {move || nguon.with(|n| (!n.link.is_empty() && n_bang.with_value(|b| b.tep.with(Vec::is_empty))).then(|| n.ten.clone())).filter(|t| !t.is_empty()).map(|t| view! { <p class="m-0 text-[0.8125rem] text-ui-ink">"Đang dùng: "<b class="font-semibold">{t}</b></p> })}
                <ChonNhieuBang n=n_bang.get_value() excel=false doc=Callback::new(|l| Box::pin(tool_qr_xem_tab(l)) as DangDoc)
                    khi_doi=Callback::new(move |()| {
                        let mut ds = untrack(|| n_bang.get_value().da_chon()).into_iter().map(|t| (t.link, t.tab.ten));
                        let (link, tab) = ds.next().unwrap_or_default();
                        doi.run(NguonQr { loai: Loai::Sheet, link, tab, them: ds.collect(), ..Default::default() });
                    }) />
            </div>
        }.into_any(),
    };
    let email = move || (loai.get() == Loai::Sheet).then(|| email_chia_se(bang, "Chia sẻ Sheet cho:"));
    let ket = move || kq.get().map(|k| {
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
                {move || if dang.get() { "Đang đọc…".to_string() } else if loai.get() == Loai::Sheet { nhan_noi(n_bang.get_value(), "Kiểm tra nguồn") } else { "Kiểm tra nguồn".into() }}
            </button>
        </div>
        {ket}
    }
}
