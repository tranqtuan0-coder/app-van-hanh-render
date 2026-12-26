//! Bước 2: lấy ảnh từ máy, thư mục Google Drive hoặc một file Excel khác. Ảnh nào cũng nén ở trình duyệt rồi mới gửi lên.

use super::noi_chen::{gui_tep, ChiaSe};
use super::*;
use crate::components::anh::nen::{tham_so, AnhGoc};
use crate::components::gui_tep::pick;

#[derive(Clone, Copy, PartialEq)]
enum Nguon {
    May,
    Drive,
    Excel,
}

/// Ảnh chờ lấy: có sẵn trong trình duyệt, hoặc phải tải từ máy chủ.
enum Cho {
    Co(AnhGoc),
    Tai { url: String, ten: String, chup: String },
}

#[component]
pub(super) fn LayAnh(ctx: Ctx) -> impl IntoView {
    let (nguon, loi, link) = (RwSignal::new(Nguon::May), RwSignal::new(String::new()), RwSignal::new(String::new()));
    // (đã xong, tổng) khi đang lấy
    let tien = RwSignal::new(None::<(usize, usize)>);
    let ban = Memo::new(move |_| tien.with(Option::is_some));
    let kho = RwSignal::new(None::<TepMo>);

    let lay = move |ds: Vec<Cho>| {
        loi.set(String::new());
        let cho = ANH_TOI_DA.saturating_sub(ctx.anh.with_untracked(Vec::len));
        if ds.is_empty() {
            return;
        }
        if ds.len() > cho {
            loi.set(format!("Mỗi lần chèn tối đa {ANH_TOI_DA} ảnh, chỉ thêm được {cho} ảnh nữa."));
            return;
        }
        let tong = ds.len();
        tien.set(Some((0, tong)));
        leptos::task::spawn_local(async move {
            let mut hong: Vec<String> = Vec::new();
            for (i, c) in ds.into_iter().enumerate() {
                let (ten, chup) = match &c {
                    Cho::Co(a) => (a.ten.clone(), String::new()),
                    Cho::Tai { ten, chup, .. } => (ten.clone(), chup.clone()),
                };
                let mot = async {
                    let a = match c {
                        Cho::Co(a) => a,
                        Cho::Tai { url, ten, .. } => nen::tai_ve(&url, ten).await?,
                    };
                    let (p, gio) = nen::nen_mot(&a, CANH_ANH).await?;
                    let id = nen::gui(ANH, &p).await?;
                    Ok::<_, String>(AnhChon { id, ten: p.name.clone(), exif: gio.as_deref().and_then(tu_exif).or_else(|| tu_exif(&chup)), xem: p.preview.clone() })
                };
                match mot.await {
                    Ok(a) => ctx.anh.update(|v| v.push(a)),
                    Err(e) => hong.push(format!("{ten}: {e}")),
                }
                // Đã rời trang thì thôi
                if tien.try_set(Some((i + 1, tong))).is_some() {
                    return;
                }
            }
            tien.set(None);
            if !hong.is_empty() {
                let con = hong.len().saturating_sub(5);
                loi.set(format!("{} ảnh không lấy được. {}{}", hong.len(), hong.into_iter().take(5).collect::<Vec<_>>().join(" "), if con > 0 { format!(" Và {con} ảnh khác.") } else { String::new() }));
            }
        });
    };
    let mo_thu_muc = Action::new(move |l: &String| {
        let l = l.clone();
        loi.set(String::new());
        async move {
            match tool_ca_thu_muc(l).await {
                Ok(Ok((ds, _))) if ds.is_empty() => loi.set("Thư mục này không có ảnh.".into()),
                Ok(Ok((ds, con))) => {
                    lay(ds.into_iter().map(|a| Cho::Tai { url: format!("{ANH}?drive={}", tham_so(&a.id)), ten: a.ten, chup: a.chup }).collect());
                    if con {
                        ctx.toasts.push(false, format!("Thư mục có hơn {ANH_TOI_DA} ảnh, chỉ lấy {ANH_TOI_DA} ảnh đầu theo tên."));
                    }
                }
                Ok(Err(e)) => loi.set(e),
                Err(e) => loi.set(err_text(&e)),
            }
        }
    });
    let the = move |n: Nguon, ten: &'static str, mo_ta: &'static str| the_chon(ten, mo_ta, move || nguon.get() == n, move || { nguon.set(n); loi.set(String::new()); });
    view! {
        <section class=KHUNG data-testid="lay-anh">
            <h2 class=H2>"2. Lấy ảnh ở đâu"</h2>
            <div class="grid grid-cols-3 gap-3">
                {the(Nguon::May, "Từ máy, điện thoại", "Chọn nhiều ảnh một lần")}
                {the(Nguon::Drive, "Thư mục Google Drive", "Dán link thư mục ảnh")}
                {the(Nguon::Excel, "Trong một file Excel khác", "Lấy ảnh đang có trong file đó")}
            </div>
            {move || match nguon.get() {
                Nguon::May => view! {
                    <div class="flex items-center gap-3">
                        <label class=move || format!("{NUT_CHINH} inline-flex cursor-pointer items-center focus-within:outline-2 focus-within:outline-offset-2 {}", if ban.get() { "pointer-events-none opacity-60" } else { "" })>
                            "+ Chọn ảnh"
                            <input type="file" accept="image/*" multiple class="sr-only" aria-label="Chọn ảnh" disabled=move || ban.get() on:change=move |ev| lay(nen::cac_tep(ev).into_iter().map(Cho::Co).collect()) />
                        </label>
                    </div>
                }.into_any(),
                Nguon::Drive => view! {
                    <ChiaSe quyen="Người xem" />
                    <form class="flex flex-wrap items-center gap-2" on:submit=move |ev| { ev.prevent_default(); mo_thu_muc.dispatch(link.get_untracked()); }>
                        <input type="text" class=format!("{O_NHAP} min-w-96 flex-1") aria-label="Link thư mục ảnh" placeholder="Dán link thư mục Google Drive" prop:value=move || link.get() on:input=move |ev| link.set(event_target_value(&ev)) />
                        <button type="submit" class=format!("{NUT_PHU} h-9!") disabled=move || ban.get() || mo_thu_muc.pending().get() || link.with(|l| l.trim().is_empty())>{move || if mo_thu_muc.pending().get() { "Đang mở…" } else { "Lấy ảnh" }}</button>
                    </form>
                }.into_any(),
                Nguon::Excel => view! {
                    <input type="file" aria-label="Chọn file Excel có ảnh" accept=DUOI class="text-[0.8125rem]" disabled=move || ban.get()
                        on:change=move |ev| if let Some((f, t, _)) = pick(ev) {
                            loi.set(String::new());
                            kho.set(None);
                            leptos::task::spawn_local(async move { match gui_tep(f, t).await { Ok(t) => kho.set(Some(t)), Err(e) => loi.set(e) } });
                        } />
                    {move || kho.get().map(|t| view! { <TuExcel t=t ban=ban lay=Callback::new(move |v: Vec<(String, String)>| lay(v.into_iter().map(|(url, ten)| Cho::Tai { url, ten, chup: String::new() }).collect())) /> })}
                }.into_any(),
            }}
            {move || tien.get().map(|(x, t)| view! { <p class="m-0 text-[0.8125rem] text-ui-muted" role="status">{format!("Đang lấy ảnh {x}/{t}…")}</p> })}
            {loi_view(loi)}
            <Show when=move || ctx.anh.with(|a| !a.is_empty())>
                <div class="flex items-center gap-3">
                    <span class="text-[0.8125rem] font-semibold" data-testid="so-anh">{move || format!("Đã chọn {} ảnh", ctx.anh.with(Vec::len))}</span>
                    <button type="button" class=NUT_PHU disabled=move || ban.get() on:click=move |_| { ctx.anh.set(vec![]); ctx.tay.update(|t| t.clear()); }>"Bỏ hết"</button>
                </div>
                <ul class="m-0 flex max-h-72 list-none flex-wrap gap-2 overflow-y-auto p-0" data-testid="anh-da-chon">
                    <For each=move || ctx.anh.get() key=|a| a.id.clone() children=move |a| {
                        let id = a.id.clone();
                        view! {
                            <li class="relative w-28">
                                <img src=a.xem.clone() alt=a.ten.clone() class="h-20 w-28 rounded-lg border border-ui-line bg-ui-chip-soft object-contain" />
                                <button type="button" aria-label=format!("Bỏ ảnh {}", a.ten) class="absolute right-1 top-1 inline-flex size-6 items-center justify-center rounded-full border border-ui-line-strong bg-ui-surface text-xs"
                                    on:click=move |_| ctx.anh.update(|v| v.retain(|x| x.id != id))>"✕"</button>
                                <div class="truncate text-xs text-ui-muted" title=a.ten.clone()>{a.ten.clone()}</div>
                            </li>
                        }
                    } />
                </ul>
            </Show>
        </section>
    }
}

/// Chọn trang, cột ảnh và cột dùng đặt tên ảnh trong file Excel nguồn.
#[component]
fn TuExcel(t: TepMo, #[prop(into)] ban: Signal<bool>, lay: Callback<Vec<(String, String)>>) -> impl IntoView {
    let trang = RwSignal::new(t.trang.first().cloned().unwrap_or_default());
    let (cot_anh, cot_ten) = (RwSignal::new(None::<usize>), RwSignal::new(None::<usize>));
    let id = StoredValue::new(t.id.clone());
    let bang = LocalResource::new(move || {
        let f = tool_ca_bang(id.get_value(), trang.get());
        async move { f.await.map_err(|e| err_text(&e)).and_then(|x| x) }
    });
    let ten_excel = StoredValue::new(t.ten.clone());
    view! {
        <div class="flex flex-col gap-2" data-testid="anh-tu-excel">
            <label class="flex items-center gap-2 text-sm font-semibold">"Trang"
                <select class=CHON aria-label="Trang có ảnh" on:change=move |ev| { cot_anh.set(None); cot_ten.set(None); trang.set(event_target_value(&ev)); }>
                    {t.trang.iter().map(|x| view! { <option value=x.clone()>{x.clone()}</option> }).collect_view()}
                </select>
            </label>
            {move || match bang.get() {
                None => view! { <p class="m-0 text-[0.8125rem] text-ui-muted">"Đang đọc file…"</p> }.into_any(),
                Some(Err(e)) => view! { <ErrorNotice title="Không đọc được trang này." message=e /> }.into_any(),
                Some(Ok(b)) if b.anh.is_empty() => view! { <p class="m-0 text-[0.8125rem] text-ui-warn-ink">"Trang này không có ảnh."</p> }.into_any(),
                Some(Ok(b)) => {
                    let ten = ten_cot(&b, b.tieu_de);
                    let cac: std::collections::BTreeSet<usize> = b.anh.iter().map(|a| a.cot as usize).collect();
                    let nhan = |i: usize| ten.get(i).cloned().unwrap_or_else(|| chu_cot(i));
                    let doan = doan_cot(&b, b.tieu_de, &["id", "mã", "code", "tên", "hạng mục", "name"]);
                    cot_ten.set(doan);
                    let chon_anh = cac.iter().map(|i| view! { <option value=i.to_string()>{nhan(*i)}</option> }).collect_view();
                    let chon_ten = ten.iter().enumerate().map(|(i, t)| view! { <option value=i.to_string() selected=doan == Some(i)>{t.clone()}</option> }).collect_view();
                    let b = StoredValue::new(b);
                    let ds = move || b.with_value(|b| {
                        b.anh.iter().filter(|a| cot_anh.get().is_none_or(|c| c == a.cot as usize)).map(|a| {
                            let o = format!("{}{}", chu_cot(a.cot as usize), a.dong + 1);
                            // Ảnh lấy tên theo ô cùng dòng: "TB-001"; không có thì theo file và địa chỉ ô
                            let ten = cot_ten.get().and_then(|c| b.dong.get(a.dong as usize)?.get(c).cloned()).filter(|s| !s.trim().is_empty()).unwrap_or_else(|| ten_excel.with_value(|t| format!("{t} {o}")));
                            (format!("{ANH}?tep={}&phan={}", id.get_value(), tham_so(&a.phan)), ten)
                        }).collect::<Vec<_>>()
                    });
                    view! {
                        <div class="flex flex-wrap items-center gap-x-4 gap-y-2 text-sm font-semibold">
                            <label class="flex items-center gap-2">"Lấy ảnh ở cột"
                                <select class=CHON aria-label="Lấy ảnh ở cột" on:change=move |ev| cot_anh.set(event_target_value(&ev).parse().ok())><option value="">"Mọi cột"</option>{chon_anh}</select>
                            </label>
                            <label class="flex items-center gap-2">"Đặt tên ảnh theo cột"
                                <select class=CHON aria-label="Đặt tên ảnh theo cột" on:change=move |ev| cot_ten.set(event_target_value(&ev).parse().ok())><option value="">"Không"</option>{chon_ten}</select>
                            </label>
                            <button type="button" class=format!("{NUT_PHU} h-9!") data-testid="nut-lay-excel" disabled=move || ban.get() on:click=move |_| lay.run(untrack(ds))>{move || format!("Lấy {} ảnh", ds().len())}</button>
                        </div>
                    }.into_any()
                }
            }}
        </div>
    }
}
