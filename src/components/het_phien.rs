//! Hết phiên khi đang dùng: hiện ô đăng nhập ngay trên trang, chữ đang nhập ở form phía sau còn nguyên.
//! `public/xem/ket-noi.js` thấy máy chủ trả lời hết phiên thì phát sự kiện `het-phien`.

use leptos::prelude::*;

use super::form::TextField;
use super::toast::Toasts;
use super::ui::form_chung::{CauLoi, NUT_CHINH, NUT_PHU};
use super::ui::{err_text, Dialog, DialogActions};
use crate::api::auth::login;
use crate::browser::hard_navigate;
use crate::state::UserContext;

#[component]
pub fn HetPhien() -> impl IntoView {
    let user = expect_context::<UserContext>();
    let ten = RwSignal::new(None::<String>);
    Effect::new(move |_| {
        let h = window_event_listener_untyped("het-phien", move |_| {
            // Trang mở khi chưa đăng nhập (quét mã QR, đăng nhập) thì không hiện
            if let Some(Ok(Some(u))) = user.0.get_untracked() {
                if ten.get_untracked().is_none() {
                    ten.set(Some(u.username));
                }
            }
        });
        on_cleanup(move || h.remove());
    });
    view! { {move || ten.get().map(|cu| view! { <DangNhapLai cu dong=Callback::new(move |_| ten.set(None)) /> })} }
}

#[component]
fn DangNhapLai(cu: String, dong: Callback<()>) -> impl IntoView {
    let toasts = expect_context::<Toasts>();
    let (ten, mat_khau, loi) = (RwSignal::new(cu.clone()), RwSignal::new(String::new()), RwSignal::new(None::<String>));
    let vao = Action::new(|(t, m): &(String, String)| login(t.clone(), m.clone()));
    let ban = vao.pending();
    Effect::new(move |_| match vao.value().get() {
        Some(Ok(r)) if r.ok => {
            // Người khác đăng nhập: tải lại để quyền, menu và dữ liệu là của người đó
            if r.must_change_password {
                hard_navigate("/change-password");
            } else if ten.get_untracked().trim().to_lowercase() != cu.to_lowercase() {
                let _ = window().location().reload();
            } else {
                toasts.push(true, "Đã đăng nhập lại. Bấm Lưu lần nữa.");
                dong.run(());
            }
        }
        Some(Ok(r)) if r.needs_password_setup => hard_navigate("/login"),
        Some(Ok(r)) => loi.set(Some(r.message)),
        Some(Err(e)) => loi.set(Some(err_text(&e))),
        None => {}
    });
    view! {
        <Dialog title="Phiên đăng nhập đã hết" on_close=dong narrow=true>
            <form
                class="flex flex-col gap-3 p-4 md:p-5"
                data-testid="dang-nhap-lai"
                on:submit=move |ev| {
                    ev.prevent_default();
                    loi.set(None);
                    vao.dispatch((ten.get_untracked(), mat_khau.get_untracked()));
                }
            >
                <p class="m-0 text-sm">"Đăng nhập lại để lưu tiếp. Nội dung đang nhập còn nguyên."</p>
                <TextField label="Tên đăng nhập" value=ten autocomplete="username" name="username" />
                <TextField label="Mật khẩu" value=mat_khau kind="password" autocomplete="current-password" name="password" />
                <CauLoi loi />
                <DialogActions>
                    <button type="button" class=NUT_PHU on:click=move |_| dong.run(())>"Đóng"</button>
                    <button type="submit" data-main="" class=NUT_CHINH disabled=move || ban.get()>
                        {move || if ban.get() { "Đang đăng nhập…" } else { "Đăng nhập" }}
                    </button>
                </DialogActions>
            </form>
        </Dialog>
    }
}
