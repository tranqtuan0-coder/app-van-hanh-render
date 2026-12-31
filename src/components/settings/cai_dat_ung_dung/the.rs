//! Tên app, logo, màu chung; tên, màu, thứ tự, tên mục của từng thẻ. Sửa xong bấm Lưu một lần, menu, logo, màu đổi ngay
//! tại chỗ (`giao_dien::dat_moi`), không tải lại trang. Công tắc Bật của từng thẻ thì lưu ngay như ở phần quyền.

use leptos::prelude::*;

use super::chung::{Actions, ScopeData, Switch};
use super::thu_tu::dept_summary;
use crate::api::apps::{set_app_enabled, AppAdminItem};
use crate::api::giao_dien::{giao_dien_bieu_tuong, giao_dien_logo, giao_dien_luu};
use crate::components::anh::nen::chon_png;
use crate::components::app_header::Logo;
use crate::components::nav::{card_name_goc, card_order, card_keys, muc_cua};
use crate::components::toast::Toasts;
use crate::components::ui::{err_text, Dialog, DialogActions};
use crate::giao_dien::{dang, dat_moi, dia_chi_bieu_tuong, mau_goc, theo_doi, GiaoDien, MAU_GOC, TEN_DAI};
use crate::home::config::APP_NAME;

const O: &str = "h-10 min-w-0 rounded-lg border border-ui-line-strong bg-ui-surface px-2.5 text-sm text-ui-ink";
const O_MAU: &str = "h-9 w-11 shrink-0 cursor-pointer rounded-lg border border-ui-line-strong bg-ui-surface p-1";
const NUT: &str = "inline-flex h-10 cursor-pointer items-center whitespace-nowrap rounded-[10px] border border-ui-line-strong bg-ui-surface px-3 text-sm font-semibold text-ui-ink disabled:cursor-not-allowed disabled:text-ui-faint";
const NUT_CHINH: &str = "h-10 cursor-pointer whitespace-nowrap rounded-[10px] border-0 bg-ui-accent-2 px-4 text-sm font-semibold text-ui-surface disabled:cursor-not-allowed disabled:bg-ui-chip disabled:text-ui-faint";
const MUI_TEN: &str = "size-9 shrink-0 cursor-pointer rounded-lg border border-ui-line-strong bg-ui-surface text-sm text-ui-ink disabled:cursor-not-allowed disabled:text-ui-faint";
const LOGO_CANH: f64 = 256.0;

/// Đặt hoặc bỏ một giá trị (rỗng = bỏ, về mặc định).
fn dat(m: &mut std::collections::BTreeMap<String, String>, khoa: &str, v: String) {
    if v.trim().is_empty() {
        m.remove(khoa);
    } else {
        m.insert(khoa.to_string(), v);
    }
}

/// Thứ tự đang soạn; chưa đặt thì là thứ tự gốc (không phải thứ tự chung đang lưu).
fn xep(thu_tu: &[String]) -> Vec<&'static str> {
    if thu_tu.is_empty() { card_keys() } else { card_order(thu_tu) }
}

/// Các tên thẻ sẽ đổi khi lưu: (tên đang dùng, tên mới).
fn doi_ten(cu: &GiaoDien, moi: &GiaoDien) -> Vec<(String, String)> {
    let ten = |g: &GiaoDien, k: &'static str| g.ten.get(k).cloned().unwrap_or_else(|| card_name_goc(k).to_string());
    card_keys().into_iter().map(|k| (ten(cu, k), ten(moi, k))).filter(|(a, b)| a != b).collect()
}

#[component]
pub(super) fn GiaoDienChung(
    list: Resource<Result<Vec<AppAdminItem>, ServerFnError>>,
    scope: Resource<ScopeData>,
    actions: Actions,
) -> impl IntoView {
    let toasts = expect_context::<Toasts>();
    let goc = RwSignal::new(GiaoDien { logo: 0, bieu_tuong: 0, the_moi: Vec::new(), cot: Default::default(), ..(*dang()).clone() });
    let nhap = RwSignal::new(goc.get_untracked());
    let ban = RwSignal::new(false);
    let hoi = RwSignal::new(None::<Vec<(String, String)>>);
    let sach = move || nhap.get().sach();
    let doi = Memo::new(move |_| sach().map_or(true, |s| goc.with(|g| *g != s)));
    let xong = move |r: Result<(), ServerFnError>| match r {
        Ok(()) => {
            toasts.push(true, "Đã lưu giao diện.");
            actions.on_changed.run(());
        }
        Err(e) => toasts.push(false, err_text(&e)),
    };
    let luu = move || {
        ban.set(true);
        let gui = nhap.get_untracked();
        leptos::task::spawn_local(async move {
            let r = giao_dien_luu(gui.clone()).await;
            if let (Ok(()), Ok(moi)) = (&r, gui.sach()) {
                let cu = dang();
                dat_moi(GiaoDien { logo: cu.logo, bieu_tuong: cu.bieu_tuong, the_moi: cu.the_moi.clone(), cot: cu.cot.clone(), ..moi.clone() });
                let _ = goc.try_set(moi.clone());
                let _ = nhap.try_set(moi);
                let _ = hoi.try_set(None);
            }
            xong(r);
            let _ = ban.try_set(false);
        });
    };
    let bam_luu = move |_| match untrack(sach) {
        Err(m) => toasts.push(false, m),
        Ok(moi) => {
            let ds = goc.with_untracked(|g| doi_ten(g, &moi));
            if ds.is_empty() {
                luu();
            } else {
                hoi.set(Some(ds));
            }
        }
    };
    // `bt`: biểu tượng trên điện thoại, không thì logo
    let gui_anh = move |bt: bool, anh: String| {
        ban.set(true);
        leptos::task::spawn_local(async move {
            let r = if bt {
                giao_dien_bieu_tuong(anh).await.map(|v| GiaoDien { bieu_tuong: v, ..(*dang()).clone() })
            } else {
                giao_dien_logo(anh).await.map(|v| GiaoDien { logo: v, ..(*dang()).clone() })
            };
            xong(r.map(dat_moi));
            let _ = ban.try_set(false);
        });
    };
    let chon_anh = move |bt: bool, ev: leptos::ev::Event| {
        leptos::task::spawn_local(async move {
            match chon_png(ev, LOGO_CANH, bt).await {
                Ok(Some(a)) => gui_anh(bt, a),
                Ok(None) => {}
                Err(m) => toasts.push(false, m),
            }
        });
    };
    let co_anh = move |bt: bool| {
        theo_doi();
        if bt { dang().bieu_tuong != 0 } else { dang().logo != 0 }
    };
    let thu_tu = Memo::new(move |_| xep(&nhap.with(|g| g.thu_tu.clone())));

    view! {
        <section class="flex flex-wrap items-end gap-x-5 gap-y-3 rounded-xl border border-ui-line bg-ui-surface px-4 py-3">
            <label class="flex min-w-0 flex-1 basis-56 flex-col gap-1 text-xs text-ui-ink-3">
                "Tên app"
                <input
                    class=O
                    maxlength=TEN_DAI
                    data-testid="ten-app"
                    placeholder=APP_NAME
                    prop:value=move || nhap.with(|g| g.ten_app.clone())
                    on:input=move |ev| nhap.update(|g| g.ten_app = event_target_value(&ev))
                />
            </label>
            <label class="flex flex-col gap-1 text-xs text-ui-ink-3">
                "Màu chính"
                <input
                    type="color"
                    class=O_MAU
                    data-testid="mau-chinh"
                    prop:value=move || nhap.with(|g| if g.mau.is_empty() { MAU_GOC.to_string() } else { g.mau.clone() })
                    on:input=move |ev| nhap.update(|g| {
                        let v = event_target_value(&ev);
                        g.mau = if v == MAU_GOC { String::new() } else { v };
                    })
                />
            </label>
            <div class="flex flex-col gap-1 text-xs text-ui-ink-3">
                "Logo"
                <div class="flex items-center gap-2">
                    <Logo class="size-9 shrink-0" />
                    <label class=NUT>
                        "Đổi logo"
                        <input type="file" accept="image/png,image/jpeg,image/webp" class="hidden" data-testid="chon-logo" on:change=move |ev| chon_anh(false, ev) />
                    </label>
                    {move || co_anh(false).then(|| view! {
                        <button type="button" class=NUT disabled=move || ban.get() on:click=move |_| gui_anh(false, String::new())>"Bỏ logo"</button>
                    })}
                </div>
            </div>
            <div class="flex flex-col gap-1 text-xs text-ui-ink-3">
                "Biểu tượng trên điện thoại"
                <div class="flex flex-wrap items-center gap-2">
                    // Bo góc như điện thoại hiện
                    <img
                        src=move || { theo_doi(); dia_chi_bieu_tuong() }
                        alt="Biểu tượng trên điện thoại"
                        class="size-14 shrink-0 rounded-[13px] border border-ui-line object-cover"
                        data-testid="bieu-tuong"
                    />
                    <label class=NUT>
                        "Đổi biểu tượng"
                        <input type="file" accept="image/png,image/jpeg,image/webp" class="hidden" data-testid="chon-bieu-tuong" on:change=move |ev| chon_anh(true, ev) />
                    </label>
                    {move || co_anh(true).then(|| view! {
                        <button type="button" class=NUT disabled=move || ban.get() on:click=move |_| gui_anh(true, String::new())>"Bỏ biểu tượng"</button>
                    })}
                </div>
                <span>"Máy đã lưu app: xóa biểu tượng cũ rồi thêm lại vào màn hình chính."</span>
            </div>
        </section>

        <section class="rounded-xl border border-ui-line bg-ui-surface px-4 py-3" data-testid="cac-the">
            <h2 class="m-0 mb-1 text-base font-bold">"Các thẻ"</h2>
            // `For` theo khóa thẻ: bấm ▲▼ thì dời dòng, khung "Đổi tên" đang mở còn nguyên
            <For each=move || thu_tu.get() key=|k| *k let:k>
                <DongThe khoa=k thu_tu=thu_tu nhap=nhap list=list scope=scope actions=actions />
            </For>
        </section>

        <div class="flex flex-wrap items-center gap-2">
            <button type="button" class=NUT_CHINH data-testid="luu-giao-dien" disabled=move || ban.get() || !doi.get() on:click=bam_luu>"Lưu"</button>
            <button type="button" class=NUT disabled=move || ban.get() || !doi.get() on:click=move |_| nhap.set(goc.get_untracked())>"Hủy thay đổi"</button>
            <button
                type="button"
                class=format!("{NUT} md:ml-auto")
                disabled=move || ban.get() || nhap.with(|g| *g == GiaoDien::default())
                on:click=move |_| nhap.set(GiaoDien::default())
            >
                "Về mặc định"
            </button>
        </div>

        {move || hoi.get().map(|ds| view! {
            <Dialog title="Đổi tên thẻ" on_close=Callback::new(move |_| hoi.set(None))>
                <div class="flex flex-col gap-3 px-4 pb-4 pt-3.5 text-sm">
                    {ds.into_iter().map(|(a, b)| view! { <p class="m-0">{a}" → "<b>{b}</b></p> }).collect_view()}
                    <p class="m-0 text-ui-ink-3">"Tên mới hiện ở menu, Trang chủ, tiêu đề trang, Cài đặt dữ liệu, Nhật ký. Tên tab Google Sheet và thư mục Drive giữ nguyên."</p>
                    <DialogActions>
                        <button type="button" class=NUT on:click=move |_| hoi.set(None)>"Hủy"</button>
                        <button type="button" data-main="" class=NUT_CHINH disabled=move || ban.get() on:click=move |_| luu()>"Đổi tên"</button>
                    </DialogActions>
                </div>
            </Dialog>
        })}
    }
}

/// Một thẻ. Dòng "Tên mục" mở ra các ô đổi tên từng mục.
#[component]
fn DongThe(
    khoa: &'static str,
    thu_tu: Memo<Vec<&'static str>>,
    nhap: RwSignal<GiaoDien>,
    list: Resource<Result<Vec<AppAdminItem>, ServerFnError>>,
    scope: Resource<ScopeData>,
    actions: Actions,
) -> impl IntoView {
    let mo = RwSignal::new(false);
    let i = Memo::new(move |_| thu_tu.with(|t| t.iter().position(|k| *k == khoa).unwrap_or(0)));
    let ban = RwSignal::new(false);
    let goc = card_name_goc(khoa);
    let muc = muc_cua(khoa);
    let ten_muc = move || {
        let ten = nhap.with(|g| muc.iter().take(2).map(|m| g.ten.get(m.href).cloned().unwrap_or_else(|| m.ten_chua_doi().to_string())).collect::<Vec<_>>().join(" · "));
        if muc.len() > 2 { format!("{ten} · +{}", muc.len() - 2) } else { ten }
    };
    let chuyen = move |len: bool| {
        nhap.update(|g| {
            let mut ds: Vec<String> = xep(&g.thu_tu).into_iter().map(String::from).collect();
            let i = ds.iter().position(|k| k == khoa).unwrap_or(0);
            let toi = if len { i.saturating_sub(1) } else { (i + 1).min(ds.len() - 1) };
            ds.swap(i, toi);
            // Đúng thứ tự gốc thì không lưu gì
            g.thu_tu = if ds == card_keys() { Vec::new() } else { ds };
        });
    };
    view! {
        <div class="border-t border-ui-line-soft py-2.5 first-of-type:border-t-0" data-testid=format!("the-{khoa}")>
            <div class="flex flex-wrap items-center gap-x-3 gap-y-2">
                <div class="flex shrink-0 gap-1">
                    <button type="button" class=MUI_TEN aria-label=format!("Đưa {goc} lên") disabled=move || i.get() == 0 on:click=move |_| chuyen(true)>"▲"</button>
                    <button type="button" class=MUI_TEN aria-label=format!("Đưa {goc} xuống") disabled=move || i.get() + 1 == thu_tu.with(Vec::len) on:click=move |_| chuyen(false)>"▼"</button>
                </div>
                <input
                    class=format!("{O} flex-1 basis-40 font-semibold md:max-w-72")
                    aria-label=format!("Tên thẻ {goc}")
                    maxlength=TEN_DAI
                    placeholder=goc
                    prop:value=move || nhap.with(|g| g.ten.get(khoa).cloned().unwrap_or_else(|| goc.to_string()))
                    on:change=move |ev| nhap.update(|g| dat(&mut g.ten, khoa, event_target_value(&ev)))
                />
                <input
                    type="color"
                    class=O_MAU
                    aria-label=format!("Màu thẻ {goc}")
                    prop:value=move || nhap.with(|g| g.mau_the.get(khoa).cloned().unwrap_or_else(|| mau_goc(khoa).to_string()))
                    on:input=move |ev| nhap.update(|g| {
                        let v = event_target_value(&ev);
                        dat(&mut g.mau_the, khoa, if v == mau_goc(khoa) { String::new() } else { v });
                    })
                />
                <div class="flex min-w-0 flex-1 basis-64 items-center gap-2 text-[0.8125rem] text-ui-ink-3">
                    <span class="min-w-0 truncate">{ten_muc}</span>
                    <button type="button" class="min-h-9 shrink-0 cursor-pointer whitespace-nowrap rounded-lg border border-ui-line-strong bg-ui-surface px-2.5 text-xs text-ui-ink" aria-expanded=move || mo.get().to_string() on:click=move |_| mo.update(|m| *m = !*m)>
                        {move || if mo.get() { "Ẩn ▴" } else { "Đổi tên ▾" }}
                    </button>
                </div>
                <Transition fallback=|| view! { <span class="h-6 w-32"></span> }>
                    {move || {
                        let a = list.get().and_then(|r| r.ok()).and_then(|l| l.into_iter().find(|a| a.key == khoa))?;
                        let s = scope.get()?;
                        let bo_phan: Vec<_> = a.features.iter().filter(|f| f.min_role != "ADMIN").map(|f| f.departments.clone()).collect();
                        let dung = match dept_summary(&bo_phan, &s.departments) {
                            t if t == "Tất cả" => "Mọi bộ phận".to_string(),
                            t => t,
                        };
                        let bat = a.enabled;
                        let bam = Callback::new(move |_| actions.run(ban, async move { set_app_enabled(khoa.to_string(), !bat).await }));
                        Some(view! {
                            <span class="w-28 truncate text-[0.8125rem] text-ui-ink-3">{dung}</span>
                            <Switch on=bat busy=ban on_click=bam label=format!("Bật/tắt {goc}") />
                        })
                    }}
                </Transition>
            </div>
            {move || mo.get().then(|| view! {
                <div class="mt-2.5 grid gap-2 sm:grid-cols-2 lg:grid-cols-3">
                    {muc.iter().map(|m| view! {
                        <label class="flex min-w-0 flex-col gap-1 text-xs text-ui-ink-3">
                            {m.ten_chua_doi()}
                            <input
                                class=O
                                maxlength=TEN_DAI
                                placeholder=m.ten_chua_doi()
                                prop:value=move || nhap.with(|g| g.ten.get(m.href).cloned().unwrap_or_default())
                                on:change=move |ev| nhap.update(|g| dat(&mut g.ten, m.href, event_target_value(&ev)))
                            />
                        </label>
                    }).collect_view()}
                </div>
            })}
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chi_hoi_khi_doi_ten_the() {
        let cu = GiaoDien::default();
        let mut moi = GiaoDien { mau: "#112233".into(), ..Default::default() };
        dat(&mut moi.ten, "/equipment", "Máy móc".into());
        assert!(doi_ten(&cu, &moi).is_empty());
        dat(&mut moi.ten, "hoso", "Tài liệu".into());
        assert_eq!(doi_ten(&cu, &moi), [("Hồ sơ".to_string(), "Tài liệu".to_string())]);
        dat(&mut moi.ten, "hoso", " ".into());
        assert!(doi_ten(&cu, &moi).is_empty());
    }
}
