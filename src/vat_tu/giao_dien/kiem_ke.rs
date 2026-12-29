//! Kiểm kê (`/vat-tu/kiem-ke`): chọn tháng, kho; nhập số đếm được ngay tại dòng.

use leptos::prelude::*;

use super::chung::*;
use super::form_phieu::{FormPhieu, MoPhieu};
use crate::components::anh::{AnhDong, AnhMuc, KhungXemNhanh, XemNhanh};
use crate::components::format::fmt_int;
use crate::components::toast::Toasts;
use crate::components::ui::{err_text, errors_visible, giu_loc, loc_dau, LoadError, NutAnHien, CHON};
use crate::state::{FeaturesContext, UserContext};
use crate::vat_tu::api::*;
use crate::vat_tu::logic::viet_so;

#[component]
pub fn KiemKePage() -> impl IntoView {
    let user = expect_context::<UserContext>();
    let features = expect_context::<FeaturesContext>();
    let kho = RwSignal::new(loc_dau("kho"));
    let thang = RwSignal::new(loc_dau("thang"));
    giu_loc(vec![("kho", kho.into()), ("thang", thang.into())]);
    let moi = RwSignal::new(0u32);
    // Chưa chọn kho thì lấy kho đầu danh sách
    let data = Resource::new(
        move || (kho.get(), thang.get(), moi.get()),
        |(k, t, _)| async move {
            let l = vattu_lua_chon().await?;
            let k = if l.kho.iter().any(|x| x.id == k) { k } else { l.kho.first().map(|x| x.id.clone()).unwrap_or_default() };
            let b = vattu_kiem_ke(k.clone(), t).await?;
            Ok::<_, ServerFnError>((l.kho, k, b))
        },
    );
    let mo = RwSignal::new(false);
    let xem = XemNhanh::new();
    let them = RwSignal::new(None::<MoPhieu>);
    let toasts = expect_context::<Toasts>();
    view! {
        <div class="flex flex-col gap-3 px-1 pt-2 text-ui-ink md:gap-4 md:px-0 md:pt-3.5">
            <Transition fallback=|| view! { <div class="h-[20rem] rounded-xl border border-ui-line bg-ui-surface" aria-busy="true"></div> }>
                {move || Suspend::new(async move {
                    let ghi = co_quyen(features, &["vattu.kiem_ghi", "vattu.view"]).await;
                    let (cac_kho, dang, b) = match data.await {
                        Ok(x) => x,
                        Err(e) => {
                            let show = errors_visible(user).await;
                            return view! { <LoadError show=show title="Không tải được bảng kiểm kê." message=err_text(&e) /> }.into_any();
                        }
                    };
                    let ghi = ghi && b.thang_nay;
                    let co_kho = !cac_kho.is_empty();
                    let thang_dang = thang.get_untracked();
                    let ds = StoredValue::new(b.dong.into_iter().map(RwSignal::new).collect::<Vec<_>>());
                    let tong = ds.with_value(|d| d.len());
                    let da_dem = move || ds.with_value(|d| d.iter().filter(|x| x.with(|x| x.dem.is_some())).count());
                    let lech = move || ds.with_value(|d| d.iter().filter(|x| x.with(|x| x.dem.zip(x.theo_so).is_some_and(|(a, b)| (a - b).abs() >= 0.0005))).count());
                    let dang2 = dang.clone();
                    let kho_ghi = StoredValue::new(dang.clone());
                    view! {
                        <div class="dau-co-dinh flex flex-col gap-3 md:gap-4">
                        <header class="flex flex-wrap items-center gap-2 md:gap-3">
                            <h1 class="m-0 mr-auto text-2xl font-bold md:text-[1.75rem]">{crate::giao_dien::ten_muc("/vat-tu/kiem-ke", "Kiểm kê")}</h1>
                            {(ghi && co_kho).then(|| view! { <button type="button" class=NUT_CHINH data-testid="them-kiem" on:click=move |_| them.set(Some(MoPhieu { viec: "KIEM", vat_tu: None, kho: dang2.clone(), sua: None }))>"+ Kiểm kê"</button> })}
                        </header>
                        <div class="grid grid-cols-2 items-center gap-2 md:flex md:flex-wrap">
                            <select class=format!("{CHON} max-md:w-full max-md:max-w-none") aria-label="Tháng" on:change=move |e| thang.set(event_target_value(&e))>
                                {b.cac_thang.into_iter().enumerate().map(|(i, (k, t))| { let c = k == thang_dang || (thang_dang.is_empty() && i == 0); view! { <option value=k selected=c>{t}</option> } }).collect_view()}
                            </select>
                            <select class=format!("{CHON} max-md:w-full max-md:max-w-none") aria-label="Kho" on:change=move |e| kho.set(event_target_value(&e))>
                                {cac_kho.into_iter().map(|k| { let c = k.id == dang; view! { <option value=k.id selected=c>{k.ten}</option> } }).collect_view()}
                            </select>
                            <span class="rounded-full bg-ui-beo-bg px-3 py-1 text-center text-xs font-semibold text-ui-beo-ink" data-testid="da-dem">{move || format!("Đã đếm {} / {}", fmt_int(da_dem() as i64), fmt_int(tong as i64))}</span>
                            {move || (lech() > 0).then(|| view! { <span class="rounded-full bg-ui-warn-bg px-3 py-1 text-center text-xs font-semibold text-ui-warn-ink">{format!("{} mục lệch", lech())}</span> })}
                        </div>
                        </div>
                        {if tong == 0 {
                            view! { <p class=TRONG>{if co_kho { "Kho này chưa có vật tư" } else { "Chưa có kho" }}</p> }.into_any()
                        } else {
                            view! {
                                <section class="rounded-xl border border-ui-line bg-ui-surface">
                                    <div class="flex items-center justify-between gap-2 px-4 py-2 text-sm"><span class="font-semibold">{format!("{} · {} vật tư", b.kho, fmt_int(tong as i64))}</span><NutAnHien mo/></div>
                                    {move || mo.get().then(|| view! {
                                        <div class="bang-cuon px-1.5 pb-1.5 max-md:max-h-none! max-md:overflow-visible!">
                                            <table class="w-full border-collapse text-[0.8125rem] max-md:block md:min-w-[68rem]">
                                                <thead class="text-xs text-ui-muted max-md:hidden"><tr>{["Ảnh", crate::giao_dien::cot_vt("TÊN VẬT TƯ", "Vật tư"), crate::giao_dien::cot_vt("DVT", "ĐVT"), "Đầu tháng", "Nhập", "Xuất", "Theo sổ", "Đếm được", "Lệch", "Tình trạng", "Người kiểm"].map(|t| view! { <th scope="col" class=format!("{DAU_COT} whitespace-nowrap")>{t}</th> }).collect_view()}</tr></thead>
                                                <tbody class="max-md:block">{ds.get_value().into_iter().map(|d| view! { <Dong d kho=kho_ghi ghi toasts xem /> }).collect_view()}</tbody>
                                            </table>
                                        </div>
                                    })}
                                </section>
                            }.into_any()
                        }}
                    }
                    .into_any()
                })}
            </Transition>
            <KhungXemNhanh xem />
            {move || them.get().map(|m| view! { <FormPhieu mo=m on_dong=Callback::new(move |_| them.set(None)) on_xong=Callback::new(move |_| { them.set(None); mo.set(true); moi.update(|n| *n += 1); }) /> })}
        </div>
    }
}

/// Lưu xong chỉ đổi dòng này, để số đang gõ ở dòng khác không mất. Điện thoại: mỗi dòng thành một thẻ.
#[component]
fn Dong(d: RwSignal<DongKiem>, kho: StoredValue<String>, ghi: bool, toasts: Toasts, xem: XemNhanh) -> impl IntoView {
    let so = RwSignal::new(String::new());
    let tt = RwSignal::new(d.with_untracked(|d| d.tinh_trang.clone()));
    let sua = RwSignal::new(false);
    // Tính theo sổ mà đếm lệch: số theo sổ, chờ chọn số để chốt
    let hoi_chot = RwSignal::new(None::<f64>);
    let v = d.get_untracked();
    let luu = Action::new(move |chot: &&'static str| {
        vattu_ghi_kiem(LuuPhieu { viec: "KIEM".into(), vat_tu: d.with_untracked(|d| d.vat_tu_id.clone()), so_luong: so.get_untracked(), kho: kho.get_value(), tinh_trang: tt.get_untracked(), chot: chot.to_string(), ..Default::default() })
    });
    let ban = luu.pending();
    Effect::new(move |_| match luu.value().get() {
        Some(Ok(r)) if r.ok => {
            let dem = crate::vat_tu::logic::doc_so(&so.get_untracked());
            d.update(|d| {
                d.theo_so = r.theo_so;
                d.dem = dem;
                d.chot = r.chot;
                d.lay_ky = None;
                d.tinh_trang = tt.get_untracked();
                d.nguoi = "Vừa lưu".into();
                d.luc.clear();
            });
            sua.set(false);
            hoi_chot.set(None);
            so.set(String::new());
            toasts.push(true, r.message);
        }
        Some(Ok(r)) if r.theo_so.is_some() => hoi_chot.set(r.theo_so),
        Some(Ok(r)) => toasts.push(false, r.message),
        Some(Err(e)) => toasts.push(false, err_text(&e)),
        None => {}
    });
    let nhap = Memo::new(move |_| ghi && (sua.get() || d.with(|d| d.dem.is_none())));
    let gui = move || {
        if !ban.get_untracked() && !so.with_untracked(|s| s.trim().is_empty()) {
            luu.dispatch("");
        }
    };
    let ten = format!("Đếm được {}", v.ten);
    let dem = move || if nhap.get() {
        let ten = ten.clone();
        view! {
            <span class="inline-flex flex-wrap items-center gap-1.5 max-md:justify-end">
                <input type="text" inputmode="decimal" autocomplete="off" aria-label=ten placeholder="Nhập số" class="h-9 w-24 rounded-lg border border-ui-line-strong bg-ui-surface px-2.5 text-sm" prop:value=move || so.get() on:input=move |e| { hoi_chot.set(None); so.set(event_target_value(&e)) } on:keydown=move |e| if e.key() == "Enter" { gui() } />
                {move || match hoi_chot.get().zip(so.with(|s| crate::vat_tu::logic::doc_so(s))) {
                    Some((theo_so, dem)) => view! { <ChonChot dem theo_so ban chon=Callback::new(move |c| { luu.dispatch(c); }) /> }.into_any(),
                    None => so.with(|s| !s.trim().is_empty()).then(|| view! { <button type="button" class="h-9 rounded-lg bg-ui-accent-2 px-3 text-xs font-semibold text-ui-surface disabled:opacity-60" disabled=move || ban.get() on:click=move |_| gui()>"Lưu"</button> }).into_any(),
                }}
                {move || d.with(|d| d.lay_ky.clone()).filter(|_| so.with(|s| s.trim().is_empty())).map(|(n, ngay)| view! { <span class="text-xs text-ui-muted" data-testid="lay-ky">{format!("Lấy {} của kỳ {ngay}", viet_so(n))}</span> })}
            </span>
        }.into_any()
    } else {
        let so = d.with(|d| d.dem.map(viet_so));
        let ky = d.with(|d| d.lay_ky.clone()).filter(|_| so.is_none()).map(|(n, ngay)| view! { <span class="text-xs text-ui-ink-2" data-testid="lay-ky"><b class="text-[0.8125rem] tabular-nums">{viet_so(n)}</b>{format!(" kỳ {ngay}")}</span> });
        view! { <span class="inline-flex items-center gap-2">{ky}<b class="tabular-nums">{so}</b>{ghi.then(|| view! { <button type="button" class=NUT_NHO on:click=move |_| sua.set(true)>"Đếm lại"</button> })}</span> }.into_any()
    };
    let lech = move || d.with(|d| d.dem.map(|n| chu_lech(d.theo_so, n))).filter(|l| !l.is_empty()).map(|l| {
        let mau = if l == "Khớp" { "bg-ui-beo-bg text-ui-beo-ink" } else { "bg-ui-warn-bg text-ui-warn-ink" };
        let chot = d.with(|d| chu_chot(&d.chot));
        view! { <span class="inline-flex flex-col gap-0.5 max-md:items-end"><span class=format!("inline-block w-fit rounded-md px-2 py-0.5 text-xs font-semibold {mau}")>{l}</span>{(!chot.is_empty()).then(|| view! { <span class="text-xs text-ui-ink-2">{chot}</span> })}</span> }
    });
    let tinh_trang = move || if nhap.get() {
        view! {
            <select class="h-9 rounded-lg border border-ui-line-strong bg-ui-surface px-2 text-xs" aria-label="Tình trạng" on:change=move |e| tt.set(event_target_value(&e))>
                <option value="" selected=tt.with_untracked(|t| t.is_empty())>"Chọn"</option>
                {TINH_TRANG.map(|t| view! { <option value=t selected=tt.with_untracked(|x| x == t)>{t}</option> }).collect_view()}
            </select>
        }.into_any()
    } else {
        d.with(|d| d.tinh_trang.clone()).into_any()
    };
    const O_KIEM: &str = "md:px-2.5 md:py-2 max-md:flex max-md:items-center max-md:justify-between max-md:gap-3 max-md:before:text-xs max-md:before:text-ui-muted max-md:before:content-[attr(data-nhan)]";
    let anh: Vec<AnhMuc> = v.anh.iter().map(|a| AnhMuc { url: anh_url(a), ten: v.ten.clone(), nhan: None }).collect();
    let dau = StoredValue::new(anh.first().map(|a| (a.url.clone(), a.ten.clone())));
    view! {
        <tr class="border-t border-ui-line-soft max-md:flex max-md:flex-col max-md:gap-1.5 max-md:px-2.5 max-md:py-3" data-testid="dong-kiem">
            // Rê vào ảnh hoặc tên mới hiện ảnh lớn, để không che ô đang gõ số
            <td class="max-md:empty:hidden md:relative md:w-16 md:min-w-16 md:p-0" on:mouseenter=move |e| xem.vao(dau, &e) on:mousemove=move |e| xem.di(&e) on:mouseleave=move |_| xem.ra()><AnhDong anh xem lop="max-md:relative max-md:h-14 max-md:w-20 md:absolute md:inset-x-1 md:inset-y-0.5" /></td>
            <td class="md:min-w-44 md:px-2.5 md:py-2 [overflow-wrap:anywhere]" on:mouseenter=move |e| xem.vao(dau, &e) on:mousemove=move |e| xem.di(&e) on:mouseleave=move |_| xem.ra()><b class="font-semibold">{v.ten.clone()}</b><span class="block text-xs text-ui-muted">{format!("{} · {}", v.ma, ten_cach(&v.cach))}</span></td>
            <td class="px-2.5 py-2 max-md:hidden">{v.dvt.clone()}</td>
            <td class=format!("{O_KIEM} tabular-nums") data-nhan="Đầu tháng">{v.truoc.map(viet_so)}</td>
            <td class=format!("{O_KIEM} tabular-nums") data-nhan="Nhập">{viet_so(v.nhap)}</td>
            <td class=format!("{O_KIEM} tabular-nums") data-nhan="Xuất">{viet_so(v.xuat)}</td>
            <td class=format!("{O_KIEM} tabular-nums font-semibold") data-nhan="Theo sổ">{move || d.with(|d| d.theo_so.map(viet_so).unwrap_or_else(|| "Chưa có".into()))}</td>
            <td class=O_KIEM data-nhan=format!("Đếm được ({})", v.dvt)>{dem}</td>
            <td class=format!("{O_KIEM} max-md:has-[span]:flex max-md:hidden") data-nhan="Lệch">{lech}</td>
            <td class=O_KIEM data-nhan="Tình trạng">{tinh_trang}</td>
            <td class=format!("{O_KIEM} text-ui-ink-2") data-nhan="Người kiểm">{move || d.with(|d| [d.nguoi.clone(), d.luc.clone()].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(" · "))}</td>
        </tr>
    }
}
