//! Bước 1, phần nguồn bên ngoài và kết hợp nguồn: thêm Google Sheet, Excel, CSV; ghép nguồn; so sánh chéo; app gợi ý.

use leptos::prelude::*;

use super::chung::*;
use super::nguon::MotBo;
use super::sua_slide::{chip, ds_so, tinh_so, tinh_tu, Loc, Tick};
use super::trang_thai::Soan;
use crate::bao_cao::api::{baocao_them_ngoai, baocao_xem_tab};
use crate::bao_cao::ket_hop::*;
use crate::bao_cao::kieu::*;
use crate::components::nhieu_bang::{ChonNhieuBang, DangDoc, NhieuBang};
use crate::components::toast::Toasts;
use crate::components::ui::{err_text, Dialog, DialogActions, DialogSize};

/// Hộp đang mở.
#[derive(Clone, PartialEq)]
enum Hop {
    /// `Some(id)` = thay file cho nguồn này
    Ngoai(Option<u32>),
    Ghep(Ghep),
    Cheo(Cheo),
    Bo(String),
}

#[component]
pub fn KetHopNguon(soan: Soan) -> impl IntoView {
    let toasts = expect_context::<Toasts>();
    let hop = RwSignal::new(None::<Hop>);
    let dong = Callback::new(move |_| hop.set(None));
    let kh = Memo::new(move |_| soan.noi.with(|n| n.ket_hop.clone()));
    let bo_cua = move |khoa: String| Memo::new(move |_| soan.bo_so(&khoa));
    // Nguồn đang nằm trong phần ghép, so sánh thì phải bỏ phần đó trước
    let hoi_bo = move |khoa: String| {
        let dung = kh.with_untracked(|k| {
            let khac = k.ghep.iter().map(|g| (g.khoa(), g.ten.clone())).chain(k.cheo.iter().map(|c| (c.khoa(), c.ten.clone())));
            khac.filter(|(x, _)| *x != khoa && k.can(x).contains(&khoa)).map(|x| format!("“{}”", x.1)).collect::<Vec<_>>()
        });
        if dung.is_empty() {
            hop.set(Some(Hop::Bo(khoa)));
        } else {
            toasts.push(false, format!("Nguồn này đang dùng trong {}. Bỏ phần đó trước.", dung.join(", ")));
        }
    };
    let dong_nguon = move |khoa: String, nut: AnyView| {
        let b = bo_cua(khoa.clone());
        let k = StoredValue::new(khoa);
        view! {
            <div class="rounded-lg border border-ui-line px-2 py-1.5" data-testid="nguon-them">
                {move || match b.get() {
                    Some(b) => {
                        let (bao, loi) = (b.bao.clone(), !b.loi.is_empty());
                        view! {
                            <MotBo soan b />
                            {(!bao.is_empty() && !loi).then(|| view! { <p class="m-0 pb-1 pl-8 text-xs text-ui-ink-3 [overflow-wrap:anywhere]" data-testid="muc-du">{bao}</p> })}
                        }.into_any()
                    }
                    None => view! { <p class="m-0 px-1.5 py-2 text-sm text-ui-ink-3">{format!("{}: đang đọc…", k.with_value(|k| kh.with(|x| x.ten(k).unwrap_or_default().to_string())))}</p> }.into_any(),
                }}
                <div class="flex flex-wrap items-end gap-2 pb-1 pl-8">
                    {nut}
                    <button type="button" class=format!("{NUT_NHO} text-ui-count-3-ink") on:click=move |_| hoi_bo(k.get_value())>"Bỏ"</button>
                </div>
            </div>
        }
    };
    let cac_ngoai = move || {
        kh.get().ngoai.into_iter().map(|n| {
            let id = n.id;
            let b = bo_cua(n.khoa());
            let ds = Signal::derive(move || {
                let cot = b.with(|b| b.iter().flat_map(|b| &b.cot).map(|c| c.0.clone()).collect::<Vec<_>>());
                let mut v = vec![("*".to_string(), "Tự nhận".to_string()), (String::new(), "Không lọc theo ngày".to_string())];
                v.extend(cot.into_iter().map(|c| (c.clone(), c)));
                v
            });
            let gia = n.cot_ngay.clone().unwrap_or_else(|| "*".into());
            let nut = view! {
                <div class="w-44"><OChonTen nhan="Cột ngày" gia=Signal::stored(gia) ds on=Callback::new(move |v: String| soan.noi.update(|x| if let Some(n) = x.ket_hop.ngoai.iter_mut().find(|n| n.id == id) { n.cot_ngay = (v != "*").then_some(v) })) /></div>
                <button type="button" class=NUT_NHO data-testid="thay-file" on:click=move |_| hop.set(Some(Hop::Ngoai(Some(id))))>{if n.la_tep() { "Thay file" } else { "Thay link" }}</button>
            }.into_any();
            dong_nguon(n.khoa(), nut)
        }).collect_view()
    };
    let cac_ghep = move || {
        let k = kh.get();
        let sua = |h: Hop| view! { <button type="button" class=NUT_NHO on:click=move |_| hop.set(Some(h.clone()))>"Sửa"</button> }.into_any();
        let ghep = k.ghep.into_iter().map(|g| (g.khoa(), Hop::Ghep(g)));
        let cheo = k.cheo.into_iter().map(|c| (c.khoa(), Hop::Cheo(c)));
        ghep.chain(cheo).map(|(khoa, h)| dong_nguon(khoa, sua(h))).collect_view()
    };
    let goi_y = Memo::new(move |_| soan.bo.with(|b| kh.with(|k| goi_y(b, k))));
    view! {
        <section class=KHOI>
            <div class="mb-3 flex flex-wrap items-center gap-2">
                <h2 class=format!("{TEN_KHOI} mr-auto")>"Nguồn bên ngoài"</h2>
                <button type="button" class=NUT_PHU data-testid="them-ngoai" disabled=move || kh.with(|k| k.ngoai.len() >= TOI_DA) on:click=move |_| hop.set(Some(Hop::Ngoai(None)))>"+ Google Sheet, Excel, CSV"</button>
            </div>
            <div class="grid grid-cols-2 gap-3">{cac_ngoai}</div>
        </section>
        <section class=KHOI>
            <div class="mb-3 flex flex-wrap items-center gap-2">
                <h2 class=format!("{TEN_KHOI} mr-auto")>"Kết hợp nguồn"</h2>
                <button type="button" class=NUT_PHU data-testid="ghep-nguon" disabled=move || kh.with(|k| k.ghep.len() >= TOI_DA) on:click=move |_| hop.set(Some(Hop::Ghep(Ghep { phan: vec![Phan::default(); 2], ..Default::default() })))>"+ Ghép nguồn"</button>
                <button type="button" class=NUT_PHU data-testid="so-sanh-cheo" disabled=move || kh.with(|k| k.cheo.len() >= TOI_DA) on:click=move |_| hop.set(Some(Hop::Cheo(Cheo { hien: kieu_san(false), ..Default::default() })))>"+ So sánh chéo"</button>
            </div>
            <div class="grid grid-cols-2 gap-3">{cac_ghep}</div>
            {move || goi_y.with(|g| !g.is_empty()).then(|| view! {
                <div class="mt-3 flex flex-wrap items-center gap-2" data-testid="app-goi-y">
                    <span class="text-sm font-semibold text-ui-ink-2">"App gợi ý"</span>
                    {goi_y.get().into_iter().map(|h| {
                        let ten = match &h { Hop::Ghep(g) => format!("Ghép: {}", g.ten), Hop::Cheo(c) => format!("So sánh: {}", c.ten), _ => String::new() };
                        view! { <button type="button" class=NUT_NHO on:click=move |_| hop.set(Some(h.clone()))>{ten}</button> }
                    }).collect_view()}
                </div>
            })}
        </section>
        {move || hop.get().map(|h| match h {
            Hop::Ngoai(thay) => view! { <HopNgoai soan thay on_dong=dong /> }.into_any(),
            Hop::Ghep(g) => view! { <HopGhep soan g on_dong=dong /> }.into_any(),
            Hop::Cheo(c) => view! { <HopCheo soan c on_dong=dong /> }.into_any(),
            Hop::Bo(khoa) => {
                let (ten, so) = soan.noi.with_untracked(|n| (n.ket_hop.ten(&khoa).unwrap_or_default().to_string(), n.so_slide_dung(&khoa)));
                let cau = if so > 0 { format!("Bỏ “{ten}” khỏi báo cáo? {so} slide đang dùng nguồn này sẽ trống.") } else { format!("Bỏ “{ten}” khỏi báo cáo?") };
                view! { <HoiXoa tieu_de="Bỏ nguồn" noi_dung=cau ban=Signal::stored(false) loi=Signal::stored(None::<String>) on_dong=dong on_xoa=Callback::new(move |_| {
                    soan.noi.update(|n| n.bo_nguon(&khoa));
                    dong.run(());
                }) /> }.into_any()
            }
        })}
    }
}

/// Dán link, chọn file, tick tab: mỗi tab thành một nguồn của báo cáo.
#[component]
fn HopNgoai(soan: Soan, thay: Option<u32>, on_dong: Callback<()>) -> impl IntoView {
    let toasts = expect_context::<Toasts>();
    let n = NhieuBang::default();
    let doc = Callback::new(|l: String| Box::pin(baocao_xem_tab(l)) as DangDoc);
    let con = move || if thay.is_some() { 1 } else { TOI_DA - soan.noi.with(|x| x.ket_hop.ngoai.len()) };
    let them = move |_| {
        leptos::task::spawn_local(async move {
            let (xong, hong) = n
                .lam_tung_tab(true, move |t| async move {
                    let moi = baocao_them_ngoai(t).await.map_err(|e| err_text(&e))?;
                    soan.noi.update(|x| match thay {
                        Some(id) => {
                            if let Some(cu) = x.ket_hop.ngoai.iter_mut().find(|c| c.id == id) {
                                *cu = NguonNgoai { id, ten: cu.ten.clone(), cot_ngay: cu.cot_ngay.clone(), ..moi };
                            }
                        }
                        None => {
                            let moi = NguonNgoai { id: x.ket_hop.id_moi(), ..moi };
                            x.nguon.push(moi.khoa());
                            x.ket_hop.ngoai.push(moi);
                        }
                    });
                    Ok("Đã thêm".to_string())
                })
                .await;
            if hong == 0 && xong > 0 {
                toasts.push(true, if thay.is_some() { "Đã thay nguồn".to_string() } else { format!("Đã thêm {xong} nguồn") });
                on_dong.run(());
            }
        });
    };
    view! {
        <Dialog title=if thay.is_some() { "Thay file của nguồn" } else { "Thêm nguồn bên ngoài" } on_close=on_dong size=DialogSize::Wide>
            <div class="flex flex-col gap-4 p-4 md:p-5">
                <ChonNhieuBang n doc />
                {move || (n.so_chon() > con()).then(|| view! { <p class="m-0 rounded-lg bg-ui-warn-bg px-3 py-2 text-sm text-ui-warn-ink">{if thay.is_some() { "Chọn đúng một tab để thay.".to_string() } else { format!("Báo cáo còn thêm được {} nguồn.", con()) }}</p> })}
                <DialogActions>
                    <button type="button" class=NUT_PHU on:click=move |_| on_dong.run(())>"Hủy"</button>
                    <button type="button" data-main="" class=NUT_CHINH data-testid="dua-vao" disabled=move || { n.ban.get() || n.so_chon() == 0 || n.so_chon() > con() } on:click=them>
                        {move || if n.ban.get() { "Đang đọc…".to_string() } else if thay.is_some() { "Thay".into() } else { format!("Thêm {} nguồn", n.so_chon()) }}
                    </button>
                </DialogActions>
            </div>
        </Dialog>
    }
}

fn ds_nguon(soan: Soan, bo_dau: &'static [&'static str]) -> Signal<Vec<(String, String)>> {
    Signal::derive(move || {
        let co = soan.bo.with(|b| b.iter().filter(|b| b.loi.is_empty() && !bo_dau.iter().any(|d| b.khoa.starts_with(d))).map(|b| (b.khoa.clone(), format!("{} · {}", b.ten_the, b.ten))).collect::<Vec<_>>());
        std::iter::once((String::new(), "Chọn nguồn".to_string())).chain(co).collect()
    })
}

fn ds_cot(b: Option<BoSo>, dau: &str) -> Vec<(String, String)> {
    std::iter::once((String::new(), dau.to_string())).chain(b.into_iter().flat_map(|b| b.cot).map(|c| (c.0.clone(), c.0))).collect()
}

/// Cột mã, tên: hay dùng để ghép.
fn cot_ma(b: &BoSo) -> Option<&str> {
    let chu = |c: &&(String, LoaiCot)| c.1 != LoaiCot::So;
    let hop = |t: &str| {
        let t = t.to_lowercase();
        t.split(' ').any(|x| x == "mã" || x == "id")
    };
    b.cot.iter().filter(chu).find(|c| hop(&c.0)).map(|c| c.0.as_str())
}

/// Cột ghép đề nghị cho nguồn `b` khi nguồn đầu ghép theo `dau`.
fn cot_ghep(b: &BoSo, dau: Option<&str>) -> String {
    let cung = dau.and_then(|d| b.cot.iter().find(|c| c.0.to_lowercase() == d.to_lowercase()));
    cung.map(|c| c.0.as_str()).or(cot_ma(b)).or(b.cot.iter().find(|c| c.1 == LoaiCot::Ngay).map(|c| c.0.as_str())).or(b.cot.first().map(|c| c.0.as_str())).unwrap_or_default().to_string()
}

#[component]
fn OTen(ten: RwSignal<String>) -> impl IntoView {
    view! { <label class="block"><span class=NHAN>"Tên"</span><input class=O maxlength="80" data-testid="ten-ket-hop" prop:value=ten on:input=move |e| ten.set(event_target_value(&e)) /></label> }
}

#[component]
fn NutLuu(on_dong: Callback<()>, on_luu: Callback<()>, loi: RwSignal<Option<String>>) -> impl IntoView {
    view! {
        <CauLoi loi />
        <DialogActions>
            <button type="button" class=NUT_PHU on:click=move |_| on_dong.run(())>"Hủy"</button>
            <button type="button" data-main="" class=NUT_CHINH data-testid="luu-ket-hop" on:click=move |_| on_luu.run(())>"Lưu"</button>
        </DialogActions>
    }
}

#[component]
fn HopGhep(soan: Soan, g: Ghep, on_dong: Callback<()>) -> impl IntoView {
    let (ten, loi) = (RwSignal::new(g.ten.clone()), RwSignal::new(None::<String>));
    let g = RwSignal::new(g);
    let nguon = ds_nguon(soan, &["ghep.", "cheo."]);
    let so_phan = Memo::new(move |_| g.with(|g| g.phan.len()));
    let noi = Memo::new(move |_| g.with(|g| g.noi));
    let luu = Callback::new(move |_| {
        let mut moi = g.get_untracked();
        moi.ten = ten.get_untracked().trim().to_string();
        if moi.ten.is_empty() {
            moi.ten = moi.phan.iter().filter_map(|p| soan.bo_so(&p.bo)).map(|b| b.ten).collect::<Vec<_>>().join(" và ").chars().take(80).collect();
        }
        let mut kh = soan.noi.with_untracked(|n| n.ket_hop.clone());
        let la_moi = moi.id == 0;
        if la_moi {
            moi.id = kh.id_moi();
        }
        kh.ghep.retain(|x| x.id != moi.id);
        kh.ghep.push(moi.clone());
        kh.ghep.sort_by_key(|x| x.id);
        if let Err(e) = kh.kiem() {
            return loi.set(Some(e));
        }
        soan.noi.update(|n| {
            n.ket_hop = kh;
            if la_moi {
                n.nguon.push(moi.khoa());
            }
        });
        on_dong.run(());
    });
    let mot_phan = move |i: usize| {
        let bo = Memo::new(move |_| soan.bo_so(&g.with(|g| g.phan.get(i).map(|p| p.bo.clone()).unwrap_or_default())));
        let lay = move |f: fn(&Phan) -> String| Signal::derive(move || g.with(|g| g.phan.get(i).map(f).unwrap_or_default()));
        view! {
            <div class="rounded-lg border border-ui-line p-3" data-testid="phan-ghep">
                <div class="grid grid-cols-[minmax(0,1fr)_minmax(0,1fr)_auto] items-end gap-2">
                    <OChonTen nhan=format!("Nguồn {}", i + 1) gia=lay(|p| p.bo.clone()) ds=nguon on=Callback::new(move |v: String| {
                        let dau = g.with_untracked(|g| g.phan.first().filter(|p| i > 0 && !p.cot.is_empty()).map(|p| p.cot.clone()));
                        let cot = soan.bo_so(&v).map(|b| cot_ghep(&b, dau.as_deref())).unwrap_or_default();
                        g.update(|g| if let Some(p) = g.phan.get_mut(i) { *p = Phan { bo: v, cot, lay: vec![] } });
                    }) />
                    {move || (!noi.get()).then(|| view! { <OChonTen nhan="Cột ghép" gia=lay(|p| p.cot.clone()) ds=Signal::derive(move || ds_cot(bo.get(), "Chọn cột")) on=Callback::new(move |v: String| g.update(|g| if let Some(p) = g.phan.get_mut(i) { p.cot = v })) /> })}
                    {move || (so_phan.get() > 2).then(|| view! { <button type="button" class=format!("{NUT_NHO} mb-1") aria-label="Bỏ nguồn này" on:click=move |_| g.update(|g| { g.phan.remove(i); })>"×"</button> })}
                </div>
                {move || bo.get().map(|b| {
                    let cot = move || { let k = g.with(|g| g.phan.get(i).map(|p| p.cot.clone()).unwrap_or_default()); b.cot.iter().map(|c| c.0.clone()).filter(|c| noi.get() || *c != k).collect::<Vec<_>>() };
                    view! {
                        <span class=format!("{NHAN} mt-2")>"Cột lấy (không chọn cột nào là lấy hết)"</span>
                        <div class="flex max-h-28 flex-wrap gap-1.5 overflow-y-auto">
                            {move || cot().into_iter().map(|c| {
                                let (c1, co) = (c.clone(), g.with(|g| g.phan.get(i).is_some_and(|p| p.lay.contains(&c))));
                                view! { <button type="button" class=chip(co) aria-pressed=co.to_string() on:click=move |_| g.update(|g| if let Some(p) = g.phan.get_mut(i) {
                                    if co { p.lay.retain(|x| *x != c1) } else { p.lay.push(c1.clone()) }
                                })>{c}</button> }
                            }).collect_view()}
                        </div>
                    }
                })}
            </div>
        }
    };
    let chon = move |chu: &'static str, co: Signal<bool>, dat: fn(&mut Ghep)| view! { <button type="button" class=move || lop_chon(co.get()) aria-pressed=move || co.get().to_string() on:click=move |_| g.update(dat)>{chu}</button> };
    let la = move |f: fn(&Ghep) -> bool| Signal::derive(move || g.with(f));
    view! {
        <Dialog title="Ghép nguồn" on_close=on_dong size=DialogSize::Wide>
            <div class="flex flex-col gap-3 p-4 md:p-5">
                <OTen ten />
                <div class="flex flex-wrap gap-2">
                    {chon("Theo cột chung", la(|g| !g.noi), |g| g.noi = false)}
                    {chon("Nối tiếp các dòng", la(|g| g.noi), |g| g.noi = true)}
                </div>
                {move || (0..so_phan.get()).map(mot_phan).collect_view()}
                {move || (so_phan.get() < PHAN_TOI_DA).then(|| view! { <div><button type="button" class=NUT_NHO on:click=move |_| g.update(|g| g.phan.push(Phan::default()))>"+ Thêm nguồn"</button></div> })}
                {move || (!noi.get()).then(|| view! {
                    <div class="grid grid-cols-2 gap-3">
                        <div><span class=NHAN>"Dòng không khớp"</span><div class="flex gap-2">{chon("Vẫn giữ", la(|g| !g.bo_le), |g| g.bo_le = false)}{chon("Bỏ ra", la(|g| g.bo_le), |g| g.bo_le = true)}</div></div>
                        <div><span class=NHAN>"Trùng mã"</span><div class="flex gap-2">{chon("Cộng lại", la(|g| !g.giu_trung), |g| g.giu_trung = false)}{chon("Giữ từng dòng", la(|g| g.giu_trung), |g| g.giu_trung = true)}</div></div>
                    </div>
                })}
                <NutLuu on_dong on_luu=luu loi />
            </div>
        </Dialog>
    }
}

/// Số liệu đề nghị của một nguồn: cột tổng, số khách; không có thì đếm dòng.
fn so_de_nghi(b: &BoSo) -> Ben {
    let so: Vec<&str> = b.cot.iter().filter(|c| c.1 == LoaiCot::So).map(|c| c.0.as_str()).collect();
    let co = |tu: &str| so.iter().find(|c| c.to_lowercase().contains(tu)).copied();
    let chon = co("tổng").or(co("khách")).or(co("số lượng")).or(so.first().copied());
    let ten = match chon {
        None => b.ten.clone(),
        Some(c) if la_ket_hop(&b.khoa) => c.to_string(),
        Some(c) => format!("{} · {c}", b.ten),
    };
    Ben { bo: b.khoa.clone(), ten: ten.chars().take(80).collect(), so: chon.unwrap_or_default().into(), tinh: if chon.is_some() { Tinh::Tong } else { Tinh::Dem }, cot: cot_ghep(b, None), ..Default::default() }
}

#[component]
fn HopCheo(soan: Soan, c: Cheo, on_dong: Callback<()>) -> impl IntoView {
    let toasts = expect_context::<Toasts>();
    let cu = StoredValue::new(c.clone());
    let (ten, loi) = (RwSignal::new(c.ten.clone()), RwSignal::new(None::<String>));
    let c = RwSignal::new(c);
    let nguon = ds_nguon(soan, &["cheo."]);
    let theo_cot = Memo::new(move |_| c.with(|c| c.theo_cot));
    let luu = Callback::new(move |_| {
        let mut moi = c.get_untracked();
        moi.ten = ten.get_untracked().trim().to_string();
        if moi.ten.is_empty() {
            moi.ten = format!("{} và {}", moi.a.ten, moi.b.ten).chars().take(80).collect();
        }
        let hop: Vec<KieuCheo> = moi.hien.iter().copied().filter(|k| moi.dung_duoc(*k)).collect();
        if hop.is_empty() {
            return loi.set(Some("Chọn ít nhất một cách so sánh.".into()));
        }
        let mut kh = soan.noi.with_untracked(|n| n.ket_hop.clone());
        let la_moi = moi.id == 0;
        if la_moi {
            moi.id = kh.id_moi();
        }
        kh.cheo.retain(|x| x.id != moi.id);
        kh.cheo.push(moi.clone());
        kh.cheo.sort_by_key(|x| x.id);
        if let Err(e) = kh.kiem() {
            return loi.set(Some(e));
        }
        let mut them = 0;
        soan.noi.update(|n| {
            n.ket_hop = kh;
            let khoa = moi.khoa();
            if la_moi {
                n.nguon.push(khoa);
            } else {
                // Đổi tên số liệu thì slide đang dùng đổi theo
                let doi: Vec<_> = cu.with_value(|c| c.ten_cot()).into_iter().zip(moi.ten_cot()).filter(|(a, b)| a != b && !a.is_empty() && !b.is_empty()).collect();
                n.doi_ten_cot(&khoa, &doi);
            }
            // Đã có slide thì thêm slide của những cách so sánh mới chọn
            if !n.slide.is_empty() {
                let da = if la_moi { vec![] } else { cu.with_value(|c| c.hien.iter().copied().filter(|k| c.dung_duoc(*k)).collect::<Vec<_>>()) };
                let phan = Cheo { hien: moi.hien.iter().copied().filter(|k| !da.contains(k)).collect(), ..moi.clone() };
                for mut s in phan.slide(n.ky) {
                    s.id = n.id_moi();
                    n.slide.push(s);
                    them += 1;
                }
                n.danh_so_con();
            }
        });
        if them > 0 {
            toasts.push(true, format!("Đã thêm {them} slide so sánh vào cuối báo cáo"));
        }
        on_dong.run(());
    });
    let mot_ben = move |la_a: bool| {
        let lay = move |f: fn(&Ben) -> String| Signal::derive(move || c.with(|c| f(if la_a { &c.a } else { &c.b })));
        let sua = move |f: &dyn Fn(&mut Ben)| c.update(|c| f(if la_a { &mut c.a } else { &mut c.b }));
        let khoa = lay(|b| b.bo.clone());
        let bo = Memo::new(move |_| soan.bo_so(&khoa.get()));
        view! {
            <div class="flex min-w-0 flex-col gap-2 rounded-lg border border-ui-line p-3" data-testid="ben-so-sanh">
                <OChonTen nhan=if la_a { "Bên A" } else { "Bên B" } gia=khoa ds=nguon on=Callback::new(move |v: String| {
                    let moi = soan.bo_so(&v).map(|b| so_de_nghi(&b)).unwrap_or_default();
                    sua(&|b| *b = moi.clone());
                    c.update(|c| if c.nhom.as_ref().is_some_and(|n| n.0 == la_a) { c.nhom = None });
                }) />
                {move || bo.with(Option::is_some).then(|| view! {
                    <div class="grid grid-cols-2 gap-2">
                        <OChonTen nhan="Số liệu" gia=lay(|b| b.so.clone()) ds=Signal::derive(move || bo.with(ds_so)) on=Callback::new(move |v: String| sua(&|b| {
                            b.tinh = if v.is_empty() { Tinh::Dem } else if b.tinh == Tinh::Dem { Tinh::Tong } else { b.tinh };
                            b.so = v.clone();
                        })) />
                        {move || (!lay(|b| b.so.clone()).get().is_empty()).then(|| view! { <OChonTen nhan="Cách tính" gia=lay(|b| tinh_so(b.tinh)) ds=Signal::derive(|| [Tinh::Tong, Tinh::TrungBinh].map(|t| (tinh_so(t), TINH.iter().find(|x| x.0 == t).map_or("", |x| x.1).to_string())).to_vec()) on=Callback::new(move |v: String| sua(&|b| b.tinh = tinh_tu(&v))) /> })}
                        <label class="block"><span class=NHAN>"Tên số liệu"</span><input class=O maxlength="80" prop:value=lay(|b| b.ten.clone()) on:input=move |e| { let v = event_target_value(&e); sua(&|b| b.ten = v.clone()) } /></label>
                        <label class="block"><span class=NHAN>"Đơn vị"</span><input class=O maxlength="20" prop:value=lay(|b| b.don_vi.clone()) on:input=move |e| { let v = event_target_value(&e); sua(&|b| b.don_vi = v.clone()) } /></label>
                        {move || theo_cot.get().then(|| view! { <OChonTen nhan="Cột mã" gia=lay(|b| b.cot.clone()) ds=Signal::derive(move || ds_cot(bo.get(), "Chọn cột")) on=Callback::new(move |v: String| sua(&|b| b.cot = v.clone())) /> })}
                    </div>
                    <Loc bo loc=Signal::derive(move || c.with(|c| if la_a { c.a.loc.clone() } else { c.b.loc.clone() })) on=Callback::new(move |l: Option<LocDong>| sua(&|b| b.loc = l.clone())) />
                })}
            </div>
        }
    };
    // Cột chia nhóm: cột chữ của hai bên
    let ds_nhom = Signal::derive(move || {
        let (a, b) = c.with(|c| (c.a.bo.clone(), c.b.bo.clone()));
        let cot = |khoa: &str, d: &str| soan.bo_so(khoa).into_iter().flat_map(|b| { let t = b.ten; b.cot.into_iter().filter(|c| c.1 == LoaiCot::Chu).map(move |c| (c.0, t.clone())) }).map(|(c, t)| (format!("{d}{c}"), format!("{c} ({t})"))).collect::<Vec<_>>();
        let mut v = vec![(String::new(), "Không chia nhóm".to_string())];
        v.extend(cot(&a, "a"));
        v.extend(cot(&b, "b"));
        v
    });
    let theo = move |chu: &'static str, v: bool| view! { <button type="button" class=move || lop_chon(theo_cot.get() == v) aria-pressed=move || (theo_cot.get() == v).to_string() on:click=move |_| c.update(|c| {
        c.theo_cot = v;
        if v && !c.hien.contains(&KieuCheo::DoiChieu) {
            c.hien.push(KieuCheo::DoiChieu);
        }
    })>{chu}</button> };
    view! {
        <Dialog title="So sánh chéo" on_close=on_dong size=DialogSize::Wide>
            <div class="flex flex-col gap-3 p-4 md:p-5">
                <OTen ten />
                <div class="flex gap-2">{theo("Theo ngày", false)}{theo("Theo cột mã", true)}</div>
                <div class="grid grid-cols-2 gap-3">{mot_ben(true)}{mot_ben(false)}</div>
                <OChonTen nhan="Cột chia nhóm" gia=Signal::derive(move || c.with(|c| c.nhom.as_ref().map(|n| format!("{}{}", if n.0 { 'a' } else { 'b' }, n.1)).unwrap_or_default())) ds=ds_nhom on=Callback::new(move |v: String| c.update(|c| c.nhom = v.strip_prefix('a').map(|t| (true, t.to_string())).or(v.strip_prefix('b').map(|t| (false, t.to_string()))))) />
                <div>
                    <span class=NHAN>"Cách so sánh, mỗi cách một slide"</span>
                    <div class="grid grid-cols-2 gap-1.5">
                        {KIEU_CHEO.into_iter().map(|(k, t)| view! {
                            {move || c.with(|c| c.dung_duoc(k)).then(|| view! { <Tick chu=t gia=Signal::derive(move || c.with(|c| c.hien.contains(&k))) on=Callback::new(move |v| c.update(|c| { c.hien.retain(|x| *x != k); if v { c.hien.push(k); } })) /> })}
                        }).collect_view()}
                    </div>
                </div>
                <NutLuu on_dong on_luu=luu loi />
            </div>
        </Dialog>
    }
}

/// Gợi ý theo cột có sẵn: năng lượng và số khách theo ngày; nguồn ngoài có cột ngày; hai nguồn cùng tên cột mã.
/// Cách so sánh chọn sẵn: khác đơn vị thì phép trừ và bảng lệch không có nghĩa, người dùng tự chọn khi cần.
fn kieu_san(cung_don_vi: bool) -> Vec<KieuCheo> {
    KIEU_CHEO.iter().map(|k| k.0).filter(|k| cung_don_vi || !matches!(k, KieuCheo::ChenhLech | KieuCheo::DoiChieu)).collect()
}

fn goi_y(bo: &[BoSo], k: &KetHop) -> Vec<Hop> {
    let co: Vec<&BoSo> = bo.iter().filter(|b| b.loi.is_empty() && b.so_dong > 0).collect();
    let ngoai: Vec<&BoSo> = co.iter().filter(|b| b.khoa.starts_with("ngoai.")).copied().collect();
    let ngay = |b: &BoSo| b.cot.iter().any(|c| c.1 == LoaiCot::Ngay);
    let tiec = co.iter().find(|b| b.khoa == "events.tiec").copied();
    let da_cheo = |a: &str, b: &str| k.cheo.iter().any(|c| [&c.a.bo, &c.b.bo].iter().all(|x| *x == a || *x == b));
    let da_ghep = |a: &str, b: &str| k.ghep.iter().any(|g| [a, b].iter().all(|x| g.phan.iter().any(|p| p.bo == *x)));
    let cheo = |a: &BoSo, b: &BoSo| {
        // Sự kiện của ngày (Event, Setup, No event) là cách chia nhóm sẵn có của Năng Lượng
        let nhom = a.cot.iter().find(|c| c.0 == "Sự kiện").map(|c| (true, c.0.clone()));
        let (x, y) = (so_de_nghi(a), so_de_nghi(b));
        let hien = kieu_san(!x.don_vi.is_empty() && x.don_vi == y.don_vi);
        Hop::Cheo(Cheo { ten: format!("{} và {}", a.ten, b.ten).chars().take(80).collect(), a: x, b: y, nhom, hien, ..Default::default() })
    };
    let mut v = Vec::new();
    if let Some(t) = tiec {
        v.extend(co.iter().filter(|b| b.khoa.starts_with("nangluong.") && ngay(b) && !da_cheo(&b.khoa, &t.khoa)).take(2).map(|b| cheo(b, t)));
    }
    for n in &ngoai {
        let cung = cot_ma(n).and_then(|c| co.iter().find(|b| b.khoa != n.khoa && !da_ghep(&b.khoa, &n.khoa) && !b.khoa.starts_with("ghep.") && !b.khoa.starts_with("cheo.") && b.cot.iter().any(|x| x.0.to_lowercase() == c.to_lowercase())).map(|b| (c, b)));
        if let Some((c, b)) = cung {
            let phan = [*b, *n].map(|x| Phan { bo: x.khoa.clone(), cot: cot_ghep(x, Some(c)), lay: vec![] }).to_vec();
            v.push(Hop::Ghep(Ghep { ten: format!("{} và {}", b.ten, n.ten).chars().take(80).collect(), phan, ..Default::default() }));
        } else if let Some(t) = tiec.filter(|t| ngay(n) && !da_cheo(&n.khoa, &t.khoa)) {
            v.push(cheo(n, t));
        }
    }
    v.truncate(4);
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn goi_y_theo_cot_co_san() {
        let b = |khoa: &str, ten: &str, cot: &[(&str, LoaiCot)]| BoSo { khoa: khoa.into(), ten: ten.into(), cot: cot.iter().map(|c| (c.0.to_string(), c.1)).collect(), so_dong: 3, ..Default::default() };
        use LoaiCot::*;
        let v = [
            b("nangluong.dien", "Điện", &[("Ngày", Ngay), ("Sự kiện", Chu), ("Tổng/Kw", So)]),
            b("events.tiec", "Tiệc", &[("NGÀY", Ngay), ("KHÁCH", So)]),
            b("vattu.ton", "Tồn", &[("Mã vật tư", Chu), ("Tồn", So)]),
            b("ngoai.1", "Kho", &[("mã vật tư", Chu), ("Số lượng", So)]),
        ];
        let g = goi_y(&v, &KetHop::default());
        assert_eq!(g.len(), 2);
        let (Hop::Cheo(c), Hop::Ghep(h)) = (&g[0], &g[1]) else { panic!() };
        assert_eq!((c.a.so.as_str(), c.b.so.as_str(), c.nhom.clone()), ("Tổng/Kw", "KHÁCH", Some((true, "Sự kiện".into()))));
        assert_eq!((h.phan[0].cot.as_str(), h.phan[1].cot.as_str()), ("Mã vật tư", "mã vật tư"));
        let da = KetHop { cheo: vec![c.clone()], ghep: vec![h.clone()], ..Default::default() };
        assert!(goi_y(&v, &da).is_empty(), "đã làm rồi thì thôi gợi ý");
    }
}
