//! Mục G, phần "Tự báo khi có thay đổi": admin gốc chọn nội dung, loại thay đổi và người nhận; bot nhắn khi app có dòng mới, sửa, xóa.

use leptos::prelude::*;

use super::bao_cao_zalo::{bat_ds, da_them, nhom_da_them, ChonNhan, CHON, O_CHON};
use super::bot_zalo::DONG;
use super::chung::FGCtx;
use crate::api::zalo::{zalo_tu_bao_luu, zalo_tu_bao_xoa, ZaloCaiDat, ZaloCo, ZaloTuBao};
use crate::components::toast::Toasts;
use crate::components::ui::form_chung::{CauLoi, HoiXoa, NHAN, NUT_CHINH, NUT_NHO, NUT_PHU, O};
use crate::components::ui::{da_doi, err_text, CongTac, Dialog, DialogActions};

/// Loại thay đổi được báo: "mới, sửa".
fn loai(t: &ZaloTuBao) -> String {
    [(t.moi, "mới"), (t.sua, "sửa"), (t.xoa, "xóa")].iter().filter(|l| l.0).map(|l| l.1).collect::<Vec<_>>().join(", ")
}

#[component]
pub(super) fn TuBao(c: ZaloCaiDat, mo: RwSignal<bool>) -> impl IntoView {
    let d = expect_context::<FGCtx>().zalo;
    let toasts = expect_context::<Toasts>();
    let ban = RwSignal::new(false);
    let sua = RwSignal::new(None::<ZaloTuBao>);
    let xoa = RwSignal::new(None::<(String, String)>);
    let loi_xoa = RwSignal::new(None::<String>);
    let nguoi = StoredValue::new(da_them(&c));
    let nhom = StoredValue::new(nhom_da_them(&c));
    let co = StoredValue::new(c.co.iter().filter(|x| x.tu_bao_duoc()).cloned().collect::<Vec<_>>());
    let bat_tat = move |mut b: ZaloTuBao| {
        if ban.get_untracked() {
            return;
        }
        ban.set(true);
        b.bat = !b.bat;
        leptos::task::spawn_local(async move {
            let bat = b.bat;
            match zalo_tu_bao_luu(b).await {
                Ok(()) => toasts.push(true, if bat { "Đã bật." } else { "Đã tắt." }),
                Err(e) => toasts.push(false, err_text(&e)),
            }
            let _ = ban.try_set(false);
            d.refetch();
        });
    };
    let bam_xoa = Callback::new(move |()| {
        let Some((id, _)) = xoa.get_untracked() else { return };
        if ban.get_untracked() {
            return;
        }
        ban.set(true);
        leptos::task::spawn_local(async move {
            match zalo_tu_bao_xoa(id).await {
                Ok(()) => {
                    xoa.try_set(None);
                    toasts.push(true, "Đã xóa.");
                    d.refetch();
                }
                Err(e) => {
                    loi_xoa.try_set(Some(err_text(&e)));
                }
            }
            let _ = ban.try_set(false);
        });
    });
    let so = c.tu_bao.len();
    view! {
        <div class="flex flex-col gap-2 border-t border-ui-line-soft pt-3" data-testid="zalo-tu-bao">
            <div class="flex flex-wrap items-center gap-3">
                <b>"Tự báo khi có thay đổi"</b>
                <button type="button" class=NUT_NHO on:click=move |_| sua.set(Some(ZaloTuBao { moi: true, sua: true, bat: true, ..Default::default() }))>"Thêm mục báo"</button>
            </div>
            {(so > 0).then(|| view! {
                <details open=mo.get_untracked()>
                    <summary class="cursor-pointer text-ui-accent" on:click=move |_| mo.update(|m| *m = !*m)>{format!("Đã đặt ({so})")}</summary>
                    <ul class="m-0 mt-1 list-none p-0">
                        {c.tu_bao.into_iter().map(|b| {
                            let phan = co.with_value(|v| v.iter().filter(|x| b.noi_dung.contains(&x.ma)).map(|x| x.ten.clone()).collect::<Vec<_>>().join(", "));
                            let (b1, b2, b3) = (b.clone(), b.clone(), b.clone());
                            view! {
                                <li class=DONG>
                                    <CongTac on=b.bat busy=ban label=format!("Tự báo {}", b.ten) on_click=Callback::new(move |()| bat_tat(b1.clone())) />
                                    <span class="flex min-w-56 flex-1 flex-col gap-0.5">
                                        <b class="[overflow-wrap:anywhere]">{b.ten.clone()}</b>
                                        <span>"Khi có dòng "{loai(&b)}" · "{b.nguoi.len()}" người nhận"{(!b.nhom.is_empty()).then(|| format!(", {} nhóm", b.nhom.len()))}</span>
                                        <span class="text-xs text-ui-muted [overflow-wrap:anywhere]">{phan}</span>
                                        {(!b.gan_nhat.is_empty()).then(|| view! { <span class="text-xs text-ui-muted [overflow-wrap:anywhere]">"Gần nhất: "{b.gan_nhat}</span> })}
                                    </span>
                                    <button type="button" class=NUT_NHO on:click=move |_| sua.set(Some(b2.clone()))>"Sửa"</button>
                                    <button type="button" class=NUT_NHO on:click=move |_| { loi_xoa.set(None); xoa.set(Some((b3.id.clone(), b3.ten.clone()))) }>"Xóa"</button>
                                </li>
                            }
                        }).collect_view()}
                    </ul>
                </details>
            })}
            {move || sua.get().map(|b| view! { <FormTuBao b co nguoi nhom dong=Callback::new(move |()| sua.set(None)) xong=Callback::new(move |()| { sua.set(None); mo.set(true); d.refetch() }) /> })}
            {move || xoa.get().map(|(_, ten)| view! {
                <HoiXoa tieu_de="Xóa mục tự báo" noi_dung=format!("Xóa hẳn 1 mục: {ten}. Bot thôi báo theo mục này.") ban loi=loi_xoa on_dong=Callback::new(move |()| xoa.set(None)) on_xoa=bam_xoa />
            })}
        </div>
    }
}

#[component]
fn FormTuBao(b: ZaloTuBao, co: StoredValue<Vec<ZaloCo>>, nguoi: StoredValue<Vec<(String, String)>>, nhom: StoredValue<Vec<(String, String)>>, dong: Callback<()>, xong: Callback<()>) -> impl IntoView {
    let toasts = expect_context::<Toasts>();
    let moi = b.id.is_empty();
    let tieu_de = if moi { "Thêm mục tự báo" } else { "Sửa mục tự báo" };
    let f = RwSignal::new(b);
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
            match zalo_tu_bao_luu(f.get_untracked()).await {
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
    // Còn thiếu gì thì nút Lưu mờ và ghi rõ
    let thieu = Memo::new(move |_| {
        f.with(|b| {
            let ds = [
                (b.ten.trim().is_empty(), "tên"),
                (!co.with_value(|v| v.iter().any(|x| b.noi_dung.contains(&x.ma))), "nội dung"),
                (!(b.moi || b.sua || b.xoa), "loại thay đổi"),
                (b.bat && b.nguoi.is_empty() && b.nhom.is_empty(), "người hoặc nhóm nhận"),
            ];
            ds.iter().filter(|d| d.0).map(|d| d.1).collect::<Vec<_>>().join(", ")
        })
    });
    let moi_ma = move || co.with_value(|v| v.iter().map(|x| x.ma.clone()).collect::<Vec<_>>());
    let du = move || co.with_value(|v| f.with(|b| v.iter().all(|x| b.noi_dung.contains(&x.ma))));
    // Xếp theo thẻ, giữ thứ tự trong app
    let mut theo_the: Vec<(String, Vec<ZaloCo>)> = Vec::new();
    for n in co.get_value() {
        match theo_the.iter_mut().find(|t| t.0 == n.nguon) {
            Some(t) => t.1.push(n),
            None => theo_the.push((n.nguon.clone(), vec![n])),
        }
    }
    view! {
        <Dialog title=tieu_de on_close=dong>
            <form
                class="flex flex-col gap-4 p-4 text-sm md:p-5"
                on:submit=move |ev| {
                    ev.prevent_default();
                    luu();
                }
            >
                <label class="block">
                    <span class=NHAN>"Tên"</span>
                    <input class=O maxlength="100" placeholder="Phiếu và tiệc mới" prop:value=move || f.with(|b| b.ten.clone()) on:input=move |ev| { let v = event_target_value(&ev); f.update(|b| b.ten = v) } />
                </label>
                <fieldset class="m-0 border-0 p-0">
                    <legend class=NHAN>"Nội dung"</legend>
                    <label class=CHON>
                        <input type="checkbox" class=O_CHON prop:checked=du on:change=move |ev| { let v = if event_target_checked(&ev) { moi_ma() } else { Vec::new() }; f.update(|b| b.noi_dung = v) } />
                        <b>"Tất cả"</b>
                    </label>
                    <div class="max-h-80 overflow-y-auto rounded-xl border border-ui-line-soft px-3 py-2" data-testid="tu-bao-noi-dung">
                        {theo_the.into_iter().map(|(the, ds)| view! {
                            <div class="mb-1 grid grid-cols-1 gap-x-4 md:grid-cols-2">
                                <span class="pt-1 text-xs font-semibold text-ui-muted md:col-span-2">{the}</span>
                                {ds.into_iter().map(|n| {
                                    let (m1, m2) = (n.ma.clone(), n.ma.clone());
                                    view! {
                                        <label class=CHON>
                                            <input type="checkbox" class=O_CHON prop:checked=move || f.with(|b| b.noi_dung.contains(&m1)) on:change=move |ev| { let co = event_target_checked(&ev); f.update(|b| bat_ds(&mut b.noi_dung, &m2, co)) } />
                                            <span class="[overflow-wrap:anywhere]">{n.ten}</span>
                                        </label>
                                    }
                                }).collect_view()}
                            </div>
                        }).collect_view()}
                    </div>
                </fieldset>
                <fieldset class="m-0 border-0 p-0">
                    <legend class=NHAN>"Báo khi"</legend>
                    <div class="flex flex-wrap gap-x-6">
                        <label class=CHON><input type="checkbox" class=O_CHON prop:checked=move || f.with(|b| b.moi) on:change=move |ev| { let co = event_target_checked(&ev); f.update(|b| b.moi = co) } />"Có dòng mới"</label>
                        <label class=CHON><input type="checkbox" class=O_CHON prop:checked=move || f.with(|b| b.sua) on:change=move |ev| { let co = event_target_checked(&ev); f.update(|b| b.sua = co) } />"Có dòng được sửa"</label>
                        <label class=CHON><input type="checkbox" class=O_CHON prop:checked=move || f.with(|b| b.xoa) on:change=move |ev| { let co = event_target_checked(&ev); f.update(|b| b.xoa = co) } />"Có dòng bị xóa"</label>
                    </div>
                </fieldset>
                <ChonNhan nguoi nhom da=Signal::derive(move || f.with(|b| (b.nguoi.clone(), b.nhom.clone()))) doi=Callback::new(move |(la_nhom, z, co): (bool, String, bool)| f.update(|b| bat_ds(if la_nhom { &mut b.nhom } else { &mut b.nguoi }, &z, co))) />
                <label class=CHON>
                    <input type="checkbox" class=O_CHON prop:checked=move || f.with(|b| b.bat) on:change=move |ev| { let co = event_target_checked(&ev); f.update(|b| b.bat = co) } />
                    "Bật tự báo"
                </label>
                <CauLoi loi />
                {move || Some(thieu.get()).filter(|t| !t.is_empty()).map(|t| view! { <p class="m-0 text-ui-warn-ink">"Còn thiếu: "{t}"."</p> })}
                <DialogActions>
                    <button type="button" class=NUT_PHU on:click=move |_| dong.run(())>"Hủy"</button>
                    <button type="submit" data-main="" class=NUT_CHINH disabled=move || ban.get() || !thieu.with(String::is_empty) || !(moi || doi.get())>"Lưu"</button>
                </DialogActions>
            </form>
        </Dialog>
    }
}
