//! Trang mở ra khi quét mã QR (`/q/<mẫu>?m=<mã>`): danh sách form người quét được dùng. Không có thanh ứng dụng dưới cùng.
//! Thêm `&f=<form>`: mở form tự tạo để điền. Chưa đăng nhập mà mẫu không có form nào mở cho người ngoài thì `quet_qr` đưa sang
//! trang đăng nhập, xong quay lại đúng trang này.

use leptos::prelude::*;
use leptos_router::hooks::{use_params_map, use_query_map};

use crate::api::export::urlencode;
use crate::api::quet_qr::{dang_nhap, quet_qr};
use crate::components::auth_shell::AuthShell;
use crate::components::ui::err_text;
use crate::tool::ui::DienForm;

const NUT: &str = "nut-chinh flex min-h-12 w-full items-center justify-center rounded-[10px] px-4 text-base font-semibold text-ui-surface no-underline";

const NUT_2: &str = "flex min-h-12 w-full items-center justify-center rounded-[10px] border border-ui-line-strong bg-ui-surface px-4 text-base text-ui-ink no-underline";

#[component]
pub fn QuetQrPage() -> impl IntoView {
    let (p, q) = (use_params_map(), use_query_map());
    let xem = Memo::new(move |_| (p.with(|p| p.get("mau")).unwrap_or_default(), q.with(|q| q.get("m")).unwrap_or_default(), q.with(|q| q.get("f")).unwrap_or_default()));
    move || {
        let (mau, ma, form) = xem.get();
        if form.is_empty() {
            return view! { <ChonViec mau=mau ma=ma /> }.into_any();
        }
        let ve = duong(&mau, &ma);
        view! { <AuthShell title="Điền form" subtitle=""><div class="flex flex-col gap-3" data-testid="quet-form"><DienForm mau=mau ma=ma form=form ve=ve /></div></AuthShell> }.into_any()
    }
}

fn duong(mau: &str, ma: &str) -> String {
    format!("/q/{}?m={}", urlencode(mau), urlencode(ma))
}

#[component]
fn ChonViec(mau: String, ma: String) -> impl IntoView {
    let khoa = StoredValue::new((mau, ma));
    // Chỉ gọi một lần: máy chủ dựng trang xong thì trình duyệt dùng lại kết quả
    let kq = Resource::new_blocking(|| (), move |_| { let (mau, ma) = khoa.get_value(); quet_qr(mau, ma) });
    let bao = |m: String| view! { <p class="m-0 rounded-lg bg-ui-late-bg px-3 py-2.5 text-sm text-ui-late-ink" role="alert" data-testid="loi-quet">{m}</p> };
    view! {
        <AuthShell title="Chọn việc" subtitle="">
            <div class="flex flex-col gap-3" data-testid="quet-qr">
                <Suspense fallback=|| view! { <p class="m-0 text-sm text-ui-muted">"Đang tìm mã…"</p> }>
                    {move || Suspend::new(async move {
                        let k = match kq.await {
                            Ok(k) => k,
                            Err(e) => return bao(err_text(&e)).into_any(),
                        };
                        // Chỉ có một form có sẵn: vào thẳng form, như nút Quét mã trong app
                        if let ([mot], [], 0) = (&k.form[..], &k.tu_tao[..], k.can_dang_nhap) {
                            return view! { <leptos_router::components::Redirect path=mot.1.clone() /> }.into_any();
                        }
                        view! {
                            <div class="rounded-xl border border-ui-line bg-ui-bg px-4 py-3">
                                <p class="m-0 break-all text-lg font-bold" data-testid="ma-quet">{k.ma}</p>
                                {(!k.ten.is_empty()).then(|| view! { <p class="m-0 mt-0.5 break-words text-sm">{k.ten}</p> })}
                                {(!k.mau.is_empty()).then(|| view! { <p class="m-0 mt-1 text-xs text-ui-muted">{k.mau}</p> })}
                            </div>
                            {(!k.loi.is_empty()).then(|| bao(k.loi))}
                            {k.form.into_iter().map(|(ten, href)| view! { <a class=NUT href=href rel="external">{ten}</a> }).collect_view()}
                            {k.tu_tao.into_iter().map(|(id, ten, _)| view! { <a class=NUT href=khoa.with_value(|k| format!("{}&f={id}", duong(&k.0, &k.1))) data-testid="mo-form">{ten}</a> }).collect_view()}
                            {(k.can_dang_nhap > 0).then(|| view! {
                                <p class="m-0 text-center text-sm text-ui-ink-3">{format!("Còn {} form cần đăng nhập", k.can_dang_nhap)}</p>
                                <a class=NUT_2 href=khoa.with_value(|k| dang_nhap(&k.0, &k.1)) rel="external">"Đăng nhập để thấy thêm"</a>
                            })}
                            {k.da_dang_nhap.then(|| view! { <a class=NUT_2 href="/quet-ma" rel="external">"Quét mã khác"</a> })}
                            {k.da_dang_nhap.then(|| view! { <a class="text-center text-sm text-ui-ink-3" href="/" rel="external">"Về trang chủ"</a> })}
                        }.into_any()
                    })}
                </Suspense>
            </div>
        </AuthShell>
    }
}
