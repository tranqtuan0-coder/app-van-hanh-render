//! Mục G: gắn bot Zalo (dán Bot Token một lần), báo cáo tự gửi (`bao_cao_zalo.rs`) và thêm người được hỏi bot.

use leptos::prelude::*;

use super::bao_cao_zalo::BaoCaoTuGui;
use super::chung::FGCtx;
use super::nhom_zalo::NhomZalo;
use super::noi_dung_zalo::NoiDungZalo;
use super::tu_bao_zalo::TuBao;
use crate::api::zalo::{zalo_bo, zalo_luu, zalo_them, zalo_xoa, ZaloCaiDat, ZaloNguoi};
use crate::components::equipment_table::TableSkeleton;
use crate::components::toast::Toasts;
use crate::components::ui::form_chung::{NUT_CHINH, NUT_NHO, NUT_PHU, NUT_XOA, O};
use crate::components::ui::{err_text, Dialog, DialogActions};

const BUOC: &[&str] = &[
    "Mở app ở địa chỉ trên mạng (https). Máy local gắn được bot nhưng Zalo không gửi tin tới được.",
    "Chép Bot Token Zalo đã gửi lúc tạo bot, dán vào ô trên, bấm Lưu. Token như mật khẩu, đừng gửi cho ai.",
    "Mỗi người mở bot trên Zalo và nhắn một tin bất kỳ. Bot trả lời một mã 4 số.",
    "Người đó hiện ở danh sách Chờ thêm. Đối chiếu mã, chọn tài khoản app, bấm Thêm. Mỗi người chỉ làm một lần.",
    "Đưa bot vào nhóm: trong Zalo Bot Creator chọn bot, Mời Bot vào nhóm, trưởng nhóm bấm link rồi xác nhận. Trong nhóm gõ @ chọn tên bot, gửi một tin; bot báo mã và nhóm hiện ở phần Nhóm. Ai cần gọi bot trong nhóm cũng gõ như vậy một lần để được cho phép, không phải nhắn riêng.",
];

/// Việc cần hỏi lại trước khi làm.
#[derive(Clone, PartialEq)]
enum Hoi {
    GoBot,
    BoNguoi(String, String),
}

#[component]
pub(super) fn BotZalo() -> impl IntoView {
    let d = expect_context::<FGCtx>().zalo;
    let toasts = expect_context::<Toasts>();
    let token = RwSignal::new(String::new());
    let dang = RwSignal::new(false);
    let hoi = RwSignal::new(None::<Hoi>);
    // Giữ danh sách đang mở sau mỗi lần đổi
    let mo = RwSignal::new(false);
    let mo_bc = RwSignal::new(false);
    let mo_tb = RwSignal::new(false);
    let mo_nhom = RwSignal::new(false);
    let mo_nd = RwSignal::new(false);
    let xong = move |r: Result<(), ServerFnError>, cau: &str| {
        match r {
            Ok(()) => toasts.push(true, cau),
            Err(e) => toasts.push(false, err_text(&e)),
        }
        let _ = dang.try_set(false);
        d.refetch();
    };
    let luu = move |t: String| {
        if dang.get_untracked() {
            return;
        }
        dang.set(true);
        leptos::task::spawn_local(async move {
            let r = zalo_luu(t).await;
            if r.is_ok() {
                let _ = token.try_set(String::new());
            }
            xong(r, "Bot đang hoạt động.");
        });
    };
    let them = Callback::new(move |(z, u): (String, String)| {
        leptos::task::spawn_local(async move { xong(zalo_them(z, u).await, "Đã thêm. Từ giờ người đó hỏi bot được.") });
    });
    let lam = move |h: Hoi| {
        hoi.set(None);
        leptos::task::spawn_local(async move {
            match h {
                Hoi::GoBot => xong(zalo_xoa().await, "Đã gỡ bot."),
                Hoi::BoNguoi(z, _) => xong(zalo_bo(z).await, "Đã xóa khỏi bot."),
            }
        });
    };
    view! {
        <Transition fallback=|| view! { <TableSkeleton /> }>
            {move || d.get().flatten().map(|r| match r {
                Err(e) => view! { <p class="m-0 text-sm text-ui-danger">{err_text(&e)}</p> }.into_any(),
                Ok(c) => view! {
                    <div class="flex flex-col gap-3 text-sm" data-testid="bot-zalo">
                        <TinhTrang c=c.clone() />
                        <form
                            class="flex flex-wrap items-center gap-2"
                            on:submit=move |ev| {
                                ev.prevent_default();
                                luu(token.get_untracked());
                            }
                        >
                            <input
                                type="password"
                                autocomplete="off"
                                class=format!("{O} min-w-0 flex-1 basis-60 md:max-w-md")
                                aria-label="Bot Token"
                                placeholder=if c.co_bot { "Dán Bot Token mới để thay" } else { "Dán Bot Token" }
                                prop:value=token
                                on:input=move |ev| token.set(event_target_value(&ev))
                            />
                            <button type="submit" class=NUT_CHINH disabled=move || dang.get() || token.with(|t| t.trim().is_empty())>
                                {move || if dang.get() { "Đang gọi Zalo…" } else { "Lưu" }}
                            </button>
                            {c.co_bot.then(|| view! {
                                <button type="button" class=NUT_PHU disabled=dang on:click=move |_| luu(String::new())>"Kiểm tra kết nối"</button>
                                <button type="button" class=NUT_XOA on:click=move |_| hoi.set(Some(Hoi::GoBot))>"Gỡ bot"</button>
                            })}
                        </form>
                        <details open=!c.co_bot>
                            <summary class="cursor-pointer text-ui-accent">"Cách gắn bot và thêm người"</summary>
                            <ol class="mb-0 mt-2 flex list-decimal flex-col gap-1.5 pl-5">{BUOC.iter().map(|b| view! { <li>{*b}</li> }).collect_view()}</ol>
                        </details>
                        <NoiDungZalo co=c.co.clone() luu=c.noi_dung.clone() mo=mo_nd />
                        {(c.co_bot || !c.bao_cao.is_empty()).then(|| view! { <BaoCaoTuGui c=c.clone() mo=mo_bc /> })}
                        {(c.co_bot || !c.tu_bao.is_empty()).then(|| view! { <TuBao c=c.clone() mo=mo_tb /> })}
                        {(c.co_bot || !c.nhom.is_empty()).then(|| view! { <NhomZalo c=c.clone() mo=mo_nhom /> })}
                        {(c.co_bot || !c.nguoi.is_empty()).then(|| view! {
                            <Nguoi c=c mo them bo=Callback::new(move |(z, ten)| hoi.set(Some(Hoi::BoNguoi(z, ten)))) tai=Callback::new(move |()| d.refetch()) />
                        })}
                    </div>
                }
                .into_any(),
            })}
        </Transition>
        {move || hoi.get().map(|h| {
            let (tieu_de, cau, nut) = match &h {
                Hoi::GoBot => ("Gỡ bot Zalo", "Bot thôi trả lời và Bot Token bị xóa khỏi app. Người đã thêm vẫn giữ.".to_string(), "Gỡ bot"),
                Hoi::BoNguoi(_, ten) => ("Xóa khỏi bot", format!("{ten} không hỏi bot được nữa. Nhắn lại cho bot thì phải thêm lại."), "Xóa"),
            };
            view! {
                <Dialog title=tieu_de narrow=true on_close=Callback::new(move |()| hoi.set(None))>
                    <div class="flex flex-col gap-4 px-3 py-3 text-sm md:px-5 md:py-4">
                        <p class="m-0">{cau}</p>
                        <DialogActions>
                            <button type="button" class=NUT_PHU on:click=move |_| hoi.set(None)>"Hủy"</button>
                            <button type="button" data-main class=NUT_CHINH on:click=move |_| lam(h.clone())>{nut}</button>
                        </DialogActions>
                    </div>
                </Dialog>
            }
        })}
    }
}

#[component]
fn TinhTrang(c: ZaloCaiDat) -> impl IntoView {
    let (mau, chu) = match (c.co_bot, c.dia_chi.is_empty()) {
        (false, _) => ("font-semibold text-ui-warn-ink", "● Chưa gắn bot".to_string()),
        (_, true) => ("font-semibold text-ui-warn-ink", format!("● {}: token đúng, chưa nhận được tin. Mở app ở địa chỉ https rồi bấm Kiểm tra kết nối.", c.ten)),
        _ => ("font-semibold text-ui-accent", format!("● {}: đang hoạt động", c.ten)),
    };
    view! {
        <div class="flex flex-col gap-1">
            <span class=mau data-testid="zalo-tinh-trang">{chu}</span>
            {(!c.dia_chi.is_empty()).then(|| view! { <span class="break-all text-xs text-ui-muted">"Nhận tin ở "{c.dia_chi}</span> })}
            {(!c.loi.is_empty()).then(|| view! { <span class="text-ui-danger">{c.loi}</span> })}
        </div>
    }
}

#[component]
fn Nguoi(c: ZaloCaiDat, mo: RwSignal<bool>, them: Callback<(String, String)>, bo: Callback<(String, String)>, tai: Callback<()>) -> impl IntoView {
    let (cho, da): (Vec<_>, Vec<_>) = c.nguoi.into_iter().partition(|n| n.user_id.is_empty());
    let tai_khoan = StoredValue::new(c.tai_khoan);
    let so_da = da.len();
    view! {
        <div class="flex flex-col gap-2 border-t border-ui-line-soft pt-3">
            <div class="flex flex-wrap items-center gap-3">
                <b>{format!("Chờ thêm ({})", cho.len())}</b>
                <button type="button" class=NUT_NHO on:click=move |_| tai.run(())>"Tải lại danh sách"</button>
            </div>
            <ul class="m-0 list-none p-0" data-testid="zalo-cho">
                {cho.into_iter().map(|n| view! { <Cho n tai_khoan them bo /> }).collect_view()}
            </ul>
            <details data-testid="zalo-da-them" open=mo.get_untracked()>
                <summary class="cursor-pointer text-ui-accent" on:click=move |_| mo.update(|m| *m = !*m)>{format!("Đã thêm ({so_da})")}</summary>
                <ul class="m-0 mt-1 list-none p-0">
                    {da.into_iter().map(|n| {
                        let (z, ten) = (n.zalo_id, ten_zalo(&n.ten));
                        let t2 = ten.clone();
                        view! {
                            <li class=DONG>
                                <span class="min-w-40 flex-1 font-semibold">{ten}</span>
                                <span class=if n.khoa { "text-ui-danger" } else { "text-ui-accent" }>{n.tai_khoan}{n.khoa.then_some(" (tài khoản đã khóa)")}</span>
                                <button type="button" class=NUT_NHO on:click=move |_| bo.run((z.clone(), t2.clone()))>"Xóa"</button>
                            </li>
                        }
                    }).collect_view()}
                </ul>
            </details>
        </div>
    }
}

pub(super) const DONG: &str = "flex flex-wrap items-center gap-x-4 gap-y-2 border-b border-ui-line-soft py-2 last:border-0";

pub(super) fn ten_zalo(ten: &str) -> String {
    if ten.is_empty() { "Không có tên".into() } else { ten.into() }
}

#[component]
fn Cho(n: ZaloNguoi, tai_khoan: StoredValue<Vec<(String, String)>>, them: Callback<(String, String)>, bo: Callback<(String, String)>) -> impl IntoView {
    let chon = RwSignal::new(String::new());
    let ten = ten_zalo(&n.ten);
    let (z1, z2, t2) = (n.zalo_id.clone(), n.zalo_id, ten.clone());
    view! {
        <li class=DONG>
            <span class="min-w-40 flex-1"><b>{ten.clone()}</b>" · mã "<b class="tabular-nums">{n.ma}</b></span>
            <select
                class="h-10 max-w-full rounded-lg border border-ui-line-strong bg-ui-surface px-2 text-sm"
                aria-label=format!("Tài khoản app của {ten}")
                on:change=move |ev| chon.set(event_target_value(&ev))
            >
                <option value="">"Chọn tài khoản app"</option>
                {tai_khoan.with_value(|ds| ds.iter().map(|(id, ten)| view! { <option value=id.clone()>{ten.clone()}</option> }).collect_view())}
            </select>
            <button type="button" class=NUT_CHINH disabled=move || chon.with(String::is_empty) on:click=move |_| them.run((z1.clone(), chon.get_untracked()))>"Thêm"</button>
            <button type="button" class=NUT_NHO on:click=move |_| bo.run((z2.clone(), t2.clone()))>"Xóa"</button>
        </li>
    }
}
