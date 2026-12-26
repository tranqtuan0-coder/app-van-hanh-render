//! Trang Tổng quan Năng Lượng (`/nang-luong/tong-quan`, bản vẽ `NangLuong`, `MobileNangLuong`).

use leptos::prelude::*;

use super::so_sanh::{chenh_text, dong_trung_binh, nguoi_nhap};
use super::SoSanhText;
use crate::components::ui::{chu_thich_muc, mau_theo_ten, overview_page, use_period_query, BlockGrid, Muc, NutAnHien, SectionCard, APP_FRAME, APP_STRIP};
use crate::nang_luong::api::{nangluong_overview, BatThuong, BieuDo, Dong, KieuBatThuong, OSo, SoSanh, TongQuan};
use crate::nang_luong::cot::So;
use crate::nang_luong::logic::{tron, viet_so};

/// Biểu đồ nào đang mở. Nằm ở thân trang nên đổi kỳ không làm biểu đồ đang mở bị thu lại; mở trang thì thu gọn hết.
#[derive(Clone, Copy)]
struct DangMo([RwSignal<bool>; 4], RwSignal<bool>);

#[component]
pub fn TongQuanPage() -> impl IntoView {
    let query = use_period_query();
    provide_context(DangMo(std::array::from_fn(|_| RwSignal::new(false)), RwSignal::new(false)));
    let data = Resource::new(move || query.get(), |q| nangluong_overview(q.ky.map(|k| k.param()), q.nam));
    overview_page("nangluong", data, body)
}

fn body(d: TongQuan) -> AnyView {
    if !d.co_nguon && d.o_so.iter().all(|o| o.gia_tri.is_none()) {
        return view! { <p class="m-0 rounded-xl border border-ui-line bg-ui-surface p-8 text-center text-sm text-ui-muted">"Chưa có số liệu"</p> }.into_any();
    }
    let DangMo(mo, mo_bat_thuong) = expect_context::<DangMo>();
    view! {
        <div class="grid grid-cols-1 gap-2 sm:grid-cols-2 md:gap-3 lg:grid-cols-[repeat(3,minmax(0,1fr))]">{d.o_so.into_iter().map(o_so).collect_view()}</div>
        {(!d.bat_thuong.is_empty()).then(|| khung_bat_thuong(d.bat_thuong, &d.ky, mo_bat_thuong))}
        <BlockGrid>{d.bieu_do.into_iter().zip(mo).map(|(b, mo)| bieu_do(b, mo)).collect_view()}</BlockGrid>
    }
    .into_any()
}

fn o_so(o: OSo) -> impl IntoView {
    let mau = mau_theo_ten(&o.ten);
    let so = if o.don_vi == "đ" { So::Tien } else { So::Luong };
    let don_vi = o.don_vi.clone();
    let dong = |s: SoSanh| match s.phan_tram {
        None => view! { <span class="text-ui-muted">{format!("Chưa có số liệu {} để so", s.voi)}</span> }.into_any(),
        Some(_) => {
            let thieu = if s.thieu > 0 { format!(" ({} thiếu {} ngày)", s.voi, s.thieu) } else { String::new() };
            let chenh = s.chenh.filter(|c| *c != 0.0).map(|c| format!(" ({}{} {don_vi})", if c > 0.0 { "+" } else { "" }, viet_so(tron(c), so)));
            view! { <span><SoSanhText phan_tram=s.phan_tram />{chenh}{format!(" so với {}", s.voi)}<span class="text-xs text-ui-muted">{thieu}</span></span> }.into_any()
        }
    };
    let gia_tri = match o.gia_tri {
        Some(v) => view! { <span class="text-2xl font-bold leading-[1.1] md:text-[1.75rem]">{viet_so(v, so)}" "<span class="text-sm font-medium text-ui-ink-3">{o.don_vi}</span></span> }.into_any(),
        None => view! { <span class="text-sm text-ui-muted">"Chưa có số liệu"</span> }.into_any(),
    };
    view! {
        <div class=format!("flex min-w-0 flex-col {APP_FRAME} {mau}")>
            <span class=format!("px-3.5 py-2 text-sm font-semibold md:px-[1.125rem] {APP_STRIP}")>{o.ten}</span>
            <div class="flex flex-col gap-1.5 px-3.5 py-3 md:px-[1.125rem]">
            {gia_tri}
            {(o.gia_tri.is_some() && o.thieu > 0).then(|| view! { <span class="text-xs text-ui-warn-ink">{format!("Kỳ này thiếu số liệu {} ngày", o.thieu)}</span> })}
            {o.gia_tri.is_some().then(|| view! { <span class="flex flex-col gap-0.5 text-sm text-ui-ink-2">{dong(o.ky_truoc)}{dong(o.nam_truoc)}</span> })}
            </div>
        </div>
    }
}

/// Nhãn của một dòng bất thường: chữ và mũi tên đi kèm màu.
fn nhan_kieu(k: KieuBatThuong) -> (&'static str, &'static str) {
    match k {
        KieuBatThuong::Cao => ("▲ Cao", "bg-ui-late-bg text-ui-late-ink"),
        KieuBatThuong::Thap => ("▼ Thấp", "bg-ui-low-bg text-ui-low-ink"),
        KieuBatThuong::Lech => ("≠ Lịch tiệc", "bg-ui-count-2-bg text-ui-count-2-ink"),
    }
}

/// Chỉ hiện khi có lỗi (bản vẽ `NangLuong_BatThuong`): hai nhóm Điện, Nước. Bấm một dòng: mở trang số liệu của file, đúng tháng.
fn khung_bat_thuong(ds: Vec<BatThuong>, ky: &str, mo: RwSignal<bool>) -> impl IntoView {
    let ten = format!("⚠ {} dòng số liệu bất thường · {ky}", ds.len());
    let (dien, nuoc): (Vec<_>, Vec<_>) = ds.into_iter().partition(|b| b.dien);
    let nhom = StoredValue::new([("Điện", "sac-vang", dien), ("Nước", "sac-xanh-duong", nuoc)]);
    let mo_nhom = [RwSignal::new(true), RwSignal::new(true)];
    let cac_nhom = move || nhom.get_value().into_iter().zip(mo_nhom).filter(|(n, _)| !n.2.is_empty()).map(|((ten, sac, ds), mo)| nhom_bat_thuong(ten, sac, ds, mo)).collect_view();
    view! {
        <section class="rounded-xl border border-ui-count-3-ink/40 bg-ui-surface px-4 py-2.5" data-testid="bat-thuong">
            <div class="flex items-center justify-between gap-2">
                <h2 class="m-0 text-sm font-semibold text-ui-count-3-ink">{ten}</h2>
                <NutAnHien mo/>
            </div>
            {move || mo.get().then(|| view! { <div class="mt-2 flex flex-col gap-3 text-[0.8125rem]">{cac_nhom()}</div> })}
        </section>
    }
}

fn nhom_bat_thuong(ten: &'static str, sac: &'static str, ds: Vec<BatThuong>, mo: RwSignal<bool>) -> impl IntoView {
    let dem = [KieuBatThuong::Cao, KieuBatThuong::Thap, KieuBatThuong::Lech].map(|k| (k, ds.iter().filter(|b| b.kieu == k).count()));
    let ds = StoredValue::new(ds);
    let nhan = |k: KieuBatThuong, chu: String| view! { <span class=format!("justify-self-start whitespace-nowrap rounded-md px-2 py-0.5 text-xs font-bold {}", nhan_kieu(k).1)>{chu}</span> };
    let bang = move || {
        ds.get_value()
            .into_iter()
            .map(|b| {
                let href = format!("/nang-luong/{}?ky={}&nam={}", b.slug, b.ky, b.nam);
                view! {
                    <li class="border-t border-ui-line-soft first:border-t-0">
                        <a href=href class="noi-3d nen grid grid-cols-[5.5rem_minmax(0,1fr)_auto] items-center gap-x-3 gap-y-0.5 px-3 py-2 text-ui-ink no-underline lg:grid-cols-[5.5rem_8rem_6rem_minmax(0,1fr)_minmax(0,12.5rem)]">
                            <span class="tabular-nums">{b.ngay}</span>
                            <span class="font-semibold">{b.ten}</span>
                            {nhan(b.kieu, nhan_kieu(b.kieu).0.into())}
                            <span class="col-span-3 min-w-0 [overflow-wrap:anywhere] lg:col-span-1">{b.loi}</span>
                            <span class="col-span-3 min-w-0 text-ui-muted [overflow-wrap:anywhere] empty:hidden lg:col-span-1 lg:text-right">{(!b.nguoi_nhap.is_empty()).then(|| nguoi_nhap(&b.nguoi_nhap))}</span>
                        </a>
                    </li>
                }
            })
            .collect_view()
    };
    view! {
        <div class=format!("overflow-hidden rounded-lg border border-(--app) {sac}") data-testid="nhom-bat-thuong">
            <div class="flex flex-wrap items-center gap-2 bg-(--app-bg) px-3 py-1.5">
                <h3 class="m-0 mr-1 text-sm font-bold text-ui-ink">{format!("{ten} · {} dòng", ds.with_value(Vec::len))}</h3>
                {dem.into_iter().filter(|x| x.1 > 0).map(|(k, n)| nhan(k, format!("{} {n}", nhan_kieu(k).0))).collect_view()}
                <span class="ml-auto"><NutAnHien mo/></span>
            </div>
            {move || mo.get().then(|| view! { <ul class="m-0 list-none p-0">{bang()}</ul> })}
        </div>
    }
}

fn bieu_do(b: BieuDo, mo: RwSignal<bool>) -> impl IntoView {
    let (ten, pham_vi) = (b.ten.clone(), b.pham_vi.clone());
    view! {
        <SectionCard title=ten scope=pham_vi action=view! { <NutAnHien mo/> }.into_any()>
            {move || mo.get().then(|| view! { <div class="px-4 pb-4 pt-3 md:px-5 md:pb-5">{thanh(&b)}</div> })}
        </SectionCard>
    }
}

fn thanh(b: &BieuDo) -> AnyView {
    let lon_nhat = b.dong.iter().map(|d| if let Dong::So { gia_tri, .. } = d { *gia_tri } else { 0.0 }).fold(0.0_f64, f64::max);
    let don_vi = b.don_vi.clone();
    let co_so = b.dong.iter().any(|d| matches!(d, Dong::So { .. }));
    // Nhãn "Tháng 12" của kỳ quý rộng hơn "01/12"
    let luoi = if b.dong.iter().any(|d| matches!(d, Dong::So { nhan, .. } | Dong::Trong { nhan } if nhan.starts_with('T'))) {
        "grid-cols-[3.875rem_minmax(0,1fr)_max-content] md:grid-cols-[3.875rem_minmax(0,1fr)_5.5rem_8.5rem]"
    } else {
        "grid-cols-[2.75rem_3.5rem_minmax(0,1fr)_max-content] md:grid-cols-[2.75rem_3.5rem_minmax(0,1fr)_5rem_7rem]"
    };
    let dong = b
        .dong
        .iter()
        .cloned()
        .map(|d| match d {
            Dong::So { nhan, loai, gia_tri, muc, hom_nay, bat_thuong } => {
                let chu = format!("{} {don_vi}", viet_so(gia_tri, So::Luong));
                let rong = if lon_nhat > 0.0 { (gia_tri.max(0.0) * 100.0 / lon_nhat * 10.0).round() / 10.0 } else { 0.0 };
                let dam = if hom_nay { "font-bold text-ui-ink" } else { "" };
                let mau = match muc.filter(|m| *m > 0.0) {
                    _ if bat_thuong => Muc::Cao.mau_thanh(),
                    Some(m) => Muc::theo_trung_binh(gia_tri, m).mau_thanh(),
                    None => "bg-ui-line-strong",
                };
                let mau_so = if bat_thuong { "font-bold text-ui-count-3-ink" } else { "" };
                let tb = muc.map(|m| format!(", trung bình {} {don_vi}", viet_so(tron(m), So::Luong))).unwrap_or_default();
                let mo_ta = format!("{nhan} {loai}: {chu}{tb}{}", if bat_thuong { " (bất thường)" } else { "" });
                let thang = nhan.starts_with('T');
                view! {
                    <li class=format!("noi-3d nen -mx-2 grid {luoi} items-center gap-2 px-2 py-0.5 {dam}") title=mo_ta>
                        <span class=if hom_nay { "" } else { "text-ui-muted" }>{nhan}</span>
                        {(!thang).then(|| view! { <span class="truncate text-ui-muted">{loai}</span> })}
                        <span class="h-3.5 overflow-hidden rounded-[3px] bg-ui-chip-soft"><span class=format!("thanh-3d block h-full rounded-[3px] {mau}") style=format!("width: {rong}%")></span></span>
                        <span class=format!("min-w-[4.875rem] text-right tabular-nums {mau_so}")>{bat_thuong.then_some("⚠ ")}{chu}</span>
                        <span class="col-span-full -mt-1 text-right tabular-nums empty:hidden md:col-span-1 md:mt-0">{chenh_text(gia_tri, muc)}</span>
                    </li>
                }
                .into_any()
            }
            Dong::Trong { nhan } => view! { <li class="text-ui-muted">{format!("{nhan}: chưa có số liệu")}</li> }.into_any(),
        })
        .collect_view();
    let tb = dong_trung_binh(&b.trung_binh, &b.don_vi);
    if co_so { view! { <div class="mb-2.5">{tb}</div>{chu_thich_muc(["Dưới trung bình", "Trên trung bình", "Cao, từ 1,5 lần trung bình · ⚠ Bất thường"])}<ul class="m-0 flex list-none flex-col gap-0.5 p-0 text-xs">{dong}</ul> }.into_any() } else { view! { <p class="m-0 text-sm text-ui-muted">"Chưa có số liệu"</p> }.into_any() }
}
