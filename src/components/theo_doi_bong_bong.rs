//! Hỏi số của bong bóng thông báo. Chỉ tải ở trình duyệt sau khi trang đã hiện, không làm chậm trang.
//! Hỏi lại khi sang ứng dụng khác, hoặc đổi trang / quay lại tab sau `GIU_MS`; không hỏi định kỳ (database không phải thức suốt).

use leptos::prelude::*;
use leptos_router::hooks::use_location;

use crate::api::bong_bong::bong_bong_so;
use crate::components::bong_bong::BongBongContext;

/// Trong cùng một ứng dụng, số vừa hỏi chưa quá ngần này thì dùng lại.
const GIU_MS: f64 = 60_000.0;

/// Mili giây hiện tại của trình duyệt (chỉ gọi trong `Effect`, máy chủ không chạy tới).
fn bay_gio() -> f64 {
    #[cfg(feature = "hydrate")]
    {
        web_sys::js_sys::Date::now()
    }
    #[cfg(not(feature = "hydrate"))]
    {
        0.0
    }
}

/// Đặt một lần trong Router: theo dõi trang đang mở và cập nhật số.
#[component]
pub fn TheoDoiBongBong() -> impl IntoView {
    let ctx = expect_context::<BongBongContext>();
    let toasts = expect_context::<crate::components::toast::Toasts>();
    let path = use_location().pathname;
    let nhip = RwSignal::new(0u32);
    let lan = StoredValue::new(0u32);
    // (ứng dụng, lúc hỏi) của lần hỏi gần nhất
    let vua_hoi = StoredValue::new(None::<(String, f64)>);
    Effect::new(move |_| {
        let h = window_event_listener(leptos::ev::visibilitychange, move |_| {
            if !document().hidden() {
                nhip.update(|n| *n += 1);
            }
        });
        on_cleanup(move || h.remove());
    });
    Effect::new(move |_| {
        nhip.track();
        let p = path.get();
        if p == "/login" || p == "/change-password" || p.starts_with("/q/") {
            return;
        }
        let app = crate::apps::app_for_path(&p).unwrap_or_default().to_string();
        // Mở ứng dụng nào thì bong bóng của ứng dụng đó mất ngay
        if ctx.0.with_untracked(|l| l.iter().any(|(a, _)| *a == app)) {
            ctx.0.update(|l| l.retain(|(a, _)| *a != app));
        }
        let luc = bay_gio();
        if vua_hoi.with_value(|v| v.as_ref().is_some_and(|(a, t)| *a == app && luc - t < GIU_MS)) {
            return;
        }
        vua_hoi.set_value(Some((app.clone(), luc)));
        lan.update_value(|n| *n += 1);
        let nay = lan.get_value();
        leptos::task::spawn_local(async move {
            if let Ok(crate::api::bong_bong::SoMoi { so, tin }) = bong_bong_so(app).await {
                for t in tin {
                    toasts.push(true, t);
                }
                // Đã chuyển trang khác trong lúc chờ: bỏ kết quả cũ
                if lan.try_get_value() == Some(nay) {
                    ctx.0.try_set(so);
                }
            } else {
                let _ = vua_hoi.try_set_value(None); // lỗi: trang sau hỏi lại
            }
        });
    });
}
