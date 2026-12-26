//! Thẻ "Vật tư" ở Trang chủ: đã hết, sắp hết, số lượt xuất tháng này. Resource riêng nên lỗi chỉ ảnh hưởng thẻ này.

use leptos::prelude::*;

use crate::components::ui::{errors_visible, CardFrame, CardLoadError, CardLoading, CardNote, CardStat, CardStats};
use crate::state::{FeaturesContext, UserContext};
use crate::vat_tu::api::{vattu_home, TongQuan};

const SCOPE: &str = "Tháng này";
pub const FEATURE: &str = "vattu.overview";

pub type Data = Resource<Result<Option<TongQuan>, ServerFnError>>;

/// Tạo ở thân `HomePage`, không tạo trong `Suspend` (quy tắc hydrate, TASK-157).
pub fn resource(features: FeaturesContext) -> Data {
    Resource::new(
        || (),
        move |_| async move {
            match features.0.await {
                Ok(list) if list.iter().any(|f| f == FEATURE) => vattu_home().await,
                Ok(_) => Ok(None),
                Err(e) => Err(e),
            }
        },
    )
}

#[component]
pub fn SuppliesCard(data: Data) -> impl IntoView {
    let user = expect_context::<UserContext>();
    let href = crate::apps::find("vattu").map(|a| a.href).unwrap_or("/");
    let ten = || crate::components::nav::card_name("vattu");
    view! {
        <Suspense fallback=move || view! { <CardFrame title=ten() scope=SCOPE href=href app="vattu"><CardLoading /></CardFrame> }>
            {Suspend::new(async move {
                match data.await {
                    Ok(Some(t)) if t.so_vat_tu == 0 => view! { <CardFrame title=ten() scope=t.ky href=href app="vattu"><CardNote>"Chưa có vật tư"</CardNote></CardFrame> }.into_any(),
                    Ok(Some(t)) => view! {
                        <CardFrame title=ten() scope=t.ky href=href app="vattu">
                            <CardStats stats=vec![
                                CardStat { label: "Đã hết".into(), value: t.het, warn: t.het > 0 },
                                CardStat { label: "Sắp hết".into(), value: t.sap_het, warn: false },
                                CardStat { label: "Lượt xuất".into(), value: t.so_xuat, warn: false },
                            ] />
                        </CardFrame>
                    }
                    .into_any(),
                    Ok(None) => ().into_any(),
                    Err(_) => {
                        let show = errors_visible(user).await;
                        view! { <CardFrame title=ten() scope=SCOPE href=href app="vattu"><CardLoadError show=show /></CardFrame> }.into_any()
                    }
                }
            })}
        </Suspense>
    }
}
