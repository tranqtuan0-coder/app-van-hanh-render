//! Bước 1: thêm nguồn (Google Sheet, File Excel, Database), chọn dòng tiêu đề, chọn bảng cần điền kết quả.

use leptos::prelude::*;

use super::huong_dan::TaiKhoanGoogle;
use super::*;
use crate::components::format::fmt_int;
use crate::api::nhieu_bang::cung_cot;
use crate::components::nhieu_bang::{ChonNhieuBang, DangDoc, NhieuBang};
use crate::components::ui::{CongTac, NutAnHien};
use crate::state::UserContext;

/// Cột đầu tiên hiện ra, còn lại ghi "+ n cột".
const COT_HIEN: usize = 14;

#[component]
pub(super) fn ChonNguon(p: Phien, ctx: Ctx) -> impl IntoView {
    let them = RwSignal::new(None::<Loai>);
    let nut = |l: Loai| {
        view! {
            <button type="button" class=move || format!("{NUT_CHINH} {}", if them.get() == Some(l) { "ring-2 ring-ui-accent-2 ring-offset-2" } else { "" }) aria-expanded=move || (them.get() == Some(l)).to_string()
                on:click=move |_| them.update(|t| *t = if *t == Some(l) { None } else { Some(l) })>
                {format!("+ {}", l.ten())}
            </button>
        }
    };
    let xong = Callback::new(move |_| { them.set(None); ctx.moi.update(|m| *m += 1); });
    let co = !p.nguon.is_empty();
    let du = !p.chinh.is_empty();
    let den = if p.phu.is_empty() { 4 } else { 2 };
    let chinh = p.chinh.clone();
    view! {
        <div class="flex flex-col gap-3" data-testid="buoc-1">
            <div class="flex flex-wrap items-center gap-2">{[Loai::Sheet, Loai::Excel, Loai::Db].map(nut).collect_view()}</div>
            {move || match them.get() {
                Some(Loai::Sheet) => view! { <ThemTab sheet=true id=ctx.id xong=xong ctx=ctx /> }.into_any(),
                Some(Loai::Excel) => view! { <ThemTab sheet=false id=ctx.id xong=xong ctx=ctx /> }.into_any(),
                Some(Loai::Db) => view! { <ThemBang id=ctx.id xong=xong /> }.into_any(),
                None => ().into_any(),
            }}
            {(!co).then(|| view! { <p class="m-0 rounded-xl border border-dashed border-ui-line-strong bg-ui-surface p-6 text-center text-sm text-ui-muted">"Chưa có nguồn nào."</p> })}
            {p.nguon.into_iter().map(|n| { let la = n.id == chinh; view! { <TheNguon n=n chinh=la co_chinh=du ctx=ctx /> } }).collect_view()}
            {du.then(|| tiep(den))}
        </div>
    }
}

#[component]
fn TheNguon(n: NguonXem, chinh: bool, co_chinh: bool, ctx: Ctx) -> impl IntoView {
    let mo = RwSignal::new(false);
    let (id1, id2, id3) = (n.id.clone(), n.id.clone(), n.id.clone());
    let du = n.cot.len().saturating_sub(COT_HIEN);
    let vien = if chinh { "border-2! border-ui-accent-2!" } else { "" };
    let dong_dau = n.dong_dau;
    let cot: Vec<String> = n.cot.iter().map(|c| c.1.clone()).collect();
    let (dau, dau_cot) = (StoredValue::new(n.dau), StoredValue::new(cot.clone()));
    let ghi = if n.loai == Loai::Excel { "Kết quả ra file mới".to_string() } else { n.khong_ghi };
    view! {
        <section class=format!("{KHUNG} the-noi {vien}") data-testid="the-nguon">
            <div class="flex flex-wrap items-center justify-between gap-2">
                <div class="flex min-w-0 flex-wrap items-center gap-2">
                    {nhan_loai(n.loai)}
                    <h2 class=format!("{H2} break-words")>{n.ten}</h2>
                    <span class="text-xs text-ui-muted">{format!("{} dòng · {} cột", fmt_int(n.so_dong as i64), cot.len())}</span>
                    {(!ghi.is_empty()).then(|| view! { <span class=format!("{NHAN} {XAM}")>{ghi.clone()}</span> })}
                </div>
                <div class="flex flex-wrap items-center gap-1.5">
                    {if chinh {
                        view! { <span class=format!("{NHAN} {XANH}") data-testid="la-chinh">"★ Bảng cần điền kết quả"</span> }.into_any()
                    } else {
                        view! {
                            {co_chinh.then(|| view! { <span class=format!("{NHAN} {XAM}")>"Bảng dữ liệu"</span> })}
                            <button type="button" class=NUT_PHU data-testid="chon-chinh" on:click=move |_| ctx.lenh(Lenh::Chinh(id1.clone()))>"Chọn làm bảng cần điền kết quả"</button>
                        }.into_any()
                    }}
                    <button type="button" class=NUT_PHU on:click=move |_| ctx.lenh(Lenh::BoNguon(id2.clone()))>"Bỏ"</button>
                </div>
            </div>
            {(n.loai != Loai::Db).then(|| view! {
                <label class="flex flex-wrap items-center gap-2 text-[0.8125rem] text-ui-muted">
                    "Dòng tiêu đề"
                    <select class="h-9 max-w-[36rem] rounded-lg border border-ui-line-strong bg-ui-surface px-2 text-[0.8125rem] text-ui-ink" aria-label="Dòng tiêu đề"
                        on:change=move |ev| if let Ok(d) = event_target_value(&ev).parse() { ctx.lenh(Lenh::TieuDe(id3.clone(), d)) }>
                        {(n.tieu_de >= dong_dau.len()).then(|| view! { <option value=n.tieu_de.to_string() selected=true>{format!("Dòng {}", n.tieu_de + 1)}</option> })}
                        {dong_dau.into_iter().enumerate().map(|(i, s)| view! { <option value=i.to_string() selected=i == n.tieu_de>{format!("Dòng {}: {s}", i + 1)}</option> }).collect_view()}
                    </select>
                </label>
            })}
            <div class="flex flex-wrap items-center gap-1.5">
                {cot.into_iter().take(COT_HIEN).map(|c| view! { <span class=format!("{NHAN} {XAM} max-w-[14rem] overflow-hidden text-ellipsis")>{c}</span> }).collect_view()}
                {(du > 0).then(|| view! { <span class="text-xs text-ui-muted">{format!("+ {du} cột")}</span> })}
            </div>
            <div class="flex items-center gap-2 text-[0.8125rem]">"Dòng mẫu" <NutAnHien mo=mo /></div>
            <Show when=move || mo.get()>
                <div class="bang-cuon overflow-x-auto">
                    <table class=BANG data-testid="bang-mau">
                        {dau_bang(dau_cot.get_value())}
                        <tbody>{dau.get_value().into_iter().map(|r| view! { <tr>{r.into_iter().map(|c| view! { <td class=TD>{c}</td> }).collect_view()}</tr> }).collect_view()}</tbody>
                    </table>
                </div>
            </Show>
        </section>
    }
}

pub(in crate::tool::giao_dien) fn loi_view(loi: RwSignal<String>) -> impl IntoView {
    move || loi.with(|l| !l.is_empty()).then(|| view! { <p class="m-0 rounded-lg bg-ui-late-bg px-3 py-2 text-[0.8125rem] text-ui-late-ink" role="alert">{loi.get()}</p> })
}

/// Thêm nhiều tab của nhiều Google Sheet hoặc nhiều file: mỗi tab một nguồn, hoặc nối lại thành một bảng.
#[component]
fn ThemTab(sheet: bool, id: RwSignal<String>, xong: Callback<()>, ctx: Ctx) -> impl IntoView {
    let n = NhieuBang::default();
    let noi = RwSignal::new(false);
    let loi = RwSignal::new(String::new());
    let so = move || n.so_chon();
    let cung = Memo::new(move |_| { let d = n.da_chon(); d.len() > 1 && cung_cot(d.iter().map(|t| &t.tab)) });
    let them = move |_| {
        loi.set(String::new());
        leptos::task::spawn_local(async move {
            let phien = id.get_untracked();
            if noi.get_untracked() && untrack(so) > 1 {
                n.ban.set(true);
                let chon = untrack(|| n.da_chon()).into_iter().map(|t| (t.link, t.tab.ten)).collect();
                let r = tool_cd_them_tab(phien, chon).await;
                n.ban.set(false);
                match r {
                    Ok(k) if k.ok => xong.run(()),
                    Ok(k) => loi.set(k.message),
                    Err(e) => loi.set(err_text(&e)),
                }
                return;
            }
            let (_, hong) = n.lam_tung_tab(true, move |t| {
                let phien = phien.clone();
                async move {
                    match tool_cd_them_tab(phien, vec![(t.link, t.tab.ten)]).await {
                        Ok(k) if k.ok => Ok("Đã thêm".into()),
                        Ok(k) => Err(k.message),
                        Err(e) => Err(err_text(&e)),
                    }
                }
            }).await;
            if hong == 0 { xong.run(()) } else { ctx.moi.update(|m| *m += 1) }
        });
    };
    let kieu = move |v: bool, ten: &'static str, ta: String| view! {
        <label class="flex cursor-pointer items-start gap-2">
            <input type="radio" name="cd-kieu" class="mt-0.5 size-4 shrink-0 accent-ui-accent-2" prop:checked=move || noi.get() == v on:change=move |_| noi.set(v) />
            <span><b class="font-semibold">{ten}</b><span class="block text-xs text-ui-muted">{ta}</span></span>
        </label>
    };
    view! {
        <div class=KHUNG data-testid=if sheet { "them-sheet" } else { "them-excel" }>
            {sheet.then(|| view! { <TaiKhoanGoogle /> })}
            <ChonNhieuBang n=n sheet=sheet excel=!sheet doc=Callback::new(|l| Box::pin(tool_cd_xem_tab(l)) as DangDoc) khi_doi=Callback::new(move |()| loi.set(String::new())) />
            <Show when=move || (so() > 1)>
                <div class="flex flex-col gap-2 rounded-lg border border-ui-line px-3 py-2 text-[0.8125rem]" data-testid="cach-them">
                    {kieu(false, "Mỗi tab là một nguồn riêng", "Dùng khi các tab có nội dung khác nhau, cần so với nhau.".into())}
                    {move || kieu(true, "Nối các tab thành một bảng", format!("{}Dùng khi các tab cùng loại nội dung, ví dụ mỗi tháng một tab. App thêm cột “Lấy từ” ghi tên file, tab. Bảng nối chỉ đọc, kết quả ra file mới.", if cung.get() { "Các tab đã tick có cùng các cột. " } else { "" }))}
                </div>
            </Show>
            {loi_view(loi)}
            <Show when=move || n.tep.with(|t| !t.is_empty())>
                <div><button type="button" class=NUT_CHINH data-testid="them-tab" disabled=move || n.ban.get() || so() == 0 on:click=them>
                    {move || if n.ban.get() { "Đang đọc…".to_string() } else if noi.get() && so() > 1 { format!("Nối {} tab thành một bảng", so()) } else { format!("Thêm {} tab", so()) }}
                </button></div>
            </Show>
        </div>
    }
}

#[component]
fn ThemBang(id: RwSignal<String>, xong: Callback<()>) -> impl IntoView {
    let toasts = expect_context::<Toasts>();
    let admin = expect_context::<UserContext>().0;
    let moi = RwSignal::new(0);
    let bang = LocalResource::new(move || { moi.track(); tool_cd_cac_bang() });
    let loi = RwSignal::new(String::new());
    let them = Action::new(move |ma: &String| {
        let ma = ma.clone();
        loi.set(String::new());
        async move {
            match tool_cd_them_bang(id.get_untracked(), ma).await {
                Ok(k) if k.ok => xong.run(()),
                Ok(k) => loi.set(k.message),
                Err(e) => loi.set(err_text(&e)),
            }
        }
    });
    let cho_ghi = Action::new(move |x: &(String, bool)| {
        let (ma, co) = x.clone();
        async move {
            if let Err(e) = tool_cd_cho_ghi(ma, co).await {
                toasts.push(false, err_text(&e));
            }
            moi.update(|m| *m += 1);
        }
    });
    view! {
        <div class=KHUNG data-testid="them-bang">
            <p class="m-0 text-[0.8125rem] text-ui-ink">"Bảng của app chỉ đọc. Bảng do tool này tạo thì ghi được khi Admin cho phép."</p>
            {loi_view(loi)}
            <Transition fallback=|| view! { <TableSkeleton /> }>
                {move || Suspend::new(async move {
                    let la_admin = matches!(admin.await, Ok(Some(u)) if u.role == "ADMIN");
                    match bang.await {
                        Ok(b) => view! {
                            <div class="bang-cuon overflow-x-auto">
                                <table class=BANG data-testid="bang-db">
                                    {dau_bang(["Bảng", "Số dòng", "Cho phép ghi", ""].map(String::from).to_vec())}
                                    <tbody>{b.into_iter().map(|b| {
                                        let (ma, ma2, co) = (b.ma.clone(), b.ma.clone(), b.cho_ghi);
                                        let ghi = if !b.tu_tao { view! { <span class="text-ui-muted">"Chỉ đọc"</span> }.into_any() }
                                            else if la_admin { view! { <CongTac on=Signal::stored(co) busy=cho_ghi.pending() label=format!("Cho phép ghi vào {}", b.ten) on_click=Callback::new(move |_| { cho_ghi.dispatch((ma2.clone(), !co)); }) /> }.into_any() }
                                            else { (if co { "Có" } else { "Không" }).into_any() };
                                        view! { <tr>
                                            <td class=TD>{b.ten.clone()}</td>
                                            <td class=TD>{if b.so_dong < 0 { String::new() } else { fmt_int(b.so_dong) }}</td>
                                            <td class=TD>{ghi}</td>
                                            <td class=format!("{TD} text-right")><button type="button" class=NUT_PHU disabled=move || them.pending().get() on:click=move |_| { them.dispatch(ma.clone()); }>"Chọn bảng này"</button></td>
                                        </tr> }
                                    }).collect_view()}</tbody>
                                </table>
                            </div>
                        }.into_any(),
                        Err(e) => view! { <ErrorNotice title="Không tải được danh sách bảng." message=err_text(&e) /> }.into_any(),
                    }
                })}
            </Transition>
        </div>
    }
}
