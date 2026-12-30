//! Mục G, phần "Nhóm": thêm nhóm chat đã mời bot vào, cho phép từng người đã gọi bot trong nhóm.

use leptos::prelude::*;

use super::bot_zalo::{ten_zalo, DONG};
use super::chung::FGCtx;
use crate::api::zalo::{zalo_nhom_bo, zalo_nhom_luu, ZaloCaiDat, ZaloNhom};
use crate::components::toast::Toasts;
use crate::components::ui::form_chung::{CauLoi, HoiXoa, NHAN, NUT_CHINH, NUT_NHO, NUT_PHU, O};
use crate::components::ui::{da_doi, err_text, Dialog, DialogActions};

#[component]
pub(super) fn NhomZalo(c: ZaloCaiDat, mo: RwSignal<bool>) -> impl IntoView {
    let d = expect_context::<FGCtx>().zalo;
    let toasts = expect_context::<Toasts>();
    let tai_khoan = StoredValue::new(c.tai_khoan);
    let sua = RwSignal::new(None::<ZaloNhom>);
    let xoa = RwSignal::new(None::<ZaloNhom>);
    let ban = RwSignal::new(false);
    let loi_xoa = RwSignal::new(None::<String>);
    let bam_xoa = Callback::new(move |()| {
        let Some(n) = xoa.get_untracked() else { return };
        if ban.get_untracked() {
            return;
        }
        ban.set(true);
        leptos::task::spawn_local(async move {
            match zalo_nhom_bo(n.chat).await {
                Ok(()) => {
                    xoa.try_set(None);
                    toasts.push(true, "Đã xóa nhóm khỏi bot.");
                    d.refetch();
                }
                Err(e) => {
                    loi_xoa.try_set(Some(err_text(&e)));
                }
            }
            let _ = ban.try_set(false);
        });
    });
    let hoi_xoa = move |n: ZaloNhom| {
        loi_xoa.set(None);
        xoa.set(Some(n));
    };
    let bao_cao = StoredValue::new(c.bao_cao);
    let (da, cho): (Vec<_>, Vec<_>) = c.nhom.into_iter().partition(|n| n.duyet);
    let (so_da, so_cho) = (da.len(), cho.len());
    view! {
        <div class="flex flex-col gap-2 border-t border-ui-line-soft pt-3" data-testid="zalo-nhom">
            <div class="flex flex-wrap items-center gap-3">
                <b>{format!("Nhóm chờ thêm ({so_cho})")}</b>
                <button type="button" class=NUT_NHO on:click=move |_| d.refetch()>"Tải lại danh sách"</button>
            </div>
            <ul class="m-0 list-none p-0">
                {cho.into_iter().map(|n| {
                    let (n1, n2) = (n.clone(), n.clone());
                    view! {
                        <li class=DONG>
                            <span class="min-w-40 flex-1">"Nhóm có mã "<b class="tabular-nums">{n.ma}</b></span>
                            <button type="button" class=NUT_CHINH on:click=move |_| sua.set(Some(n1.clone()))>"Thêm"</button>
                            <button type="button" class=NUT_NHO on:click=move |_| hoi_xoa(n2.clone())>"Xóa"</button>
                        </li>
                    }
                }).collect_view()}
            </ul>
            {(so_da > 0).then(|| view! {
                <details open=mo.get_untracked()>
                    <summary class="cursor-pointer text-ui-accent" on:click=move |_| mo.update(|m| *m = !*m)>{format!("Nhóm đã thêm ({so_da})")}</summary>
                    <ul class="m-0 mt-1 list-none p-0">
                        {da.into_iter().map(|n| {
                            let so_cho_goi = n.goi.iter().filter(|g| g.user_id.is_empty()).count();
                            let (n1, n2) = (n.clone(), n.clone());
                            view! {
                                <li class=DONG>
                                    <span class="flex min-w-40 flex-1 flex-col gap-0.5">
                                        <b class="[overflow-wrap:anywhere]">{n.ten}</b>
                                        <span class="text-xs text-ui-muted">{format!("{} người được gọi bot", n.goi.len() - so_cho_goi)}</span>
                                        {(so_cho_goi > 0).then(|| view! { <span class="text-xs font-semibold text-ui-warn-ink">{format!("{so_cho_goi} người chờ cho phép gọi bot")}</span> })}
                                    </span>
                                    <button type="button" class=NUT_NHO on:click=move |_| sua.set(Some(n1.clone()))>"Sửa"</button>
                                    <button type="button" class=NUT_NHO on:click=move |_| hoi_xoa(n2.clone())>"Xóa"</button>
                                </li>
                            }
                        }).collect_view()}
                    </ul>
                </details>
            })}
            {move || sua.get().map(|n| view! { <FormNhom n tai_khoan dong=Callback::new(move |()| sua.set(None)) xong=Callback::new(move |()| { sua.set(None); mo.set(true); d.refetch() }) /> })}
            {move || xoa.get().map(|n| {
                let so = bao_cao.with_value(|ds| ds.iter().filter(|b| b.nhom.contains(&n.chat)).count());
                let ten = if n.duyet { n.ten } else { format!("có mã {}", n.ma) };
                view! {
                    <HoiXoa tieu_de="Xóa nhóm khỏi bot" noi_dung=format!("Xóa nhóm {ten} khỏi app. Bot thôi trả lời trong nhóm, {so} báo cáo thôi gửi vào nhóm này.") ban loi=loi_xoa on_dong=Callback::new(move |()| xoa.set(None)) on_xoa=bam_xoa />
                }
            })}
        </div>
    }
}

#[component]
fn FormNhom(n: ZaloNhom, tai_khoan: StoredValue<Vec<(String, String)>>, dong: Callback<()>, xong: Callback<()>) -> impl IntoView {
    let toasts = expect_context::<Toasts>();
    let (moi, ma) = (!n.duyet, n.ma.clone());
    let goi = n.goi.clone();
    let f = RwSignal::new(n);
    let doi = da_doi(move || f.get());
    let ban = RwSignal::new(false);
    let loi = RwSignal::new(None::<String>);
    let luu = move || {
        if ban.get_untracked() {
            return;
        }
        ban.set(true);
        loi.set(None);
        leptos::task::spawn_local(async move {
            match zalo_nhom_luu(f.get_untracked()).await {
                Ok(()) => {
                    toasts.push(true, "Đã lưu.");
                    xong.run(());
                }
                Err(e) => {
                    let _ = loi.try_set(Some(err_text(&e)));
                    let _ = ban.try_set(false);
                }
            }
        });
    };
    view! {
        <Dialog title=if moi { format!("Thêm nhóm có mã {ma}") } else { "Sửa nhóm".to_string() } on_close=dong>
            <form
                class="flex flex-col gap-4 p-4 text-sm md:p-5"
                on:submit=move |ev| {
                    ev.prevent_default();
                    luu();
                }
            >
                <label class="block">
                    <span class=NHAN>"Tên nhóm"</span>
                    <input class=O maxlength="100" placeholder="Tổ Kỹ thuật" prop:value=move || f.with(|n| n.ten.clone()) on:input=move |ev| { let v = event_target_value(&ev); f.update(|n| n.ten = v) } />
                </label>
                <fieldset class="m-0 border-0 p-0">
                    <legend class=NHAN>"Người được gọi bot trong nhóm"</legend>
                    {goi.is_empty().then(|| view! { <p class="m-0 text-ui-warn-ink">"Chưa ai gọi bot. Người cần gọi gõ @ chọn tên bot trong nhóm, gửi một tin, rồi tải lại danh sách."</p> })}
                    <ul class="m-0 max-h-72 list-none overflow-y-auto p-0" data-testid="nguoi-goi">
                        {goi.into_iter().map(|g| {
                            let ten = ten_zalo(&g.ten);
                            // Tài khoản đang gắn nhưng đã khóa thì không có trong danh sách chọn
                            let khoa = !g.user_id.is_empty() && !tai_khoan.with_value(|ds| ds.iter().any(|t| t.0 == g.user_id));
                            let (cu, z) = (g.user_id.clone(), g.zalo_id);
                            view! {
                                <li class=DONG>
                                    <span class="min-w-32 flex-1 font-semibold [overflow-wrap:anywhere]">{ten.clone()}</span>
                                    <select
                                        class="h-10 max-w-full rounded-lg border border-ui-line-strong bg-ui-surface px-2 text-sm"
                                        aria-label=format!("Tài khoản app của {ten}")
                                        on:change=move |ev| {
                                            let v = event_target_value(&ev);
                                            f.update(|n| if let Some(g) = n.goi.iter_mut().find(|g| g.zalo_id == z) { g.user_id = v })
                                        }
                                    >
                                        <option value="" selected=cu.is_empty()>"Không cho gọi"</option>
                                        {khoa.then(|| view! { <option value=cu.clone() selected=true>{format!("{} (đã khóa)", g.tai_khoan)}</option> })}
                                        {tai_khoan.with_value(|ds| ds.iter().map(|(id, t)| view! { <option value=id.clone() selected=*id == cu>{t.clone()}</option> }).collect_view())}
                                    </select>
                                </li>
                            }
                        }).collect_view()}
                    </ul>
                    {move || f.with(|n| n.goi.iter().any(|g| !g.user_id.is_empty())).then(|| view! { <p class="m-0 mt-1 text-ui-warn-ink">"Bot trả lời theo quyền của tài khoản đã chọn, cả nhóm sẽ thấy câu trả lời."</p> })}
                </fieldset>
                <CauLoi loi />
                <DialogActions>
                    <button type="button" class=NUT_PHU on:click=move |_| dong.run(())>"Hủy"</button>
                    <button type="submit" data-main="" class=NUT_CHINH disabled=move || ban.get() || f.with(|n| n.ten.trim().is_empty()) || !(moi || doi.get())>"Lưu"</button>
                </DialogActions>
            </form>
        </Dialog>
    }
}
