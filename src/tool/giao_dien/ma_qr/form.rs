//! Form tự tạo của một mẫu, ở đầu trang danh sách mã.

use leptos::prelude::*;

use super::*;
use crate::components::format::fmt_int;
use crate::components::ui::{Dialog, DialogActions};

#[component]
pub(super) fn CacForm(mau: String) -> impl IntoView {
    let toasts = expect_context::<Toasts>();
    let moi = RwSignal::new(0u32);
    let mau = StoredValue::new(mau);
    let ds = Resource::new(move || moi.get(), move |_| tool_qrf_cac(mau.get_value()));
    let hoi = RwSignal::new(None::<(String, String)>);
    let xoa = Action::new(move |id: &String| {
        let id = id.clone();
        async move {
            match tool_qrf_xoa(id).await {
                Ok(k) => toasts.push(k.ok, k.message),
                Err(e) => toasts.push(false, err_text(&e)),
            }
            hoi.set(None);
            moi.update(|m| *m += 1);
        }
    });
    let thu_lai = Action::new(move |id: &String| {
        let id = id.clone();
        async move {
            match tool_qrf_thu_lai(id).await {
                Ok(k) => toasts.push(k.ok, k.message),
                Err(e) => toasts.push(false, err_text(&e)),
            }
            moi.update(|m| *m += 1);
        }
    });
    let dong = move |f: FormDong| {
        let k = StoredValue::new((f.id.clone(), f.ten.clone()));
        let (co_cho, co_loi) = (f.cho > 0, !f.loi.is_empty());
        let sua = mau.with_value(|m| href(&[("form", &f.id), ("mau", m)]));
        view! {
            <div class="flex flex-wrap items-center justify-between gap-2 border-t border-ui-line-soft pt-2" data-testid="form-tu-tao">
                <div class="min-w-0">
                    <p class="m-0 break-words text-sm font-semibold">{f.ten}</p>
                    <p class="m-0 text-xs text-ui-muted">{format!("Bản {} · {} · {}", f.ban, f.nguoi, f.luc)}</p>
                    {(!f.noi.is_empty()).then(|| view! { <p class="m-0 break-words text-xs text-ui-muted" data-testid="noi-luu-form">{format!("Lưu vào {}", f.noi)}{(f.cho > 0).then(|| format!(" · {} dòng đang chờ ghi", fmt_int(f.cho)))}</p> })}
                    {(!f.loi.is_empty()).then(|| view! { <p class="m-0 mt-1 break-words rounded-lg bg-ui-late-bg px-2.5 py-1.5 text-xs text-ui-late-ink" role="alert" data-testid="loi-ghi">{format!("Chưa ghi được: {} Dữ liệu vẫn giữ trong app. Mã tra cứu {}.", f.loi, f.ma_loi)}</p> })}
                </div>
                <div class="flex flex-wrap gap-1.5">
                    <a class=format!("{NUT_PHU} {NUT_LINK}") href=href(&[("gui", &f.id)])>{format!("Dữ liệu đã gửi ({})", fmt_int(f.so_gui))}</a>
                    <TheoQuyen feature=SUA>
                        {co_cho.then(|| view! { <button type="button" class=NUT_CHINH data-testid="thu-lai" disabled=move || thu_lai.pending().get() on:click=move |_| { thu_lai.dispatch(k.with_value(|k| k.0.clone())); }>{move || match (thu_lai.pending().get(), co_loi) { (true, _) => "Đang ghi…", (_, true) => "Thử lại", _ => "Ghi ngay" }}</button> })}
                        <a class=format!("{NUT_PHU} {NUT_LINK}") href=sua.clone()>"Sửa"</a>
                        <button type="button" class=NUT_PHU on:click=move |_| hoi.set(Some(k.get_value()))>"Xóa"</button>
                    </TheoQuyen>
                </div>
            </div>
        }
    };
    view! {
        <section class=KHUNG data-testid="cac-form">
            <div class="flex flex-wrap items-center justify-between gap-2">
                <h2 class=H2>"Form tự tạo"</h2>
                <TheoQuyen feature=SUA><a class=format!("{NUT_CHINH} {NUT_LINK}") data-testid="tao-form" href=mau.with_value(|m| href(&[("form", "moi"), ("mau", m)]))>"+ Tạo form"</a></TheoQuyen>
            </div>
            <Transition fallback=|| ()>{move || Suspend::new(async move {
                match ds.await {
                    Ok(d) if d.is_empty() => view! { <p class="m-0 text-[0.8125rem] text-ui-muted">"Chưa có form nào."</p> }.into_any(),
                    Ok(d) => d.into_iter().map(dong).collect_view().into_any(),
                    Err(e) => view! { <ErrorNotice title="Không tải được các form." message=err_text(&e) /> }.into_any(),
                }
            })}</Transition>
        </section>
        {move || hoi.get().map(|(id, ten)| view! {
            <Dialog title="Xóa form?" narrow=true on_close=Callback::new(move |_| hoi.set(None))>
                <div class="flex flex-col gap-3 px-5 pb-5 pt-4">
                    <p class="m-0 text-sm">{format!("Quét mã sẽ không thấy form “{ten}” nữa. Dữ liệu đã gửi vẫn giữ.")}</p>
                    <DialogActions>
                        <button type="button" class=NUT_PHU on:click=move |_| hoi.set(None)>"Đóng"</button>
                        <button type="button" class=NUT_CHINH data-testid="dong-y-xoa" disabled=move || xoa.pending().get() on:click=move |_| { xoa.dispatch(id.clone()); }>"Xóa form"</button>
                    </DialogActions>
                </div>
            </Dialog>
        })}
    }
}
