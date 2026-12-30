//! Mục G, phần "Báo cáo tự gửi": admin gốc đặt nội dung, lịch và người nhận; bot nhắn theo lịch.

use leptos::prelude::*;

use super::bot_zalo::{ten_zalo, DONG};
use super::chung::FGCtx;
use crate::api::zalo::{zalo_bao_cao_luu, zalo_bao_cao_thu, zalo_bao_cao_xoa, ZaloBaoCao, ZaloCaiDat, NOI_DUNG, THU};
use crate::components::toast::Toasts;
use crate::components::ui::form_chung::{CauLoi, HoiXoa, NHAN, NUT_CHINH, NUT_NHO, NUT_PHU, O};
use crate::components::ui::{da_doi, err_text, CongTac, Dialog, DialogActions};

pub(super) const CHON: &str = "flex min-h-9 cursor-pointer items-center gap-2.5 text-sm";
pub(super) const O_CHON: &str = "m-0 size-[1.125rem] accent-ui-accent-2";

/// Người đã thêm vào bot: (zalo_id, tên kèm tài khoản app).
pub(super) fn da_them(c: &ZaloCaiDat) -> Vec<(String, String)> {
    c.nguoi.iter().filter(|n| !n.user_id.is_empty()).map(|n| (n.zalo_id.clone(), if n.tai_khoan == n.ten { ten_zalo(&n.ten) } else { format!("{} ({})", ten_zalo(&n.ten), n.tai_khoan) })).collect()
}

#[component]
pub(super) fn BaoCaoTuGui(c: ZaloCaiDat, mo: RwSignal<bool>) -> impl IntoView {
    let d = expect_context::<FGCtx>().zalo;
    let toasts = expect_context::<Toasts>();
    let ban = RwSignal::new(false);
    let sua = RwSignal::new(None::<ZaloBaoCao>);
    let xoa = RwSignal::new(None::<(String, String)>);
    let loi_xoa = RwSignal::new(None::<String>);
    // Chỉ người đã thêm mới nhận được
    let nguoi = StoredValue::new(da_them(&c));
    let nhom = StoredValue::new(c.nhom.iter().filter(|n| n.duyet).map(|n| (n.chat.clone(), n.ten.clone())).collect::<Vec<_>>());
    let bat_tat = move |mut b: ZaloBaoCao| {
        if ban.get_untracked() {
            return;
        }
        ban.set(true);
        b.bat = !b.bat;
        leptos::task::spawn_local(async move {
            let bat = b.bat;
            match zalo_bao_cao_luu(b).await {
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
            match zalo_bao_cao_xoa(id).await {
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
    let so = c.bao_cao.len();
    view! {
        <div class="flex flex-col gap-2 border-t border-ui-line-soft pt-3" data-testid="zalo-bao-cao">
            <div class="flex flex-wrap items-center gap-3">
                <b>"Báo cáo tự gửi"</b>
                <button
                    type="button"
                    class=NUT_NHO
                    on:click=move |_| sua.set(Some(ZaloBaoCao { kieu: "ngay".into(), ngay: 1, gio: "07:00".into(), bat: true, ..Default::default() }))
                >"Thêm báo cáo"</button>
            </div>
            {(so > 0).then(|| view! {
                <details open=mo.get_untracked()>
                    <summary class="cursor-pointer text-ui-accent" on:click=move |_| mo.update(|m| *m = !*m)>{format!("Đã đặt ({so})")}</summary>
                    <ul class="m-0 mt-1 list-none p-0">
                        {c.bao_cao.into_iter().map(|b| {
                            let phan = NOI_DUNG.iter().filter(|x| b.noi_dung.iter().any(|n| n == x.0)).map(|x| x.1).collect::<Vec<_>>().join(", ");
                            let (b1, b2, b3) = (b.clone(), b.clone(), b.clone());
                            view! {
                                <li class=DONG>
                                    <CongTac on=b.bat busy=ban label=format!("Tự gửi {}", b.ten) on_click=Callback::new(move |()| bat_tat(b1.clone())) />
                                    <span class="flex min-w-56 flex-1 flex-col gap-0.5">
                                        <b class="[overflow-wrap:anywhere]">{b.ten.clone()}</b>
                                        <span>{b.lich()}" · "{b.nguoi.len()}" người nhận"{(!b.nhom.is_empty()).then(|| format!(", {} nhóm", b.nhom.len()))}</span>
                                        <span class="text-xs text-ui-muted">{phan}</span>
                                        {(!b.lan_toi.is_empty()).then(|| view! { <span class="text-xs text-ui-muted">"Lần tới: "{b.lan_toi}</span> })}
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
            {move || sua.get().map(|b| view! { <FormBaoCao b nguoi nhom dong=Callback::new(move |()| sua.set(None)) xong=Callback::new(move |()| { sua.set(None); mo.set(true); d.refetch() }) /> })}
            {move || xoa.get().map(|(_, ten)| view! {
                <HoiXoa tieu_de="Xóa báo cáo tự gửi" noi_dung=format!("Xóa hẳn 1 báo cáo: {ten}. Bot thôi gửi báo cáo này.") ban loi=loi_xoa on_dong=Callback::new(move |()| xoa.set(None)) on_xoa=bam_xoa />
            })}
        </div>
    }
}

#[component]
fn FormBaoCao(b: ZaloBaoCao, nguoi: StoredValue<Vec<(String, String)>>, nhom: StoredValue<Vec<(String, String)>>, dong: Callback<()>, xong: Callback<()>) -> impl IntoView {
    let toasts = expect_context::<Toasts>();
    let tieu_de = if b.id.is_empty() { "Thêm báo cáo tự gửi" } else { "Sửa báo cáo tự gửi" };
    let moi = b.id.is_empty();
    let f = RwSignal::new(b);
    let doi = da_doi(move || f.get());
    let kieu = Memo::new(move |_| f.with(|b| b.kieu.clone()));
    let ban = RwSignal::new(false);
    let loi = RwSignal::new(None::<String>);
    let mau = RwSignal::new(None::<Vec<String>>);
    // Xem trước chỉ đúng với nội dung và lịch lúc bấm
    let sua = move |doi: &dyn Fn(&mut ZaloBaoCao)| {
        f.update(|b| doi(b));
        mau.set(None);
    };
    let bat_ds = |ds: &mut Vec<String>, ma: &str, co: bool| {
        ds.retain(|x| x != ma);
        if co {
            ds.push(ma.to_string());
        }
    };
    let thu = move |gui: bool| {
        if ban.get_untracked() {
            return;
        }
        ban.set(true);
        loi.set(None);
        leptos::task::spawn_local(async move {
            match zalo_bao_cao_thu(f.get_untracked(), gui).await {
                Ok(t) => {
                    if gui {
                        toasts.push(true, "Đã gửi thử vào Zalo của bạn.");
                    }
                    let _ = mau.try_set(Some(t));
                }
                Err(e) => {
                    let _ = loi.try_set(Some(err_text(&e)));
                }
            }
            let _ = ban.try_set(false);
        });
    };
    let luu = move || {
        if ban.get_untracked() {
            return;
        }
        ban.set(true);
        loi.set(None);
        leptos::task::spawn_local(async move {
            match zalo_bao_cao_luu(f.get_untracked()).await {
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
    let chua_chon = move || f.with(|b| b.noi_dung.is_empty() || b.ten.trim().is_empty());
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
                    <span class=NHAN>"Tên báo cáo"</span>
                    <input class=O maxlength="100" placeholder="Báo cáo năng lượng" prop:value=move || f.with(|b| b.ten.clone()) on:input=move |ev| { let v = event_target_value(&ev); sua(&|b| b.ten = v.clone()) } />
                </label>
                <fieldset class="m-0 border-0 p-0">
                    <legend class=NHAN>"Nội dung"</legend>
                    <div class="grid grid-cols-2 gap-x-4">
                        {NOI_DUNG.iter().map(|(ma, ten)| view! {
                            <label class=CHON>
                                <input type="checkbox" class=O_CHON prop:checked=move || f.with(|b| b.noi_dung.iter().any(|x| x == ma)) on:change=move |ev| { let co = event_target_checked(&ev); sua(&|b| bat_ds(&mut b.noi_dung, ma, co)) } />
                                {*ten}
                            </label>
                        }).collect_view()}
                    </div>
                </fieldset>
                <div class="grid grid-cols-2 gap-3 md:grid-cols-3">
                    <label class="block">
                        <span class=NHAN>"Lịch gửi"</span>
                        <select class=O prop:value=move || f.with(|b| b.kieu.clone()) on:change=move |ev| { let v = event_target_value(&ev); sua(&|b| b.kieu = v.clone()) }>
                            {[("ngay", "Hằng ngày"), ("tuan", "Hằng tuần"), ("thang", "Hằng tháng")].map(|(ma, ten)| view! { <option value=ma selected=f.with_untracked(|b| b.kieu == ma)>{ten}</option> })}
                        </select>
                    </label>
                    {move || {
                        match kieu.get().as_str() {
                            "tuan" => Some(view! {
                                <label class="block">
                                    <span class=NHAN>"Thứ"</span>
                                    <select class=O on:change=move |ev| { let v = event_target_value(&ev).parse().unwrap_or(0); sua(&|b| b.thu = v) }>
                                        {THU.iter().enumerate().map(|(i, t)| view! { <option value=i.to_string() selected=f.with_untracked(|b| b.thu as usize == i)>{*t}</option> }).collect_view()}
                                    </select>
                                </label>
                            }.into_any()),
                            "thang" => Some(view! {
                                <label class="block">
                                    <span class=NHAN>"Ngày"</span>
                                    <select class=O on:change=move |ev| { let v = event_target_value(&ev).parse().unwrap_or(1); sua(&|b| b.ngay = v) }>
                                        {(1..=31i16).map(|i| view! { <option value=i.to_string() selected=f.with_untracked(|b| b.ngay == i)>{if i == 31 { "Ngày cuối tháng".to_string() } else { i.to_string() }}</option> }).collect_view()}
                                    </select>
                                </label>
                            }.into_any()),
                            _ => None,
                        }
                    }}
                    <label class="block">
                        <span class=NHAN>"Giờ gửi"</span>
                        <input type="time" class=O required prop:value=move || f.with(|b| b.gio.clone()) on:change=move |ev| { let v = event_target_value(&ev); sua(&|b| b.gio = v.clone()) } />
                    </label>
                </div>
                <fieldset class="m-0 border-0 p-0">
                    <legend class=NHAN>"Người nhận"</legend>
                    {if nguoi.with_value(Vec::is_empty) {
                        view! { <p class="m-0 text-ui-warn-ink">"Chưa có ai trong bot. Thêm người ở danh sách Chờ thêm trước."</p> }.into_any()
                    } else {
                        view! {
                            <div class="grid max-h-48 grid-cols-1 gap-x-4 overflow-y-auto md:grid-cols-2">
                                {nguoi.get_value().into_iter().map(|(z, ten)| {
                                    let z2 = z.clone();
                                    view! {
                                        <label class=CHON>
                                            <input type="checkbox" class=O_CHON prop:checked=move || f.with(|b| b.nguoi.contains(&z)) on:change=move |ev| { let co = event_target_checked(&ev); f.update(|b| bat_ds(&mut b.nguoi, &z2, co)) } />
                                            <span class="[overflow-wrap:anywhere]">{ten}</span>
                                        </label>
                                    }
                                }).collect_view()}
                            </div>
                        }.into_any()
                    }}
                </fieldset>
                {(!nhom.with_value(Vec::is_empty)).then(|| view! {
                    <fieldset class="m-0 border-0 p-0" data-testid="nhom-nhan">
                        <legend class=NHAN>"Nhóm nhận"</legend>
                        <div class="grid max-h-48 grid-cols-1 gap-x-4 overflow-y-auto md:grid-cols-2">
                            {nhom.get_value().into_iter().map(|(z, ten)| {
                                let z2 = z.clone();
                                view! {
                                    <label class=CHON>
                                        <input type="checkbox" class=O_CHON prop:checked=move || f.with(|b| b.nhom.contains(&z)) on:change=move |ev| { let co = event_target_checked(&ev); f.update(|b| bat_ds(&mut b.nhom, &z2, co)) } />
                                        <span class="[overflow-wrap:anywhere]">{ten}</span>
                                    </label>
                                }
                            }).collect_view()}
                        </div>
                        {move || f.with(|b| !b.nhom.is_empty()).then(|| view! { <p class="m-0 mt-1 text-ui-warn-ink">"Cả nhóm sẽ thấy nội dung này."</p> })}
                    </fieldset>
                })}
                <label class=CHON>
                    <input type="checkbox" class=O_CHON prop:checked=move || f.with(|b| b.bat) on:change=move |ev| { let co = event_target_checked(&ev); f.update(|b| b.bat = co) } />
                    "Tự gửi theo lịch"
                </label>
                <div class="flex flex-wrap gap-2 border-t border-ui-line-soft pt-3">
                    <button type="button" class=NUT_PHU disabled=move || ban.get() || chua_chon() on:click=move |_| thu(false)>"Xem trước"</button>
                    <button type="button" class=NUT_PHU disabled=move || ban.get() || chua_chon() on:click=move |_| thu(true)>"Gửi thử cho tôi"</button>
                </div>
                {move || mau.get().map(|ds| view! {
                    <div class="flex max-h-80 flex-col gap-2 overflow-y-auto" data-testid="zalo-xem-truoc">
                        {if ds.is_empty() { vec!["Bạn không có quyền xem nội dung nào đã chọn.".to_string()] } else { ds }
                            .into_iter()
                            .map(|t| view! { <p class="m-0 whitespace-pre-wrap rounded-xl bg-ui-chip-soft px-3.5 py-3 text-sm [overflow-wrap:anywhere]">{t}</p> })
                            .collect_view()}
                    </div>
                })}
                <CauLoi loi />
                <DialogActions>
                    <button type="button" class=NUT_PHU on:click=move |_| dong.run(())>"Hủy"</button>
                    <button type="submit" data-main="" class=NUT_CHINH disabled=move || ban.get() || chua_chon() || !(moi || doi.get())>"Lưu"</button>
                </DialogActions>
            </form>
        </Dialog>
    }
}
