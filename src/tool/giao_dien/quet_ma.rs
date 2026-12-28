//! Quét mã QR ngay trong app (`/quet-ma`): mở camera, thấy tem của app là vào form. Không mở được camera thì chụp hoặc chọn ảnh có mã.
//! Ảnh đọc trên máy người dùng, không gửi đi. Cần dòng `camera=(self)` ở `server/security.rs`.

use leptos::prelude::*;

use crate::api::quet_qr::quet_qr;
use crate::components::ui::err_text;
use crate::tool::doc_qr::{noi_den, tach};

/// Cạnh dài của ảnh đem đọc (px): đủ thấy tem nhỏ, máy yếu vẫn đọc kịp.
#[cfg(feature = "hydrate")]
const CANH: f64 = 800.0;
#[cfg(feature = "hydrate")]
const CANH_ANH: f64 = 1600.0;

#[component]
pub fn QuetMaPage() -> impl IntoView {
    let (loi, cam, dang) = (RwSignal::new(String::new()), RwSignal::new(false), RwSignal::new(false));
    // Mã vừa đọc: không hỏi máy chủ liên tục khi tem còn nằm trong khung
    let vua = StoredValue::new(String::new());
    // Chuyển trang tại chỗ, không tải lại cả app
    let di = StoredValue::new(leptos_router::hooks::use_navigate());
    let mo = Action::new_local(move |chu: &String| {
        let chu = chu.clone();
        async move {
            let Some((mau, ma)) = tach(&chu) else {
                loi.set("Đây không phải mã QR tạo từ app này.".into());
                return;
            };
            dang.set(true);
            match quet_qr(mau.clone(), ma).await.map_err(|e| err_text(&e)).and_then(|k| noi_den(&k, &mau)) {
                Ok(toi) => di.with_value(|d| d(&toi, Default::default())),
                Err(e) => {
                    dang.set(false);
                    loi.set(e);
                }
            }
        }
    });
    let thay = move |chu: String| {
        if dang.get_untracked() || vua.with_value(|v| *v == chu) {
            return;
        }
        vua.set_value(chu.clone());
        set_timeout(move || { vua.try_set_value(String::new()); }, std::time::Duration::from_secs(4));
        mo.dispatch_local(chu);
    };
    let video = NodeRef::<leptos::html::Video>::new();
    #[cfg(feature = "hydrate")]
    may::theo_camera(video, cam, loi, thay);
    let chon = move |ev: leptos::ev::Event| {
        #[cfg(feature = "hydrate")]
        leptos::task::spawn_local(async move {
            match may::doc_anh(&ev).await {
                Ok(None) => {}
                Ok(Some(Some(chu))) => thay(chu),
                Ok(Some(None)) => loi.set("Không thấy mã QR trong ảnh. Chụp gần và rõ hơn.".into()),
                Err(e) => loi.set(e),
            }
        });
        #[cfg(not(feature = "hydrate"))]
        let _ = (ev, thay);
    };
    view! {
        <section class="mx-auto flex max-w-lg flex-col gap-3" data-testid="quet-ma">
            <h1 class="m-0 text-xl font-bold text-ui-ink">"Quét mã QR"</h1>
            <div class="relative aspect-square w-full overflow-hidden rounded-2xl border border-ui-line bg-ui-chip">
                <video node_ref=video class="size-full object-cover" class:hidden=move || !cam.get() autoplay muted playsinline data-testid="khung-camera"></video>
                {move || if cam.get() {
                    view! { <div class="pointer-events-none absolute inset-[14%] rounded-2xl border-4 border-ui-surface/80"></div> }.into_any()
                } else {
                    view! { <p class="absolute inset-0 m-0 flex items-center justify-center px-6 text-center text-sm text-ui-muted">{move || if loi.with(String::is_empty) { "Đang mở camera…" } else { "Camera chưa mở" }}</p> }.into_any()
                }}
                {move || dang.get().then(|| view! { <p class="absolute inset-x-0 bottom-0 m-0 bg-ui-surface/90 py-2 text-center text-sm font-semibold text-ui-ink">"Đang mở form…"</p> })}
            </div>
            {move || (!loi.with(String::is_empty)).then(|| view! { <p class="m-0 rounded-lg bg-ui-late-bg px-3 py-2.5 text-sm text-ui-late-ink" role="alert" data-testid="loi-quet-ma">{loi.get()}</p> })}
            <label class="flex min-h-12 cursor-pointer items-center justify-center rounded-[10px] border border-ui-line-strong bg-ui-surface px-4 text-base font-semibold text-ui-ink focus-within:outline-2 focus-within:outline-offset-2 focus-within:outline-ui-accent-2">
                "Chụp hoặc chọn ảnh có mã"
                <input type="file" accept="image/*" class="sr-only" data-testid="anh-ma" on:change=chon />
            </label>
        </section>
    }
}

#[cfg(feature = "hydrate")]
mod may {
    use leptos::html::Video;
    use leptos::prelude::*;
    use wasm_bindgen::{JsCast, JsValue};
    use wasm_bindgen_futures::JsFuture;
    use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement, HtmlVideoElement, MediaStream, MediaStreamConstraints, MediaStreamTrack};

    use super::{CANH, CANH_ANH};
    use crate::tool::doc_qr;

    fn tat(s: &MediaStream) {
        s.get_tracks().iter().filter_map(|t| t.dyn_into::<MediaStreamTrack>().ok()).for_each(|t| t.stop());
    }

    async fn xin_camera() -> Result<MediaStream, String> {
        const KHONG_CO: &str = "Trình duyệt này không mở được camera trong app. Bấm nút dưới để chụp mã, hoặc mở app bằng Chrome, Safari.";
        let may = window().navigator().media_devices().ok().filter(|m| !m.is_undefined() && !m.is_null()).ok_or(KHONG_CO)?;
        let (c, v) = (MediaStreamConstraints::new(), js_sys::Object::new());
        let _ = js_sys::Reflect::set(&v, &"facingMode".into(), &"environment".into());
        let rong = js_sys::Object::new();
        let _ = js_sys::Reflect::set(&rong, &"ideal".into(), &1280.into());
        let _ = js_sys::Reflect::set(&v, &"width".into(), &rong);
        c.set_video(&v);
        let s = JsFuture::from(may.get_user_media_with_constraints(&c).map_err(|_| KHONG_CO)?).await.map_err(|e| {
            let ten = js_sys::Reflect::get(&e, &"name".into()).ok().and_then(|n| n.as_string()).unwrap_or_default();
            match ten.as_str() {
                "NotAllowedError" => "Camera đang bị chặn. Cho phép camera trong cài đặt trình duyệt rồi mở lại trang, hoặc bấm nút dưới để chụp mã.",
                "NotFoundError" => "Máy này không có camera. Bấm nút dưới để chọn ảnh có mã.",
                "NotReadableError" => "Camera đang được ứng dụng khác dùng. Đóng ứng dụng đó rồi mở lại trang.",
                _ => KHONG_CO,
            }
            .to_string()
        })?;
        s.dyn_into().map_err(|_| KHONG_CO.to_string())
    }

    fn khung() -> Option<(HtmlCanvasElement, CanvasRenderingContext2d)> {
        let c: HtmlCanvasElement = document().create_element("canvas").ok()?.dyn_into().ok()?;
        let tuy = js_sys::Object::new();
        let _ = js_sys::Reflect::set(&tuy, &"willReadFrequently".into(), &JsValue::TRUE);
        let ctx = c.get_context_with_context_options("2d", &tuy).ok()??.dyn_into().ok()?;
        Some((c, ctx))
    }

    fn doc(ctx: &CanvasRenderingContext2d, w: f64, h: f64) -> Option<String> {
        let d = ctx.get_image_data(0.0, 0.0, w, h).ok()?;
        doc_qr::doc(w as usize, h as usize, &doc_qr::xam(&d.data()))
    }

    fn vua_khung(w: f64, h: f64, canh: f64) -> (f64, f64) {
        let s = (canh / w.max(h)).min(1.0);
        ((w * s).round().max(1.0), (h * s).round().max(1.0))
    }

    fn doc_video(v: &HtmlVideoElement, (c, ctx): &(HtmlCanvasElement, CanvasRenderingContext2d)) -> Option<String> {
        let (w, h) = (v.video_width() as f64, v.video_height() as f64);
        if w < 1.0 || h < 1.0 {
            return None;
        }
        let (w, h) = vua_khung(w, h, CANH);
        if (c.width(), c.height()) != (w as u32, h as u32) {
            c.set_width(w as u32);
            c.set_height(h as u32);
        }
        ctx.draw_image_with_html_video_element_and_dw_and_dh(v, 0.0, 0.0, w, h).ok()?;
        doc(ctx, w, h)
    }

    /// Mở camera khi trang hiện, đọc 4 lần mỗi giây, rời trang là tắt camera.
    pub fn theo_camera(video: NodeRef<Video>, cam: RwSignal<bool>, loi: RwSignal<String>, thay: impl Fn(String) + Copy + 'static) {
        let dong = StoredValue::new_local(None::<MediaStream>);
        let con = StoredValue::new_local(std::rc::Rc::new(std::cell::Cell::new(true)));
        let song = con.get_value();
        let da_mo = StoredValue::new(false);
        Effect::new(move |_| {
            let Some(v) = video.get() else { return };
            if da_mo.get_value() {
                return;
            }
            da_mo.set_value(true);
            let song = con.get_value();
            leptos::task::spawn_local(async move {
                match xin_camera().await {
                    // Rời trang trong lúc chờ người dùng cho phép
                    Ok(s) if !song.get() => tat(&s),
                    Ok(s) => {
                        v.set_muted(true);
                        v.set_src_object(Some(&s));
                        let _ = v.play();
                        dong.set_value(Some(s));
                        cam.set(true);
                    }
                    Err(e) if song.get() => loi.set(e),
                    Err(_) => {}
                }
            });
        });
        let k = StoredValue::new_local(None);
        let nhip = set_interval_with_handle(
            move || {
                if !cam.get_untracked() || document().hidden() {
                    return;
                }
                if k.with_value(Option::is_none) {
                    k.set_value(khung());
                }
                let chu = video.get_untracked().and_then(|v| k.with_value(|k| k.as_ref().and_then(|k| doc_video(&v, k))));
                if let Some(chu) = chu {
                    thay(chu);
                }
            },
            std::time::Duration::from_millis(250),
        )
        .ok();
        let don = StoredValue::new_local(Some(song));
        on_cleanup(move || {
            if let Some(n) = nhip {
                n.clear();
            }
            don.try_with_value(|s| if let Some(s) = s { s.set(false) });
            dong.try_with_value(|s| if let Some(s) = s { tat(s) });
        });
    }

    /// `None` = chưa chọn ảnh, `Some(None)` = ảnh không có mã đọc được.
    pub async fn doc_anh(ev: &leptos::ev::Event) -> Result<Option<Option<String>>, String> {
        let o = event_target::<web_sys::HtmlInputElement>(ev);
        let f = o.files().and_then(|l| l.get(0));
        let Some(f) = f else { return Ok(None) };
        o.set_value("");
        // Ảnh chụp có thể quá to hoặc quá mịn: đọc bản lớn, không ra thì đọc bản nhỏ
        for canh in [CANH_ANH, CANH] {
            let c = crate::components::anh::ve_anh(&f, canh).await?;
            let ctx: Option<CanvasRenderingContext2d> = c.get_context("2d").ok().flatten().and_then(|x| x.dyn_into().ok());
            if let Some(chu) = ctx.and_then(|x| doc(&x, c.width() as f64, c.height() as f64)) {
                return Ok(Some(Some(chu)));
            }
        }
        Ok(Some(None))
    }
}
