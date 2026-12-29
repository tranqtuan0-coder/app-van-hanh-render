//! Tạo, sửa form tự tạo: tên, nguồn đọc, các ô, nơi lưu, xem trước trên khung điện thoại, đồng ý rồi mới lưu.

use std::collections::BTreeMap;

use leptos::prelude::*;
use leptos_router::hooks::use_navigate;

use super::chon_nguon::{cac_muc, doc_nguon, CacBang, ChonNguon, CHON_RONG, NHAN_O};
use super::dien::{cac_o, the_ma, Dien};
use super::*;

/// Tải mẫu và cài đặt điền sẵn rồi mở trang tạo form.
#[component]
pub(super) fn MoTaoForm(mau: String, id: String, tu: String, ban: Option<i32>) -> impl IntoView {
    let k = StoredValue::new((mau, id, tu));
    let tai = Resource::new(|| (), move |_| async move {
        let (mau, _, tu) = k.get_value();
        let goc = if tu.is_empty() { None } else { tool_qrf_mot(tu, ban).await? };
        let mau = if mau.is_empty() { goc.as_ref().map(|g| g.mau.clone()).unwrap_or_default() } else { mau };
        Ok::<_, ServerFnError>((tool_qr_mot(mau, None).await?, goc))
    });
    view! {
        <Suspense fallback=|| view! { <TableSkeleton /> }>{move || Suspend::new(async move {
            match tai.await {
                Ok((Some(m), goc)) if goc.is_some() || k.with_value(|k| k.2.is_empty()) => view! { <TaoForm mau=m id=k.with_value(|k| k.1.clone()) goc=goc.unwrap_or_default() ban=ban /> }.into_any(),
                Ok(_) => view! { <p class="m-0 rounded-xl border border-ui-line bg-ui-surface p-6 text-center text-sm text-ui-muted">"Không tìm thấy form này."</p> }.into_any(),
                Err(e) => view! { <ErrorNotice title="Không tải được form này." message=err_text(&e) /> }.into_any(),
            }
        })}</Suspense>
    }
}

type CacCot = RwSignal<BTreeMap<String, KiemNguon>>;

#[derive(Clone, Copy)]
struct Ctx {
    ch: RwSignal<CauHinhForm>,
    /// Kết quả đọc từng nguồn, theo mã nguồn (rỗng = nguồn mã)
    cot: CacCot,
    ten_goc: StoredValue<String>,
}

impl Ctx {
    fn sua(self, ma: &str, f: impl FnOnce(&mut O)) {
        self.ch.update(|c| if let Some(o) = c.o.iter_mut().find(|o| o.ma == ma) { f(o) });
    }
    /// Mã tạm cho ô, nguồn mới; máy chủ cấp mã thật cho ô khi lưu.
    fn ma_moi(self, dau: &str) -> String {
        self.ch.with_untracked(|c| (1..).map(|i| format!("{dau}{i}")).find(|m| !c.o.iter().any(|o| o.ma == *m) && !c.nguon.iter().any(|n| n.ma == *m))).unwrap_or_default()
    }
    fn them(self, loai: LoaiO) {
        let o = O { ma: self.ma_moi("m"), loai, so_dong: 5, ..Default::default() };
        self.ch.update(|c| c.o.push(o));
    }
}

#[component]
fn TaoForm(mau: MauChiTiet, id: String, goc: FormChiTiet, ban: Option<i32>) -> impl IntoView {
    let toasts = expect_context::<Toasts>();
    let sao = id.is_empty() && !goc.id.is_empty();
    let tu = StoredValue::new(match ban {
        Some(b) if sao => format!("{}, bản {b}", goc.ten),
        Some(b) => format!("bản {b}"),
        None if sao => goc.ten.clone(),
        None => String::new(),
    });
    let ten = RwSignal::new(if sao { format!("{} (bản sao)", goc.ten) } else { goc.ten.clone() });
    let k = StoredValue::new((mau.id.clone(), id));
    let nguon_goc = StoredValue::new(mau.cau_hinh.nguon.clone());
    let c = Ctx { ch: RwSignal::new(goc.cau_hinh), cot: RwSignal::default(), ten_goc: StoredValue::new(mau.cau_hinh.nguon.ten.clone()) };
    let ch = c.ch;
    let (kq, dong_y) = (RwSignal::new(None::<KiemForm>), RwSignal::new(false));
    Effect::new(move |truoc: Option<()>| {
        ten.track();
        ch.track();
        if truoc.is_some() {
            kq.set(None);
            dong_y.set(false);
        }
    });
    let bang: CacBang = Resource::new(|| (), |_| tool_qr_bang());
    // Đọc nguồn mã và các nguồn đã có để hiện tên cột
    Effect::new(move |_| {
        let ds: Vec<(String, NguonQr)> = std::iter::once((String::new(), nguon_goc.get_value())).chain(ch.with_untracked(|c| c.nguon.iter().map(|n| (n.ma.clone(), n.nguon.clone())).collect::<Vec<_>>())).collect();
        leptos::task::spawn_local(async move {
            for (ma, n) in ds {
                let r = doc_nguon(n).await;
                c.cot.update(|m| { m.insert(ma, r); });
            }
        });
    });
    let kiem = Action::new(move |_: &()| async move {
        let (mau, id) = k.get_value();
        match tool_qrf_kiem(mau, id, ten.get_untracked(), ch.get_untracked()).await {
            Ok(r) => kq.set(Some(r)),
            Err(e) => toasts.push(false, err_text(&e)),
        }
    });
    // Form mới: người tạo phải tự chọn đăng nhập. Form đã có thì đổi ở Sửa mẫu
    let dang_nhap = RwSignal::new(None::<bool>);
    let moi = k.with_value(|k| k.1.is_empty());
    let doi = crate::components::ui::da_doi(move || (ten.get(), ch.get()));
    let sua = !moi && ban.is_none();
    let navigate = StoredValue::new(use_navigate());
    let luu = Action::new(move |_: &()| async move {
        let (mau, id) = k.get_value();
        match tool_qrf_luu(mau.clone(), id, ten.get_untracked(), ch.get_untracked(), tu.get_value(), dang_nhap.get_untracked()).await {
            Ok(r) => {
                toasts.push(r.ok, r.message);
                if r.ok {
                    navigate.with_value(|n| n(&href(&[("mau", &mau)]), Default::default()));
                }
            }
            Err(e) => toasts.push(false, err_text(&e)),
        }
    });
    let dat = move || kq.with(|k| k.as_ref().is_some_and(|k| k.dat));
    let nut_them = move |l: LoaiO, t: &'static str| view! { <button type="button" class=NUT_PHU disabled=move || ch.with(|c| c.o.len() >= O_TOI_DA) on:click=move |_| c.them(l)>{t}</button> };
    view! {
        <div class="grid grid-cols-1 items-start gap-3 lg:grid-cols-[minmax(0,1fr)_22rem]">
            <div class="flex min-w-0 flex-col gap-3">
                <section class=KHUNG>
                    <p class="m-0 text-xs text-ui-muted">{format!("Mẫu: {}", mau.ten)}</p>
                    <label class=format!("{NHAN_O} max-w-[36rem]")>"Tên form"
                        <input type="text" class=O_NHAP maxlength="100" data-testid="ten-form" prop:value=move || ten.get() on:input=move |ev| ten.set(event_target_value(&ev)) />
                    </label>
                </section>
                <section class=KHUNG data-testid="nguon-doc">
                    <div class="flex flex-wrap items-center justify-between gap-2">
                        <h2 class=H2>"1. Nguồn đọc"</h2>
                        <button type="button" class=NUT_PHU data-testid="them-nguon" disabled=move || ch.with(|c| c.nguon.len() >= NGUON_THEM_TOI_DA)
                            on:click=move |_| { let ma = c.ma_moi("n"); ch.update(|c| c.nguon.push(NguonGhep { ma, ..Default::default() })) }>"+ Thêm nguồn"</button>
                    </div>
                    <p class="m-0 text-[0.8125rem]"><b class="font-semibold">"Nguồn mã: "</b>{c.ten_goc.get_value()}
                        {move || c.cot.with(|m| m.get("").filter(|k| !k.ok).map(|k| view! { <span class="ml-1 text-ui-late-ink" role="alert">{k.message.clone()}</span> }))}
                    </p>
                    <For each=move || ch.with(|c| c.nguon.iter().map(|n| n.ma.clone()).collect::<Vec<_>>()) key=|m| m.clone() children=move |m| view! { <NguonThem c=c ma=m bang=bang /> } />
                </section>
                <section class=KHUNG data-testid="cac-o">
                    <h2 class=H2>"2. Các ô trên form"</h2>
                    <For each=move || ch.with(|c| c.o.iter().map(|o| (o.ma.clone(), o.loai)).collect::<Vec<_>>()) key=|k| (k.0.clone(), k.1 as u8) children=move |(m, l)| view! { <MotO c=c ma=m loai=l /> } />
                    <div class="flex flex-wrap gap-1.5">{nut_them(LoaiO::Hien, "+ Hiện dữ liệu")} {nut_them(LoaiO::Chu, "+ Ô nhập")} {nut_them(LoaiO::LichSu, "+ Bảng lịch sử")}</div>
                </section>
                <super::noi_luu::NoiLuu ch=ch bang=bang />
                <section class=KHUNG>
                    <div class="flex flex-wrap items-center justify-between gap-2">
                        <h2 class=H2>"4. Kiểm tra và lưu"</h2>
                        <button type="button" class=NUT_CHINH data-testid="kiem-form" disabled=move || kiem.pending().get() on:click=move |_| { kiem.dispatch(()); }>{move || if kiem.pending().get() { "Đang kiểm tra…" } else { "Kiểm tra" }}</button>
                    </div>
                    {move || kq.get().map(|k| view! { <div data-testid="ket-qua-kiem">{cac_muc(k.muc)}</div> })}
                    {moi.then(|| view! {
                        <div class="flex flex-wrap items-center gap-2 text-sm" data-testid="chon-dang-nhap">
                            <span class="font-semibold">"Người quét mã"</span>
                            <super::tao_mau::ChonDangNhap ten=ten gia=dang_nhap dat=Callback::new(move |v| dang_nhap.set(v)) />
                        </div>
                    })}
                    <div class="flex flex-wrap items-center justify-end gap-3">
                        <label class="flex items-center gap-2 text-sm">
                            <input type="checkbox" class="size-4" data-testid="dong-y" disabled=move || !dat() prop:checked=move || dong_y.get() on:change=move |ev| dong_y.set(event_target_checked(&ev)) />
                            "Tôi đã xem mẫu và đồng ý"
                        </label>
                        <button type="button" class=NUT_CHINH data-testid="luu-form" disabled=move || (sua && !doi.get()) || !dat() || !dong_y.get() || (moi && dang_nhap.get().is_none()) || luu.pending().get() on:click=move |_| { luu.dispatch(()); }>{move || if luu.pending().get() { "Đang lưu…" } else { "Lưu form" }}</button>
                    </div>
                </section>
            </div>
            <XemTruoc c=c ten=ten kq=kq />
        </div>
    }
}

/// Khung điện thoại và dòng sẽ ghi. Chưa kiểm tra thì lấy ví dụ của cột; kiểm tra xong thì là dữ liệu thật của một mã.
#[component]
fn XemTruoc(c: Ctx, ten: RwSignal<String>, kq: RwSignal<Option<KiemForm>>) -> impl IntoView {
    let xem = Memo::new(move |_| {
        if let Some(x) = kq.with(|k| k.as_ref().map(|k| k.xem.clone()).filter(|x| !x.o.is_empty())) {
            return x;
        }
        let vd = |m: &BTreeMap<String, KiemNguon>, o: &O, cot: &str, i: usize| m.get(&o.nguon).and_then(|k| k.cot.iter().find(|x| x.ten == cot)).and_then(|x| x.vi_du.get(i)).cloned().unwrap_or_default();
        let o = c.cot.with(|m| c.ch.with(|ch| ch.o.iter().map(|o| OMo {
            gia_tri: vd(m, o, &o.cot, 0),
            dong: if o.loai == LoaiO::LichSu && !o.cot_ls.is_empty() { (0..o.so_dong.min(2)).map(|i| o.cot_ls.iter().map(|k| vd(m, o, k, i)).collect()).collect() } else { Vec::new() },
            o: o.clone(),
            loi: String::new(), ..Default::default() }).collect()));
        MoForm { ma: "Mã".into(), ten: "Tên thiết bị".into(), o, ..Default::default() }
    });
    view! {
        <aside class="flex flex-col gap-2 lg:sticky lg:top-3" data-testid="xem-truoc">
            <h2 class=H2>"Xem trước"</h2>
            {move || {
                let x = xem.get();
                let d = Dien::moi(&x.o);
                let cot: Vec<O> = x.o.iter().filter(|o| o.o.loai.la_nhap()).map(|o| o.o.clone()).collect();
                let (ma, ten_ma) = (x.ma.clone(), x.ten.clone());
                view! {
                    <div class="flex max-h-[38rem] flex-col gap-3 overflow-y-auto rounded-[1.75rem] border-[6px] border-ui-line-strong bg-ui-surface px-4 py-5">
                        {the_ma(x.ma, x.ten)}
                        <h3 class="m-0 break-words text-lg font-bold">{move || ten.with(|t| if t.trim().is_empty() { "Tên form".to_string() } else { t.clone() })}</h3>
                        {cac_o(x.o, d)}
                        <span class="nut-chinh flex min-h-12 items-center justify-center rounded-[10px] text-base font-semibold text-ui-surface" aria-hidden="true">"Gửi"</span>
                    </div>
                    <div class=KHUNG data-testid="dong-ghi">
                        <h3 class="m-0 text-[0.8125rem] font-semibold">"Dòng sẽ ghi khi gửi"</h3>
                        <dl class="m-0 grid grid-cols-[auto_minmax(0,1fr)] gap-x-3 gap-y-1 text-xs">
                            {[("Thời gian gửi", "lúc bấm Gửi".to_string()), ("Người gửi", "tài khoản đang đăng nhập".to_string()), ("Mã", ma), ("Tên", ten_ma)].map(|(a, b)| view! { <dt class="text-ui-muted">{a}</dt><dd class="m-0 break-words">{b}</dd> }).collect_view()}
                            {cot.into_iter().map(|o| { let (m, l) = (o.ma, o.loai); view! {
                                <dt class="break-words text-ui-muted">{o.ten}</dt>
                                <dd class="m-0 break-words">{move || { let v = d.gt.with(|g| g.get(&m).map(|v| hien_gia_tri(l, v)).unwrap_or_default()); if v.is_empty() { "—".to_string() } else { v } }}</dd>
                            } }).collect_view()}
                        </dl>
                    </div>
                }
            }}
        </aside>
    }
}

#[component]
fn NguonThem(c: Ctx, ma: String, bang: CacBang) -> impl IntoView {
    let ma = StoredValue::new(ma);
    let lay = Memo::new(move |_| ma.with_value(|m| c.ch.with(|ch| ch.nguon.iter().find(|n| n.ma == *m).cloned())).unwrap_or_default());
    let kq = Memo::new(move |_| ma.with_value(|m| c.cot.with(|k| k.get(m).cloned())));
    let doc = Action::new(move |_: &()| {
        let n = lay.get_untracked().nguon;
        async move {
            let r = doc_nguon(n).await;
            // Gợi ý cột khớp với mã khi chưa chọn
            if r.ok && !r.goi_y.0.is_empty() {
                let g = r.goi_y.0.clone();
                ma.with_value(|m| c.ch.update(|ch| if let Some(n) = ch.nguon.iter_mut().find(|n| n.ma == *m && n.cot_ma.is_empty()) { n.cot_ma = g }));
            }
            c.cot.update(|m| { m.insert(ma.get_value(), r); });
        }
    });
    let doi = Callback::new(move |n: NguonQr| {
        ma.with_value(|m| {
            c.ch.update(|ch| if let Some(x) = ch.nguon.iter_mut().find(|x| x.ma == *m) { x.nguon = n; x.cot_ma.clear(); });
            c.cot.update(|k| { k.remove(m); });
        })
    });
    let bo = move |_| {
        let m = ma.get_value();
        c.ch.update(|ch| {
            ch.nguon.retain(|n| n.ma != m);
            // Ô đang lấy từ nguồn này: về nguồn mã, chọn lại cột
            for o in ch.o.iter_mut().filter(|o| o.nguon == m) {
                (o.nguon, o.cot, o.cot_ls, o.cot_ngay) = Default::default();
            }
        });
        c.cot.update(|k| { k.remove(&m); });
    };
    view! {
        <div class="flex flex-col gap-2 rounded-lg border border-ui-line p-2.5" data-testid="nguon-them">
            <div class="flex items-center justify-between gap-2"><span class="text-[0.8125rem] font-semibold">"Nguồn thêm"</span><button type="button" class=NUT_PHU on:click=bo>"Bỏ nguồn"</button></div>
            <ChonNguon nguon=Signal::derive(move || lay.get().nguon) kq=kq.into() dang=doc.pending().into() bang=bang doi=doi doc=Callback::new(move |()| { doc.dispatch(()); }) />
            <label class=format!("{NHAN_O} max-w-[20rem]")>"Cột khớp với mã vừa quét"
                {move || { let nay = lay.get().cot_ma; chon_cot(cac_cot(c, &ma.get_value()), nay, "cot-khop", move |v| ma.with_value(|m| c.ch.update(|ch| if let Some(n) = ch.nguon.iter_mut().find(|n| n.ma == *m) { n.cot_ma = v }))) }}
            </label>
        </div>
    }
}

fn cac_cot(c: Ctx, nguon: &str) -> Vec<String> {
    c.cot.with(|m| m.get(nguon).map(|k| k.cot.iter().map(|x| x.ten.clone()).collect()).unwrap_or_default())
}

fn chon_cot(mut cot: Vec<String>, nay: String, id: &'static str, dat: impl Fn(String) + 'static) -> impl IntoView {
    if !nay.is_empty() && !cot.contains(&nay) {
        cot.push(nay.clone());
    }
    view! {
        <select class=CHON_RONG data-testid=id on:change=move |ev| dat(event_target_value(&ev))>
            <option value="">"— Chọn —"</option>
            {cot.into_iter().map(|c| { let d = c == nay; view! { <option value=c.clone() selected=d>{c.clone()}</option> } }).collect_view()}
        </select>
    }
}

#[component]
fn MotO(c: Ctx, ma: String, loai: LoaiO) -> impl IntoView {
    let ma = StoredValue::new(ma);
    let o = Memo::new(move |_| ma.with_value(|m| c.ch.with(|ch| ch.o.iter().find(|o| o.ma == *m).cloned())).unwrap_or_default());
    let sua = move |f: &dyn Fn(&mut O)| ma.with_value(|m| c.sua(m, f));
    let vi_tri = Memo::new(move |_| ma.with_value(|m| c.ch.with(|ch| (ch.o.iter().position(|o| o.ma == *m).unwrap_or(0), ch.o.len()))));
    let doi_cho = move |len: bool| ma.with_value(|m| c.ch.update(|ch| if let Some(i) = ch.o.iter().position(|o| o.ma == *m) {
        let j = if len { i.checked_sub(1) } else { Some(i + 1).filter(|j| *j < ch.o.len()) };
        if let Some(j) = j { ch.o.swap(i, j) }
    }));
    let cac_loai: Vec<LoaiO> = if loai.la_nhap() { LoaiO::NHAP.to_vec() } else { vec![loai] };
    let nguon = Memo::new(move |_| o.with(|o| o.nguon.clone()));
    let cot_nay = Memo::new(move |_| o.with(|o| o.cot.clone()));
    let ngay_nay = Memo::new(move |_| o.with(|o| o.cot_ngay.clone()));
    let nguon_view = move || {
        // Chỉ vẽ lại khi danh sách nguồn đổi
        let ds = c.ch.with(|ch| ch.nguon.iter().map(|n| (n.ma.clone(), n.nguon.ten.clone())).collect::<Vec<_>>());
        let ten = c.cot.with(|m| ds.into_iter().enumerate().map(|(i, (k, t))| { let t = m.get(&k).map(|x| x.ten.clone()).filter(|t| !t.is_empty()).unwrap_or(t); (k, if t.is_empty() { format!("Nguồn thêm {}", i + 1) } else { t }) }).collect::<Vec<_>>());
        let nay = nguon.get();
        view! {
            <label class=format!("{NHAN_O} min-w-[12rem] flex-1")>"Nguồn"
                <select class=CHON_RONG data-testid="o-nguon" on:change=move |ev| { let v = event_target_value(&ev); sua(&|o| { o.nguon = v.clone(); o.cot.clear(); o.cot_ls.clear(); o.cot_ngay.clear(); }) }>
                    <option value="" selected=nay.is_empty()>{format!("Nguồn mã: {}", c.ten_goc.get_value())}</option>
                    {ten.into_iter().map(|(k, t)| { let d = k == nay; view! { <option value=k selected=d>{t}</option> } }).collect_view()}
                </select>
            </label>
        }
    };
    let rieng = match loai {
        LoaiO::Hien => view! {
            {nguon_view}
            <label class=format!("{NHAN_O} min-w-[12rem] flex-1")>"Cột"
                {move || chon_cot(cac_cot(c, &nguon.get()), cot_nay.get(), "o-cot", move |v| sua(&|o| { if o.ten.trim().is_empty() { o.ten = v.clone(); } o.cot = v.clone(); }))}
            </label>
        }.into_any(),
        LoaiO::LichSu => view! {
            {nguon_view}
            <label class=format!("{NHAN_O} w-28")>"Số dòng mới"
                <input type="number" min="1" max=DONG_LS_TOI_DA.to_string() class=O_NHAP data-testid="o-so-dong" prop:value=move || o.with(|o| o.so_dong.to_string()) on:change=move |ev| { let n = event_target_value(&ev).parse().unwrap_or(0); sua(&|o| o.so_dong = n) } />
            </label>
            <label class=format!("{NHAN_O} min-w-[12rem] flex-1")>"Xếp theo cột ngày"
                {move || chon_cot(cac_cot(c, &nguon.get()), ngay_nay.get(), "o-cot-ngay", move |v| sua(&|o| o.cot_ngay = v.clone()))}
            </label>
            <div class="flex w-full flex-wrap gap-x-4 gap-y-1.5" data-testid="o-cot-ls">
                {move || cac_cot(c, &nguon.get()).into_iter().map(|k| { let (a, b) = (k.clone(), k.clone()); view! {
                    <label class="flex items-center gap-1.5 text-[0.8125rem]"><input type="checkbox" class="size-4" prop:checked=move || o.with(|o| o.cot_ls.contains(&a))
                        on:change=move |ev| { let co = event_target_checked(&ev); sua(&|o| { o.cot_ls.retain(|x| *x != b); if co { o.cot_ls.push(b.clone()); } }) } />{k}</label>
                } }).collect_view()}
            </div>
        }.into_any(),
        LoaiO::So => [("Từ", true), ("Đến", false)].map(|(t, la_tu)| view! {
            <label class=format!("{NHAN_O} w-28")>{t}
                <input type="text" inputmode="decimal" class=O_NHAP data-testid=if la_tu { "o-tu" } else { "o-den" } prop:value=move || o.with(|o| if la_tu { o.tu.clone() } else { o.den.clone() })
                    on:change=move |ev| { let v = event_target_value(&ev).trim().to_string(); sua(&|o| if la_tu { o.tu = v.clone() } else { o.den = v.clone() }) } />
            </label>
        }).collect_view().into_any(),
        LoaiO::Chon => view! {
            <label class=format!("{NHAN_O} w-full")>"Các mục, mỗi dòng một mục"
                <textarea rows="3" class="rounded-lg border border-ui-line-strong bg-ui-surface px-3 py-1.5 text-[0.8125rem] text-ui-ink" data-testid="o-chon" prop:value=o.with_untracked(|o| o.chon.join("\n"))
                    on:change=move |ev| { let v: Vec<String> = event_target_value(&ev).lines().map(|l| l.trim().to_string()).filter(|l| !l.is_empty()).collect(); sua(&|o| o.chon = v.clone()) }></textarea>
            </label>
        }.into_any(),
        _ => ().into_any(),
    };
    view! {
        <div class="flex flex-col gap-2 rounded-lg border border-ui-line p-2.5" data-testid="mot-o">
            <div class="flex flex-wrap items-end gap-2">
                <label class=format!("{NHAN_O} min-w-[12rem] flex-1")>{move || format!("Ô {} · tên", vi_tri.get().0 + 1)}
                    <input type="text" class=O_NHAP maxlength="100" data-testid="o-ten" prop:value=move || o.with(|o| o.ten.clone()) on:input=move |ev| { let v = event_target_value(&ev); sua(&|o| o.ten = v.clone()) } />
                </label>
                <label class=format!("{NHAN_O} w-44")>"Loại"
                    <select class=CHON_RONG data-testid="o-loai" disabled=!loai.la_nhap() on:change=move |ev| { let i: usize = event_target_value(&ev).parse().unwrap_or(0); sua(&|o| o.loai = LoaiO::NHAP[i.min(5)]) }>
                        {cac_loai.into_iter().enumerate().map(|(i, l)| view! { <option value=i.to_string() selected=l == loai>{l.ten()}</option> }).collect_view()}
                    </select>
                </label>
                {loai.la_nhap().then(|| view! { <label class="flex h-9 items-center gap-1.5 text-[0.8125rem]"><input type="checkbox" class="size-4" data-testid="o-bat-buoc" prop:checked=move || o.with(|o| o.bat_buoc) on:change=move |ev| { let co = event_target_checked(&ev); sua(&|o| o.bat_buoc = co) } />"Bắt buộc"</label> })}
                <div class="flex gap-1">
                    <button type="button" class=NUT_PHU aria-label="Đưa lên" disabled=move || vi_tri.get().0 == 0 on:click=move |_| doi_cho(true)>"↑"</button>
                    <button type="button" class=NUT_PHU aria-label="Đưa xuống" disabled=move || { let (i, n) = vi_tri.get(); i + 1 >= n } on:click=move |_| doi_cho(false)>"↓"</button>
                    <button type="button" class=NUT_PHU on:click=move |_| ma.with_value(|m| c.ch.update(|ch| ch.o.retain(|o| o.ma != *m)))>"Bỏ ô"</button>
                </div>
            </div>
            <div class="flex flex-wrap items-end gap-2 empty:hidden">{rieng}</div>
        </div>
    }
}
