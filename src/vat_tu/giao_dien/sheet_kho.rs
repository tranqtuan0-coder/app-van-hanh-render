//! Hai cửa sổ của trang Danh sách: danh sách kho, đưa dữ liệu từ Google Sheet.

use leptos::prelude::*;

use super::chung::{CauLoi, HoiXoa, NHAN, NUT_CHINH, NUT_NHO, NUT_PHU, O};
use crate::components::toast::Toasts;
use crate::components::ui::{err_text, Dialog, DialogActions, DialogSize, NutAnHien};
use crate::vat_tu::api::*;

#[component]
pub fn CacKho(on_dong: Callback<()>, on_doi: Callback<()>) -> impl IntoView {
    let toasts = expect_context::<Toasts>();
    let ds = LocalResource::new(vattu_lua_chon);
    let moi = RwSignal::new(String::new());
    let sua = RwSignal::new(None::<(String, String)>);
    let xoa = RwSignal::new(None::<Kho>);
    let loi = RwSignal::new(None::<String>);
    let luu = Action::new(move |(id, ten): &(String, String)| vattu_luu_kho(id.clone(), ten.clone()));
    Effect::new(move |_| match luu.value().get() {
        Some(Ok(r)) if r.ok => {
            toasts.push(true, r.message);
            moi.set(String::new());
            sua.set(None);
            xoa.set(None);
            ds.refetch();
            on_doi.run(());
        }
        Some(Ok(r)) => loi.set(Some(r.message)),
        Some(Err(e)) => loi.set(Some(err_text(&e))),
        None => {}
    });
    let gui = move |id: String, ten: String| {
        loi.set(None);
        luu.dispatch((id, ten));
    };
    let ban = luu.pending();
    let dong = move |k: Kho| {
        let (a, b, k2) = (k.id.clone(), (k.id.clone(), k.ten.clone()), k.clone());
        let phu = if k.so_phieu > 0 { format!("{} lượt ghi", crate::components::format::fmt_int(k.so_phieu)) } else { "Chưa dùng".into() };
        let ten = k.ten.clone();
        view! {
            <li class="flex items-center gap-2 border-t border-ui-line-soft py-2 first:border-t-0">
                {move || if sua.with(|s| s.as_ref().is_some_and(|s| s.0 == a)) {
                    view! {
                        <input type="text" class=O aria-label="Tên kho" prop:value=move || sua.with(|s| s.as_ref().map(|s| s.1.clone()).unwrap_or_default()) on:input=move |e| sua.update(|s| if let Some(s) = s { s.1 = event_target_value(&e) }) />
                        <button type="button" class=NUT_CHINH disabled=move || ban.get() on:click=move |_| if let Some((id, ten)) = sua.get_untracked() { if ten.trim().is_empty() { loi.set(Some("Nhập tên kho.".into())) } else { gui(id, ten) } }>"Lưu"</button>
                    }.into_any()
                } else {
                    let (b, k2) = (b.clone(), k2.clone());
                    view! {
                        <span class="min-w-0 flex-1 text-sm"><b class="[overflow-wrap:anywhere]">{ten.clone()}</b><span class="block text-xs text-ui-muted">{phu.clone()}</span></span>
                        <button type="button" class=NUT_NHO on:click=move |_| sua.set(Some(b.clone()))>"Đổi tên"</button>
                        {(k2.so_phieu == 0).then(|| view! { <button type="button" class=NUT_NHO on:click=move |_| xoa.set(Some(k2.clone()))>"Xóa"</button> })}
                    }.into_any()
                }}
            </li>
        }
    };
    view! {
        <Dialog title="Kho" on_close=on_dong size=DialogSize::Medium>
            <div class="flex flex-col gap-3 p-3 md:p-5">
                <form class="flex gap-2" on:submit=move |e| { e.prevent_default(); gui(String::new(), moi.get_untracked()) }>
                    <input type="text" class=O aria-label="Tên kho mới" placeholder="Tên kho mới" data-testid="kho-moi" prop:value=move || moi.get() on:input=move |e| moi.set(event_target_value(&e)) />
                    <button type="submit" class=NUT_CHINH disabled=move || ban.get()>"+ Thêm kho"</button>
                </form>
                <CauLoi loi />
                <ul class="m-0 list-none p-0">{move || ds.get().and_then(|r| r.ok()).map(|l| l.kho.into_iter().map(dong).collect_view())}</ul>
            </div>
        </Dialog>
        {move || xoa.get().map(|k| { let id = StoredValue::new(k.id); view! { <HoiXoa tieu_de="Xóa kho" noi_dung=format!("Xóa kho {}. Kho này chưa có lượt ghi nào.", k.ten) ban loi on_dong=Callback::new(move |_| xoa.set(None)) on_xoa=Callback::new(move |_| gui(id.get_value(), String::new())) /> } })}
    }
}

/// Dán link, tick các tab, xem trước chung rồi đưa vào một lượt.
#[component]
pub fn TuSheet(on_dong: Callback<()>, on_doi: Callback<()>) -> impl IntoView {
    let toasts = expect_context::<Toasts>();
    let link = RwSignal::new(String::new());
    let tabs = RwSignal::new(Vec::<TabDoc>::new());
    // Tab đã tick → loại của vật tư mới trong tab đó
    let chon = RwSignal::new(std::collections::BTreeMap::<String, String>::new());
    let kq = RwSignal::new(None::<KetQuaDoc>);
    let loi = RwSignal::new(None::<String>);
    let mo = RwSignal::new(false);
    // Vừa tick thêm: phải đọc lại để số trong bản xem trước đúng
    let can_doc = RwSignal::new(false);
    let cung = RwSignal::new(std::collections::BTreeSet::<String>::new());
    let doc = Action::new(move |ghi: &bool| {
        // Theo thứ tự tab trong file: danh mục thường đứng trước
        let cac_tab = tabs.with_untracked(|t| chon.with_untracked(|c| t.iter().filter_map(|t| Some(format!("{}|{}", c.get(&t.ten)?, t.ten))).collect::<Vec<_>>().join("\n")));
        vattu_doc_sheet(link.get_untracked(), cac_tab, cung.with_untracked(|c| c.iter().cloned().collect::<Vec<_>>().join("\n")), *ghi)
    });
    let ban = doc.pending();
    Effect::new(move |_| match doc.value().get() {
        Some(Ok(r)) if r.ok && !r.tab.is_empty() => {
            let duoc: Vec<_> = r.tab.iter().filter(|t| t.loi.is_empty()).collect();
            if let [mot] = duoc[..] {
                chon.update(|c| { c.insert(mot.ten.clone(), mot.loai.clone()); });
            }
            tabs.set(r.tab);
        }
        Some(Ok(r)) if r.ok => {
            if r.da_ghi {
                toasts.push(true, r.message.clone());
                on_doi.run(());
            }
            can_doc.set(false);
            kq.set(Some(r));
        }
        Some(Ok(r)) => loi.set(Some(r.message)),
        Some(Err(e)) => loi.set(Some(err_text(&e))),
        None => {}
    });
    let chay = move |ghi: bool| {
        if !ban.get_untracked() {
            loi.set(None);
            doc.dispatch(ghi);
        }
    };
    // Đổi tab, loại: kết quả đang hiện không còn đúng
    let doi = move || { kq.set(None); cung.set(Default::default()); loi.set(None); };
    let dong_tab = move |t: TabDoc| {
        let (t1, t2, t3, t4) = (t.ten.clone(), t.ten.clone(), t.ten.clone(), t.ten.clone());
        let (hong, loai) = (!t.loi.is_empty(), t.loai.clone());
        view! {
            <li class="flex flex-wrap items-center gap-2 border-t border-ui-line-soft py-2 text-sm first:border-t-0" data-testid="dong-tab">
                <label class="flex min-w-0 flex-1 cursor-pointer items-start gap-2">
                    <input type="checkbox" class="mt-0.5 size-4 shrink-0" disabled=move || hong || ban.get() prop:checked=move || chon.with(|c| c.contains_key(&t1))
                        on:change=move |e| { chon.update(|c| if event_target_checked(&e) { c.insert(t2.clone(), loai.clone()); } else { c.remove(&t2); }); doi(); } />
                    <span class="min-w-0 [overflow-wrap:anywhere]"><b class=if hong { "font-medium text-ui-muted" } else { "font-semibold" }>{t.ten}</b><span class="block text-xs text-ui-muted">{if hong { t.loi } else { t.kieu }}</span></span>
                </label>
                {move || chon.with(|c| c.contains_key(&t3)).then(|| {
                    let (a, b) = (t4.clone(), t4.clone());
                    let dang = chon.with_untracked(|c| c.get(&a).cloned().unwrap_or_default());
                    view! { <select class="h-9 rounded-lg border border-ui-line-strong bg-ui-surface px-2 text-xs" aria-label=format!("Loại của vật tư mới ở tab {a}") on:change=move |e| { chon.update(|c| { c.insert(b.clone(), event_target_value(&e)); }); doi(); }>{LOAI.map(|(k, t)| view! { <option value=k selected=dang == k>{t}</option> }).collect_view()}</select> }
                })}
            </li>
        }
    };
    let ket_qua = move || {
        let k = kq.get()?;
        let so = |v: usize| crate::components::format::fmt_int(v as i64);
        let d = k.da_ghi;
        let mut dong = vec![(if d { "Đã thêm vật tư" } else { "Vật tư sẽ thêm" }, so(k.them)), ("Mã đã có, giữ nguyên", so(k.da_co))];
        for (n, da, se) in [(k.kiem, "Đã thêm lượt kiểm kê", "Lượt kiểm kê sẽ thêm"), (k.nhap, "Đã thêm lượt nhập", "Lượt nhập sẽ thêm"), (k.xuat, "Đã thêm lượt xuất", "Lượt xuất sẽ thêm")] {
            if n > 0 {
                dong.push((if d { da } else { se }, so(n)));
            }
        }
        if k.luot_da_co > 0 {
            dong.push(("Lượt đã đưa vào trước đó", so(k.luot_da_co)));
        }
        if !k.kho.is_empty() {
            dong.push(("Kho", k.kho.join(", ")));
        }
        let hai_ten = (!k.da_ghi && !k.hai_ten.is_empty()).then(|| view! {
            <div class="mt-1 border-t border-ui-line-soft pt-2" data-testid="hai-ten">
                <b class="text-ui-count-3-ink">{format!("{} mã có hai tên. Tick mã nào là cùng một món", k.hai_ten.len())}</b>
                <p class="m-0 mt-0.5 text-xs text-ui-muted">"Mã không tick để Chưa kiểm, đếm lại trong app."</p>
                <ul class="m-0 mt-1 max-h-64 list-none overflow-y-auto p-0">{k.hai_ten.into_iter().map(|h| {
                    let (m, m2) = (h.ma.clone(), h.ma.clone());
                    view! {
                        <li class="border-t border-ui-line-soft first:border-t-0"><label class="flex cursor-pointer gap-2 py-1.5 text-xs">
                            <input type="checkbox" class="mt-0.5 size-4 shrink-0" prop:checked=move || cung.with(|c| c.contains(&m)) on:change=move |e| { cung.update(|c| if event_target_checked(&e) { c.insert(m2.clone()); } else { c.remove(&m2); }); can_doc.set(true); } />
                            <span class="min-w-0 [overflow-wrap:anywhere]"><b>{h.ma}</b>{h.ten.into_iter().map(|t| view! { <span class="block">{t}</span> }).collect_view()}</span>
                        </label></li>
                    }
                }).collect_view()}</ul>
            </div>
        });
        let (n, bo) = (k.bo.len(), StoredValue::new(k.bo));
        Some(view! {
            <div class="rounded-lg border border-ui-line px-3 py-2 text-sm" data-testid="ket-qua-sheet">
                <dl class="m-0">{dong.into_iter().map(|(t, v)| view! { <div class="flex justify-between gap-4 border-t border-ui-line-soft py-1.5 first:border-t-0"><dt class="shrink-0 text-ui-muted">{t}</dt><dd class="m-0 text-right font-semibold [overflow-wrap:anywhere]">{v}</dd></div> }).collect_view()}</dl>
                {hai_ten}
                {(n > 0).then(|| view! {
                    <div class="mt-1 flex items-center justify-between gap-2 border-t border-ui-line-soft pt-2"><b class="text-ui-count-3-ink">{format!("{} dòng không đưa vào", so(n))}</b><NutAnHien mo/></div>
                    {move || mo.get().then(|| view! { <ul class="m-0 mt-2 max-h-56 list-none overflow-y-auto p-0 text-xs">{bo.get_value().into_iter().map(|(t, d, l)| view! { <li class="border-t border-ui-line-soft py-1 [overflow-wrap:anywhere]"><b>{format!("{t}, dòng {d}: ")}</b>{l}</li> }).collect_view()}</ul> })}
                })}
            </div>
        })
    };
    let ghi_duoc = move || !can_doc.get() && kq.with(|k| k.as_ref().is_some_and(|k| !k.da_ghi && k.them + k.kiem + k.nhap + k.xuat > 0));
    view! {
        <Dialog title="Đưa dữ liệu từ Google Sheet" on_close=on_dong>
            <div class="flex flex-col gap-3 p-3 md:p-5">
                <div>
                    <label for="vt-link" class=NHAN>"Link Google Sheet *"</label>
                    <input id="vt-link" type="text" class=O autocomplete="off" prop:value=move || link.get() on:input=move |e| { link.set(event_target_value(&e)); tabs.set(Vec::new()); chon.set(Default::default()); doi(); } />
                </div>
                {move || tabs.with(|t| !t.is_empty()).then(|| view! {
                    <div>
                        <span class=NHAN>"Tick các tab cần lấy. App gộp lại theo mã vật tư"</span>
                        <ul class="m-0 max-h-72 list-none overflow-y-auto rounded-lg border border-ui-line px-3 py-0">{tabs.get().into_iter().map(dong_tab).collect_view()}</ul>
                    </div>
                })}
                {ket_qua}
                <CauLoi loi />
                <DialogActions>
                    <button type="button" class=NUT_PHU on:click=move |_| on_dong.run(())>"Đóng"</button>
                    {move || if ghi_duoc() {
                        view! { <button type="button" data-main="" class=NUT_CHINH disabled=move || ban.get() data-testid="sheet-ghi" on:click=move |_| chay(true)>{move || if ban.get() { "Đang đưa vào…" } else { "Đưa vào app" }}</button> }.into_any()
                    } else if tabs.with(|t| t.is_empty()) {
                        view! { <button type="button" data-main="" class=NUT_CHINH disabled=move || ban.get() || link.with(|l| l.trim().is_empty()) data-testid="sheet-tab" on:click=move |_| chay(false)>{move || if ban.get() { "Đang đọc…" } else { "Xem các tab" }}</button> }.into_any()
                    } else {
                        view! { <button type="button" data-main="" class=NUT_CHINH disabled=move || ban.get() || chon.with(|c| c.is_empty()) data-testid="sheet-xem" on:click=move |_| chay(false)>{move || if ban.get() { "Đang đọc…" } else { "Xem trước" }}</button> }.into_any()
                    }}
                </DialogActions>
            </div>
        </Dialog>
    }
}
