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

#[component]
pub fn TuSheet(on_dong: Callback<()>, on_doi: Callback<()>) -> impl IntoView {
    let toasts = expect_context::<Toasts>();
    let link = RwSignal::new(String::new());
    let tab = RwSignal::new(String::new());
    let loai = RwSignal::new("VT".to_string());
    let kq = RwSignal::new(None::<KetQuaDoc>);
    let loi = RwSignal::new(None::<String>);
    let mo = RwSignal::new(false);
    // Vừa tick thêm: phải đọc lại để số trong bản xem trước đúng
    let can_doc = RwSignal::new(false);
    let cung = RwSignal::new(std::collections::BTreeSet::<String>::new());
    let doc = Action::new(move |ghi: &bool| vattu_doc_sheet(link.get_untracked(), tab.get_untracked(), loai.get_untracked(), cung.with_untracked(|c| c.iter().cloned().collect::<Vec<_>>().join("\n")), *ghi));
    let ban = doc.pending();
    Effect::new(move |_| match doc.value().get() {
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
    // Đổi link, tab, loại: kết quả đang hiện không còn đúng
    let doi = move || kq.update(|k| if let Some(k) = k { k.kieu.clear() });
    let ket_qua = move || {
        let k = kq.get().filter(|k| !k.kieu.is_empty())?;
        let so = |v: usize| crate::components::format::fmt_int(v as i64);
        let mut dong = vec![("Bảng", k.kieu.clone()), (if k.da_ghi { "Đã thêm vật tư" } else { "Vật tư sẽ thêm" }, so(k.them)), ("Mã đã có, giữ nguyên", so(k.da_co))];
        if k.kieu == "Kiểm kê" {
            dong.push((if k.da_ghi { "Đã thêm lượt kiểm kê" } else { "Lượt kiểm kê sẽ thêm" }, so(k.luot)));
            dong.push(("Lượt đã đưa vào trước đó", so(k.luot_da_co)));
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
                    {move || mo.get().then(|| view! { <ul class="m-0 mt-2 max-h-56 list-none overflow-y-auto p-0 text-xs">{bo.get_value().into_iter().map(|(d, l)| view! { <li class="border-t border-ui-line-soft py-1 [overflow-wrap:anywhere]"><b>{format!("Dòng {d}: ")}</b>{l}</li> }).collect_view()}</ul> })}
                })}
            </div>
        })
    };
    let ghi_duoc = move || !can_doc.get() && kq.with(|k| k.as_ref().is_some_and(|k| !k.kieu.is_empty() && !k.da_ghi && k.them + k.luot > 0));
    view! {
        <Dialog title="Đưa dữ liệu từ Google Sheet" on_close=on_dong>
            <div class="flex flex-col gap-3 p-3 md:p-5">
                <div>
                    <label for="vt-link" class=NHAN>"Link Google Sheet *"</label>
                    <input id="vt-link" type="text" class=O autocomplete="off" prop:value=move || link.get() on:input=move |e| { link.set(event_target_value(&e)); tab.set(String::new()); kq.set(None); cung.set(Default::default()); } />
                </div>
                {move || kq.with(|k| k.as_ref().filter(|k| k.tab.len() > 1).map(|k| k.tab.clone())).map(|ds| view! {
                    <div>
                        <label for="vt-tab" class=NHAN>"Tab *"</label>
                        <select id="vt-tab" class=O on:change=move |e| { tab.set(event_target_value(&e)); cung.set(Default::default()); doi(); }>
                            <option value="">"Chọn tab"</option>
                            {ds.into_iter().map(|t| { let t2 = t.clone(); view! { <option value=t.clone() selected=move || tab.with(|x| *x == t2)>{t.clone()}</option> } }).collect_view()}
                        </select>
                    </div>
                })}
                <div>
                    <label for="vt-loai-moi" class=NHAN>"Vật tư mới xếp vào loại *"</label>
                    <select id="vt-loai-moi" class=O on:change=move |e| { loai.set(event_target_value(&e)); doi(); }>{LOAI.map(|(k, t)| view! { <option value=k>{t}</option> }).collect_view()}</select>
                </div>
                {ket_qua}
                <CauLoi loi />
                <DialogActions>
                    <button type="button" class=NUT_PHU on:click=move |_| on_dong.run(())>"Đóng"</button>
                    {move || if ghi_duoc() {
                        view! { <button type="button" data-main="" class=NUT_CHINH disabled=move || ban.get() data-testid="sheet-ghi" on:click=move |_| chay(true)>{move || if ban.get() { "Đang đưa vào…" } else { "Đưa vào app" }}</button> }.into_any()
                    } else {
                        view! { <button type="button" data-main="" class=NUT_CHINH disabled=move || ban.get() || link.with(|l| l.trim().is_empty()) data-testid="sheet-xem" on:click=move |_| chay(false)>{move || if ban.get() { "Đang đọc…" } else { "Xem trước" }}</button> }.into_any()
                    }}
                </DialogActions>
            </div>
        </Dialog>
    }
}
