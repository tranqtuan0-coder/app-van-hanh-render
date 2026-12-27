//! Đổi nội dung một slide: chữ, nguồn, cách gộp, cách hiển thị, lọc, nhận xét.

use leptos::prelude::*;

use super::anh::CacAnh;
use super::ke_hoach::CacViec;
use super::chung::*;
use super::trang_thai::{AnhSlide, Soan};
use crate::bao_cao::ve::kieu_slide::KIEU;
use crate::bao_cao::kieu::*;

const O_NHO: &str = "h-9 w-full rounded-lg border border-ui-line-strong bg-ui-surface px-2.5 text-sm text-ui-ink";
const CHIP: &str = "h-8 whitespace-nowrap rounded-full border px-2.5 text-xs";

pub(super) fn chip(co: bool) -> String {
    format!("{CHIP} {}", if co { "border-ui-accent-2 bg-ui-accent-bg font-semibold text-ui-accent" } else { "border-ui-line-strong bg-ui-surface text-ui-ink" })
}

fn ds_bo(soan: Soan) -> Vec<(String, String)> {
    // Nguồn đã chọn ở bước 1 lên trước
    let nguon = soan.noi.with(|n| n.nguon.clone());
    let mut v = soan.bo.get();
    v.sort_by_key(|b| !nguon.contains(&b.khoa));
    v.into_iter().map(|b| (b.khoa, format!("{} · {}", b.ten_the, b.ten))).collect()
}

pub(super) fn ds_so(b: &Option<BoSo>) -> Vec<(String, String)> {
    let cot = b.iter().flat_map(|b| &b.cot).filter(|c| c.1 == LoaiCot::So).map(|c| (c.0.clone(), c.0.clone()));
    std::iter::once((String::new(), "Đếm số dòng".to_string())).chain(cot).collect()
}

fn ds_chia(b: &Option<BoSo>) -> Vec<(String, String)> {
    let mut v = ds_so(b);
    v[0].1 = "Chọn cột".into();
    v
}

fn ds_tinh() -> Vec<(String, String)> {
    TINH.iter().enumerate().skip(1).map(|(i, t)| (i.to_string(), t.1.to_string())).collect()
}

pub(super) fn tinh_so(t: Tinh) -> String {
    TINH.iter().position(|x| x.0 == t).unwrap_or(0).to_string()
}

pub(super) fn tinh_tu(v: &str) -> Tinh {
    v.parse::<usize>().ok().and_then(|i| TINH.get(i)).map_or(Tinh::Dem, |t| t.0)
}

#[component]
pub fn SuaSlide(soan: Soan, id: u32) -> impl IntoView {
    let hien = Memo::new(move |_| soan.noi.with(|n| n.tim(id).map_or(Hien::Bia, |s| s.hien)));
    view! {
        <div class="flex flex-col gap-3">
            <label class="block"><span class=NHAN>"Tiêu đề"</span><input class=O_NHO maxlength="120" prop:value=move || soan.lay(id, |s| s.tieu_de.clone()) on:input=move |e| soan.sua(id, |s| s.tieu_de = event_target_value(&e)) /></label>
            {move || match hien.get() {
                Hien::Bia => view! { <label class="block"><span class=NHAN>"Dòng phụ"</span><input class=O_NHO maxlength="200" prop:value=move || soan.lay(id, |s| s.phu.clone()) on:input=move |e| soan.sua(id, |s| s.phu = event_target_value(&e)) /></label><CacAnh soan id /><MauBia soan id /> }.into_any(),
                Hien::KeHoach => view! { <CacViec soan id /><CacAnh soan id /> }.into_any(),
                Hien::TruocSau => view! { <CacAnh soan id /><NhanXet soan id /> }.into_any(),
                Hien::OSo => view! { <CachHien soan id hien con=false /><CacO soan id /><NhanXet soan id /><CacAnh soan id /> }.into_any(),
                Hien::Nhieu => view! { <CachHien soan id hien con=false /><CacCon soan id /><CacO soan id hang=true /> }.into_any(),
                h => view! { <CachHien soan id hien con=false /><SoLieu soan id h />{(h != Hien::Tron).then(|| view! { <NhanXet soan id /> })}<CacAnh soan id /> }.into_any(),
            }}
        </div>
    }
}

/// Đổi mẫu cho riêng slide bìa này, ảnh bìa giữ nguyên.
#[component]
fn MauBia(soan: Soan, id: u32) -> impl IntoView {
    const DAU: usize = 6;
    let het = RwSignal::new(false);
    let dang = Memo::new(move |_| soan.noi.with(|n| n.tim(id).map_or(n.kieu, |s| n.kieu_cua(s))));
    view! {
        <div>
            <span class=NHAN>"Mẫu bìa"</span>
            <div class="grid grid-cols-2 gap-2" data-testid="mau-bia">
                {move || KIEU.into_iter().take(if het.get() { KIEU.len() } else { DAU }).map(|(so, ten, _)| view! {
                    <button type="button" class=move || format!("cursor-pointer rounded-lg border-2 p-0.5 text-left {}", if dang.get() == so { "border-ui-accent-2" } else { "border-ui-line" }) aria-pressed=move || (dang.get() == so).to_string() data-kieu=so on:click=move |_| soan.sua(id, |s| s.kieu = Some(so))>
                        <AnhSlide soan id kieu=so />
                        <span class="block truncate px-1 text-xs">{format!("{so}. {ten}")}</span>
                    </button>
                }).collect_view()}
            </div>
            <button type="button" class=format!("{NUT_NHO} mt-2") on:click=move |_| het.update(|h| *h = !*h)>{move || if het.get() { "Ẩn bớt ▴".to_string() } else { format!("Hiện {} mẫu khác ▾", KIEU.len() - DAU) }}</button>
        </div>
    }
}

#[component]
fn CachHien(soan: Soan, id: u32, hien: Memo<Hien>, /// Biểu đồ con: ít cách vẽ hơn
    con: bool) -> impl IntoView {
    let hop = move || soan.lay(id, |s| Some(s.nen_hien()));
    view! {
        <div>
            <span class=NHAN>"Cách hiển thị"</span>
            <div class="grid grid-cols-3 gap-1.5">
                {HIEN.into_iter().filter(|h| !con || HIEN_CON.contains(&h.0)).map(|(h, t)| view! {
                    <button type="button" class=move || format!("relative h-9 rounded-lg border px-1 text-xs {}", if hien.get() == h { "border-ui-accent-2 bg-ui-accent-2 font-semibold text-ui-surface" } else { "border-ui-line-strong bg-ui-surface text-ui-ink" }) aria-pressed=move || (hien.get() == h).to_string() on:click=move |_| soan.sua(id, |s| s.doi_hien(h))>
                        {t}
                        {move || (!con && hop() == Some(h) && hien.get() != h).then(|| view! { <span class="absolute -right-1 -top-2 rounded-full bg-ui-warn-bg px-1.5 text-[0.625rem] font-semibold text-ui-warn-ink">"Gợi ý"</span> })}
                    </button>
                }).collect_view()}
            </div>
        </div>
    }
}

#[component]
fn SoLieu(soan: Soan, id: u32, h: Hien) -> impl IntoView {
    let bo = Memo::new(move |_| soan.bo_so(&soan.lay(id, |s| s.bo.clone())));
    let ds_gop = Signal::derive(move || {
        let mut v = Vec::new();
        bo.with(|b| {
            if let Some(b) = b {
                if b.cot.iter().any(|c| c.1 == LoaiCot::Ngay) {
                    v.extend([("@ngay".to_string(), "Ngày".to_string()), ("@thang".into(), "Tháng".into())]);
                }
                v.extend(b.cot.iter().filter(|c| c.1 == LoaiCot::Chu).map(|c| (c.0.clone(), c.0.clone())));
            }
        });
        v
    });
    let gop = Signal::derive(move || {
        soan.lay(id, |s| match &s.gop {
            Gop::Ngay => "@ngay".to_string(),
            Gop::Thang => "@thang".into(),
            Gop::Cot(c) => c.clone(),
        })
    });
    let dem = Memo::new(move |_| soan.lay(id, |s| s.so.is_empty()));
    let ty_le = Memo::new(move |_| soan.lay(id, |s| s.tinh == Tinh::TyLe));
    let theo_ngay = move || soan.lay(id, |s| !matches!(s.gop, Gop::Cot(_)));
    let co_so_voi = move || soan.noi.with(|n| n.so_voi != SoVoi::Khong);
    view! {
        <OChonTen nhan="Nguồn" gia=Signal::derive(move || soan.lay(id, |s| s.bo.clone())) ds=Signal::derive(move || ds_bo(soan)) on=Callback::new(move |v: String| if let Some(b) = soan.bo_so(&v) {
            let thang = soan.noi.with_untracked(|n| n.ky.la_thang());
            soan.sua(id, |s| s.dung_bo(&b, thang));
        }) />
        {(h != Hien::Bang).then(|| view! {
            <div class="grid grid-cols-2 gap-2">
                <OChonTen nhan="Gộp theo" gia=gop ds=ds_gop on=Callback::new(move |v: String| soan.sua(id, |s| s.gop = match v.as_str() { "@ngay" => Gop::Ngay, "@thang" => Gop::Thang, _ => Gop::Cot(v) })) />
                <OChonTen nhan="Số liệu" gia=Signal::derive(move || soan.lay(id, |s| s.so.clone())) ds=Signal::derive(move || bo.with(ds_so)) on=Callback::new(move |v: String| soan.sua(id, |s| {
                    s.tinh = if v.is_empty() { Tinh::Dem } else if s.tinh == Tinh::Dem { Tinh::Tong } else { s.tinh };
                    s.so = v;
                })) />
                {move || (!dem.get()).then(|| view! { <OChonTen nhan="Cách tính" gia=Signal::derive(move || soan.lay(id, |s| tinh_so(s.tinh))) ds=Signal::derive(ds_tinh) on=Callback::new(move |v: String| soan.sua(id, |s| s.tinh = tinh_tu(&v))) /> })}
                {move || (!dem.get() && ty_le.get()).then(|| view! { <OChonTen nhan="Chia cho" gia=Signal::derive(move || soan.lay(id, |s| s.chia.clone())) ds=Signal::derive(move || bo.with(ds_chia)) on=Callback::new(move |v: String| soan.sua(id, |s| s.chia = v)) /> })}
                <label class="block"><span class=NHAN>"Đơn vị"</span><input class=O_NHO maxlength="20" prop:value=move || soan.lay(id, |s| s.don_vi.clone()) on:input=move |e| soan.sua(id, |s| s.don_vi = event_target_value(&e)) /></label>
            </div>
            {move || (h != Hien::Tron && co_so_voi()).then(|| view! { <Tick chu="So với kỳ so sánh" gia=Signal::derive(move || soan.lay(id, |s| s.so_sanh)) on=Callback::new(move |v| soan.sua(id, |s| s.so_sanh = v)) /> })}
            {move || (matches!(h, Hien::Cot | Hien::CotNhanXet) && theo_ngay()).then(|| view! { <Tick chu="Tô xanh, vàng, đỏ theo mức trung bình" gia=Signal::derive(move || soan.lay(id, |s| s.ba_muc)) on=Callback::new(move |v| soan.sua(id, |s| s.ba_muc = v)) /> })}
        })}
        {(h == Hien::Bang).then(|| view! { <CotBang soan id bo /> })}
        <Loc bo loc=Signal::derive(move || soan.lay(id, |s| s.loc.clone())) on=Callback::new(move |l| soan.sua(id, |s| s.loc = l)) />
    }
}

#[component]
pub(super) fn Tick(chu: &'static str, gia: Signal<bool>, on: Callback<bool>) -> impl IntoView {
    view! { <label class="flex cursor-pointer items-center gap-2 text-sm"><input type="checkbox" class="size-4" prop:checked=gia on:change=move |e| on.run(event_target_checked(&e)) />{chu}</label> }
}

/// Bảng: chọn cột, cột xếp.
#[component]
fn CotBang(soan: Soan, id: u32, bo: Memo<Option<BoSo>>) -> impl IntoView {
    let cot = move || bo.with(|b| b.iter().flat_map(|b| &b.cot).map(|c| c.0.clone()).collect::<Vec<_>>());
    let ds_xep = Signal::derive(move || std::iter::once((String::new(), "Như trong thẻ".to_string())).chain(cot().into_iter().map(|c| (c.clone(), c))).collect::<Vec<_>>());
    view! {
        <div>
            <span class=NHAN>"Cột hiện (tối đa 8)"</span>
            <div class="flex flex-wrap gap-1.5">
                {move || cot().into_iter().map(|c| {
                    let (c1, c2) = (c.clone(), c.clone());
                    let co = Memo::new(move |_| soan.lay(id, |s| s.cot.contains(&c1)));
                    view! { <button type="button" class=move || chip(co.get()) aria-pressed=move || co.get().to_string() on:click=move |_| {
                        let thu_tu = untrack(cot);
                        soan.sua(id, |s| {
                            if s.cot.contains(&c2) { s.cot.retain(|x| *x != c2) } else if s.cot.len() < 8 { s.cot.push(c2.clone()) }
                            s.cot.sort_by_key(|x| thu_tu.iter().position(|t| t == x));
                        })
                    }>{c}</button> }
                }).collect_view()}
            </div>
        </div>
        <OChonTen nhan="Xếp theo" gia=Signal::derive(move || soan.lay(id, |s| s.xep.clone())) ds=ds_xep on=Callback::new(move |v| soan.sua(id, |s| s.xep = v)) />
        <Tick chu="Lớn trước, nhỏ sau" gia=Signal::derive(move || soan.lay(id, |s| s.giam)) on=Callback::new(move |v| soan.sua(id, |s| s.giam = v)) />
    }
}

/// Chỉ lấy các dòng có một cột mang giá trị đã chọn.
#[component]
pub(super) fn Loc(bo: Memo<Option<BoSo>>, loc: Signal<Option<LocDong>>, on: Callback<Option<LocDong>>) -> impl IntoView {
    let ds = Signal::derive(move || std::iter::once((String::new(), "Mọi dòng".to_string())).chain(bo.with(|b| b.iter().flat_map(|b| b.gia_tri.keys()).map(|c| (c.clone(), c.clone())).collect::<Vec<_>>())).collect::<Vec<_>>());
    view! {
        <OChonTen nhan="Chỉ lấy" gia=Signal::derive(move || loc.get().map(|l| l.cot).unwrap_or_default()) ds on=Callback::new(move |v: String| on.run((!v.is_empty()).then(|| LocDong { gia_tri: bo.with_untracked(|b| b.as_ref().and_then(|b| b.gia_tri.get(&v)).cloned().unwrap_or_default()), cot: v }))) />
        {move || loc.get().map(|l| {
            let mut gt = bo.with(|b| b.as_ref().and_then(|b| b.gia_tri.get(&l.cot)).cloned().unwrap_or_default());
            // Giá trị đang lọc mà kỳ này không có dòng nào thì vẫn hiện để bỏ được
            gt.extend(l.gia_tri.iter().filter(|g| !gt.contains(g)).cloned().collect::<Vec<_>>());
            view! {
                <div class="flex flex-wrap gap-1.5">
                    {gt.into_iter().map(|g| {
                        let (l, co, g1) = (l.clone(), l.gia_tri.contains(&g), g.clone());
                        view! { <button type="button" class=chip(co) aria-pressed=co.to_string() on:click=move |_| {
                            let mut l = l.clone();
                            if co { l.gia_tri.retain(|x| *x != g1) } else { l.gia_tri.push(g1.clone()) }
                            on.run(Some(l));
                        }>{g}</button> }
                    }).collect_view()}
                </div>
            }
        })}
    }
}

/// Các biểu đồ của slide Nhiều biểu đồ: bấm một biểu đồ để đổi nội dung của nó.
#[component]
fn CacCon(soan: Soan, id: u32) -> impl IntoView {
    let ids = Memo::new(move |_| soan.lay(id, |s| s.con.iter().map(|c| c.id).collect::<Vec<_>>()));
    let mo = RwSignal::new(None::<u32>);
    // Slide khác trong báo cáo lấy sang được, chưa có trong slide này
    let ds_lay = Signal::derive(move || {
        let co = soan.lay(id, |s| s.con.clone());
        let mut v = vec![(String::new(), "+ Thêm biểu đồ".to_string()), ("@moi".to_string(), "Biểu đồ mới".to_string())];
        soan.noi.with(|n| v.extend(n.slide.iter().filter(|s| !s.bo.is_empty() && !s.hien.khong_so() && !matches!(s.hien, Hien::OSo | Hien::Nhieu) && !co.iter().any(|c| c.cung_bieu_do(s))).map(|s| (s.id.to_string(), format!("Từ slide: {}", s.tieu_de)))));
        v
    });
    let them = Callback::new(move |v: String| {
        let thang = soan.noi.with_untracked(|n| n.ky.la_thang());
        let moi = if v == "@moi" {
            soan.bo.with_untracked(|b| b.iter().find(|b| b.so_dong > 0).cloned()).map(|b| {
                let mut s = Slide::default();
                s.dung_bo(&b, thang);
                s
            })
        } else {
            v.parse().ok().and_then(|i| soan.noi.with_untracked(|n| n.tim(i).cloned()))
        };
        if let Some(m) = moi {
            soan.sua(id, |s| s.con.push(Slide { id: 0, hien: m.hien.thanh_con(), kieu: None, mau: None, nhan_xet: None, xem_lai: false, o: vec![], con: vec![], ..m }));
        }
    });
    let nut = "size-8 text-sm disabled:opacity-40";
    view! {
        <div class="flex flex-col gap-1.5">
            <span class=NHAN>{format!("Các biểu đồ (tối đa {CON_TOI_DA})")}</span>
            <For each=move || ids.get() key=|c| *c let:c>
                {
                    let vi_tri = move || ids.with(|v| v.iter().position(|x| *x == c).unwrap_or(0));
                    let hien = Memo::new(move |_| soan.lay(c, |s| Some(s.hien)).unwrap_or(Hien::Cot));
                    view! {
                        <div class="rounded-lg border border-ui-line">
                            <div class="flex items-center gap-0.5 pl-2.5">
                                <button type="button" class="min-h-9 min-w-0 flex-1 truncate text-left text-sm" aria-expanded=move || (mo.get() == Some(c)).to_string() on:click=move |_| mo.update(|m| *m = if *m == Some(c) { None } else { Some(c) })>{move || soan.lay(c, |s| s.tieu_de.clone())}</button>
                                <button type="button" class=nut aria-label="Đưa lên" disabled=move || vi_tri() == 0 on:click=move |_| { let i = untrack(vi_tri); soan.sua(id, |s| s.con.swap(i, i - 1)); }>"↑"</button>
                                <button type="button" class=format!("{nut} text-ui-count-3-ink") aria-label="Bỏ biểu đồ" on:click=move |_| { let i = untrack(vi_tri); soan.sua(id, |s| { s.con.remove(i); }); }>"×"</button>
                            </div>
                            {move || (mo.get() == Some(c)).then(|| view! {
                                <div class="flex flex-col gap-3 border-t border-ui-line p-2.5">
                                    <label class="block"><span class=NHAN>"Tên biểu đồ"</span><input class=O_NHO maxlength="120" prop:value=move || soan.lay(c, |s| s.tieu_de.clone()) on:input=move |e| soan.sua(c, |s| s.tieu_de = event_target_value(&e)) /></label>
                                    <CachHien soan id=c hien con=true />
                                    {move || { let h = hien.get(); view! { <SoLieu soan id=c h /> } }}
                                </div>
                            })}
                        </div>
                    }
                }
            </For>
            {move || ids.with(|v| v.len() < CON_TOI_DA).then(|| view! {
                <select class="h-9 rounded-lg border border-ui-line-strong bg-ui-surface px-2.5 text-sm" aria-label="Thêm biểu đồ" data-testid="them-bieu-do" on:change=move |e| them.run(event_target_value(&e))>
                    {move || ds_lay.get().into_iter().map(|(k, t)| view! { <option value=k>{t}</option> }).collect_view()}
                </select>
            })}
        </div>
    }
}

/// Các ô của slide Ô số, hoặc hàng ô trên đầu slide Nhiều biểu đồ.
#[component]
fn CacO(soan: Soan, id: u32, #[prop(optional)] hang: bool) -> impl IntoView {
    let max = if hang { O_HANG } else { 8 };
    let n = Memo::new(move |_| soan.lay(id, |s| s.o.len()));
    let mo = RwSignal::new(None::<usize>);
    let them = move || {
        let b = soan.bo.with_untracked(|b| b.iter().find(|b| b.so_dong > 0).cloned());
        if let Some(b) = b {
            soan.sua(id, |s| s.o.push(OChon { ten: b.ten.clone(), bo: b.khoa.clone(), ..Default::default() }));
            mo.set(Some(n.get_untracked() - 1));
        }
    };
    view! {
        <div class="flex flex-col gap-1.5">
            <span class=NHAN>{format!("{} (tối đa {max})", if hang { "Hàng ô số" } else { "Các ô" })}</span>
            {move || (0..n.get()).map(|i| view! {
                <div class="rounded-lg border border-ui-line">
                    <div class="flex items-center gap-1 pl-2.5">
                        <button type="button" class="min-h-9 min-w-0 flex-1 truncate text-left text-sm" aria-expanded=move || (mo.get() == Some(i)).to_string() on:click=move |_| mo.update(|m| *m = if *m == Some(i) { None } else { Some(i) })>{move || soan.lay(id, |s| s.o.get(i).map(|o| o.ten.clone()).unwrap_or_default())}</button>
                        <button type="button" class="size-9 text-ui-count-3-ink" aria-label="Bỏ ô" on:click=move |_| { mo.set(None); soan.sua(id, |s| { s.o.remove(i); }); }>"×"</button>
                    </div>
                    {move || (mo.get() == Some(i)).then(|| view! { <MotO soan id i /> })}
                </div>
            }).collect_view()}
            {move || (n.get() < max).then(|| view! { <button type="button" class=NUT_NHO on:click=move |_| them()>"+ Thêm ô"</button> })}
        </div>
    }
}

#[component]
fn MotO(soan: Soan, id: u32, i: usize) -> impl IntoView {
    let lay = move |f: fn(&OChon) -> String| soan.lay(id, |s| s.o.get(i).map(f).unwrap_or_default());
    let sua = move |f: &dyn Fn(&mut OChon)| {
        soan.sua(id, |s| {
            if let Some(o) = s.o.get_mut(i) {
                f(o)
            }
        })
    };
    let bo = Memo::new(move |_| soan.bo_so(&lay(|o| o.bo.clone())));
    view! {
        <div class="flex flex-col gap-2 border-t border-ui-line p-2.5">
            <label class="block"><span class=NHAN>"Tên ô"</span><input class=O_NHO maxlength="60" prop:value=move || lay(|o| o.ten.clone()) on:input=move |e| { let v = event_target_value(&e); sua(&|o| o.ten = v.clone()) } /></label>
            <OChonTen nhan="Nguồn" gia=Signal::derive(move || lay(|o| o.bo.clone())) ds=Signal::derive(move || ds_bo(soan)) on=Callback::new(move |v: String| sua(&|o| *o = OChon { ten: o.ten.clone(), bo: v.clone(), ..Default::default() })) />
            <div class="grid grid-cols-2 gap-2">
                <OChonTen nhan="Số liệu" gia=Signal::derive(move || lay(|o| o.so.clone())) ds=Signal::derive(move || bo.with(ds_so)) on=Callback::new(move |v: String| sua(&|o| {
                    o.tinh = if v.is_empty() { Tinh::Dem } else if o.tinh == Tinh::Dem { Tinh::Tong } else { o.tinh };
                    o.so = v.clone();
                })) />
                <label class="block"><span class=NHAN>"Đơn vị"</span><input class=O_NHO maxlength="20" prop:value=move || lay(|o| o.don_vi.clone()) on:input=move |e| { let v = event_target_value(&e); sua(&|o| o.don_vi = v.clone()) } /></label>
                {move || (!lay(|o| o.so.clone()).is_empty()).then(|| view! { <OChonTen nhan="Cách tính" gia=Signal::derive(move || lay(|o| tinh_so(o.tinh))) ds=Signal::derive(ds_tinh) on=Callback::new(move |v: String| sua(&|o| o.tinh = tinh_tu(&v))) /> })}
                {move || (!lay(|o| if o.tinh == Tinh::TyLe { o.so.clone() } else { String::new() }).is_empty()).then(|| view! { <OChonTen nhan="Chia cho" gia=Signal::derive(move || lay(|o| o.chia.clone())) ds=Signal::derive(move || bo.with(ds_chia)) on=Callback::new(move |v: String| sua(&|o| o.chia = v.clone())) /> })}
            </div>
            <Loc bo loc=Signal::derive(move || soan.lay(id, |s| s.o.get(i).and_then(|o| o.loc.clone()))) on=Callback::new(move |l: Option<LocDong>| sua(&|o| o.loc = l.clone())) />
        </div>
    }
}

#[component]
fn NhanXet(soan: Soan, id: u32) -> impl IntoView {
    let tu_tinh = Memo::new(move |_| soan.noi.with(|n| n.slide.iter().position(|s| s.id == id)).and_then(|i| soan.kq.with(|k| k.get(i).map(|k| k.nhan_xet.clone()))).unwrap_or_default());
    let sua_tay = Memo::new(move |_| soan.lay(id, |s| s.nhan_xet.is_some()));
    let chu = move || soan.lay(id, |s| s.nhan_xet.clone()).unwrap_or_else(|| tu_tinh.get()).join("\n");
    view! {
        <div>
            <div class="mb-1 flex items-center gap-2">
                <span class="mr-auto text-xs font-medium text-ui-ink-3">"Nhận xét (mỗi dòng một câu)"</span>
                {move || soan.lay(id, |s| s.xem_lai).then(|| view! { <button type="button" class="h-7 rounded-full bg-ui-warn-bg px-2.5 text-xs font-semibold text-ui-warn-ink" on:click=move |_| soan.sua(id, |s| s.xem_lai = false)>"Cần xem lại · Đã xem"</button> })}
                {move || sua_tay.get().then(|| view! { <button type="button" class="h-7 rounded-md border border-ui-line-strong px-2 text-xs" on:click=move |_| soan.sua(id, |s| (s.nhan_xet, s.xem_lai) = (None, false))>"Dùng câu tự tính"</button> })}
            </div>
            <textarea class="min-h-28 w-full rounded-lg border border-ui-line-strong bg-ui-surface p-2.5 text-sm text-ui-ink" aria-label="Nhận xét" prop:value=chu on:change=move |e| {
                let v: Vec<String> = event_target_value(&e).lines().map(|l| l.trim().chars().take(300).collect::<String>()).filter(|l| !l.is_empty()).take(8).collect();
                soan.sua(id, |s| (s.nhan_xet, s.xem_lai) = (Some(v), false));
            }></textarea>
        </div>
    }
}
