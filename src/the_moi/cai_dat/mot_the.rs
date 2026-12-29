//! Trang quản lý một thẻ tự tạo: số dòng, nơi lưu, tình trạng Google Sheet; sửa, đưa dữ liệu vào, đồng bộ ngay, xóa.

use leptos::prelude::*;
use leptos_router::components::A;

use super::chung::KHUNG;
use super::DUONG;
use crate::api::nhieu_bang::TabChon;
use crate::browser::hard_navigate;
use crate::components::format::fmt_int;
use crate::components::nhieu_bang::{ChonNhieuBang, DangDoc, NhieuBang};
use crate::components::toast::Toasts;
use crate::components::ui::{err_text, Dialog, DialogActions, DialogSize};
use crate::the_moi::api::*;
use crate::the_moi::giao_dien::chung::*;
use crate::the_tu_tao::{khoa, KieuNoi};

#[component]
pub fn MotThe(t: TheQuanLy, reload: Callback<()>) -> impl IntoView {
    let toasts = expect_context::<Toasts>();
    let (so, k, kieu) = (t.so, khoa(t.so), t.the.noi.kieu);
    let (hoi, mo_dua) = (RwSignal::new(false), RwSignal::new(false));
    let loi = RwSignal::new(None::<String>);
    let xoa = Action::new(move |_: &()| the_moi_xoa(so));
    Effect::new(move |_| match xoa.value().get() {
        // Tải lại cả trang: menu và Trang chủ còn giữ thẻ vừa xóa
        Some(Ok(r)) if r.ok => hard_navigate(DUONG),
        Some(Ok(r)) => loi.set(Some(r.message)),
        Some(Err(e)) => loi.set(Some(err_text(&e))),
        None => {}
    });
    let dong_bo = Action::new(move |_: &()| the_moi_dong_bo(so));
    Effect::new(move |_| {
        if let Some(r) = dong_bo.value().get() {
            match r {
                Ok(r) => toasts.push(r.ok, r.message),
                Err(e) => toasts.push(false, err_text(&e)),
            }
            reload.run(());
        }
    });
    // Chốt 21/12/2026: "Đồng bộ sheet" chỉ sáng sau khi Kiểm tra dữ liệu thấy có nội dung mới
    let kiem = Action::new(move |_: &()| the_moi_kiem_tra(so));
    Effect::new(move |_| match kiem.value().get() {
        Some(Ok(r)) => toasts.push(r.ok, r.message),
        Some(Err(e)) => toasts.push(false, err_text(&e)),
        None => {}
    });
    let co_moi = move || kiem.value().with(|k| matches!(k, Some(Ok(k)) if k.code == crate::api::ban_sao::CO_MOI));
    let ban = Signal::derive(move || dong_bo.pending().get() || kiem.pending().get());
    let noi = match kieu {
        KieuNoi::App => "Lưu trong app".to_string(),
        KieuNoi::GhiSheet => format!("Lưu trong app, ghi ra Google Sheet, tab {}", t.the.noi.tab),
        KieuNoi::DocSheet => "Đọc từ Google Sheet, theo các nguồn ở trên".to_string(),
    };
    let s = t.sheet.clone();
    let lan = match kieu {
        KieuNoi::App => None,
        _ if !s.loi.is_empty() => Some((s.loi, true)),
        _ if s.luc.is_empty() => Some(("Chưa chạy lần nào".into(), false)),
        _ => Some((if s.cho > 0 { format!("Lần cuối {}, còn {} dòng chờ ghi", s.luc, s.cho) } else { format!("Lần cuối {}", s.luc) }, false)),
    };
    let dong = |ten: &'static str, gt: AnyView| view! { <div class="grid grid-cols-[8rem_minmax(0,1fr)] gap-2 border-t border-ui-line-soft py-2.5 text-sm first:border-0"><dt class="text-ui-muted">{ten}</dt><dd class="m-0 [overflow-wrap:anywhere]">{gt}</dd></div> };
    let o = t.the.o.iter().map(|o| format!("{} ({})", o.ten, o.loai.ten().to_lowercase())).collect::<Vec<_>>().join(", ");
    let ten = t.the.ten.clone();
    let mat = format!("Xóa thẻ {ten}: {} dòng, {} ảnh và file. Xóa thật, không lấy lại được.{}", fmt_int(t.so_dong), fmt_int(t.so_tep), if kieu == KieuNoi::App { "" } else { " Google Sheet không bị xóa." });
    view! {
        <section class=format!("{KHUNG} text-ui-ink") data-testid="mot-the">
            <h2 class="m-0 mb-3 text-xl font-bold">{ten.clone()}</h2>
            <dl class="m-0">
                {dong("Dữ liệu", if t.loi_db {
                    view! { <span class="text-ui-late-ink">"Chưa đọc được dữ liệu: database giữ thẻ này không kết nối được."</span> }.into_any()
                } else {
                    format!("{} dòng, {} ảnh và file", fmt_int(t.so_dong), fmt_int(t.so_tep)).into_any()
                })}
                {dong("Database", view! {
                    <span data-testid="the-db">{t.db.clone()}</span>
                    {t.goc.then(|| view! { <A href=format!("{DUONG}&o=cai-dat&muc=d") attr:class="ml-3 text-sm font-semibold text-ui-accent" attr:data-testid="doi-db">"Đổi database"</A> })}
                }.into_any())}
                {dong("Các ô", o.into_any())}
                {dong("Nơi lưu", noi.into_any())}
                {lan.map(|(chu, hong)| dong("Google Sheet", view! { <span class=if hong { "text-ui-late-ink" } else { "" }>{chu}</span> }.into_any()))}
            </dl>
            <div class="mt-4 flex flex-wrap gap-2">
                <A href=format!("{DUONG}&the={k}&sua=1") attr:class=format!("{NUT_CHINH} inline-flex items-center no-underline") attr:data-testid="sua-the">"Sửa thẻ"</A>
                <a class=format!("{NUT_PHU} inline-flex items-center no-underline") href=format!("/the/{k}/tong-quan")>"Mở thẻ"</a>
                <button type="button" class=NUT_PHU data-testid="nut-dua-vao" on:click=move |_| mo_dua.set(true)>"Đưa dữ liệu vào"</button>
                {(kieu == KieuNoi::GhiSheet).then(|| view! {
                    <button type="button" class=NUT_PHU data-testid="kiem-tra-du-lieu" disabled=move || ban.get() on:click=move |_| { kiem.dispatch(()); }>{move || if kiem.pending().get() { "Đang kiểm tra…" } else { "Kiểm tra dữ liệu" }}</button>
                    <button type="button" class=NUT_PHU data-testid="dong-bo-sheet" disabled=move || ban.get() || !co_moi() on:click=move |_| { kiem.clear(); dong_bo.dispatch(()); }>{move || if dong_bo.pending().get() { "Đang đồng bộ…" } else { "Đồng bộ sheet" }}</button>
                })}
                <button type="button" class=format!("{NUT_XOA} md:ml-auto") data-testid="xoa-the" on:click=move |_| hoi.set(true)>"Xóa thẻ"</button>
            </div>
        </section>
        {move || hoi.get().then(|| view! { <HoiXoa tieu_de="Xóa thẻ" noi_dung=mat.clone() ban=xoa.pending() loi on_dong=Callback::new(move |_| hoi.set(false)) on_xoa=Callback::new(move |_| { loi.set(None); xoa.dispatch(()); }) /> })}
        {move || mo_dua.get().then(|| view! { <DuaVao so on_dong=Callback::new(move |_| { mo_dua.set(false); reload.run(()); }) /> })}
    }
}

/// Đưa thêm dữ liệu từ nhiều file, nhiều tab; kết quả hiện ở dòng của từng tab.
#[component]
fn DuaVao(so: i32, on_dong: Callback<()>) -> impl IntoView {
    let n = NhieuBang::default();
    let chay = move |_| {
        leptos::task::spawn_local(async move {
            n.lam_tung_tab(true, move |c: TabChon| async move {
                match the_moi_dua_vao(so, c.link, c.tab.ten).await {
                    Ok(r) if r.ok => Ok(r.message),
                    Ok(r) => Err(r.message),
                    Err(e) => Err(err_text(&e)),
                }
            }).await;
        });
    };
    view! {
        <Dialog title="Đưa dữ liệu vào" on_close=on_dong size=DialogSize::Wide>
            <div class="flex flex-col gap-3 p-3 md:p-5">
                <p class="m-0 text-[0.8125rem] text-ui-muted">"Cột trùng tên ô thì app tự nhận. Dòng đã có thì bỏ qua."</p>
                <ChonNhieuBang n doc=Callback::new(move |l| Box::pin(the_moi_xem_tab(so, l)) as DangDoc) />
                <DialogActions>
                    <button type="button" class=NUT_PHU on:click=move |_| on_dong.run(())>"Đóng"</button>
                    <button type="button" data-main="" class=NUT_CHINH data-testid="dua-vao-chay" disabled=move || n.ban.get() || n.so_chon() == 0 on:click=chay>{move || if n.ban.get() { "Đang đưa vào…" } else { "Đưa vào" }}</button>
                </DialogActions>
            </div>
        </Dialog>
    }
}
