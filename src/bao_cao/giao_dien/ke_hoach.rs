//! Kế hoạch kỳ tiếp: chọn việc từ các thẻ, tự gõ thêm, sửa từng việc trên slide.

use leptos::prelude::*;
use leptos::task::spawn_local;

use super::chung::*;
use super::trang_thai::Soan;
use crate::bao_cao::api::{baocao_ke_hoach, NhomViec};
use crate::bao_cao::kieu::*;
use crate::components::toast::Toasts;
use crate::components::ui::{err_text, Dialog, DialogSize};

const O_VIEC: &str = "h-9 w-full rounded-lg border border-ui-line-strong bg-ui-surface px-2.5 text-sm text-ui-ink";

/// Các việc trên một slide kế hoạch.
#[component]
pub fn CacViec(soan: Soan, id: u32) -> impl IntoView {
    let so = Memo::new(move |_| soan.lay(id, |s| s.viec.len()));
    let mo = RwSignal::new(false);
    // Slide đã đủ việc thì sang slide mới ngay sau
    let them_viec = move |_| {
        if so.get_untracked() < VIEC_MOT_SLIDE {
            return soan.sua(id, |s| s.viec.push(Default::default()));
        }
        let mut moi = 0;
        soan.noi.update(|n| {
            let Some(i) = n.slide.iter().position(|s| s.id == id) else { return };
            moi = n.id_moi();
            let s = Slide { id: moi, tieu_de: format!("{} (tiếp)", n.slide[i].tieu_de), viec: vec![Default::default()], anh: vec![], ..n.slide[i].clone() };
            n.slide.insert(i + 1, s);
        });
        soan.chon.set(moi);
    };
    let o = move |i: usize, ten: &'static str, lay: fn(&mut ViecKH) -> &mut String| {
        view! {
            <input class=O_VIEC placeholder=ten aria-label=ten maxlength="160" prop:value=move || soan.lay(id, |s| s.viec.get(i).map(|v| lay(&mut v.clone()).clone()).unwrap_or_default()) on:input=move |e| { let v = event_target_value(&e); soan.sua(id, |s| if let Some(x) = s.viec.get_mut(i) { *lay(x) = v }) } />
        }
    };
    view! {
        <div data-testid="cac-viec">
            <div class="mb-1 flex items-center gap-2">
                <span class="mr-auto text-xs font-medium text-ui-ink-3">{format!("Việc (tối đa {VIEC_MOT_SLIDE} mỗi slide)")}</span>
                {move || soan.lay(id, |s| s.xem_lai).then(|| view! { <button type="button" class="h-7 rounded-full bg-ui-warn-bg px-2.5 text-xs font-semibold text-ui-warn-ink" on:click=move |_| soan.sua(id, |s| s.xem_lai = false)>"Cần xem lại · Đã xem"</button> })}
            </div>
            <div class="flex flex-col gap-2">
                {move || (0..so.get()).map(|i| view! {
                    <div class="flex flex-col gap-1.5 rounded-lg border border-ui-line p-2">
                        <div class="flex gap-1.5">{o(i, "Việc", |v| &mut v.viec)}<button type="button" class="size-9 shrink-0 rounded-lg border border-ui-line-strong text-ui-count-3-ink" aria-label="Bỏ việc này" on:click=move |_| soan.sua(id, |s| if i < s.viec.len() { s.viec.remove(i); })>"×"</button></div>
                        <div class="grid grid-cols-2 gap-1.5">{o(i, "Thời gian", |v| &mut v.luc)}{o(i, "Phụ trách", |v| &mut v.ai)}</div>
                        {o(i, "Ghi chú", |v| &mut v.ghi)}
                    </div>
                }).collect_view()}
                <div class="flex flex-wrap gap-2">
                    <button type="button" class=NUT_NHO disabled=move || { so.get() >= VIEC_MOT_SLIDE && soan.noi.with(|n| n.slide.len() >= SLIDE_TOI_DA) } data-testid="them-viec" on:click=them_viec>"+ Thêm việc"</button>
                    <button type="button" class=NUT_NHO data-testid="chon-viec" on:click=move |_| mo.set(true)>"Chọn việc từ các thẻ"</button>
                </div>
            </div>
            {move || mo.get().then(|| view! { <HopKeHoach soan slide=id on_dong=Callback::new(move |_| mo.set(false)) /> })}
        </div>
    }
}

/// Chọn việc của kỳ tiếp. Có `slide` thì thêm vào slide đó, đầy thì sang slide mới ngay sau.
#[component]
pub fn HopKeHoach(soan: Soan, on_dong: Callback<()>, #[prop(optional)] slide: Option<u32>) -> impl IntoView {
    let toasts = expect_context::<Toasts>();
    let ky = soan.noi.with_untracked(|n| n.ky);
    let ds = RwSignal::new(None::<Result<Vec<NhomViec>, String>>);
    let chon = RwSignal::new(Vec::<(usize, usize)>::new());
    spawn_local(async move {
        let r = baocao_ke_hoach(ky).await.map_err(|e| err_text(&e));
        ds.try_set(Some(r));
    });
    // Việc đã có trong báo cáo thì đánh dấu, không chọn lại
    let da_co = StoredValue::new(soan.noi.with_untracked(|n| n.slide.iter().flat_map(|s| s.viec.iter().map(|v| (v.bo.clone(), v.viec.clone(), v.luc.clone()))).collect::<Vec<_>>()));
    let co_roi = move |v: &ViecKH| da_co.with_value(|d| d.iter().any(|x| x.0 == v.bo && x.1 == v.viec && x.2 == v.luc));
    let dua_vao = move |viec: Vec<ViecKH>| {
        let so = viec.len();
        let mut dau = 0;
        let mut thieu = false;
        soan.noi.update(|n| {
            let cu = slide.and_then(|id| n.slide.iter().position(|s| s.id == id));
            let mut viec = viec;
            let (nen, mut i) = match cu {
                Some(i) => {
                    let s = &mut n.slide[i];
                    let cho = VIEC_MOT_SLIDE.saturating_sub(s.viec.len()).min(viec.len());
                    s.viec.extend(viec.drain(..cho));
                    dau = s.id;
                    (Slide { tieu_de: format!("{} (tiếp)", s.tieu_de), xem_lai: false, anh: vec![], ..s.clone() }, i + 1)
                }
                None => (Slide { tieu_de: ten_ke_hoach(ky), ..Default::default() }, n.slide.len()),
            };
            if cu.is_some() && viec.is_empty() {
                return;
            }
            for mut s in slide_ke_hoach(&nen, viec) {
                if n.slide.len() >= SLIDE_TOI_DA {
                    thieu = true;
                    break;
                }
                s.id = n.id_moi();
                dau = s.id;
                n.slide.insert(i, s);
                i += 1;
            }
        });
        soan.chon.set(dau);
        if thieu {
            toasts.push(false, format!("Báo cáo đã đủ {SLIDE_TOI_DA} slide, còn việc chưa đưa vào được."));
        } else if so > 0 {
            toasts.push(true, format!("Đã thêm {so} việc vào kế hoạch"));
        }
        on_dong.run(());
    };
    let lay = move |_| {
        let mut c = chon.get_untracked();
        c.sort_unstable();
        dua_vao(ds.with_untracked(|d| d.iter().flatten().next().map(|v| c.iter().filter_map(|(i, j)| v.get(*i)?.viec.get(*j).cloned()).collect()).unwrap_or_default()));
    };
    view! {
        <Dialog title=format!("Kế hoạch {}", ky.sau().ten()) on_close=on_dong size=DialogSize::Wide>
            <div class="flex flex-col gap-3 p-4 md:p-5">
                <div class="flex max-h-[60dvh] flex-col gap-3 overflow-y-auto" data-testid="nhom-viec">
                    {move || match ds.get() {
                        None => view! { <p class="m-0 text-sm text-ui-muted">"Đang đọc việc của kỳ tiếp…"</p> }.into_any(),
                        Some(Err(e)) => view! { <p class="m-0 text-sm text-ui-count-3-ink">{e}</p> }.into_any(),
                        Some(Ok(v)) if v.is_empty() => view! { <p class="m-0 text-sm text-ui-muted">{format!("Các thẻ chưa có việc nào của {}.", ky.sau().ten())}</p> }.into_any(),
                        Some(Ok(v)) => v.into_iter().enumerate().map(|(i, n)| view! { <MotNhom i n chon co_roi=Callback::new(move |v: ViecKH| co_roi(&v)) /> }).collect_view().into_any(),
                    }}
                </div>
                <div class="flex justify-end gap-2">
                    {slide.is_none().then(|| view! { <button type="button" class=NUT_PHU data-testid="tu-go" on:click=move |_| dua_vao(vec![Default::default()])>"Tự gõ kế hoạch"</button> })}
                    <button type="button" class=NUT_CHINH disabled=move || chon.with(Vec::is_empty) data-testid="dua-viec" on:click=lay>{move || format!("Thêm {} việc", chon.with(Vec::len))}</button>
                </div>
            </div>
        </Dialog>
    }
}

/// Một nhóm việc: tick cả nhóm, hiện trước vài việc đầu.
#[component]
fn MotNhom(i: usize, n: NhomViec, chon: RwSignal<Vec<(usize, usize)>>, co_roi: Callback<ViecKH, bool>) -> impl IntoView {
    const DAU: usize = 5;
    let mo = RwSignal::new(false);
    let tong = n.viec.len();
    let cu: Vec<bool> = n.viec.iter().map(|v| co_roi.run(v.clone())).collect();
    let moi: Vec<usize> = (0..tong).filter(|j| !cu[*j]).collect();
    let (so_moi, viec) = (moi.len(), StoredValue::new(n.viec.into_iter().zip(cu).collect::<Vec<_>>()));
    let da = move || chon.with(|c| c.iter().filter(|x| x.0 == i).count());
    view! {
        <section class="rounded-lg border border-ui-line">
            <label class="flex cursor-pointer items-center gap-2 border-b border-ui-line bg-ui-chip-soft px-3 py-2 text-sm font-bold">
                <input type="checkbox" class="size-4" disabled=so_moi == 0 prop:checked=move || { so_moi > 0 && da() == so_moi } on:change=move |e| { let v = event_target_checked(&e); chon.update(|c| { c.retain(|x| x.0 != i); if v { c.extend(moi.iter().map(|j| (i, *j))); } }) } />
                <span class="mr-auto">{n.ten}</span>
                <span class="text-xs font-normal text-ui-muted">{format!("{tong} việc")}</span>
            </label>
            {(!n.loi.is_empty()).then(|| view! { <p class="m-0 px-3 py-2 text-sm text-ui-count-3-ink">{n.loi}</p> })}
            <ul class="m-0 flex list-none flex-col p-0">
                {move || viec.with_value(|v| v.iter().take(if mo.get() { tong } else { DAU }).cloned().enumerate().map(|(j, (v, cu))| view! {
                    <li><label class="flex cursor-pointer items-center gap-2 px-3 py-1.5 text-sm hover:bg-ui-chip-soft">
                        <input type="checkbox" class="size-4 shrink-0" disabled=cu prop:checked=move || cu || chon.with(|c| c.contains(&(i, j))) on:change=move |e| { let v = event_target_checked(&e); chon.update(|c| { c.retain(|x| *x != (i, j)); if v { c.push((i, j)); } }) } />
                        <span class="min-w-0 flex-1 truncate">{v.viec}</span>
                        <span class="shrink-0 text-xs text-ui-muted">{[v.luc, v.ai, v.ghi].into_iter().filter(|x| !x.is_empty()).collect::<Vec<_>>().join(" · ")}</span>
                        {cu.then(|| view! { <span class="shrink-0 rounded-full bg-ui-accent-bg px-2 text-xs text-ui-accent">"Đã có"</span> })}
                    </label></li>
                }).collect_view())}
            </ul>
            {(tong > DAU).then(|| view! { <button type="button" class=format!("{NUT_NHO} m-2") on:click=move |_| mo.update(|m| *m = !*m)>{move || if mo.get() { "Ẩn bớt ▴".to_string() } else { format!("Hiện {} việc khác ▾", tong - DAU) }}</button> })}
        </section>
    }
}
