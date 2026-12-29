//! Bước 2: lấy ảnh từ máy, thư mục Google Drive, link ảnh có trong bảng, hoặc một file bảng khác. Ảnh nào cũng nén ở trình duyệt rồi mới gửi lên.

use super::noi_chen::{gui_tep, ChiaSe};
use super::*;
use crate::components::anh::nen::{tham_so, AnhGoc};
use crate::components::gui_tep::pick;

#[derive(Clone, Copy, PartialEq)]
enum Nguon {
    May,
    Drive,
    Link,
    Excel,
}

/// Số ảnh lấy cùng lúc.
const CUNG_LUC: usize = 3;

/// Ảnh chờ lấy: có sẵn trong trình duyệt, hoặc phải tải từ máy chủ.
#[derive(Clone)]
enum Cho {
    Co(AnhGoc),
    Tai(Tai),
}

#[derive(Clone, Default)]
struct Tai {
    url: String,
    ten: String,
    chup: String,
    /// Ô chứa ảnh, để báo khi không lấy được
    o: String,
    dong: Option<DongCua>,
    /// Đã biết là không lấy được
    loi: String,
    /// Link, đường dẫn ghi trong ô: để tìm trong thư mục Drive
    goc: String,
}

async fn lay_mot(c: Cho, canh: f64, stt: usize) -> Result<AnhChon, String> {
    let (ten, t) = match &c {
        Cho::Co(a) => (a.ten.clone(), Tai::default()),
        Cho::Tai(t) => (if t.o.is_empty() { t.ten.clone() } else { format!("Ô {} ({})", t.o, t.ten) }, t.clone()),
    };
    let lam = async {
        let a = match c {
            Cho::Co(a) => a,
            Cho::Tai(t) if !t.loi.is_empty() => return Err(t.loi),
            Cho::Tai(t) => nen::tai_ve(&t.url, t.ten).await?,
        };
        let (p, gio) = nen::nen_mot(&a, canh).await?;
        let id = nen::gui(ANH, &p).await?;
        Ok::<_, String>(AnhChon { id, ten: p.name.clone(), exif: gio.as_deref().and_then(tu_exif).or_else(|| tu_exif(&t.chup)), dai: p.dai(), stt, dong: t.dong, xem: p.giu_xem() })
    };
    lam.await.map_err(|e| format!("{ten}: {e}"))
}

#[component]
pub(super) fn LayAnh(ctx: Chung) -> impl IntoView {
    let (nguon, loi, link) = (RwSignal::new(Nguon::May), RwSignal::new(String::new()), RwSignal::new(String::new()));
    // (đã xong, tổng) khi đang lấy
    let tien = RwSignal::new(None::<(usize, usize)>);
    let ban = Memo::new(move |_| tien.with(Option::is_some));
    let dung = RwSignal::new(false);
    let kho = RwSignal::new(None::<TepMo>);
    let hong = RwSignal::new(Vec::<String>::new());
    let mo_hong = RwSignal::new(false);
    // Ảnh vượt số của một lượt, chờ lấy tiếp
    let con = RwSignal::<Vec<Cho>, crate::components::anh::KhoTep>::new_with_storage(Vec::new());
    let stt = StoredValue::new(0usize);
    // Bấm lấy ảnh ở sheet khác trong lúc đang lấy: làm sau
    let sau = RwSignal::<Vec<Cho>, crate::components::anh::KhoTep>::new_with_storage(Vec::new());
    // Bấm một lần, mọi sheet cùng lấy
    let lay_het = RwSignal::new(0u32);
    let dat_con = move |v: Vec<Cho>| {
        ctx.con.set(v.len());
        con.set(v);
    };

    let lay = move |ds: Vec<Cho>| {
        loi.set(String::new());
        if ds.is_empty() {
            return;
        }
        if ban.get_untracked() {
            sau.update(|v| v.extend(ds));
            return;
        }
        hong.set(vec![]);
        let co = ctx.anh.with_untracked(Vec::len);
        let cho = ANH_TOI_DA.saturating_sub(co);
        let mut ds = ds;
        dat_con(ds.split_off(cho.min(ds.len())));
        if ds.is_empty() {
            return;
        }
        let tong = ds.len();
        let canh = canh_anh(co + tong);
        let dau = stt.get_value();
        stt.set_value(dau + tong);
        dung.set(false);
        tien.set(Some((0, tong)));
        let hang = std::rc::Rc::new(std::cell::RefCell::new(ds.into_iter().enumerate().collect::<std::collections::VecDeque<_>>()));
        for _ in 0..CUNG_LUC {
            let hang = hang.clone();
            leptos::task::spawn_local(async move {
                loop {
                    let Some((i, c)) = hang.borrow_mut().pop_front() else { return };
                    let kq = lay_mot(c, canh, dau + i).await;
                    // Đã rời trang thì thôi
                    let Some((x, t)) = tien.try_get_untracked().flatten() else { return };
                    match kq {
                        Ok(a) => ctx.anh.update(|v| {
                            let vt = v.partition_point(|b| b.stt < a.stt);
                            v.insert(vt, a);
                        }),
                        Err(e) => hong.update(|h| h.push(e)),
                    }
                    let mut bo = 0;
                    if dung.get_untracked() {
                        let mut h = hang.borrow_mut();
                        bo = h.len();
                        // Chưa lấy thì để lại cho nút Lấy tiếp
                        let mut lai: Vec<Cho> = h.drain(..).map(|x| x.1).collect();
                        lai.extend(sau.try_update(std::mem::take).unwrap_or_default());
                        lai.extend(con.get_untracked());
                        dat_con(lai);
                    }
                    tien.set(Some((x + 1, t - bo)).filter(|(x, t)| x < t));
                }
            });
        }
    };
    let lay_tiep = move || lay(con.get_untracked());
    Effect::new(move |_| {
        if !ban.get() {
            let ds = sau.try_update(std::mem::take).unwrap_or_default();
            if !ds.is_empty() {
                // Giữ danh sách ảnh hỏng, ảnh chờ của lượt trước
                let (h, c) = (hong.get_untracked(), con.get_untracked());
                lay(c.into_iter().chain(ds).collect());
                hong.update(|v| v.splice(0..0, h).for_each(drop));
            }
        }
    });
    let mo_thu_muc = Action::new(move |l: &String| {
        let l = l.clone();
        loi.set(String::new());
        async move {
            match tool_ca_thu_muc(l).await {
                Ok(Ok((ds, _))) if ds.is_empty() => loi.set("Thư mục này không có ảnh.".into()),
                Ok(Ok((ds, con))) => {
                    let n = ds.len();
                    lay(ds.into_iter().map(|a| Cho::Tai(Tai { url: if a.link.is_empty() { format!("{ANH}?drive={}", tham_so(&a.id)) } else { format!("{ANH}?link={}", tham_so(&a.link)) }, ten: a.ten, chup: a.chup, ..Default::default() })).collect());
                    if con {
                        ctx.toasts.push(false, format!("Thư mục có hơn {n} ảnh, chỉ lấy {n} ảnh đầu theo tên."));
                    }
                }
                Ok(Err(e)) => loi.set(e),
                Err(e) => loi.set(err_text(&e)),
            }
        }
    });
    let link_khac = RwSignal::new(String::new());
    let mo_khac = Action::new(move |l: &String| {
        let l = l.clone();
        loi.set(String::new());
        kho.set(None);
        async move {
            match tool_ca_mo(l, false).await {
                Ok(Ok(t)) => kho.set(Some(t)),
                Ok(Err(e)) => loi.set(e),
                Err(e) => loi.set(err_text(&e)),
            }
        }
    });
    let the = move |n: Nguon, ten: &'static str, mo_ta: &'static str| the_chon(ten, mo_ta, move || nguon.get() == n, move || { nguon.set(n); loi.set(String::new()); });
    view! {
        <section class=KHUNG data-testid="lay-anh">
            <h2 class=H2>"2. Lấy ảnh ở đâu"</h2>
            <div class="grid grid-cols-4 gap-3">
                {the(Nguon::May, "Từ máy, điện thoại", "Chọn nhiều ảnh một lần")}
                {the(Nguon::Drive, "Link thư mục, link ảnh", "Dán link thư mục Google Drive, hoặc link từng ảnh trên Drive, trên web")}
                {the(Nguon::Link, "Link ảnh có trong bảng", "Có cột ghi link ảnh hoặc tên file ảnh. Cùng file, cùng sheet ở bước 1 thì ảnh vào đúng dòng có link")}
                {the(Nguon::Excel, "Trong một file bảng khác", "Lấy ảnh hoặc link ảnh trong file Excel, Google Sheet khác")}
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
                        <textarea rows="3" class="min-w-96 flex-1 rounded-lg border border-ui-line-strong bg-ui-surface px-3 py-2 text-sm text-ui-ink" aria-label="Link thư mục, link ảnh" placeholder="Dán link thư mục Google Drive hoặc link ảnh. Nhiều link thì mỗi link một dòng" prop:value=move || link.get() on:input=move |ev| link.set(event_target_value(&ev))></textarea>
                        <button type="submit" class=format!("{NUT_PHU} h-9!") disabled=move || ban.get() || mo_thu_muc.pending().get() || link.with(|l| l.trim().is_empty())>{move || if mo_thu_muc.pending().get() { "Đang mở…" } else { "Lấy ảnh" }}</button>
                    </form>
                }.into_any(),
                // Hai mục cùng một khung: ô dán link file, chọn sheet, thư mục ảnh. Bỏ trống link thì là file ở bước 1
                n => view! {
                    <ChiaSe quyen="Người xem" />
                    {(n == Nguon::Link).then(|| view! { <span class="text-sm font-semibold">"File có cột link ảnh"</span> })}
                    <form class="flex flex-wrap items-center gap-2" on:submit=move |ev| { ev.prevent_default(); mo_khac.dispatch(link_khac.get_untracked()); }>
                        <input type="text" class=format!("{O_NHAP} min-w-96 flex-1") aria-label="Link file có ảnh" placeholder=if n == Nguon::Link { "Bỏ trống: dùng file ở bước 1. File khác: dán link vào đây" } else { "Dán link file Excel, Google Sheet trên Drive" } prop:value=move || link_khac.get() on:input=move |ev| link_khac.set(event_target_value(&ev)) />
                        <button type="submit" class=format!("{NUT_PHU} h-9!") disabled=move || ban.get() || mo_khac.pending().get() || link_khac.with(|l| l.trim().is_empty())>{move || if mo_khac.pending().get() { "Đang mở…" } else { "Mở file" }}</button>
                        <span class="text-[0.8125rem] text-ui-muted">"hoặc"</span>
                        <input type="file" aria-label="Chọn file Excel có ảnh" accept=DUOI class="text-[0.8125rem]" disabled=move || ban.get()
                            on:change=move |ev| if let Some((f, t, _)) = pick(ev) {
                                loi.set(String::new());
                                kho.set(None);
                                leptos::task::spawn_local(async move { match gui_tep(f, t).await { Ok(t) => kho.set(Some(t)), Err(e) => loi.set(e) } });
                            } />
                    </form>
                    {move || {
                        let lay = Callback::new(move |v: Vec<Tai>| lay(v.into_iter().map(Cho::Tai).collect()));
                        match kho.get() {
                            Some(t) => view! {
                                <div class="flex items-center gap-2">
                                    <span class=format!("{NHAN} {XANH}") data-testid="file-anh">{format!("✓ {}", t.ten)}</span>
                                    {(n == Nguon::Link).then(|| view! { <button type="button" class=NUT_PHU disabled=move || ban.get() on:click=move |_| { kho.set(None); link_khac.set(String::new()); }>"Dùng file ở bước 1"</button> })}
                                </div>
                                <TuBang ctx=ctx t=t dich=None chi_link=n == Nguon::Link ban=ban lay lay_het />
                            }.into_any(),
                            None if n == Nguon::Link => view! {
                                <Show when=move || ctx.cac.with(|v| v.len() > 1)>
                                    <div><button type="button" class=format!("{NUT_PHU} h-9!") data-testid="lay-het" disabled=move || ban.get() on:click=move |_| lay_het.update(|x| *x += 1)>{move || format!("Lấy ảnh cho cả {} sheet", ctx.cac.with(Vec::len))}</button></div>
                                </Show>
                                <For each=move || ctx.cac.get() key=|c| (c.tep.with_untracked(|t| t.id.clone()), c.trang.get_value()) children=move |c| view! {
                                    <div class="flex flex-col gap-2 rounded-xl border border-ui-line px-3 py-2.5">
                                        <div><span class=format!("{NHAN} {XANH}") data-testid="file-anh">{move || format!("✓ Ở bước 1: {}", c.ten_du())}</span></div>
                                        <TuBang ctx=ctx t=c.tep.get_untracked() dich=Some(c) chi_link=true ban=ban lay lay_het />
                                    </div>
                                } />
                            }.into_any(),
                            None => ().into_any(),
                        }
                    }}
                }.into_any(),
            }}
            {move || tien.get().map(|(x, t)| view! {
                <div class="flex items-center gap-3">
                    <p class="m-0 text-[0.8125rem] text-ui-muted" role="status">{format!("Đang lấy ảnh {x}/{t}…")}</p>
                    <button type="button" class=NUT_PHU disabled=move || dung.get() on:click=move |_| dung.set(true)>"Dừng"</button>
                </div>
            })}
            <Show when=move || hong.with(|h| !h.is_empty())>
                <div class="flex flex-col gap-2 rounded-lg bg-ui-warn-bg px-3 py-2 text-[0.8125rem] text-ui-warn-ink" role="alert" data-testid="anh-hong">
                    <div class="flex items-center justify-between gap-3"><b>{move || format!("{} ảnh không lấy được", hong.with(Vec::len))}</b><NutAnHien mo=mo_hong /></div>
                    <Show when=move || mo_hong.get()>
                        <ul class="m-0 max-h-60 list-none overflow-y-auto p-0">{move || hong.get().into_iter().map(|h| view! { <li class="break-words py-0.5">{h}</li> }).collect_view()}</ul>
                    </Show>
                </div>
            </Show>
            <Show when=move || !ban.get() && ctx.con.get().gt(&0)>
                <div class="flex flex-wrap items-center gap-3 text-[0.8125rem]" data-testid="con-anh">
                    <b>{move || format!("Còn {} ảnh chưa lấy", ctx.con.get())}</b>
                    {move || if ctx.anh.with(Vec::len) < ANH_TOI_DA {
                        view! { <button type="button" class=NUT_PHU data-testid="nut-lay-tiep" on:click=move |_| lay_tiep()>"Lấy tiếp"</button> }.into_any()
                    } else {
                        view! { <span class="text-ui-muted">{format!("Mỗi lượt ghi {ANH_TOI_DA} ảnh. Chèn xong lượt này rồi quay lại đây bấm Lấy tiếp.")}</span> }.into_any()
                    }}
                </div>
            </Show>
            {loi_view(loi)}
            <Show when=move || ctx.anh.with(|a| !a.is_empty())>
                <div class="flex items-center gap-3">
                    <span class="text-[0.8125rem] font-semibold" data-testid="so-anh">{move || format!("Đã chọn {} ảnh", ctx.anh.with(Vec::len))}</span>
                    <button type="button" class=NUT_PHU disabled=move || ban.get() on:click=move |_| { ctx.anh.set(vec![]); dat_con(vec![]); ctx.tay.update(|t| t.clear()); }>"Bỏ hết"</button>
                </div>
                <ul class="m-0 flex max-h-72 list-none flex-wrap gap-2 overflow-y-auto p-0" data-testid="anh-da-chon">
                    <For each=move || ctx.anh.get() key=|a| a.id.clone() children=move |a| {
                        let id = a.id.clone();
                        view! {
                            <li class="relative w-28">
                                <img src=a.xem.clone() alt=a.ten.clone() loading="lazy" class="h-20 w-28 rounded-lg border border-ui-line bg-ui-chip-soft object-contain" />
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

/// Chọn sheet, cột có ảnh hoặc link ảnh, cột dùng đặt tên ảnh. `dich`: sheet đang chèn của chính file này; để đúng sheet đó thì ảnh vào đúng dòng có link.
/// `chi_link`: chỉ lấy link, không lấy ảnh có sẵn trong ô.
#[component]
fn TuBang(ctx: Chung, t: TepMo, dich: Option<Ctx>, chi_link: bool, #[prop(into)] ban: Signal<bool>, lay: Callback<Vec<Tai>>, lay_het: RwSignal<u32>) -> impl IntoView {
    let cung = dich.is_some();
    // Cùng file: theo sheet ở bước 1, đổi riêng được
    let trang = RwSignal::new(dich.map_or_else(|| sheet_dau(&t.trang), |c| c.trang.get_value()));
    let cung_sheet = move || dich.is_some_and(|c| c.trang.with_value(|t| trang.with(|x| x == t)));
    // Cột nguồn: (là link, cột); `None` = ảnh ở mọi cột
    let (cot, cot_ten) = (RwSignal::new(None::<(bool, usize)>), RwSignal::new(None::<usize>));
    // Lựa chọn của người dùng ở một trang, giữ lại khi bảng được đọc lại
    let (chon_cot, chon_ten_cot) = (StoredValue::new(None::<(String, Option<(bool, usize)>)>), StoredValue::new(None::<(String, Option<usize>)>));
    let id = StoredValue::new(t.id.clone());
    let bang = LocalResource::new(move || {
        // Đọc lại sau mỗi lần ghi
        ctx.moi.track();
        let co = trang.with(|t| !t.is_empty());
        let (b, l) = (tool_ca_bang(id.get_value(), trang.get()), tool_ca_link(id.get_value(), trang.get()));
        async move {
            if !co {
                return Ok(None);
            }
            let b = b.await.map_err(|e| err_text(&e)).and_then(|x| x)?;
            let l = l.await.map_err(|e| err_text(&e)).and_then(|x| x)?;
            Ok::<_, String>(Some((b, l)))
        }
    });
    let ten_tep = StoredValue::new(t.ten.clone());
    // Thư mục Drive chứa các file ảnh ghi tên trong bảng
    let (thu_muc, loi_tm) = (RwSignal::new(String::new()), RwSignal::new(String::new()));
    // Cột chỉ ghi tên file ảnh, cột link AppSheet
    let cot_file = RwSignal::new((std::collections::BTreeSet::<usize>::new(), std::collections::BTreeSet::<usize>::new()));
    let can_tm = Memo::new(move |_| cot.get().is_some_and(|(l, c)| l && cot_file.with(|x| x.0.contains(&c))));
    let co_tm = Memo::new(move |_| cot.get().is_some_and(|(l, c)| l && cot_file.with(|x| x.1.contains(&c))));
    view! {
        <div class="flex flex-col gap-2" data-testid=if cung { "link-trong-bang" } else { "anh-tu-excel" }>
            {chon_sheet(t.trang.clone(), move || trang.get(), || false, move |x| trang.set(x))}
            <Show when=move || chi_link || can_tm.get() || co_tm.get()>
                <label class="flex flex-wrap items-center gap-2 text-sm font-semibold" data-testid="thu-muc-anh">
                    {move || if can_tm.get() { "Link thư mục Drive chứa ảnh" } else { "Link thư mục Drive chứa ảnh (khi cột chỉ ghi tên file ảnh, hoặc link AppSheet không tải được)" }}
                    <input type="text" class=format!("{O_NHAP} min-w-96 flex-1") aria-label="Thư mục Drive chứa ảnh" placeholder="Dán link thư mục, ảnh tìm theo tên file ghi ở từng dòng" prop:value=move || thu_muc.get() on:input=move |ev| thu_muc.set(event_target_value(&ev)) />
                </label>
            </Show>
            {move || match bang.get() {
                None => view! { <p class="m-0 text-[0.8125rem] text-ui-muted">{move || format!("Đang đọc sheet “{}”…", trang.get())}</p> }.into_any(),
                Some(Err(e)) => view! { <ErrorNotice title="Không đọc được sheet này." message=e /> }.into_any(),
                Some(Ok(None)) => ().into_any(),
                Some(Ok(Some((b, l)))) => {
                    let tieu_de = dich.filter(|_| cung_sheet()).map_or(b.tieu_de, |c| c.tieu_de.get());
                    let l: Vec<LinkTrongO> = l.into_iter().filter(|x| x.dong as usize > tieu_de).collect();
                    let anh = if chi_link { vec![] } else { b.anh.clone() };
                    if l.is_empty() && anh.is_empty() {
                        return view! { <p class="m-0 text-[0.8125rem] text-ui-warn-ink">{if chi_link { "Sheet này không có link ảnh, không có tên file ảnh. Chọn sheet khác." } else { "Sheet này không có ảnh, không có link ảnh." }}</p> }.into_any();
                    }
                    let ten = ten_cot(&b, tieu_de);
                    let nhan = |i: usize| ten.get(i).cloned().unwrap_or_else(|| chu_cot(i));
                    let co_anh: std::collections::BTreeSet<usize> = anh.iter().map(|a| a.cot as usize).collect();
                    let mut co_link = std::collections::BTreeMap::<usize, usize>::new();
                    for x in &l {
                        *co_link.entry(x.cot as usize).or_default() += 1;
                    }
                    // Cột chỉ ghi tên file ảnh: phải tìm trong thư mục Drive. Có cột link web thì chọn cột đó trước
                    let la_file: std::collections::BTreeSet<usize> = l.iter().filter(|x| !x.link.contains("://")).map(|x| x.cot as usize).collect();
                    let appsheet: std::collections::BTreeSet<usize> = l.iter().filter(|x| x.link.contains("appsheet.com/")).map(|x| x.cot as usize).collect();
                    let nhieu_nhat = co_link.iter().max_by_key(|x| (!la_file.contains(x.0), *x.1, std::cmp::Reverse(*x.0))).map(|x| (true, *x.0));
                    let nay = trang.get_untracked();
                    let mac_dinh = chon_cot.get_value().filter(|x| x.0 == nay && x.1.is_none_or(|(l, c)| if l { co_link.contains_key(&c) } else { co_anh.contains(&c) })).map_or(if anh.is_empty() { nhieu_nhat } else { None }, |x| x.1);
                    let doan = chon_ten_cot.get_value().filter(|x| x.0 == nay).map_or_else(|| doan_cot(&b, tieu_de, &["id", "mã", "code", "tên", "hạng mục", "name"]), |x| x.1);
                    cot.set(mac_dinh);
                    cot_ten.set(doan);
                    let chon = view! {
                        {(!anh.is_empty()).then(|| view! { <option value="">"Ảnh ở mọi cột"</option> })}
                        {co_anh.iter().map(|i| view! { <option value=format!("a{i}") selected=mac_dinh == Some((false, *i))>{format!("{} (ảnh)", nhan(*i))}</option> }).collect_view()}
                        {co_link.iter().map(|(i, n)| view! { <option value=format!("l{i}") selected=mac_dinh == Some((true, *i))>{format!("{} ({n} {})", nhan(*i), if la_file.contains(i) { "tên file ảnh" } else { "link" })}</option> }).collect_view()}
                    };
                    let chon_ten = ten.iter().enumerate().map(|(i, t)| view! { <option value=i.to_string() selected=doan == Some(i)>{t.clone()}</option> }).collect_view();
                    let kho = StoredValue::new((b, l, anh));
                    // Dòng đã có ảnh ở cột nhận, hoặc ảnh của dòng đó đã lấy rồi
                    let bo_qua = move |d: u32| dich.filter(|_| cung_sheet()).is_some_and(|c| {
                        let (tep, trang) = (id.get_value(), trang.get());
                        let da_co = !c.chon.with(|c| c.thay) && c.bang.with(|b| b.as_ref().is_some_and(|b| b.anh.iter().any(|a| a.dong == d && Some(a.cot as usize) == c.cot.get())));
                        da_co || ctx.anh.with(|v| v.iter().any(|a| a.dong.as_ref().is_some_and(|x| x.dong == d && x.tep == tep && x.trang == trang)))
                    });
                    let dat_ten = move |b: &BangXem, d: u32, o: &str| cot_ten.get().and_then(|c| b.dong.get(d as usize)?.get(c).cloned()).filter(|s| !s.trim().is_empty()).unwrap_or_else(|| ten_tep.with_value(|t| format!("{t} {o}")));
                    let dia_chi = |c: u32, d: u32| format!("{}{}", chu_cot(c as usize), d + 1);
                    let ds = Memo::new_with_compare(move |_| kho.with_value(|(b, l, anh)| match cot.get() {
                        Some((true, c)) => l.iter().filter(|x| x.cot as usize == c && !bo_qua(x.dong)).map(|x| {
                            let o = dia_chi(x.cot, x.dong);
                            Tai { goc: x.link.clone(), url: format!("{ANH}?link={}", tham_so(&x.link)), ten: dat_ten(b, x.dong, &o), chup: String::new(), o, dong: cung_sheet().then(|| DongCua { tep: id.get_value(), trang: trang.get(), dong: x.dong }), ..Default::default() }
                        }).collect::<Vec<_>>(),
                        k => anh.iter().filter(|a| k.is_none_or(|k| k.1 == a.cot as usize)).map(|a| {
                            let o = dia_chi(a.cot, a.dong);
                            Tai { url: format!("{ANH}?tep={}&phan={}", id.get_value(), tham_so(&a.phan)), ten: if a.vat { ten_tep.with_value(|t| format!("{t} {o}")) } else { dat_ten(b, a.dong, &o) }, o, ..Default::default() }
                        }).collect(),
                    }), |_, _| true);
                    let vat = move || kho.with_value(|(_, _, anh)| anh.iter().filter(|a| a.vat && cot.get().is_none_or(|k| k == (false, a.cot as usize))).count());
                    let nhieu_link = move || kho.with_value(|(_, l, _)| l.iter().filter(|x| Some((true, x.cot as usize)) == cot.get() && x.so > 1).count());
                    cot_file.set((la_file, appsheet));
                    let tim = Action::new(move |ds: &Vec<Tai>| {
                        let ds = ds.clone();
                        loi_tm.set(String::new());
                        async move {
                            match tool_ca_tim_anh(thu_muc.get_untracked(), ds.iter().map(|t| t.goc.clone()).collect()).await {
                                Ok(Ok(kq)) => lay.run(ds.into_iter().zip(kq).map(|(t, (id, loi))| Tai { url: format!("{ANH}?drive={}", tham_so(&id)), loi, ..t }).collect()),
                                Ok(Err(e)) => loi_tm.set(e),
                                Err(e) => loi_tm.set(err_text(&e)),
                            }
                        }
                    });
                    let thieu_tm = move || can_tm.get() && thu_muc.with(|t| t.trim().is_empty());
                    let bam = move || { let d = ds.get_untracked(); if can_tm.get_untracked() || (co_tm.get_untracked() && thu_muc.with_untracked(|t| !t.trim().is_empty())) { tim.dispatch(d); } else { lay.run(d) } };
                    let luc_mo = lay_het.get_untracked();
                    Effect::new(move |truoc: Option<u32>| {
                        let nay = lay_het.get();
                        if nay != truoc.unwrap_or(luc_mo) && !untrack(thieu_tm) {
                            bam();
                        }
                        nay
                    });
                    view! {
                        {loi_view(loi_tm)}
                        <div class="flex flex-wrap items-center gap-x-4 gap-y-2 text-sm font-semibold">
                            <label class="flex items-center gap-2">"Lấy ảnh ở cột"
                                <select class=CHON aria-label="Lấy ảnh ở cột" on:change=move |ev| { let v = event_target_value(&ev); let c = v.get(1..).and_then(|c| c.parse().ok()).map(|c| (v.starts_with('l'), c)); chon_cot.set_value(Some((trang.get_untracked(), c))); cot.set(c); }>{chon}</select>
                            </label>
                            <label class="flex items-center gap-2">"Đặt tên ảnh theo cột"
                                <select class=CHON aria-label="Đặt tên ảnh theo cột" on:change=move |ev| { let c = event_target_value(&ev).parse().ok(); chon_ten_cot.set_value(Some((trang.get_untracked(), c))); cot_ten.set(c); }><option value="">"Không"</option>{chon_ten}</select>
                            </label>
                            {move || cung_sheet().then(|| view! {
                                <label class="flex cursor-pointer items-center gap-2">
                                    <input type="checkbox" class="size-4" prop:checked=move || ctx.chung(|c| c.thay).unwrap_or_default() on:change=move |ev| { let c = event_target_checked(&ev); ctx.moi_noi(|k| k.thay = c); } />
                                    "Thay cả ô đã có ảnh"
                                </label>
                            })}
                            <button type="button" class=format!("{NUT_PHU} h-9!") data-testid="nut-lay-excel" disabled=move || ban.get() || tim.pending().get() || thieu_tm() || ds.with(Vec::is_empty) on:click=move |_| bam()>{move || if tim.pending().get() { "Đang tìm ảnh…".to_string() } else { format!("Lấy {} ảnh", ds.with(Vec::len)) }}</button>
                        </div>
                        <Show when=move || vat().gt(&0)><p class="m-0 text-[0.8125rem] text-ui-warn-ink" data-testid="anh-vat">{move || format!("{} ảnh nằm vắt qua hai dòng, không chắc là của thiết bị nào nên app không tự ghép. Chọn ô cho từng ảnh ở bước 3.", vat())}</p></Show>
                        <Show when=move || nhieu_link().gt(&0)><p class="m-0 text-[0.8125rem] text-ui-warn-ink">{move || format!("{} ô có nhiều link: chỉ lấy link đầu của mỗi ô.", nhieu_link())}</p></Show>
                        <Show when=move || cung_sheet() && cot.get().is_some_and(|c| dich.is_some_and(|x| x.cot.get() == Some(c.1)))>
                            <p class="m-0 text-[0.8125rem] text-ui-warn-ink" data-testid="trung-cot">"Cột nhận ảnh ở bước 1 cũng là cột chứa link: ảnh sẽ nằm đè lên chữ của link."</p>
                        </Show>
                    }.into_any()
                }
            }}
        </div>
    }
}
