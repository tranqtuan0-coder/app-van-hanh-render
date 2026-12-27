//! Ảnh của slide: ảnh bìa, ảnh trước / sau; hộp chọn phiếu sửa chữa có ảnh.

use leptos::prelude::*;
use leptos::task::spawn_local;

use super::chung::*;
use super::trang_thai::Soan;
use crate::bao_cao::api::{baocao_lay_anh, baocao_phieu_anh, PhieuAnh};
use crate::bao_cao::kieu::*;
use crate::components::anh::nen;
use crate::components::toast::Toasts;
use crate::components::ui::{err_text, Dialog, DialogSize};

/// Nút chọn một ảnh trên máy: nén, gửi lên rồi trả ảnh đã giữ.
#[component]
pub fn NutAnh(chu: &'static str, on: Callback<AnhChen>, #[prop(default = "o-anh")] ma: &'static str) -> impl IntoView {
    let toasts = expect_context::<Toasts>();
    let dang = RwSignal::new(false);
    let chon = move |e: leptos::ev::Event| {
        let tep = nen::tep_tu_o(&e);
        if tep.is_empty() || dang.get_untracked() {
            return;
        }
        dang.set(true);
        spawn_local(async move {
            let mut p = None;
            let bao = nen::nen_loat(tep, 1, nen::CANH, |x| p = x).await;
            let kq = match &p {
                Some(p) => nen::gui("/bao-cao/anh", p).await.and_then(|m| AnhChen::tu_chu(&m).ok_or_else(|| "Phản hồi không hợp lệ.".to_string())),
                None => Err(bao),
            };
            dang.try_set(false);
            match kq {
                Ok(a) => {
                    on.try_run(a);
                }
                Err(m) => toasts.push(false, m),
            }
        });
    };
    view! {
        <label class=format!("{NUT_NHO} inline-flex cursor-pointer items-center")>
            {move || if dang.get() { "Đang gửi ảnh…" } else { chu }}
            <input type="file" accept="image/*" class="sr-only" data-testid=ma disabled=dang on:change=chon />
        </label>
    }
}

/// Slide ảnh: tối đa bốn ảnh, mỗi ảnh một dòng chữ. Slide khác: một ảnh.
#[component]
pub fn CacAnh(soan: Soan, id: u32) -> impl IntoView {
    let hien = soan.noi.with_untracked(|n| n.tim(id).map_or(Hien::Bia, |s| s.hien));
    let (bia, toi_da) = (hien != Hien::TruocSau, hien.anh_toi_da());
    let so = Memo::new(move |_| soan.lay(id, |s| s.anh.len()));
    // `i` = thay ảnh ở vị trí này, hoặc thêm vào cuối
    let nut = move |i: usize, chu: &'static str| {
        let on = Callback::new(move |a: AnhChen| {
            soan.sua(id, |s| match s.anh.get_mut(i) {
                Some(c) => *c = AnhChen { chu: std::mem::take(&mut c.chu), ..a },
                None => s.anh.push(AnhChen { chu: ["Trước", "Sau"].get(s.anh.len()).filter(|_| !bia).copied().unwrap_or_default().into(), ..a }),
            })
        });
        view! { <NutAnh chu on /> }
    };
    view! {
        <div data-testid="cac-anh">
            <span class=NHAN>{if hien == Hien::Bia { "Ảnh bìa" } else { "Ảnh" }}</span>
            <div class="flex flex-col gap-2">
                {move || (0..so.get()).map(|i| {
                    let url = Memo::new(move |_| soan.lay(id, |s| s.anh.get(i).map(AnhChen::duong).unwrap_or_default()));
                    view! {
                        <div class="flex items-center gap-2 rounded-lg border border-ui-line p-2">
                            <img src=url alt="" class="h-14 w-20 shrink-0 rounded object-cover" />
                            <div class="flex min-w-0 flex-1 flex-col gap-1.5">
                                {(!bia).then(|| view! { <input class="h-9 w-full rounded-lg border border-ui-line-strong bg-ui-surface px-2.5 text-sm" aria-label="Chữ trên ảnh" maxlength="60" prop:value=move || soan.lay(id, |s| s.anh.get(i).map(|a| a.chu.clone()).unwrap_or_default()) on:input=move |e| { let v = event_target_value(&e); soan.sua(id, |s| if let Some(a) = s.anh.get_mut(i) { a.chu = v }) } /> })}
                                <div class="flex gap-1.5">{nut(i, "Đổi ảnh")}<button type="button" class=NUT_NHO on:click=move |_| soan.sua(id, |s| if i < s.anh.len() { s.anh.remove(i); })>"Bỏ ảnh"</button></div>
                            </div>
                        </div>
                    }
                }).collect_view()}
                {move || (so.get() < toi_da).then(|| view! { <div>{nut(so.get(), "Chọn ảnh")}</div> })}
            </div>
        </div>
    }
}

/// Slide trước / sau của một phiếu.
fn slide_phieu(p: &PhieuAnh, truoc: Option<AnhChen>, sau: Option<AnhChen>) -> Slide {
    let ngay = |d: &str, chu: &str| if d.is_empty() { chu.to_string() } else { format!("{chu} · {d}") };
    let anh = truoc.map(|a| AnhChen { chu: ngay(&p.bao, "Trước"), ..a }).into_iter().chain(sau.map(|a| AnhChen { chu: ngay(&p.xong, "Sau"), ..a })).collect();
    let cau = [format!("Phiếu {}", p.ma), if p.vi_tri.is_empty() { String::new() } else { format!("Vị trí: {}", p.vi_tri) }, p.mo_ta.trim().replace('\n', " ")];
    Slide {
        hien: Hien::TruocSau,
        tieu_de: p.ten.chars().take(120).collect(),
        bo: BO_PHIEU.into(),
        anh,
        nhan_xet: Some(cau.into_iter().filter(|c| !c.is_empty()).map(|c| c.chars().take(300).collect()).collect()),
        ..Default::default()
    }
}

/// Chọn phiếu có ảnh trong kỳ, mỗi phiếu một slide; hoặc slide trống để tự chọn ảnh.
#[component]
pub fn HopAnh(soan: Soan, on_dong: Callback<()>) -> impl IntoView {
    let toasts = expect_context::<Toasts>();
    let ds = RwSignal::new(None::<Result<Vec<PhieuAnh>, String>>);
    let (chon, dang, loi) = (RwSignal::new(Vec::<String>::new()), RwSignal::new(false), RwSignal::new(None::<String>));
    let ky = soan.noi.with_untracked(|n| n.ky);
    spawn_local(async move {
        let r = baocao_phieu_anh(ky).await.map_err(|e| err_text(&e));
        ds.try_set(Some(r));
    });
    let dua_vao = move |moi: Vec<Slide>| {
        let n_moi = moi.len();
        let mut dau = 0;
        soan.noi.update(|n| {
            let mut i = n.slide.iter().position(|s| s.id == soan.chon.get_untracked()).map_or(n.slide.len(), |i| i + 1);
            for mut s in moi {
                s.id = n.id_moi();
                dau = s.id;
                n.slide.insert(i, s);
                i += 1;
            }
        });
        soan.chon.set(dau);
        toasts.push(true, format!("Đã thêm {n_moi} slide"));
        on_dong.run(());
    };
    let con_cho = move || SLIDE_TOI_DA.saturating_sub(soan.noi.with(|n| n.slide.len()));
    let lay = move |_| {
        let ma = chon.get_untracked();
        let ph: Vec<PhieuAnh> = ds.with_untracked(|d| d.iter().flatten().flatten().filter(|p| ma.contains(&p.ma)).cloned().collect());
        // Ảnh đầu lúc báo, ảnh cuối lúc xong
        let id: Vec<String> = ph.iter().flat_map(|p| p.truoc.first().into_iter().chain(p.sau.last())).cloned().collect();
        dang.set(true);
        loi.set(None);
        spawn_local(async move {
            let r = baocao_lay_anh(id).await;
            if dang.try_set(false).is_some() {
                return;
            }
            match r {
                Ok(a) => {
                    let mut a = a.into_iter();
                    let v = ph.iter().map(|p| { let t = (!p.truoc.is_empty()).then(|| a.next()).flatten(); let s = (!p.sau.is_empty()).then(|| a.next()).flatten(); slide_phieu(p, t, s) }).collect();
                    dua_vao(v);
                }
                Err(e) => loi.set(Some(err_text(&e))),
            }
        });
    };
    view! {
        <Dialog title="Thêm slide ảnh" on_close=on_dong size=DialogSize::Wide>
            <div class="flex flex-col gap-3 p-4 md:p-5">
                <h3 class=TEN_KHOI>"Ảnh trước, sau của phiếu sửa chữa"</h3>
                {move || match ds.get() {
                    None => view! { <p class="m-0 text-sm text-ui-muted">"Đang đọc phiếu…"</p> }.into_any(),
                    Some(Err(e)) => view! { <p class="m-0 text-sm text-ui-count-3-ink">{e}</p> }.into_any(),
                    Some(Ok(v)) if v.is_empty() => view! { <p class="m-0 text-sm text-ui-muted">{format!("{} không có phiếu sửa chữa nào có ảnh.", ky.ten())}</p> }.into_any(),
                    Some(Ok(v)) => view! {
                        <ul class="m-0 flex max-h-[55dvh] list-none flex-col gap-2 overflow-y-auto p-0" data-testid="phieu-anh">
                            {v.into_iter().map(|p| {
                                let (m1, m2) = (p.ma.clone(), p.ma.clone());
                                let anh = |i: Option<&String>, chu: &'static str| view! {
                                    <span class="flex w-24 shrink-0 flex-col items-center gap-0.5 text-xs text-ui-muted">
                                        {match i {
                                            Some(i) => view! { <img src=format!("/sua-chua/anh/{i}") alt=chu loading="lazy" class="h-16 w-24 rounded object-cover" /> }.into_any(),
                                            None => view! { <span class="flex h-16 w-24 items-center justify-center rounded border border-dashed border-ui-line-strong">"Chưa có"</span> }.into_any(),
                                        }}
                                        {chu}
                                    </span>
                                };
                                view! {
                                    <li><label class="flex cursor-pointer items-center gap-3 rounded-lg border border-ui-line p-2">
                                        <input type="checkbox" class="size-4 shrink-0" prop:checked=move || chon.with(|c| c.contains(&m1)) on:change=move |e| { let v = event_target_checked(&e); chon.update(|c| { c.retain(|x| *x != m2); if v { c.push(m2.clone()); } }) } />
                                        {anh(p.truoc.first(), "Trước")}{anh(p.sau.last(), "Sau")}
                                        <span class="min-w-0 flex-1 text-sm"><b class="block truncate">{p.ten.clone()}</b><span class="block truncate text-xs text-ui-muted">{format!("{} · {} · {}", p.ma, p.bao, p.vi_tri)}</span></span>
                                    </label></li>
                                }
                            }).collect_view()}
                        </ul>
                    }.into_any(),
                }}
                {move || loi.get().map(|e| view! { <p class="m-0 text-sm text-ui-count-3-ink">{e}</p> })}
                <div class="flex justify-end gap-2">
                    <button type="button" class=NUT_PHU disabled=move || dang.get() || con_cho() == 0 data-testid="anh-tu-chon" on:click=move |_| dua_vao(vec![Slide { hien: Hien::TruocSau, tieu_de: "Hình ảnh".into(), ..Default::default() }])>"Slide ảnh tự chọn"</button>
                    <button type="button" class=NUT_CHINH disabled=move || dang.get() || chon.with(|c| c.is_empty() || c.len() > con_cho().min(30)) data-testid="dua-anh" on:click=lay>
                        {move || if dang.get() { "Đang lấy ảnh…".to_string() } else { format!("Thêm {} slide", chon.with(Vec::len)) }}
                    </button>
                </div>
            </div>
        </Dialog>
    }
}
