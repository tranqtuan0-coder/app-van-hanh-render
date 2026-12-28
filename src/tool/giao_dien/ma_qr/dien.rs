//! Form tự tạo trên điện thoại: phần hiện các ô (dùng cả ở khung xem trước) và phần mở, điền, gửi khi quét mã.

use std::collections::BTreeMap;

use leptos::prelude::*;

use crate::api::quet_qr::dang_nhap;
use crate::components::anh::{gui_ben, AnhChon, AnhForm, HangGuiAnh};
use crate::components::ui::{err_text, DateInput};
use crate::tool::kieu_form::*;
use crate::tool::quet::{quet_du_lieu_form, quet_gui_form, quet_mo_form};

const NHAN: &str = "text-sm font-semibold text-ui-ink";
const O: &str = "min-h-11 w-full rounded-[10px] border border-ui-line-strong bg-ui-surface px-3 text-base text-ui-ink";
const NUT: &str = "nut-chinh flex min-h-12 w-full cursor-pointer items-center justify-center rounded-[10px] border-0 px-4 text-base font-semibold text-ui-surface no-underline disabled:cursor-not-allowed disabled:opacity-60";
const NUT_2: &str = "flex min-h-11 w-full cursor-pointer items-center justify-center rounded-[10px] border border-ui-line-strong bg-ui-surface px-4 text-base text-ui-ink no-underline";
const LOI: &str = "m-0 rounded-lg bg-ui-late-bg px-3 py-2.5 text-sm text-ui-late-ink";

/// Giá trị đang điền của form.
#[derive(Clone, Copy)]
pub(super) struct Dien {
    pub gt: RwSignal<BTreeMap<String, String>>,
    pub anh: StoredValue<Vec<(String, AnhForm)>>,
    pub loi: RwSignal<BTreeMap<String, String>>,
    /// Chữ trên nút khi đang gửi; trống = không gửi
    pub dang: RwSignal<String>,
    /// Dữ liệu của các ô `cho`; `None` = đang lấy
    pub sau: RwSignal<Option<Vec<OMo>>>,
}

impl Dien {
    pub fn moi(o: &[OMo]) -> Self {
        let anh = o.iter().filter(|x| x.o.loai == LoaiO::Anh).map(|x| (x.o.ma.clone(), AnhForm::new())).collect();
        Dien { gt: RwSignal::default(), anh: StoredValue::new(anh), loi: RwSignal::default(), dang: RwSignal::default(), sau: RwSignal::new(None) }
    }
    fn dat(self, ma: &str, v: String) {
        self.gt.update(|g| { g.insert(ma.to_string(), v); });
        if self.loi.with_untracked(|l| l.contains_key(ma)) {
            self.loi.update(|l| { l.remove(ma); });
        }
    }
    /// Giá trị gửi đi: ô ảnh là số ảnh đã chọn.
    fn gom(self) -> BTreeMap<String, String> {
        let mut g = self.gt.get_untracked();
        self.anh.with_value(|a| for (ma, p) in a { g.insert(ma.clone(), untrack(|| p.so()).to_string()); });
        g
    }
}

/// Mã và tên đang điền, ở đầu form.
pub(super) fn the_ma(ma: String, ten: String) -> impl IntoView {
    view! {
        <div class="rounded-xl border border-ui-line bg-ui-bg px-4 py-3" data-testid="ma-dang-dien">
            <p class="m-0 break-all text-lg font-bold">{ma}</p>
            {(!ten.is_empty()).then(|| view! { <p class="m-0 mt-0.5 break-words text-sm">{ten}</p> })}
        </div>
    }
}

/// Các ô của form, theo thứ tự.
pub(super) fn cac_o(o: Vec<OMo>, d: Dien) -> impl IntoView {
    o.into_iter().map(|x| mot_o(x, d)).collect_view()
}

/// Phần chữ của ô Hiện dữ liệu, Bảng lịch sử.
fn noi_dung(x: OMo) -> AnyView {
    let OMo { o, gia_tri, dong, loi, .. } = x;
    if !loi.is_empty() {
        return view! { <p class="m-0 text-sm text-ui-late-ink">{loi}</p> }.into_any();
    }
    if o.loai == LoaiO::Hien {
        return view! { <p class="m-0 whitespace-pre-line break-words text-base text-ui-ink">{if gia_tri.is_empty() { "—".to_string() } else { gia_tri }}</p> }.into_any();
    }
    if dong.is_empty() {
        return view! { <p class="m-0 text-sm text-ui-muted">"Chưa có dòng nào."</p> }.into_any();
    }
    view! {
        <div class="overflow-x-auto"><table class="w-full border-separate border-spacing-0 text-sm">
            <thead><tr>{o.cot_ls.iter().map(|c| view! { <th class="whitespace-nowrap border-b border-ui-line px-1.5 py-1 text-left text-xs font-semibold text-ui-muted">{c.clone()}</th> }).collect_view()}</tr></thead>
            <tbody>{dong.into_iter().map(|r| view! { <tr>{r.into_iter().map(|v| view! { <td class="break-words border-b border-ui-line-soft px-1.5 py-1.5 align-top text-ui-ink">{v}</td> }).collect_view()}</tr> }).collect_view()}</tbody>
        </table></div>
    }.into_any()
}

fn mot_o(x: OMo, d: Dien) -> AnyView {
    let (id, tid) = (format!("form-{}", x.o.ma), format!("o-{}", x.o.ma));
    if !x.o.loai.la_nhap() {
        let ten = x.o.ten.clone();
        let than = if x.cho {
            let ma = x.o.ma;
            (move || match d.sau.get() {
                None => view! { <p class="m-0 text-sm text-ui-muted" role="status">"Đang lấy dữ liệu…"</p> }.into_any(),
                Some(ds) => noi_dung(ds.into_iter().find(|o| o.o.ma == ma).unwrap_or_else(|| OMo { loi: "Chưa đọc được dữ liệu.".into(), ..Default::default() })),
            }).into_any()
        } else {
            noi_dung(x)
        };
        return view! { <div class="flex flex-col gap-0.5 rounded-[10px] bg-ui-chip-soft px-3 py-2" data-testid=tid><span class="text-xs font-semibold text-ui-ink-3">{ten}</span>{than}</div> }.into_any();
    }
    let o = x.o;
    let ma = StoredValue::new(o.ma.clone());
    let lay = move || ma.with_value(|m| d.gt.with(|g| g.get(m).cloned().unwrap_or_default()));
    let dat = move |v: String| ma.with_value(|m| d.dat(m, v));
    let sao = o.bat_buoc.then(|| view! { <span class="text-ui-late-ink" aria-label="bắt buộc">" *"</span> });
    let loi_o = move || ma.with_value(|m| d.loi.with(|l| l.get(m).cloned())).map(|l| view! { <span class="text-sm text-ui-late-ink" role="alert">{l}</span> });
    let nhap = match o.loai {
        LoaiO::Anh => {
            let picks = d.anh.with_value(|a| a.iter().find(|(m, _)| *m == o.ma).map(|a| a.1));
            if let Some(p) = picks {
                Effect::new(move |truoc: Option<()>| {
                    p.so();
                    if truoc.is_some() && ma.with_value(|m| d.loi.with_untracked(|l| l.contains_key(m))) {
                        ma.with_value(|m| d.loi.update(|l| { l.remove(m); }));
                    }
                });
            }
            let nhan = if o.bat_buoc { format!("{} *", o.ten) } else { o.ten.clone() };
            return view! {
                <div class="flex flex-col gap-1" data-testid=tid>
                    {picks.map(|p| view! { <AnhChon lop_nhan=NHAN picks=p max=ANH_TOI_DA label=nhan.clone() khoa=Signal::derive(move || !d.dang.with(String::is_empty)) /> })}
                    {loi_o}
                </div>
            }.into_any();
        }
        LoaiO::Tick => {
            return view! {
                <div class="flex flex-col gap-1" data-testid=tid>
                    <label class="flex min-h-11 items-center gap-2.5 text-base text-ui-ink">
                        <input type="checkbox" class="size-5 shrink-0" prop:checked=move || lay() == "1" on:change=move |ev| dat(if event_target_checked(&ev) { "1".into() } else { String::new() }) />
                        <span>{o.ten}{sao}</span>
                    </label>
                    {loi_o}
                </div>
            }.into_any();
        }
        LoaiO::Ngay => {
            let v = RwSignal::new(d.gt.with_untracked(|g| g.get(&o.ma).cloned().unwrap_or_default()));
            Effect::new(move |truoc: Option<String>| { let n = v.get(); if truoc.is_some_and(|t| t != n) { dat(n.clone()); } n });
            view! { <DateInput value=v id=id.clone() /> }.into_any()
        }
        LoaiO::Chon => view! {
            <select id=id.clone() class=O on:change=move |ev| dat(event_target_value(&ev))>
                <option value="">"— Chọn —"</option>
                {o.chon.iter().map(|c| view! { <option value=c.clone()>{c.clone()}</option> }).collect_view()}
            </select>
        }.into_any(),
        LoaiO::So => view! { <input id=id.clone() type="text" inputmode="decimal" autocomplete="off" maxlength="16" class=O placeholder=o.khoang() prop:value=lay on:input=move |ev| dat(event_target_value(&ev)) /> }.into_any(),
        _ => view! { <textarea id=id.clone() rows="2" maxlength=CHU_TOI_DA.to_string() class=format!("{O} py-2") prop:value=lay on:input=move |ev| dat(event_target_value(&ev))></textarea> }.into_any(),
    };
    view! { <div class="flex flex-col gap-1" data-testid=tid><label class=NHAN for=id>{o.ten}{sao}</label>{nhap}{loi_o}</div> }.into_any()
}

/// Mở form khi quét: `?m=<mã>&f=<form>`. `ve` = về danh sách form của mã.
#[component]
pub fn DienForm(mau: String, ma: String, form: String, ve: String) -> impl IntoView {
    let khoa = StoredValue::new((mau, ma, form));
    let mo = Resource::new_blocking(|| (), move |_| { let (a, b, c) = khoa.get_value(); quet_mo_form(a, b, c) });
    let ve = StoredValue::new(ve);
    // Form giữ ảnh đang chọn, chỉ trình duyệt giữ được: máy chủ dựng form thì có lúc hỏng luồng, trang không trả về
    let co_form = RwSignal::new(false);
    Effect::new(move |_| co_form.set(true));
    view! {
        <Suspense fallback=|| view! { <p class="m-0 text-sm text-ui-muted">"Đang mở form…"</p> }>
            {move || Suspend::new(async move {
                match mo.await {
                    Ok(m) if m.loi.is_empty() => {
                        let m = StoredValue::new(m);
                        view! { {move || if co_form.get() { view! { <Khung m=m.get_value() khoa=khoa ve=ve /> }.into_any() } else { view! { <p class="m-0 text-sm text-ui-muted">"Đang mở form…"</p> }.into_any() }} }.into_any()
                    }
                    Ok(m) => view! {
                        <p class=LOI role="alert" data-testid="loi-form">{m.loi}</p>
                        {m.can_dang_nhap.then(|| khoa.with_value(|k| view! { <a class=NUT href=dang_nhap(&k.0, &k.1) rel="external">"Đăng nhập"</a> }))}
                        <a class=NUT_2 href=ve.get_value() rel="external">"Về danh sách form"</a>
                    }.into_any(),
                    Err(e) => view! { <p class=LOI role="alert">{err_text(&e)}</p> }.into_any(),
                }
            })}
        </Suspense>
    }
}

#[component]
fn Khung(m: MoForm, khoa: StoredValue<(String, String, String)>, ve: StoredValue<String>) -> impl IntoView {
    let d = Dien::moi(&m.o);
    if m.o.iter().any(|x| x.cho) {
        let (a, b, c) = khoa.get_value();
        leptos::task::spawn_local(async move {
            let ds = quet_du_lieu_form(a, b, c).await.unwrap_or_default();
            let _ = d.sau.try_set(Some(ds));
        });
    }
    let hang = expect_context::<HangGuiAnh>();
    let (bao, dang, xong) = (RwSignal::new(String::new()), d.dang, RwSignal::new(None::<(String, usize)>));
    let ds = StoredValue::new(m.o.iter().map(|x| x.o.clone()).collect::<Vec<_>>());
    let lan = StoredValue::new(m.lan);
    let ma = StoredValue::new(m.ma.clone());
    let ten = StoredValue::new(m.ten);
    let co_nhap = m.o.iter().any(|x| x.o.loai.la_nhap());
    let gui = move || {
        if !dang.with_untracked(String::is_empty) {
            return;
        }
        bao.set(String::new());
        dang.set("Đang gửi…".into());
        leptos::task::spawn_local(async move {
            let mut anh = Vec::new();
            for (o, p) in d.anh.get_value() {
                let ds = match p.lay().await {
                    Ok(ds) => ds,
                    Err(m) => {
                        let _ = bao.try_set(m);
                        let _ = dang.try_set(String::new());
                        return;
                    }
                };
                anh.extend(ds.into_iter().enumerate().map(|(i, p)| (o.clone(), i, p)));
            }
            let gt = d.gom();
            if let Err(l) = ds.with_value(|o| kiem_gui(o, &gt)) {
                d.loi.set(l);
                dang.set(String::new());
                return;
            }
            let (a, b, c) = khoa.get_value();
            let k = match quet_gui_form(a, b, c, lan.get_value(), gt).await {
                Ok(k) => k,
                Err(e) => KetGui { message: err_text(&e), ..Default::default() },
            };
            if !k.ok {
                d.loi.set(k.loi_o);
                bao.set(if d.loi.with_untracked(|l| l.is_empty()) { k.message } else { String::new() });
                dang.set(String::new());
                return;
            }
            let (tong, mut hong) = (anh.len(), 0);
            hang.danh_dau(true);
            for (i, (o, stt, p)) in anh.iter().enumerate() {
                dang.set(format!("Đang gửi ảnh {}/{tong}…", i + 1));
                let url = format!("/quet/anh?gui={}&o={o}&stt={stt}", lan.get_value());
                if gui_ben(&url, p).await.is_err() {
                    hong += 1;
                }
            }
            hang.danh_dau(false);
            dang.set(String::new());
            xong.set(Some((k.luc, hong)));
        });
    };
    let ten_form = StoredValue::new(m.ten_form);
    let o = StoredValue::new(m.o);
    view! {
        <Show when=move || xong.with(Option::is_some) fallback=move || view! {
            <form class="flex flex-col gap-3" data-testid="dien-form" novalidate on:submit=move |ev| { ev.prevent_default(); gui(); }>
                {the_ma(ma.get_value(), ten.get_value())}
                <h2 class="m-0 break-words text-lg font-bold">{ten_form.get_value()}</h2>
                {cac_o(o.get_value(), d)}
                {co_nhap.then(|| view! { <button type="submit" class=NUT data-testid="gui-form" disabled=move || !dang.with(String::is_empty)>{move || if dang.with(String::is_empty) { "Gửi".to_string() } else { dang.get() }}</button> })}
                // Dòng báo nằm dưới nút Gửi và ẩn đường về khi đang gửi: bấm Gửi hai lần liền không trúng nút khác
                {move || {
                    // Sửa hết ô sai thì dòng báo tự mất
                    let m = if d.loi.with(|l| !l.is_empty()) { "Còn ô chưa đúng.".to_string() } else { bao.get() };
                    (!m.is_empty()).then(|| view! { <p class=LOI role="alert" data-testid="loi-gui">{m}</p> })
                }}
                {move || dang.with(String::is_empty).then(|| view! { <a class=NUT_2 href=ve.get_value()>"‹ Danh sách form"</a> })}
            </form>
        }>
            <div class="flex flex-col gap-3" data-testid="da-gui">
                <div class="rounded-xl bg-ui-beo-bg px-4 py-4 text-center text-ui-beo-ink">
                    <p class="m-0 text-xl font-bold">"✓ Đã gửi"</p>
                    <p class="m-0 mt-1 text-sm">{move || format!("{} · {}", ten_form.get_value(), xong.get().map(|x| x.0).unwrap_or_default())}</p>
                </div>
                {move || xong.get().filter(|x| x.1 > 0).map(|x| view! { <p class=LOI role="alert">{format!("{} ảnh chưa gửi được. Nội dung khác đã lưu.", x.1)}</p> })}
                <a class=NUT href=ve.get_value()>{format!("Về danh sách form của {}", ma.get_value())}</a>
            </div>
        </Show>
    }
}
