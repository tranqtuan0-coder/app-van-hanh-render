//! Ô chọn nguồn Google Sheet ở Cài đặt dữ liệu: link, tab, hàng tiêu đề, ghép cột. Dùng cho Hồ sơ và Sửa chữa.

use std::future::Future;
use std::pin::Pin;

use leptos::prelude::*;
use leptos::serde_json;
use leptos::task::spawn_local;

use super::{err_text, OGhepCot};
use crate::api::ghep_cot::{Ghep, GhepXem, NguonFile, TabCotXem};

/// Hàm server đọc các tab, cột của nguồn đang chọn (mỗi thẻ có quyền riêng nên có hàm riêng).
pub type DocCot = fn(NguonFile) -> Pin<Box<dyn Future<Output = Result<TabCotXem, ServerFnError>>>>;

const INPUT_CLASS: &str = "h-11 w-full rounded-xl border border-white/10 bg-slate-900/70 px-3.5 text-sm text-white focus:border-cyan-400 focus:outline-none focus:ring-2 focus:ring-cyan-400/30 disabled:opacity-60";
const LABEL_CLASS: &str = "mb-1.5 block text-xs font-medium text-slate-300";
const KHUNG: &str = "rounded-xl border border-ui-line p-3.5";

/// Một bảng nguồn: link, tab, hàng tiêu đề, ghép cột. `goc` = (tên, nguồn) mà ô link để trống sẽ dùng chung file.
#[component]
pub fn KhungNguon(ten: &'static str, id: &'static str, doc_cot: DocCot, n: RwSignal<NguonFile>, #[prop(optional)] goc: Option<(&'static str, RwSignal<NguonFile>)>, thieu: RwSignal<bool>, khoa_lai: RwSignal<bool>) -> impl IntoView {
    let tabs = RwSignal::new(Vec::<String>::new());
    let xem = RwSignal::new(None::<GhepXem>);
    let dang = RwSignal::new(false);
    let luot = StoredValue::new(0u32);
    let ghep = Signal::derive(move || n.with(|n| serde_json::from_str::<Ghep>(&n.ghep).unwrap_or_default()));
    Effect::new(move |_| thieu.set(xem.with(|x| x.as_ref().is_some_and(|x| x.loi.is_empty() && ghep.with(|g| !x.thieu(g).is_empty())))));
    let doc = move || {
        let mut gui = n.get_untracked();
        if gui.sheet.trim().is_empty() {
            gui.sheet = goc.map(|g| g.1.with_untracked(|g| g.sheet.clone())).unwrap_or_default();
        }
        luot.update_value(|l| *l += 1);
        let nay = luot.get_value();
        xem.set(None);
        if gui.sheet.trim().is_empty() {
            dang.set(false);
            return;
        }
        dang.set(true);
        spawn_local(async move {
            let r = doc_cot(gui).await;
            // Đã đổi file, tab khác trong lúc chờ, hoặc đã rời trang
            if luot.try_get_value() != Some(nay) {
                return;
            }
            dang.set(false);
            match r {
                Ok(r) => {
                    tabs.set(r.tabs);
                    if !r.tab.is_empty() && r.xem.loi.is_empty() {
                        n.update(|n| {
                            n.tab = r.tab;
                            n.hang = r.hang;
                            n.ghep = serde_json::to_string(&r.xem.ghep).unwrap_or_default();
                        });
                        xem.set(Some(r.xem));
                    } else if !r.xem.loi.is_empty() {
                        xem.set(Some(r.xem));
                    }
                }
                Err(e) => xem.set(Some(GhepXem { loi: err_text(&e), ..Default::default() })),
            }
        });
    };
    // Đổi file hoặc tab thì cách ghép cũ không còn đúng
    let lam_lai = move |f: &dyn Fn(&mut NguonFile)| {
        n.update(|n| {
            f(n);
            n.ghep.clear();
        });
        doc();
    };
    let co_tab = move || tabs.with(|t| n.with(|n| t.contains(&n.tab)));
    view! {
        <section class=KHUNG data-nguon=id>
            <h4 class="m-0 mb-3 text-sm font-semibold text-ui-ink">{ten}</h4>
            <div class="grid gap-3 sm:grid-cols-[minmax(0,2fr)_minmax(0,1fr)_7rem]">
                <label class="block">
                    <span class=LABEL_CLASS>"Link hoặc ID Google Sheet"</span>
                    <input class=INPUT_CLASS type="text" autocomplete="off" placeholder=goc.map(|g| format!("Để trống: cùng file với {}", g.0)).unwrap_or_default()
                        prop:value=move || n.with(|n| n.sheet.clone())
                        on:change=move |ev| { let v = event_target_value(&ev); tabs.set(vec![]); lam_lai(&|n| { n.sheet = v.clone(); n.hang = 0; }) } />
                </label>
                <label class="block">
                    <span class=LABEL_CLASS>"Tab"</span>
                    <select class=INPUT_CLASS disabled=move || dang.get()
                        on:change=move |ev| { let v = event_target_value(&ev); lam_lai(&|n| { n.tab = v.clone(); n.hang = 0; }) }>
                        {move || (!co_tab()).then(|| {
                            let cu = n.with(|n| n.tab.clone());
                            // Chưa đọc file thì hiện tab đang lưu; đọc rồi mà không có tab đó thì phải chọn lại
                            let chu = if cu.is_empty() || tabs.with(|t| !t.is_empty()) { "— Chọn tab —".to_string() } else { cu.clone() };
                            view! { <option value=cu selected=true>{chu}</option> }
                        })}
                        {move || tabs.get().into_iter().map(|t| { let k = t.clone(); view! { <option value=t.clone() selected=move || n.with(|n| n.tab == k)>{t.clone()}</option> } }).collect_view()}
                    </select>
                </label>
                <label class="block">
                    <span class=LABEL_CLASS>"Hàng tiêu đề"</span>
                    <input class=INPUT_CLASS type="number" min="1" max="1000" disabled=move || dang.get()
                        prop:value=move || n.with(|n| if n.hang > 0 { n.hang.to_string() } else { String::new() })
                        on:change=move |ev| { let v = event_target_value(&ev).trim().parse().unwrap_or(0); lam_lai(&|n| n.hang = v) } />
                </label>
            </div>
            <div class="mt-3">
                {move || match xem.get() {
                    Some(x) if x.loi.is_empty() => view! {
                        <OGhepCot xem=x ghep=ghep khoa_lai=khoa_lai on_doi=Callback::new(move |g: Ghep| n.update(|n| n.ghep = serde_json::to_string(&g).unwrap_or_default())) />
                    }.into_any(),
                    Some(x) => view! { <p class="m-0 text-[0.8125rem] text-ui-late-ink" role="alert">{x.loi}</p> }.into_any(),
                    None if dang.get() => view! { <p class="m-0 text-[0.8125rem] text-ui-muted" role="status">"Đang đọc các cột…"</p> }.into_any(),
                    None => ().into_any(),
                }}
                <button type="button" class="mt-2 h-9 rounded-lg border border-ui-line-strong bg-ui-surface px-3 text-[0.8125rem] text-ui-ink disabled:opacity-60" disabled=move || dang.get() || khoa_lai.get() on:click=move |_| doc()>"Đọc tab và cột"</button>
            </div>
        </section>
    }
}
