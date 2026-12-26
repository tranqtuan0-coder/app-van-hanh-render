//! Thẻ tự tạo ở Trang chủ: tối đa 3 số Admin chọn lúc tạo thẻ. Một Resource cho mọi thẻ tự tạo.

use leptos::prelude::*;

use crate::components::ui::{errors_visible, CacSo, CardFrame, CardLoadError, CardLoading, CardNote};
use crate::state::UserContext;
use crate::the_moi::api::{the_moi_trang_chu, SoTrangChu};

const SCOPE: &str = "Tháng này";

pub type Data = Resource<Result<Vec<SoTrangChu>, ServerFnError>>;

/// Tạo ở thân `HomePage`, không tạo trong `Suspend` (quy tắc hydrate, TASK-157). Chưa có thẻ tự tạo nào thì không gọi máy chủ.
pub fn resource() -> Data {
    Resource::new(|| (), |_| async move { if crate::giao_dien::dang().the_moi.is_empty() { Ok(vec![]) } else { the_moi_trang_chu().await } })
}

#[component]
pub fn TheMoiCard(khoa: &'static str, data: Data) -> impl IntoView {
    let user = expect_context::<UserContext>();
    let href = crate::apps::find(khoa).map_or("/", |a| a.href);
    let ten = move || crate::components::nav::card_name(khoa);
    view! {
        <Suspense fallback=move || view! { <CardFrame title=ten() scope=SCOPE href=href app=khoa><CardLoading /></CardFrame> }>
            {Suspend::new(async move {
                match data.await {
                    Ok(ds) => {
                        let so = ds.into_iter().find(|s| s.khoa == khoa).map(|s| s.so).unwrap_or_default();
                        view! {
                            <CardFrame title=ten() scope=SCOPE href=href app=khoa>
                                {if so.is_empty() {
                                    view! { <CardNote>"Mở để xem dữ liệu"</CardNote> }.into_any()
                                } else {
                                    view! { <CacSo stats=so.into_iter().map(|(t, s)| (t, s, false)).collect() /> }.into_any()
                                }}
                            </CardFrame>
                        }.into_any()
                    }
                    Err(_) => {
                        let show = errors_visible(user).await;
                        view! { <CardFrame title=ten() scope=SCOPE href=href app=khoa><CardLoadError show=show /></CardFrame> }.into_any()
                    }
                }
            })}
        </Suspense>
    }
}
