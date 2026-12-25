//! Ảnh của thiết bị ở đầu trang chi tiết: bấm để phóng to; người có quyền Sửa thiết bị thì thêm, đổi, bỏ ảnh.

use leptos::prelude::*;
use leptos::task::spawn_local;

use crate::api::equipment::remove_equipment_photo;
use crate::components::anh::{nen, AnhMuc, DaiAnh, ODangXuLy, OThemAnh, Tep};
use crate::components::toast::Toasts;

/// Cạnh dài của ảnh lưu (px): đủ nét khi phóng to, nhẹ khi rê chuột ở danh sách.
const CANH: f64 = 1024.0;
const CO: &str = "size-20 md:size-24";
const NUT: &str = "relative inline-flex min-h-9 cursor-pointer items-center rounded-md px-1 text-xs font-semibold has-focus-visible:ring-2 has-focus-visible:ring-ui-accent-2";

#[component]
pub fn AnhThietBi(code: String, name: String, anh: Option<String>, can_update: bool, on_change: Callback<()>) -> impl IntoView {
    let toasts = expect_context::<Toasts>();
    // Lưu / bỏ xong thì trang đọc lại và dựng lại khối này, nên ô chờ giữ tới lúc đó
    let dang = RwSignal::new(false);
    let hoi = RwSignal::new(false);
    let ma = StoredValue::new(code);
    let co = anh.is_some();
    let ket_thuc = move |ok: bool, m: String| {
        toasts.push(ok, m);
        if ok {
            on_change.try_run(());
        } else {
            let _ = dang.try_set(false);
        }
    };

    let chon = Callback::new(move |tep: Vec<Tep>| {
        if tep.is_empty() || dang.get_untracked() {
            return;
        }
        dang.set(true);
        let url = format!("/equipment/anh?ma={}", nen::tham_so(&ma.get_value()));
        spawn_local(async move {
            let mut p = None;
            let bao = nen::nen_loat(tep, 1, CANH, |x| p = x).await;
            match p {
                Some(p) => match nen::gui(&url, &p).await {
                    Ok(m) => ket_thuc(true, m),
                    Err(m) => ket_thuc(false, m),
                },
                None => ket_thuc(false, bao),
            }
        });
    });
    let bo = move |_| {
        if dang.get_untracked() {
            return;
        }
        dang.set(true);
        hoi.set(false);
        spawn_local(async move {
            match remove_equipment_photo(ma.get_value()).await {
                Ok(r) => ket_thuc(r.ok, r.message),
                Err(_) => ket_thuc(false, "Không kết nối được máy chủ. Vui lòng thử lại.".to_string()),
            }
        });
    };
    let muc = StoredValue::new(anh.map(|id| AnhMuc { url: format!("/equipment/anh/{id}"), ten: name, nhan: None }));

    (co || can_update).then(|| view! {
        <div class="flex shrink-0 flex-col items-center gap-1">
            {move || match (dang.get(), muc.get_value()) {
                (true, _) => view! { <ODangXuLy co=CO /> }.into_any(),
                (_, None) => view! { <OThemAnh co=CO on_tep=chon /> }.into_any(),
                (_, Some(a)) => view! {
                    <DaiAnh anh=vec![a] co=CO />
                    {can_update.then(|| view! {
                        <div class="flex gap-1.5">
                            {move || if hoi.get() {
                                view! {
                                    <button type="button" class=format!("{NUT} text-ui-late-ink") on:click=bo>"Bỏ ảnh này"</button>
                                    <button type="button" class=format!("{NUT} text-ui-ink-2") on:click=move |_| hoi.set(false)>"Giữ"</button>
                                }.into_any()
                            } else {
                                view! {
                                    <label class=format!("{NUT} text-ui-accent")>
                                        "Đổi ảnh"
                                        <input type="file" accept="image/*" class="sr-only" on:change=move |ev| chon.run(nen::tep_tu_o(&ev)) />
                                    </label>
                                    <button type="button" class=format!("{NUT} text-ui-late-ink") on:click=move |_| hoi.set(true)>"Bỏ ảnh"</button>
                                }.into_any()
                            }}
                        </div>
                    })}
                }.into_any(),
            }}
        </div>
    })
}
