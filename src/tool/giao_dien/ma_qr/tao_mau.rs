//! Tạo, sửa mẫu QR: chọn nguồn, chọn cột, gắn form, kiểm tra, đồng ý mẫu rồi mới lưu.

use leptos::prelude::*;
use leptos_router::hooks::use_navigate;

use super::chon_nguon::{cac_muc, doc_nguon, ChonNguon, CHON_RONG, NHAN_O};
use super::*;
use crate::components::ui::{Dialog, DialogActions};

/// `id` rỗng = mẫu mới. `goc` = cài đặt điền sẵn. `tu_ban` = bản cũ đang khôi phục hoặc sao chép.
#[component]
pub(super) fn TaoMau(id: String, goc: MauChiTiet, tu_ban: Option<i32>) -> impl IntoView {
    let toasts = expect_context::<Toasts>();
    let sao = id.is_empty() && !goc.id.is_empty();
    let ghi_tu_ban = match tu_ban {
        Some(b) if sao => format!("{}, bản {b}", goc.ten),
        Some(b) => format!("bản {b}"),
        None if sao => goc.ten.clone(),
        None => String::new(),
    };
    let ten = RwSignal::new(if sao { format!("{} (bản sao)", goc.ten) } else { goc.ten.clone() });
    let co_san = !goc.id.is_empty();
    let ch = RwSignal::new(goc.cau_hinh);
    if sao {
        // Form tự tạo thuộc về mẫu gốc, bản sao không dùng chung
        ch.update_untracked(|c| c.form_tt.clear());
    }
    let nguon_kq = RwSignal::new(None::<KiemNguon>);
    let kiem_kq = RwSignal::new(None::<KiemMau>);
    let dong_y = RwSignal::new(false);
    let ma = StoredValue::new(id);
    // Đổi bất cứ gì thì phải kiểm tra và đồng ý lại
    Effect::new(move |truoc: Option<()>| {
        ten.track();
        ch.track();
        if truoc.is_some() {
            kiem_kq.set(None);
            dong_y.set(false);
        }
    });

    let doc = Action::new(move |giu_cot: &bool| {
        let giu = *giu_cot;
        async move {
            let n = ch.with_untracked(|c| c.nguon.clone());
            let k = doc_nguon(n).await;
            if k.ok && !giu {
                ch.update(|c| (c.cot_ma, c.cot_ten) = k.goi_y.clone());
            }
            nguon_kq.set(Some(k));
        }
    });
    if co_san {
        Effect::new(move |_| { doc.dispatch(true); });
    }
    let kiem = Action::new(move |_: &()| async move {
        match tool_qr_kiem(ma.get_value(), ten.get_untracked(), ch.get_untracked()).await {
            Ok(k) => kiem_kq.set(Some(k)),
            Err(e) => toasts.push(false, err_text(&e)),
        }
    });
    let navigate = StoredValue::new(use_navigate());
    let tu = StoredValue::new(ghi_tu_ban);
    let luu = Action::new(move |_: &()| async move {
        match tool_qr_luu(ma.get_value(), ten.get_untracked(), ch.get_untracked(), tu.get_value()).await {
            Ok(k) => {
                toasts.push(k.ok, k.message);
                if k.ok {
                    navigate.with_value(|n| n(&href(&[("mau", &k.ma)]), Default::default()));
                }
            }
            Err(e) => toasts.push(false, err_text(&e)),
        }
    });

    // Mẫu mới, bản sao, bản cũ khôi phục thì lưu được ngay; sửa mẫu đang dùng thì phải có thay đổi
    let sua = co_san && !sao && tu_ban.is_none();
    let doi = crate::components::ui::da_doi(move || (ten.get(), ch.get()));

    let bang = Resource::new(|| (), |_| tool_qr_bang());
    let kq_nguon = move || nguon_kq.get().filter(|k| k.ok).map(|k| {
        let vi_du = StoredValue::new(k.cot.clone());
        let o = move |nhan: &'static str, id: &'static str, la_ma: bool, cot: &[CotNguon]| {
            let dang = Memo::new(move |_| ch.with(|c| if la_ma { c.cot_ma.clone() } else { c.cot_ten.clone() }));
            let nay = dang.get_untracked();
            view! {
                <div class="flex min-w-[16rem] flex-1 flex-col gap-1">
                    <label class=NHAN_O>{nhan}
                        <select class=CHON_RONG data-testid=id on:change=move |ev| { let v = event_target_value(&ev); ch.update(|c| if la_ma { c.cot_ma = v } else { c.cot_ten = v }) }>
                            <option value="">{if la_ma { "— Chọn —" } else { "— Không in tên —" }}</option>
                            {cot.iter().map(|c| view! { <option value=c.ten.clone() selected=c.ten == nay>{c.ten.clone()}</option> }).collect_view()}
                        </select>
                    </label>
                    <span class="break-words text-xs text-ui-muted">{move || vi_du.with_value(|v| dang.with(|d| v.iter().find(|c| c.ten == *d).map(|c| format!("Ví dụ: {}", c.vi_du.join(" · ")))))}</span>
                </div>
            }
        };
        view! { <div class="flex flex-wrap gap-3">{o("Cột làm mã", "cot-ma", true, &k.cot)} {o("Cột tên in dưới mã", "cot-ten", false, &k.cot)}</div> }
    });
    let dat = move || kiem_kq.with(|k| k.as_ref().is_some_and(|k| k.dat));

    view! {
        <section class=KHUNG>
            <label class=format!("{NHAN_O} max-w-[36rem]")>"Tên mẫu"
                <input type="text" class=O_NHAP maxlength="100" data-testid="ten-mau" prop:value=move || ten.get() on:input=move |ev| ten.set(event_target_value(&ev)) />
            </label>
        </section>
        <section class=KHUNG>
            <h2 class=H2>"1. Nguồn mã"</h2>
            <ChonNguon nguon=Signal::derive(move || ch.with(|c| c.nguon.clone())) kq=nguon_kq.into() dang=doc.pending().into() bang=bang
                doi=Callback::new(move |n| { ch.update(|c| c.nguon = n); nguon_kq.set(None); }) doc=Callback::new(move |()| { doc.dispatch(false); }) />
            {kq_nguon}
        </section>
        <section class=KHUNG>
            <h2 class=H2>"2. Form mở ra khi quét"</h2>
            <div class="flex flex-wrap gap-x-6 gap-y-2">
                {FORM.map(|(khoa, ten, _)| view! {
                    <label class="flex items-center gap-2 text-sm">
                        <input type="checkbox" class="size-4" data-testid=format!("form-{khoa}") prop:checked=move || ch.with(|c| c.form.iter().any(|f| f == khoa))
                            on:change=move |ev| { let co = event_target_checked(&ev); ch.update(|c| { c.form.retain(|f| f != khoa); if co { c.form.push(khoa.into()); } }) } />
                        {ten}
                        <span class=format!("{NHAN} {XAM}")>"Bắt buộc đăng nhập"</span>
                    </label>
                }).collect_view()}
            </div>
            <GanForm mau=ma.get_value() ch=ch />
        </section>
        <section class=KHUNG>
            <div class="flex flex-wrap items-center justify-between gap-2">
                <h2 class=H2>"3. Kiểm tra và xem mẫu"</h2>
                <button type="button" class=NUT_CHINH data-testid="kiem-mau" disabled=move || kiem.pending().get() || !nguon_kq.with(|k| k.as_ref().is_some_and(|k| k.ok)) on:click=move |_| { kiem.dispatch(()); }>
                    {move || if kiem.pending().get() { "Đang kiểm tra…" } else { "Kiểm tra" }}
                </button>
            </div>
            {move || kiem_kq.get().map(|k| view! {
                <div class="flex flex-wrap items-start gap-4" data-testid="ket-qua-kiem">
                    {cac_muc(k.muc)}
                    {(!k.tem.is_empty()).then(|| view! { <div class="w-[17rem] shrink-0 [&>svg]:block [&>svg]:w-full" data-testid="tem-mau" inner_html=k.tem></div> })}
                </div>
            })}
            <div class="flex flex-wrap items-center justify-end gap-3">
                <label class="flex items-center gap-2 text-sm">
                    <input type="checkbox" class="size-4" data-testid="dong-y" disabled=move || !dat() prop:checked=move || dong_y.get() on:change=move |ev| dong_y.set(event_target_checked(&ev)) />
                    "Đồng ý mẫu"
                </label>
                <button type="button" class=NUT_CHINH data-testid="luu-mau" disabled=move || (sua && !doi.get()) || !dat() || !dong_y.get() || luu.pending().get() on:click=move |_| { luu.dispatch(()); }>
                    {move || if luu.pending().get() { "Đang lưu…" } else { "Lưu mẫu" }}
                </button>
            </div>
        </section>
    }
}

/// Form tự tạo của mẫu: tick để gắn, mỗi form phải tự chọn có cần đăng nhập không.
#[component]
fn GanForm(mau: String, ch: RwSignal<CauHinh>) -> impl IntoView {
    let ds = Resource::new(move || mau.clone(), |m| async move { if m.is_empty() { Ok(Vec::new()) } else { tool_qrf_cac(m).await } });
    let dat = move |id: &str, v: Option<bool>| ch.update(|c| if let Some(g) = c.form_tt.iter_mut().find(|g| g.id == id) { g.dang_nhap = v });
    let dong = move |id: String, ten: String, da_xoa: bool| {
        let k = StoredValue::new((id, ten.clone()));
        let nay = Memo::new(move |_| k.with_value(|k| ch.with(|c| c.form_tt.iter().find(|g| g.id == k.0).map(|g| g.dang_nhap))));
        view! {
            <div class="flex flex-wrap items-center gap-2 text-sm" data-testid="gan-form">
                <label class="flex items-center gap-2">
                    <input type="checkbox" class="size-4" prop:checked=move || nay.get().is_some()
                        on:change=move |ev| { let co = event_target_checked(&ev); let (id, ten) = k.get_value(); ch.update(|c| { c.form_tt.retain(|g| g.id != id); if co { c.form_tt.push(FormGan { id, ten, dang_nhap: None }); } }) } />
                    {ten}
                </label>
                {da_xoa.then(|| view! { <span class=format!("{NHAN} {DO}")>"Form đã xóa"</span> })}
                {move || nay.get().map(|d| {
                    let k = k.get_value();
                    view! { <ChonDangNhap ten=k.1 gia=d dat=Callback::new(move |v| dat(&k.0, v)) /> }
                })}
            </div>
        }
    };
    view! {
        <Suspense fallback=|| ()>{move || Suspend::new(async move {
            let d = ds.await.unwrap_or_default();
            let mat: Vec<FormGan> = ch.with_untracked(|c| c.form_tt.iter().filter(|g| !d.iter().any(|f| f.id == g.id)).cloned().collect());
            view! {
                {d.into_iter().map(|f| dong(f.id, f.ten, false)).collect_view()}
                {mat.into_iter().map(|g| dong(g.id, g.ten, true)).collect_view()}
            }
        })}</Suspense>
    }
}

/// Chọn đăng nhập của một form tự tạo: không có giá trị sẵn, chưa chọn thì báo đỏ (chốt 17/12/2026). "Không cần" phải tick Tôi hiểu.
#[component]
pub(super) fn ChonDangNhap(#[prop(into)] ten: Signal<String>, #[prop(into)] gia: Signal<Option<bool>>, dat: Callback<Option<bool>>) -> impl IntoView {
    let hoi = RwSignal::new(false);
    // Tăng để vẽ lại ô chọn khi người dùng bấm Hủy
    let ve_lai = RwSignal::new(0u32);
    view! {
        {move || { ve_lai.track(); let d = gia.get(); view! {
            <select class=CHON aria-label="Đăng nhập" data-testid="dang-nhap" on:change=move |ev| match event_target_value(&ev).as_str() {
                "co" => dat.run(Some(true)),
                "khong" => hoi.set(true),
                _ => dat.run(None),
            }>
                <option value="" selected=d.is_none()>"— Chọn —"</option>
                <option value="co" selected=d == Some(true)>"Bắt buộc đăng nhập"</option>
                <option value="khong" selected=d == Some(false)>"Không cần đăng nhập"</option>
            </select>
            {d.is_none().then(|| view! { <span class="text-xs font-semibold text-ui-late-ink">"Chưa chọn đăng nhập"</span> })}
        } }}
        {move || hoi.get().then(|| {
            let hieu = RwSignal::new(false);
            let huy = Callback::new(move |()| { dat.run(None); hoi.set(false); ve_lai.update(|v| *v += 1); });
            view! {
                <Dialog title="Form không cần đăng nhập?" narrow=true on_close=huy>
                    <div class="flex flex-col gap-3 px-5 pb-5 pt-4">
                        <p class="m-0 text-sm">{format!("Ai có mã QR đều xem được dữ liệu hiện trên form “{}” và gửi được. App không biết ai đã gửi.", ten.get_untracked())}</p>
                        <label class="flex items-start gap-2 text-sm">
                            <input type="checkbox" class="mt-0.5 size-4 shrink-0" data-testid="toi-hieu" prop:checked=move || hieu.get() on:change=move |ev| hieu.set(event_target_checked(&ev)) />
                            "Tôi hiểu ai có mã cũng xem và gửi được form này."
                        </label>
                        <DialogActions>
                            <button type="button" class=NUT_PHU on:click=move |_| huy.run(())>"Hủy"</button>
                            <button type="button" class=NUT_CHINH data-testid="xac-nhan-khong-can" disabled=move || !hieu.get() on:click=move |_| { dat.run(Some(false)); hoi.set(false); }>"Xác nhận Không cần"</button>
                        </DialogActions>
                    </div>
                </Dialog>
            }
        })}
    }
}
