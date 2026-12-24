//! Nơi lưu của form: trong app, bảng có sẵn hoặc Google Sheet; ghép từng ô với cột đang có và tần suất ghi.

use leptos::prelude::*;

use super::chon_nguon::{email_chia_se, loi_view, CacBang, CHON_RONG, NHAN_O};
use super::*;

/// Giá trị trong ô chọn cột: "" = chưa chọn, `BO` = không ghi, còn lại là "=" + tên cột.
const BO: &str = "bo";

#[component]
pub(super) fn NoiLuu(ch: RwSignal<CauHinhForm>, bang: CacBang) -> impl IntoView {
    let noi = Memo::new(move |_| ch.with(|c| c.luu.noi));
    let kq = RwSignal::new(None::<KiemNguon>);
    let doc = Action::new(move |_: &()| async move {
        let (noi, nguon) = ch.with_untracked(|c| (c.luu.noi, c.luu.nguon.clone()));
        let r = tool_qrf_noi_luu(noi, nguon).await.unwrap_or_else(|e| KiemNguon { message: err_text(&e), ..Default::default() });
        if r.ok {
            // Cột trùng tên với ô thì ghép sẵn, người dùng đổi được
            let sua: Vec<(String, String)> = ch.with_untracked(|c| {
                c.cac_muc_ghi().into_iter().filter(|m| !c.luu.ghep.contains_key(&m.0)).filter_map(|(k, ten)| Some((k, r.cot.iter().find(|x| x.ten.to_lowercase() == ten.to_lowercase())?.ten.clone()))).collect()
            });
            if !sua.is_empty() {
                ch.update(|c| c.luu.ghep.extend(sua.into_iter().map(|(k, v)| (k, Some(v)))));
            }
        }
        kq.set(Some(r));
    });
    Effect::new(move |truoc: Option<()>| if truoc.is_none() && noi.get_untracked() != Noi::App { doc.dispatch(()); });
    let dat_nguon = move |n: NguonQr| {
        ch.update(|c| { c.luu.nguon = n; c.luu.ghep.clear(); });
        kq.set(None);
    };
    let nut = move |n: Noi| view! {
        <button type="button" aria-pressed=move || (noi.get() == n).to_string() data-testid=format!("noi-{}", n as u8)
            class=move || format!("{NUT_LOC} {}", if noi.get() == n { "border-ui-accent-2 bg-ui-accent-2 text-ui-surface" } else { "border-ui-line-strong bg-ui-surface text-ui-ink" })
            on:click=move |_| if noi.get_untracked() != n { ch.update(|c| c.luu = Luu { noi: n, ..Default::default() }); kq.set(None); }>{n.ten()}</button>
    };
    let chon = move || match noi.get() {
        Noi::App => view! { <p class="m-0 text-[0.8125rem]">"Bảng riêng của form, trong database của app"</p> }.into_any(),
        Noi::Bang => view! {
            <Suspense fallback=|| view! { <span class="text-[0.8125rem] text-ui-muted">"Đang tải…"</span> }>{move || Suspend::new(async move {
                let ds: Vec<_> = bang.await.map(|b| b.0).unwrap_or_default().into_iter().filter(|b| b.tu_tao && b.cho_ghi).collect();
                if ds.is_empty() {
                    return loi_view("Chưa có bảng nào được Admin cho phép ghi. Bảng do Chuyển đổi dữ liệu tạo ra mới chọn được ở đây.".into()).into_any();
                }
                let nay = ch.with_untracked(|c| c.luu.nguon.bang.clone());
                view! {
                    <label class=format!("{NHAN_O} max-w-[28rem]")>"Bảng"
                        <select class=CHON_RONG data-testid="noi-bang" on:change=move |ev| { let v = event_target_value(&ev); let co = !v.is_empty(); dat_nguon(NguonQr { bang: v, ..Default::default() }); if co { doc.dispatch(()); } }>
                            <option value="">"— Chọn —"</option>
                            {ds.into_iter().map(|b| { let c = b.ma == nay; view! { <option value=b.ma selected=c>{b.ten}</option> } }).collect_view()}
                        </select>
                    </label>
                }.into_any()
            })}</Suspense>
        }.into_any(),
        Noi::Sheet => view! {
            {email_chia_se(bang, "Chia sẻ Sheet, quyền Người chỉnh sửa, cho:")}
            <div class="flex flex-wrap items-end gap-2">
                <label class=format!("{NHAN_O} min-w-[18rem] flex-1")>"Link Google Sheet"
                    <input type="text" class=O_NHAP data-testid="noi-link" prop:value=move || ch.with(|c| c.luu.nguon.link.clone())
                        on:change=move |ev| dat_nguon(NguonQr { loai: crate::tool::kieu::Loai::Sheet, link: event_target_value(&ev), ..Default::default() }) />
                </label>
                <button type="button" class=NUT_CHINH data-testid="doc-noi" disabled=move || doc.pending().get() on:click=move |_| { doc.dispatch(()); }>{move || if doc.pending().get() { "Đang đọc…" } else { "Đọc các cột" }}</button>
                <label class=format!("{NHAN_O} w-52")>"Tần suất ghi"
                    <select class=CHON_RONG data-testid="tan-suat" on:change=move |ev| if let Ok(p) = event_target_value(&ev).parse() { ch.update(|c| c.luu.phut = p) }>
                        {TAN_SUAT.map(|(p, t)| { let d = ch.with_untracked(|c| c.luu.phut == p); view! { <option value=p.to_string() selected=d>{t}</option> } }).collect_view()}
                    </select>
                </label>
            </div>
        }.into_any(),
    };
    let muc = Memo::new(move |_| ch.with(CauHinhForm::cac_muc_ghi));
    let ket = move || noi.get().ne(&Noi::App).then(|| kq.get()).flatten().map(|k| {
        if !k.tab.is_empty() {
            return view! {
                <div class="flex flex-col gap-1.5" data-testid="noi-tab">
                    <span class="text-[0.8125rem] font-semibold">"File có nhiều trang tính, chọn một:"</span>
                    <div class="flex flex-wrap gap-1.5">{k.tab.into_iter().map(|t| { let g = t.clone(); view! {
                        <button type="button" class=NUT_PHU on:click=move |_| { ch.update(|c| c.luu.nguon.tab = g.clone()); doc.dispatch(()); }>{t}</button>
                    } }).collect_view()}</div>
                </div>
            }.into_any();
        }
        if !k.ok {
            return loi_view(k.message).into_any();
        }
        let cot = StoredValue::new(k.cot.into_iter().map(|c| c.ten).collect::<Vec<_>>());
        view! {
            <p class="m-0 text-[0.8125rem] font-semibold text-ui-beo-ink">{format!("✓ {}: {} cột", k.ten, cot.with_value(Vec::len))}</p>
            <div class="grid grid-cols-1 gap-2 sm:grid-cols-2" data-testid="ghep-cot">
                {move || muc.get().into_iter().map(|(k, ten)| {
                    let nay = ch.with_untracked(|c| c.luu.ghep.get(&k).cloned());
                    let nhan = if ten.is_empty() { "(ô chưa đặt tên)".to_string() } else { ten };
                    let mut ds = cot.get_value();
                    if let Some(Some(c)) = nay.as_ref().filter(|c| c.as_ref().is_some_and(|c| !ds.contains(c))) {
                        ds.push(c.clone());
                    }
                    view! {
                        <label class=NHAN_O>{nhan.clone()}
                            <select class=CHON_RONG aria-label=format!("Cột cho {nhan}") on:change=move |ev| {
                                let v = event_target_value(&ev);
                                ch.update(|c| match v.strip_prefix('=') {
                                    Some(x) => { c.luu.ghep.insert(k.clone(), Some(x.into())); }
                                    None if v == BO => { c.luu.ghep.insert(k.clone(), None); }
                                    None => { c.luu.ghep.remove(&k); }
                                });
                            }>
                                <option value="" selected=nay.is_none()>"— Chọn cột —"</option>
                                <option value=BO selected=nay == Some(None)>"Không ghi ô này"</option>
                                {ds.into_iter().map(|c| { let d = nay == Some(Some(c.clone())); let v = format!("={c}"); view! { <option value=v selected=d>{c}</option> } }).collect_view()}
                            </select>
                        </label>
                    }
                }).collect_view()}
            </div>
        }.into_any()
    });
    view! {
        <section class=KHUNG data-testid="noi-luu">
            <h2 class=H2>"3. Nơi lưu"</h2>
            <div class="flex flex-wrap gap-1.5">{Noi::HET.map(nut).collect_view()}</div>
            {chon}
            {ket}
        </section>
    }
}
