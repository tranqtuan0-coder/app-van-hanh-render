//! Phần của thẻ tự tạo trong Cài đặt dữ liệu: nút "+ Thêm thẻ", trang quản lý một thẻ, màn thêm và sửa thẻ.

mod buoc_cac_o;
mod buoc_cuoi;
mod buoc_dau;
mod buoc_noi;
mod buoc_tep;
mod buoc_tinh;
mod chung;
mod mot_the;
mod sua_o;
mod trinh_tao;
mod tu_tinh;

use leptos::prelude::*;
use leptos_router::components::A;

use super::api::TheQuanLy;
use super::giao_dien::chung::{NUT_CHINH, TRONG};
use crate::components::ssr_once::reactive_view;
use crate::components::ui::err_text;

pub type Ds = Resource<Result<Vec<TheQuanLy>, ServerFnError>>;

/// Đang mở phần nào của thẻ tự tạo, theo `?the=` trên địa chỉ.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TheMo {
    Moi,
    Xem(i32),
    Sua(i32),
}

pub const DUONG: &str = "/settings?tab=sources";

pub fn the_mo(search: &str) -> Option<TheMo> {
    let lay = |k: &str| search.trim_start_matches('?').split('&').find_map(|kv| kv.strip_prefix(k)).map(str::to_string);
    let t = lay("the=")?;
    if t == "moi" {
        return Some(TheMo::Moi);
    }
    let so = crate::the_tu_tao::so_cua(&t)?;
    Some(if lay("sua=").is_some() { TheMo::Sua(so) } else { TheMo::Xem(so) })
}

/// Nút "+ Thêm thẻ". Mỗi thẻ đã thêm là một nút trong hàng nút ứng dụng (`settings/nguon_du_lieu/hang_nut.rs`).
#[component]
pub fn NutThemThe() -> impl IntoView {
    view! {
        <div class="mb-3" data-testid="hang-the">
            <A href=format!("{DUONG}&the=moi") attr:class=format!("{NUT_CHINH} inline-flex items-center no-underline") attr:data-testid="them-the">"+ Thêm thẻ"</A>
        </div>
    }
}

/// Phần thân khi đang mở một thẻ tự tạo hoặc màn Thêm thẻ.
#[component]
pub fn CaiDatThe(#[prop(into)] dang_mo: Signal<Option<TheMo>>, ds: Ds, reload: Callback<()>) -> impl IntoView {
    reactive_view(move || match dang_mo.get() {
        None => ().into_any(),
        Some(TheMo::Moi) => view! { <trinh_tao::TrinhTao goc=None /> }.into_any(),
        Some(m) => view! {
            <Transition fallback=|| view! { <div class="h-[16rem] rounded-xl border border-ui-line bg-ui-surface" aria-busy="true"></div> }>
                {move || Suspend::new(async move {
                    match ds.await {
                        Ok(ds) => {
                            let (TheMo::Xem(so) | TheMo::Sua(so)) = m else { return ().into_any() };
                            match ds.into_iter().find(|t| t.so == so) {
                                None => view! { <p class=TRONG>"Thẻ này không còn."</p> }.into_any(),
                                Some(t) if m == TheMo::Sua(so) => view! { <trinh_tao::TrinhTao goc=Some(t) /> }.into_any(),
                                Some(t) => view! { <mot_the::MotThe t reload /> }.into_any(),
                            }
                        }
                        Err(e) => view! { <p class=TRONG>{err_text(&e)}</p> }.into_any(),
                    }
                })}
            </Transition>
        }.into_any(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn doc_dia_chi() {
        assert_eq!(the_mo("?tab=sources&the=moi"), Some(TheMo::Moi));
        assert_eq!(the_mo("?tab=sources&the=tt3"), Some(TheMo::Xem(3)));
        assert_eq!(the_mo("?tab=sources&the=tt3&sua=1"), Some(TheMo::Sua(3)));
        assert_eq!([the_mo("?tab=sources&o=mr"), the_mo("?the=events")], [None, None]);
    }
}
