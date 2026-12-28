//! Bước 3: giống, gần giống, chỉ có ở một bên; người dùng quyết từng dòng gần giống.

use leptos::prelude::*;

use super::*;
use crate::components::ui::{NutAnHien, PhanTrang, StatTile};

#[component]
pub(super) fn SoSanh(p: Phien, ctx: Ctx) -> impl IntoView {
    let p = StoredValue::new(p);
    // 0 đang tải, 1 lỗi, 2 chưa đủ cột, 3 có bảng: chỉ dựng lại khi đổi giữa các trạng thái này
    let tt = Memo::new(move |_| ctx.bang_so.with(|b| match b { None => 0, Some(Err(_)) => 1, Some(Ok(b)) if !b.s.du => 2, _ => 3 }));
    view! {
        <div class="flex flex-col gap-3" data-testid="buoc-3">
            <ChonPhu p=p.get_value() ctx=ctx />
            {move || match tt.get() {
                0 => view! { <TableSkeleton /> }.into_any(),
                1 => view! { <ErrorNotice title="Không so sánh được." message=ctx.bang_so.with(|b| match b { Some(Err(m)) => m.clone(), _ => String::new() }) /> }.into_any(),
                2 => thieu("Chưa khớp đủ cột để nhận ra từng món. Quay lại bước Khớp cột."),
                _ => view! { <Xem p=p.get_value() ctx=ctx /> }.into_any(),
            }}
        </div>
    }
}

#[component]
fn Xem(p: Phien, ctx: Ctx) -> impl IntoView {
    let mo = ctx.mo_so;
    let p = StoredValue::new(p);
    let b = Memo::new(move |truoc: Option<&SoHien>| ctx.bang_so.with(|b| match b { Some(Ok(b)) => Some(b.clone()), _ => None }).or_else(|| truoc.cloned()).unwrap_or_default());
    let nhom = Memo::new(move |_| b.with(|b| b.xem.nhom));
    let dem = Memo::new(move |_| b.with(|b| (b.s.dem, b.s.chua_duyet)));
    let tong = Memo::new(move |_| b.with(|b| b.s.tong));
    let ly_do = Memo::new(move |_| b.with(|b| b.s.ly_do.clone()));
    let co_sl = Memo::new(move |_| b.with(|b| b.s.sl.is_some()));
    let xem = Memo::new(move |_| b.with(|b| b.xem.clone()));
    let o = NhomXem::ALL.into_iter().enumerate().map(|(i, n)| {
        view! {
            <button type="button" class=move || format!("cursor-pointer rounded-xl border-0 bg-transparent p-0 text-left text-ui-ink {}", if n == nhom.get() { "ring-2 ring-ui-accent-2 ring-offset-2" } else { "" }) aria-pressed=move || (n == nhom.get()).to_string() data-testid="o-nhom"
                on:click=move |_| { mo.set(true); if ctx.loc.with_untracked(|l| l.nhom != n) { ctx.loc.update(|l| { l.nhom = n; l.trang = 1; l.ly_do.clear(); }) } }>
                {move || {
                    let (d, chua) = dem.get();
                    let ten = if n == NhomXem::GanGiong && chua > 0 { format!("{} · còn {chua} chưa duyệt", n.ten()) } else { n.ten().to_string() };
                    view! { <StatTile label=ten value=d[i] as i64 class="h-full" /> }
                }}
            </button>
        }
    }).collect_view();
    view! {
        {move || co_sl.get().then(|| view! { <SoLuong b=b ctx=ctx /> })}
        <div class="grid grid-cols-4 gap-3">{o}</div>
        <section class=KHUNG>
            <div class="flex flex-wrap items-center justify-between gap-2">
                <div class="flex items-center gap-2"><h2 class=H2>{move || format!("{} {}", nhom.get().ten(), tong.get())}</h2><NutAnHien mo=mo /></div>
                {move || (nhom.get() == NhomXem::GanGiong).then(|| view! {
                    <div class="flex flex-wrap items-center gap-1.5">
                        <select class=format!("{CHON} max-w-[24rem]!") aria-label="Lý do" on:change=move |ev| ctx.loc.update(|l| { l.ly_do = event_target_value(&ev); l.trang = 1; })>
                            <option value="">"Lý do: tất cả"</option>
                            {move || { let dang = ctx.loc.with_untracked(|l| l.ly_do.clone()); ly_do.get().into_iter().map(|t| { let c = t == dang; view! { <option value=t.clone() selected=c>{t.clone()}</option> } }).collect_view() }}
                        </select>
                        <button type="button" class=NUT_PHU disabled=move || dem.get().1 == 0 data-testid="duyet-het" on:click=move |_| ctx.lenh(Lenh::QuyetHet(b.with_untracked(|b| b.xem.phu.clone()), ctx.loc.with_untracked(|l| l.ly_do.clone())))>"Cùng món hết nhóm đang lọc"</button>
                    </div>
                })}
            </div>
            <Show when=move || mo.get()>
                {move || view! { <BangDong b=b xem=xem.get() p=p.get_value() ctx=ctx /> }}
                {move || view! { <PhanTrang trang=ctx.loc.with(|l| l.trang.max(1)) as i64 tong=tong.get().div_ceil(MOI_TRANG) as i64 on_toi=Callback::new(move |t: i64| ctx.loc.update(|l| l.trang = t.max(1) as usize)) /> }}
            </Show>
        </section>
        {tiep(4)}
    }
}

/// Các ô của một dòng: ô đầu là tên, các ô sau nhỏ hơn; ô khác nhau tô vàng.
fn mot_ben(o: &[String], khac: &[bool]) -> AnyView {
    if o.iter().all(String::is_empty) {
        return view! { <span class="text-ui-muted">"—"</span> }.into_any();
    }
    let chu = |i: usize| {
        let k = khac.get(i).copied().unwrap_or(false);
        let s = if o[i].is_empty() && k { "trống".to_string() } else { o[i].clone() };
        if k { view! { <mark class="rounded-[3px] bg-[#ffe08a] px-0.5 text-ui-ink">{s}</mark> }.into_any() } else { s.into_any() }
    };
    let sau = (1..o.len()).filter(|&i| !o[i].is_empty() || khac.get(i).copied().unwrap_or(false)).map(|i| view! { <span>{chu(i)}</span> }).collect_view();
    view! { <div>{chu(0)}</div><div class="flex flex-wrap gap-x-2 text-xs text-ui-muted">{sau}</div> }.into_any()
}

/// Một bên ghi tổng, một bên ghi từng món: mỗi dòng tổng có đủ số món không, là những ID nào.
#[component]
fn SoLuong(b: Memo<SoHien>, ctx: Ctx) -> impl IntoView {
    let mo = ctx.mo_sl;
    let s = Memo::new(move |_| b.with(|b| b.s.sl.clone()).unwrap_or_default());
    let loc = move || ctx.loc.with(|l| l.sl);
    let o = SO_LUONG.into_iter().enumerate().map(|(i, t)| view! {
        <button type="button" data-testid="o-so-luong" aria-pressed=move || (loc() == Some(i)).to_string() class=move || format!("cursor-pointer rounded-xl border-0 bg-transparent p-0 text-left text-ui-ink {}", if loc() == Some(i) { "ring-2 ring-ui-accent-2 ring-offset-2" } else { "" })
            on:click=move |_| { mo.set(true); ctx.loc.update(|l| { l.sl = if l.sl == Some(i) { None } else { Some(i) }; l.sl_trang = 1; }) }>
            {move || view! { <StatTile label=t value=s.with(|s| s.dem[i]) as i64 class="h-full" /> }}
        </button>
    }).collect_view();
    let mot = |d: DongSl| {
        let so = |x: f64| if x.fract() == 0.0 { format!("{x:.0}") } else { x.to_string().replace('.', ",") };
        let (mau, chu) = match d.lech {
            None => (VANG, SO_LUONG[3].to_string()),
            Some(l) if l < 0.0 => (DO, format!("Thiếu {}", so(-l))),
            Some(l) if l > 0.0 => (VANG, format!("Dư {}", so(l))),
            Some(_) => (XANH, SO_LUONG[0].to_string()),
        };
        view! { <tr data-testid="dong-so-luong">
            <td class=TD>{mot_ben(&d.ten, &[])}</td>
            <td class=format!("{TD} font-semibold")>{o_chu(&d.ghi)}</td>
            <td class=format!("{TD} font-semibold")>{d.co}{(d.cho > 0).then(|| view! { <div class="text-xs font-normal text-ui-muted">{format!("chờ duyệt {}", d.cho)}</div> })}</td>
            <td class=TD><span class=format!("{NHAN} {mau}")>{chu}</span></td>
            <td class=format!("{TD} max-w-[32rem]")>{d.mon.iter().filter(|m| !m.is_empty()).cloned().collect::<Vec<_>>().join(" · ")}</td>
        </tr> }
    };
    view! {
        <section class=KHUNG data-testid="so-luong">
            <div class="flex flex-wrap items-center gap-2">
                <h2 class=H2>{move || s.with(|s| format!("Đối chiếu số lượng: bảng tổng ghi {}, bảng chi tiết có {}", s.tong_ghi, s.tong_co))}</h2><NutAnHien mo=mo />
            </div>
            <div class="grid grid-cols-4 gap-3">{o}</div>
            <Show when=move || mo.get()>
                <div class="bang-cuon overflow-x-auto"><table class=BANG>
                    {move || dau_bang(vec!["Dòng của bảng tổng".into(), "Số lượng ghi".into(), "Số món có".into(), "Kết quả".into(), s.with(|s| format!("Các món ({})", s.cot_mon))])}
                    <tbody><For each=move || s.with(|s| s.dong.clone()) key=|d| format!("{d:?}") children=mot /></tbody>
                </table></div>
                {move || view! { <PhanTrang trang=ctx.loc.with(|l| l.sl_trang.max(1)) as i64 tong=s.with(|s| s.tong.div_ceil(MOI_TRANG)) as i64 on_toi=Callback::new(move |t: i64| ctx.loc.update(|l| l.sl_trang = t.max(1) as usize)) /> }}
            </Show>
        </section>
    }
}

/// Phần của dòng không đổi khi bấm nút, dùng làm khóa: quyết xong thì dòng đứng yên, chỉ nút đổi màu.
fn khoa_dong(d: &DongSo) -> String {
    format!("{:?}", DongSo { quyet: None, them: false, ..d.clone() })
}

#[component]
pub(super) fn BangDong(#[prop(into)] b: Signal<SoHien>, xem: DangXem, p: Phien, ctx: Ctx) -> impl IntoView {
    let DangXem { phu, nhom, .. } = xem;
    let ten = |id: &str| p.nguon.iter().find(|n| n.id == id).map(|n| n.ten.clone()).unwrap_or_default();
    let (ten_a, ten_b) = (format!("{}{CAN_DIEN}", ten(&p.chinh)), format!("{} (dữ liệu)", ten(&phu)));
    let phu = StoredValue::new(phu);
    let quyet = move |d: usize, q: Option<Quyet>| ctx.lenh(Lenh::Quyet(phu.get_value(), d, q));
    let cot = StoredValue::new(match nhom {
        NhomXem::ChiChinh => vec![ten_a],
        NhomXem::ChiPhu => vec!["Thêm".into(), ten_b, "Thật ra là món có sẵn".into()],
        NhomXem::Giong => vec![ten_a, ten_b, String::new()],
        NhomXem::GanGiong => vec![ten_a, ten_b, "Lý do".into(), "Quyết định".into()],
    });
    let mot_dong = move |d: DongSo| {
        let dp = d.dong_phu.unwrap_or_default();
        let (cp, cc) = (d.dong_phu, d.dong_chinh);
        let dau = (d.quyet, d.them);
        let nay = Memo::new(move |truoc: Option<&(Option<Quyet>, bool)>| b.with(|b| b.s.dong.iter().find(|x| x.dong_phu == cp && x.dong_chinh == cc).map(|x| (x.quyet, x.them))).or(truoc.copied()).unwrap_or(dau));
        let chon_khac = |nhan: &'static str| {
            let ds = d.goi_y.clone();
            (!ds.is_empty()).then(|| view! {
                <select class=CHON aria-label=nhan on:change=move |ev| if let Ok(n) = event_target_value(&ev).parse() { quyet(dp, Some(Quyet::Cung(n))) }>
                    <option value="">{nhan}</option>
                    {ds.into_iter().map(|(n, t, phan)| view! { <option value=n.to_string()>{format!("{t} ({phan}%)")}</option> }).collect_view()}
                </select>
            })
        };
        let la_khac = move || nay.get().0 == Some(Quyet::Khac);
        let doi_khac = move |_| quyet(dp, if nay.get_untracked().0 == Some(Quyet::Khac) { None } else { Some(Quyet::Khac) });
        match nhom {
            NhomXem::ChiChinh => view! { <tr><td class=TD>{mot_ben(&d.chinh, &[])}</td>{cp.map(|_| view! { <td class=TD>{chon_khac("Chọn món")}</td> })}</tr> }.into_any(),
            // Dòng của bảng tổng số lượng: không phải một món để thêm
            NhomXem::ChiPhu if cp.is_none() => view! { <tr><td class=TD>"—"</td><td class=TD>{mot_ben(&d.phu, &[])}</td><td class=TD>"—"</td></tr> }.into_any(),
            NhomXem::ChiPhu => view! { <tr>
                <td class=format!("{TD} w-16")><input type="checkbox" class="size-4 accent-ui-accent-2" aria-label=format!("Thêm {}", d.phu.first().cloned().unwrap_or_default()) prop:checked=move || nay.get().1
                    on:change=move |ev| ctx.lenh(Lenh::Them(phu.get_value(), Some(dp), event_target_checked(&ev))) /></td>
                <td class=TD>{mot_ben(&d.phu, &[])}</td>
                <td class=TD>{chon_khac("Chọn món")}</td>
            </tr> }.into_any(),
            NhomXem::Giong => view! { <tr>
                <td class=TD>{mot_ben(&d.chinh, &d.khac)}</td><td class=TD>{mot_ben(&d.phu, &d.khac)}</td>
                <td class=format!("{TD} text-right")><button type="button" class=NUT_PHU on:click=doi_khac>{move || if la_khac() { "Đã để khác món · Bỏ" } else { "Thật ra khác món" }}</button></td>
            </tr> }.into_any(),
            NhomXem::GanGiong => {
                let la_cung = move || matches!(nay.get().0, Some(Quyet::Cung(_)));
                let n = d.dong_chinh;
                view! { <tr data-testid="dong-gan">
                    <td class=TD>{mot_ben(&d.chinh, &d.khac)}</td><td class=TD>{mot_ben(&d.phu, &d.khac)}</td>
                    <td class=TD><div class="flex flex-wrap gap-1">{d.ly_do.iter().map(|l| view! { <span class=format!("{NHAN} {VANG} whitespace-normal!")>{l.clone()}</span> }).collect_view()}</div></td>
                    <td class=TD><div class="flex flex-wrap items-center gap-1.5">
                        <button type="button" aria-pressed=move || la_cung().to_string() class=move || format!("{NUT_PHU} {}", if la_cung() { "border-ui-ok! bg-ui-ok! text-ui-surface! font-semibold" } else { "" }) disabled=n.is_none()
                            on:click=move |_| quyet(dp, if untrack(la_cung) { None } else { n.map(Quyet::Cung) })>"✓ Cùng món"</button>
                        <button type="button" aria-pressed=move || la_khac().to_string() class=move || format!("{NUT_PHU} {}", if la_khac() { "border-ui-bar-late! bg-ui-bar-late! text-ui-surface! font-semibold" } else { "" })
                            on:click=doi_khac>"✕ Khác món"</button>
                        {chon_khac("Chọn món khác")}
                    </div></td>
                </tr> }.into_any()
            }
        }
    };
    let trong = Memo::new(move |_| b.with(|b| b.s.dong.is_empty()));
    move || if trong.get() {
        view! { <p class="m-0 py-3 text-center text-[0.8125rem] text-ui-muted">"Không có dòng nào."</p> }.into_any()
    } else {
        view! { <div class="bang-cuon overflow-x-auto"><table class=BANG data-testid="bang-so">{dau_bang(cot.get_value())}<tbody>
            <For each=move || b.with(|b| b.s.dong.clone()) key=khoa_dong children=mot_dong />
        </tbody></table></div> }.into_any()
    }
}
