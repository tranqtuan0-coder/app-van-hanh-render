//! Khung chọn nhiều file, nhiều tab dùng chung cho mọi nơi lấy dữ liệu dạng bảng (`docs/quy-trinh-repo.md` mục 5.2).
//!
//! Nơi dùng đưa vào hàm `doc` (đọc các tab của những link vừa thêm). Các tab đã tick lấy ở `NhieuBang::da_chon`;
//! nơi nào nhận từng tab riêng thì gọi `NhieuBang::lam_tung_tab`, kết quả hiện ngay ở dòng của tab đó.

use std::collections::BTreeMap;
use std::future::Future;
use std::pin::Pin;

use leptos::prelude::*;

use super::gui_tep::{pick_nhieu, send_fields};
use crate::api::nhieu_bang::{TabChon, TabXem, TepXem};
use crate::components::ui::err_text;

pub type DangDoc = Pin<Box<dyn Future<Output = Result<Vec<TepXem>, ServerFnError>> + Send>>;
type Khoa = (String, String);

const NUT: &str = "h-9 whitespace-nowrap rounded-lg border border-ui-line-strong bg-ui-surface px-3 text-[0.8125rem] text-ui-ink hover:bg-ui-chip-soft disabled:cursor-not-allowed disabled:opacity-60";
const NHO: &str = "shrink-0 rounded-md px-2 py-1 text-xs text-ui-accent-2 hover:bg-ui-chip-soft disabled:opacity-60";

#[derive(Clone, Copy)]
pub struct NhieuBang {
    pub tep: RwSignal<Vec<TepXem>>,
    chon: RwSignal<Vec<Khoa>>,
    kq: RwSignal<BTreeMap<Khoa, (bool, String)>>,
    pub ban: RwSignal<bool>,
}

impl Default for NhieuBang {
    fn default() -> Self {
        NhieuBang { tep: RwSignal::new(vec![]), chon: RwSignal::new(vec![]), kq: RwSignal::new(BTreeMap::new()), ban: RwSignal::new(false) }
    }
}

impl NhieuBang {
    /// Các tab đã tick, theo thứ tự file rồi thứ tự tab.
    pub fn da_chon(&self) -> Vec<TabChon> {
        self.chon.with(|c| {
            self.tep.with(|ds| {
                ds.iter()
                    .flat_map(|f| f.tab.iter().filter(|t| c.iter().any(|k| k.0 == f.link && k.1 == t.ten)).map(|t| TabChon { link: f.link.clone(), tep: f.ten.clone(), tab: t.clone() }))
                    .collect()
            })
        })
    }

    pub fn so_chon(&self) -> usize {
        self.chon.with(Vec::len)
    }

    /// Thêm các file vừa đọc. File đọc lại thì thay bản cũ. Cả lượt chỉ có một tab lấy được thì tick luôn.
    fn them(&self, moi: Vec<TepXem>) {
        let duoc: Vec<Khoa> = moi.iter().flat_map(|f| f.tab.iter().filter(|t| t.loi.is_empty()).map(|t| (f.link.clone(), t.ten.clone()))).collect();
        self.chon.update(|c| {
            c.retain(|k| !moi.iter().any(|f| f.link == k.0) || duoc.contains(k));
            if let [mot] = &duoc[..] {
                if !c.contains(mot) {
                    c.push(mot.clone());
                }
            }
        });
        self.tep.update(|ds| {
            for f in moi {
                match ds.iter_mut().find(|x| x.link == f.link) {
                    Some(x) => *x = f,
                    None => ds.push(f),
                }
            }
        });
    }

    fn bo_tep(&self, link: &str) {
        self.chon.update(|c| c.retain(|k| k.0 != link));
        self.kq.update(|c| c.retain(|k, _| k.0 != link));
        self.tep.update(|ds| ds.retain(|f| f.link != link));
    }

    /// Làm lần lượt từng tab đã tick. `bo_tick`: tab làm xong thì bỏ tick để không làm lại. Trả về (số tab xong, số tab lỗi).
    pub async fn lam_tung_tab<F, R>(self, bo_tick: bool, f: F) -> (usize, usize)
    where
        F: Fn(TabChon) -> R,
        R: Future<Output = Result<String, String>>,
    {
        self.ban.set(true);
        self.kq.set(BTreeMap::new());
        let (mut xong, mut hong) = (0, 0);
        for t in untrack(|| self.da_chon()) {
            let khoa = (t.link.clone(), t.tab.ten.clone());
            let r = f(t).await;
            let ok = r.is_ok();
            if ok { xong += 1 } else { hong += 1 }
            self.kq.update(|k| { k.insert(khoa.clone(), (ok, r.unwrap_or_else(|e| e))); });
            if ok && bo_tick {
                self.chon.update(|c| c.retain(|k| *k != khoa));
            }
        }
        self.ban.set(false);
        (xong, hong)
    }
}

#[component]
pub fn ChonNhieuBang(
    n: NhieuBang,
    doc: Callback<String, DangDoc>,
    #[prop(default = true)] sheet: bool,
    #[prop(default = true)] excel: bool,
    /// Phần thêm ở dòng của tab đã tick
    #[prop(optional)] kem: Option<Callback<TabChon, AnyView>>,
    /// Gọi khi tick, thêm hay bỏ file: kết quả xem trước cũ không còn đúng
    #[prop(optional)] khi_doi: Option<Callback<()>>,
) -> impl IntoView {
    let (link, loi, dang) = (RwSignal::new(String::new()), RwSignal::new(Vec::<String>::new()), RwSignal::new(String::new()));
    let doi = move || if let Some(f) = khi_doi { f.run(()) };
    let ban = n.ban;
    let doc_link = move |ds: String, tu_o: bool| async move {
        match doc.run(ds).await {
            Ok(r) => {
                n.them(r);
                if tu_o {
                    link.set(String::new());
                }
                doi();
            }
            Err(e) => loi.update(|l| l.push(err_text(&e))),
        }
    };
    let xem = move || {
        if ban.get_untracked() || link.with_untracked(|l| l.trim().is_empty()) {
            return;
        }
        loi.set(vec![]);
        ban.set(true);
        dang.set("Đang đọc các tab…".into());
        leptos::task::spawn_local(async move {
            doc_link(link.get_untracked(), true).await;
            dang.set(String::new());
            ban.set(false);
        });
    };
    let gui_file = move |ev| {
        let ds = pick_nhieu(ev);
        if ds.is_empty() {
            return;
        }
        loi.set(vec![]);
        ban.set(true);
        leptos::task::spawn_local(async move {
            let (tong, mut ma) = (ds.len(), Vec::new());
            for (i, (f, ten)) in ds.into_iter().enumerate() {
                dang.set(format!("Đang đọc file {}/{tong}: {ten}", i + 1));
                match send_fields("/bang/tep", &[("file_name", &ten)], &f, 10).await {
                    Ok((true, _, Some(k))) => ma.push(k),
                    Ok((_, m, _)) | Err(m) => loi.update(|l| l.push(format!("{ten}: {m}"))),
                }
            }
            for lo in ma.chunks(crate::api::nhieu_bang::TEP_TOI_DA) {
                doc_link(lo.join("\n"), false).await;
            }
            dang.set(String::new());
            ban.set(false);
        });
    };
    let dong_tab = move |f: TepXem, t: TabXem| {
        let khoa = StoredValue::new((f.link.clone(), t.ten.clone()));
        let co = Memo::new(move |_| khoa.with_value(|k| n.chon.with(|c| c.contains(k))));
        let hong = !t.loi.is_empty();
        let chon = StoredValue::new(TabChon { link: f.link, tep: f.ten, tab: t.clone() });
        view! {
            <li class="flex flex-wrap items-start gap-x-3 gap-y-1 border-t border-ui-line-soft py-2 text-[0.8125rem]" data-testid="dong-tab">
                <label class=format!("flex min-w-0 flex-1 items-start gap-2 {}", if hong { "" } else { "cursor-pointer" })>
                    <input type="checkbox" class="mt-0.5 size-4 shrink-0 accent-ui-accent-2" disabled=move || hong || ban.get() prop:checked=move || co.get()
                        on:change=move |e| {
                            let bat = event_target_checked(&e);
                            khoa.with_value(|k| {
                                n.chon.update(|c| { c.retain(|x| x != k); if bat { c.push(k.clone()); } });
                                n.kq.update(|x| { x.remove(k); });
                            });
                            doi();
                        } />
                    <span class="min-w-0 [overflow-wrap:anywhere]">
                        <b class=if hong { "font-medium text-ui-muted" } else { "font-semibold text-ui-ink" }>{t.ten}</b>
                        <span class=format!("block text-xs {}", if hong { "font-semibold text-ui-late-ink" } else { "text-ui-muted" })>{if hong { format!("Không chọn được: {}", t.loi) } else { t.kieu }}</span>
                    </span>
                </label>
                {move || kem.filter(|_| co.get()).map(|k| k.run(chon.get_value()))}
                {move || khoa.with_value(|k| n.kq.with(|x| x.get(k).cloned())).map(|(ok, m)| view! {
                    <p class=format!("m-0 w-full pl-6 text-xs font-semibold [overflow-wrap:anywhere] {}", if ok { "text-ui-count-1-ink" } else { "text-ui-late-ink" }) role=if ok { "status" } else { "alert" } data-testid="kq-tab">{if ok { "✓ " } else { "✗ " }}{m}</p>
                })}
            </li>
        }
    };
    let mot_tep = move |f: TepXem| {
        let (l1, l2) = (f.link.clone(), f.link.clone());
        let duoc: Vec<Khoa> = f.tab.iter().filter(|t| t.loi.is_empty()).map(|t| (f.link.clone(), t.ten.clone())).collect();
        let (nhieu, so, so_hong) = (duoc.len() > 1, f.tab.len(), f.tab.len() - duoc.len());
        let duoc = StoredValue::new(duoc);
        let het = Memo::new(move |_| duoc.with_value(|d| n.chon.with(|c| d.iter().all(|k| c.contains(k)))));
        let loi_tep = f.loi.clone();
        let tab = f.tab.clone().into_iter().map(|t| dong_tab(f.clone(), t)).collect_view();
        view! {
            <section class="rounded-xl border border-ui-line bg-ui-surface px-3 py-2" data-testid="mot-tep">
                <div class="flex flex-wrap items-center gap-2 pb-1.5">
                    <span class="rounded-md bg-ui-chip px-2 py-0.5 text-xs font-semibold text-ui-ink-2">{if f.la_file() { "File" } else { "Google Sheet" }}</span>
                    <b class="min-w-0 flex-1 text-sm text-ui-ink [overflow-wrap:anywhere]">{f.ten}</b>
                    {(so > 0).then(|| view! { <span class="text-xs text-ui-muted">{if so_hong > 0 { format!("{so} tab, {so_hong} tab không chọn được") } else { format!("{so} tab") }}</span> })}
                    {nhieu.then(|| view! { <button type="button" class=NHO disabled=move || ban.get() data-testid="tick-het" on:click=move |_| {
                        let bat = !het.get_untracked();
                        n.chon.update(|c| { c.retain(|k| k.0 != l1); if bat { c.extend(duoc.get_value()); } });
                        doi();
                    }>{move || if het.get() { "Bỏ tick hết" } else { "Tick hết" }}</button> })}
                    <button type="button" class=NHO disabled=move || ban.get() on:click=move |_| { n.bo_tep(&l2); doi(); }>"Bỏ file"</button>
                </div>
                {(!loi_tep.is_empty()).then(|| view! { <p class="m-0 rounded-lg bg-ui-late-bg px-3 py-2 text-[0.8125rem] text-ui-late-ink [overflow-wrap:anywhere]" role="alert">{loi_tep}</p> })}
                <ul class="m-0 list-none p-0">{tab}</ul>
            </section>
        }
    };
    view! {
        <div class="flex flex-col gap-3" data-testid="nhieu-bang">
            {sheet.then(|| view! {
                <div class="flex flex-col gap-1.5">
                    <label class="flex flex-col gap-1 text-[0.8125rem] font-semibold text-ui-ink">"Link Google Sheet, file Excel hoặc thư mục trên Drive, mỗi dòng một link"
                        <textarea rows="2" class="w-full rounded-lg border border-ui-line-strong bg-ui-surface px-3 py-2 text-[0.8125rem] font-normal text-ui-ink" autocomplete="off" spellcheck="false" data-testid="o-link"
                            placeholder="https://docs.google.com/spreadsheets/d/…" prop:value=move || link.get() on:input=move |e| link.set(event_target_value(&e))></textarea>
                    </label>
                    <div><button type="button" class=NUT data-testid="xem-tab" disabled=move || ban.get() || link.with(|l| l.trim().is_empty()) on:click=move |_| xem()>"Xem các tab"</button></div>
                </div>
            })}
            {excel.then(|| view! {
                <label class="flex flex-col gap-1 text-[0.8125rem] font-semibold text-ui-ink">"File Excel, CSV, chọn được nhiều file (mỗi file tối đa 10 MB)"
                    <input type="file" multiple accept=".xlsx,.xlsm,.xls,.ods,.csv,.txt" class="text-[0.8125rem] font-normal" data-testid="o-tep" disabled=move || ban.get() on:change=gui_file />
                </label>
            })}
            {move || Some(dang.get()).filter(|d| !d.is_empty()).map(|d| view! { <p class="m-0 text-[0.8125rem] text-ui-muted [overflow-wrap:anywhere]" role="status">{d}</p> })}
            {move || loi.with(|l| !l.is_empty()).then(|| view! { <ul class="m-0 list-none rounded-lg bg-ui-late-bg px-3 py-2 text-[0.8125rem] text-ui-late-ink [overflow-wrap:anywhere]" role="alert">{loi.get().into_iter().map(|l| view! { <li>{l}</li> }).collect_view()}</ul> })}
            <For each=move || n.tep.get() key=|f| (f.link.clone(), f.tab.clone().into_iter().map(|t| (t.ten, t.kieu, t.loi)).collect::<Vec<_>>()) children=mot_tep />
        </div>
    }
}
