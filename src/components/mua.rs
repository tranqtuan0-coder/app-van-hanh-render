//! Giao diện theo mùa: ảnh nền chụp thật có chiều sâu + câu chúc (`Canh`, đầu Trang chủ, mọi trang Tổng quan, trang đăng nhập),
//! tông nền cả app theo ảnh, và hình rơi 3D (`HinhRoi`, đặt một lần ở gốc app; hiện lúc vào trang, chuyển trang, chờ dữ liệu lâu).
//! Không chặn thao tác (`pointer-events: none`). Chuyển động của ảnh: `public/xem/mua/canh3d.js`; của hình rơi: `style/tailwind.css` (`.mua`).

use leptos::prelude::*;
use leptos_router::hooks::use_location;

use crate::api::mua::SeasonNow;
use crate::api::mua_canh::{find, Scene};
use crate::state::UserContext;

#[derive(Clone, Copy)]
pub struct SeasonContext {
    pub now: Resource<Result<Option<SeasonNow>, ServerFnError>>,
    /// Admin bấm "Xem thử": hiện mùa này vài giây, bất kể ngày và công tắc
    pub preview: RwSignal<Option<SeasonNow>>,
}

const COUNT: usize = 18;

/// Hình của một kiểu (`api::mua::SHAPES`), dùng xoay vòng; file ở `public/xem/mua/roi`.
fn sprites(key: &str) -> &'static [&'static str] {
    match key {
        "hoa" => &["mai", "dao", "mai"],
        "sen" => &["senhong", "sen"],
        "li_xi" => &["lixi", "xu", "mai"],
        "phao_giay" | "phao_hoa" => &["giay", "sao", "xu"],
        "long_den" => &["den", "sao"],
        "tuyet" => &["tuyet"],
        "tim" => &["tim", "dao"],
        "bong_bay" => &["bong"],
        "bi_ngo" => &["bingo"],
        _ => &["sao"],
    }
}

/// Mùa phải hiện cho người đang xem; `None` khi chưa tải xong, không có mùa, hoặc người này đã tắt.
fn visible(ctx: SeasonContext, user: UserContext) -> Option<SeasonNow> {
    // Đọc cả hai trước khi xét để Suspense chờ đủ
    let (now, me) = (ctx.now.get(), user.0.get());
    if matches!(me, None | Some(Ok(Some(crate::api::auth::CurrentUser { season_off: true, .. })))) {
        return None;
    }
    now?.ok().flatten()
}

/// Màu menu và nền trang theo tông ảnh; phần còn lại ở `style/tailwind.css` (`--mua-ben`).
fn tone(s: &Scene) -> String {
    format!(":root{{--color-ui-bg:{};--mua-ben:{}}}", s.page, s.side)
}

/// "dang-nhap": rơi liên tục; "trang": rơi hai lượt rồi thôi để không rối mắt khi đọc số; "cho": chỉ hiện khi đang chờ.
fn mode(path: &str) -> &'static str {
    match path {
        "/login" => "mua dang-nhap",
        "/" => "mua trang",
        p if p.ends_with("/tong-quan") => "mua trang",
        _ => "mua cho",
    }
}

#[component]
pub fn HinhRoi(#[prop(into)] is_routing: Signal<bool>) -> impl IntoView {
    let ctx = expect_context::<SeasonContext>();
    let user = expect_context::<UserContext>();
    let path = use_location().pathname;
    view! {
        <Transition fallback=|| ()>
            {move || visible(ctx, user).map(|now| {
                let list = sprites(&now.shape);
                // Ngày thường chỉ có ảnh và tông nền, không rơi khắp trang
                let holiday = !now.label.is_empty();
                view! {
                    {find(&now.scene).map(|s| view! { <style id="mua-tong" inner_html=tone(s)></style> })}
                    {holiday.then(|| view! {
                        <div class=move || path.with(|p| mode(p)) class:dang-cho=move || is_routing.get() aria-hidden="true">
                            // Đổi trang thì rơi lại từ đầu
                            {move || { path.track(); fall(list) }}
                            <span class="mua-chuc mua-chuc-noi">{now.text}</span>
                        </div>
                    })}
                }
            })}
        </Transition>
        {move || ctx.preview.get().map(|now| view! {
            <div class="mua dang-nhap xem-thu" aria-hidden="true">
                {scene_view(now.clone(), "canh-xem-thu")}
                {fall(sprites(&now.shape))}
            </div>
        })}
    }
}

/// Ảnh nền có chiều sâu và câu chúc, đặt ở đầu trang. `kind`: "canh-trang-chu", "canh-tong-quan", "canh-dang-nhap".
#[component]
pub fn Canh(kind: &'static str) -> impl IntoView {
    let ctx = expect_context::<SeasonContext>();
    let user = expect_context::<UserContext>();
    view! {
        <Transition fallback=|| ()>
            {move || visible(ctx, user).map(|now| scene_view(now, kind))}
        </Transition>
    }
}

/// `object-position` dọc (%) để chỗ chính của ảnh nằm giữa khung. `part` = khung cao bằng bao nhiêu phần ảnh (ảnh 3:2 phủ hết bề ngang).
fn position(focus: u8, part: f64) -> u8 {
    ((f64::from(focus) / 100.0 - part / 2.0) / (1.0 - part) * 100.0).clamp(0.0, 100.0).round() as u8
}

fn scene_view(now: SeasonNow, kind: &'static str) -> Option<impl IntoView> {
    let s = find(&now.scene)?;
    // Trang chủ: khung ảnh dài xuống sau hàng thẻ đầu nên chỗ nhìn thấy là phần trên
    let y = if kind == "canh-tong-quan" { position(s.focus, 0.36) } else { position(s.focus + 9, 0.72) };
    let base = format!("/xem/mua/anh/{}", s.key);
    Some(view! {
        <section class=format!("canh {kind}") class:chu-dam=s.dark_text data-testid="canh-mua" data-canh=s.key>
            <div class="canh-anh" aria-hidden="true">
                <picture>
                    <source media="(max-width: 767px)" srcset=format!("{base}-nho.webp") />
                    <img src=format!("{base}.webp") alt="" style=format!("object-position:50% {y}%") />
                </picture>
                <canvas class="canh-3d" data-canh=s.key data-y=y data-nuoc=s.water data-dem=u8::from(s.night) data-suong=u8::from(s.mist)></canvas>
                <canvas class="canh-3d" data-canh=s.key data-y=y data-hat=now.shape></canvas>
            </div>
            <div class="canh-chu">
                {(!now.label.is_empty()).then(|| view! { <span class="canh-nhan">{now.label}</span> })}
                <p class="m-0" data-testid="loi-chuc">{now.text}</p>
            </div>
            {(!s.place.is_empty()).then(|| view! { <span class="canh-nhan canh-noi">{s.place}</span> })}
        </section>
    })
}

/// Vị trí, cỡ, tốc độ tính từ số thứ tự (không ngẫu nhiên) để máy chủ và trình duyệt ra cùng một HTML.
fn fall(list: &'static [&'static str]) -> impl IntoView {
    (0..COUNT)
        .map(|i| {
            let left = (i * 37 + 5) % 100;
            let secs = 9 + (i * 5) % 7;
            let delay = (i * 7) % 13;
            // Ba lớp gần, vừa, xa
            let size = [2.0, 3.0, 4.5][i % 3];
            view! {
                <i style=format!("left:{left}%;width:{size}rem;animation-duration:{secs}s;animation-delay:-{delay}s")>
                    <img src=format!("/xem/mua/roi/{}.webp", list[i % list.len()]) alt="" />
                </i>
            }
        })
        .collect_view()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chi_hien_o_trang_da_chon() {
        assert_eq!(mode("/login"), "mua dang-nhap");
        for p in ["/", "/bao-tri/tong-quan", "/sua-chua/tong-quan", "/events/tong-quan", "/ho-so/tong-quan", "/nang-luong/tong-quan"] {
            assert_eq!(mode(p), "mua trang", "{p}");
        }
        for p in ["/equipment", "/events", "/settings", "/sua-chua"] {
            assert_eq!(mode(p), "mua cho", "{p}");
        }
    }

    #[test]
    fn hinh_roi_co_file() {
        let dir = std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../public/xem/mua/roi"));
        for (key, _) in crate::api::mua::SHAPES {
            for f in sprites(key) {
                assert!(dir.join(format!("{f}.webp")).is_file(), "{f}");
            }
        }
    }

    #[test]
    fn cho_dat_anh() {
        assert_eq!((position(50, 0.5), position(0, 0.5), position(100, 0.5)), (50, 0, 100));
    }

    #[test]
    fn hinh_nam_trong_man_hinh() {
        let mut lefts: Vec<_> = (0..COUNT).map(|i| (i * 37 + 5) % 100).collect();
        lefts.sort_unstable();
        lefts.dedup();
        assert_eq!(lefts.len(), COUNT, "không hình nào rơi trùng cột");
    }
}
