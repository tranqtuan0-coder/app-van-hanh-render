//! Cài đặt → Cài đặt dữ liệu → Hồ sơ kỹ thuật (ADMIN): file, tab, cột của Danh mục hồ sơ và Hướng dẫn vận hành, thư mục Drive, ngưỡng "sắp hết hạn", kiểm tra kết nối.

use leptos::prelude::*;
use crate::components::ui::{err_text, KhungNguon};
use leptos::task::spawn_local;

use super::api::*;

const INPUT_CLASS: &str = "h-11 w-full rounded-xl border border-white/10 bg-slate-900/70 px-3.5 text-sm text-white focus:border-cyan-400 focus:outline-none focus:ring-2 focus:ring-cyan-400/30 disabled:opacity-60";
const LABEL_CLASS: &str = "mb-1.5 block text-xs font-medium text-slate-300";
const SUBMIT_CLASS: &str = "h-11 rounded-xl bg-cyan-400 px-5 text-sm font-semibold text-slate-950 transition hover:bg-cyan-300 disabled:cursor-not-allowed disabled:opacity-60";
const SECONDARY_CLASS: &str = "h-11 rounded-xl border border-white/10 px-5 text-sm text-slate-200 transition hover:bg-white/5 hover:text-white disabled:cursor-not-allowed disabled:opacity-60";

/// `loaded` do trang Cài đặt dữ liệu tạo (cùng lý do với `SuaChuaSourcePanel`, L032).
#[component]
pub fn HoSoSourcePanel(loaded: Resource<Result<SettingsView, ServerFnError>>) -> impl IntoView {
    view! {
        <div class="rounded-2xl border border-white/10 bg-slate-900/60 p-5">
            <Transition fallback=|| view! { <p class="text-sm text-slate-400">"Đang tải…"</p> }>
                {move || loaded.get().map(|r| match r {
                    Ok(v) => view! { <Form v=v /> }.into_any(),
                    Err(e) => view! { <p class="text-sm text-rose-300" role="alert">{err_text(&e)}</p> }.into_any(),
                })}
            </Transition>
        </div>
    }
}

#[component]
fn Form(v: SettingsView) -> impl IntoView {
    let danh_muc = RwSignal::new(v.o.danh_muc.clone());
    let huong_dan = RwSignal::new(v.o.huong_dan.clone());
    let folder = RwSignal::new(v.o.folder.clone());
    let hd_folder = RwSignal::new(v.o.hd_folder.clone());
    let soon = RwSignal::new(v.o.soon_days.to_string());
    let (thieu_dm, thieu_hd) = (RwSignal::new(false), RwSignal::new(false));
    let busy = RwSignal::new(false);
    let note = RwSignal::new(None::<(bool, String)>);
    let lines = RwSignal::new(Vec::<CheckLine>::new());
    // Lưu chỉ sáng khi có thay đổi so với đã lưu (task-ccdc-cai-dat.md, 21/12/2026)
    let nay = move || CaiDatHoSo { danh_muc: danh_muc.get(), huong_dan: huong_dan.get(), folder: folder.get(), hd_folder: hd_folder.get(), soon_days: soon.with(|s| s.trim().parse().unwrap_or(0)) };
    let goc = RwSignal::new(untrack(nay));
    let doi = Memo::new(move |_| goc.with(|g| *g != nay()));

    let save = move |_| {
        busy.set(true);
        note.set(None);
        spawn_local(async move {
            let r = hoso_settings_save(untrack(nay)).await;
            if r.is_ok() {
                crate::api::giao_dien::nap_lai_cot().await;
            }
            busy.set(false);
            match r {
                Ok(s) => {
                    danh_muc.set(s.o.danh_muc);
                    huong_dan.set(s.o.huong_dan);
                    folder.set(s.o.folder);
                    hd_folder.set(s.o.hd_folder);
                    soon.set(s.o.soon_days.to_string());
                    goc.set(untrack(nay));
                    note.set(Some((true, "Đã lưu.".into())));
                }
                Err(e) => note.set(Some((false, err_text(&e)))),
            }
        });
    };
    let check = move |_| {
        busy.set(true);
        note.set(None);
        lines.set(Vec::new());
        spawn_local(async move {
            let r = hoso_check(untrack(nay)).await;
            busy.set(false);
            match r {
                Ok(l) => lines.set(l),
                Err(e) => note.set(Some((false, err_text(&e)))),
            }
        });
    };
    let o_chu = |id: &'static str, nhan: &'static str, goi: &'static str, v: RwSignal<String>| view! {
        <div>
            <label class=LABEL_CLASS for=id>{nhan}</label>
            <input id=id class=INPUT_CLASS type="text" autocomplete="off" placeholder=goi prop:value=move || v.get() on:input=move |ev| v.set(event_target_value(&ev)) />
        </div>
    };

    view! {
        <h3 class="text-sm font-semibold text-white">"Nguồn dữ liệu Hồ sơ kỹ thuật"</h3>
        <p class="mb-4 mt-1 text-sm text-slate-400">
            "Chia sẻ Google Sheet và thư mục Drive cho tài khoản dịch vụ dưới đây với quyền Người chỉnh sửa. Cần bật Google Drive API cho dự án chứa tài khoản dịch vụ."
        </p>
        {v.sa_email.clone().map(|m| view! {
            <p class="mb-4 rounded-xl border border-white/10 bg-slate-950/60 px-3.5 py-2.5 text-xs text-slate-300">
                "Tài khoản dịch vụ: "
                <span class="select-all break-all font-mono text-cyan-200">{m}</span>
            </p>
        })}
        <div class="space-y-4">
            <KhungNguon ten="Danh mục hồ sơ" id="danh-muc" doc_cot=|n| Box::pin(hoso_doc_cot(false, n)) n=danh_muc thieu=thieu_dm khoa_lai=busy />
            <KhungNguon ten="Hướng dẫn vận hành" id="huong-dan" doc_cot=|n| Box::pin(hoso_doc_cot(true, n)) n=huong_dan goc=("Danh mục hồ sơ", danh_muc) thieu=thieu_hd khoa_lai=busy />
            <div class="grid gap-4 sm:grid-cols-2">
                {o_chu("hs-folder", "Link hoặc ID thư mục Drive gốc", "", folder)}
                {o_chu("hs-hd-folder", "Thư mục Drive của hướng dẫn", "Để trống: app tạo trong thư mục gốc", hd_folder)}
                <div>
                    <label class=LABEL_CLASS for="hs-soon">"Sắp hết hạn khi còn ≤ (ngày)"</label>
                    <input id="hs-soon" class=INPUT_CLASS type="number" min="1" max="365" prop:value=move || soon.get() on:input=move |ev| soon.set(event_target_value(&ev)) />
                </div>
            </div>
        </div>
        <div class="mt-4 flex flex-wrap gap-3">
            <button type="button" class=SUBMIT_CLASS disabled=move || busy.get() || !doi.get() || thieu_dm.get() || thieu_hd.get() on:click=save>
                {move || if busy.get() { "Đang xử lý…" } else { "Lưu" }}
            </button>
            <button type="button" class=SECONDARY_CLASS disabled=move || busy.get() on:click=check>"Kiểm tra kết nối"</button>
        </div>
        {move || note.get().map(|(ok, m)| view! {
            <p class=if ok { "mt-4 rounded-xl border border-emerald-400/30 bg-emerald-400/10 px-3.5 py-2.5 text-sm text-emerald-200" } else { "mt-4 rounded-xl border border-rose-400/30 bg-rose-400/10 px-3.5 py-2.5 text-sm text-rose-200" } role="alert">{m}</p>
        })}
        {move || {
            let l = lines.get();
            (!l.is_empty()).then(|| view! {
                <ul class="mt-4 space-y-1.5 rounded-xl border border-white/10 bg-slate-950/60 p-4 text-sm">
                    {l.into_iter().map(|c| {
                        let (icon, cls) = match c.level.as_str() {
                            "ok" => ("✔", "text-emerald-300"),
                            "warn" => ("⚠", "text-amber-300"),
                            _ => ("✖", "text-rose-300"),
                        };
                        view! { <li class=cls>{format!("{icon} {}", c.text)}</li> }
                    }).collect_view()}
                </ul>
            })
        }}
    }
}
