//! Form nhập, sửa một dòng, dựng theo các ô của thẻ.

use leptos::prelude::*;

use super::chung::*;
use crate::components::anh::nen::{cac_tep as doc_tep, nguyen, tham_so};
use crate::components::anh::{AnhChon, AnhForm, HangGuiAnh, KhoTep, Picked};
use crate::components::toast::Toasts;
use crate::components::ui::{err_text, DateInput, DeviceChoice, DevicePicker, DialogActions};
use crate::the_moi::api::*;
use crate::the_tu_tao::tinh::{doc_so, tinh_dong, viet_so};
use crate::the_tu_tao::{Dong, LoaiO, TheTuTao, O as OThe, TEP_TOI_DA};

type ChonTep = RwSignal<Vec<Picked>, KhoTep>;

/// Ảnh hoặc file đang chọn của một ô.
#[derive(Clone, Copy)]
enum Chon {
    Anh(AnhForm),
    Tep(ChonTep),
}

/// "DEN-01 · Đèn sảnh": cách lưu thiết bị trong dòng.
fn chu_thiet_bi(d: &DeviceChoice) -> String {
    format!("{} · {}", d.code, d.name)
}

/// Giá trị đang gõ thành dạng phép tính đọc được.
fn de_tinh(t: &TheTuTao, d: &Dong) -> Dong {
    d.iter()
        .filter_map(|(ma, v)| match t.o(ma)?.loai {
            LoaiO::So => doc_so(v).map(|s| (ma.clone(), s.to_string())),
            _ => Some((ma.clone(), v.clone())),
        })
        .collect()
}

/// Giá trị ban đầu của các ô: dòng mới thì điền sẵn ngày hôm nay (ô ngày đầu tiên) và người đang nhập.
fn ban_dau(mau: &MauNhap, dong: Option<&DongXem>) -> Dong {
    let t = &mau.the;
    if let Some(d) = dong {
        let viet = |(ma, v): (&String, &String)| {
            let o = t.o(ma).filter(|o| !o.loai.la_tep())?;
            Some((ma.clone(), if o.loai == LoaiO::So { v.replace('.', ",") } else { v.clone() }))
        };
        return d.d.iter().filter_map(viet).collect();
    }
    let ngay = t.o_ngay().map(|o| (o.ma.clone(), mau.nay.clone()));
    let nguoi = t.o.iter().filter(|o| o.loai == LoaiO::Nguoi).map(|o| (o.ma.clone(), mau.toi.clone()));
    ngay.into_iter().chain(nguoi).collect()
}

#[component]
pub fn FormDong(m: DangMo, mau: MauNhap, #[prop(optional_no_strip)] dong: Option<DongXem>, on_xong: Callback<()>, #[prop(optional)] on_dong: Option<Callback<()>>) -> impl IntoView {
    let toasts = expect_context::<Toasts>();
    let hang = expect_context::<HangGuiAnh>();
    let gt = RwSignal::new(ban_dau(&mau, dong.as_ref()));
    let loi = RwSignal::new(None::<String>);
    let (id, ban) = dong.as_ref().map_or((0, 0), |d| (d.id, d.ban));
    let MauNhap { the, thiet_bi, .. } = mau;
    let moi = |l: LoaiO| if l == LoaiO::Anh { Chon::Anh(AnhForm::new()) } else { Chon::Tep(RwSignal::new_with_storage(vec![])) };
    let cac_anh: Vec<(String, Chon)> = the.o.iter().filter(|o| o.loai.la_tep()).map(|o| (o.ma.clone(), moi(o.loai))).collect();
    let anh = StoredValue::new(cac_anh.clone());
    let goi = the.goi.clone();
    let t = StoredValue::new(the);
    let luu = Action::new_unsync(move |_: &()| {
        let (d, ds) = (gt.get_untracked(), anh.get_value());
        async move {
            // Ảnh đang nén dở thì chờ, để không mất ảnh vừa chọn
            for (_, c) in ds {
                if let Chon::Anh(a) = c {
                    a.lay().await.map_err(ServerFnError::new)?;
                }
            }
            the_moi_luu_dong(m.so, id, ban, d).await
        }
    });
    let dang = luu.pending();
    let doi = crate::components::ui::da_doi(move || gt.get());
    let co_tep = move || anh.with_value(|ds| ds.iter().any(|(_, c)| match c {
        Chon::Anh(a) => a.so() > 0,
        Chon::Tep(t) => t.with(|t| !t.is_empty()),
    }));
    Effect::new(move |_| match luu.value().get() {
        Some(Ok(r)) if r.ok => {
            // Dòng đã lưu: ảnh, file gửi tiếp ở nền, không bắt người nhập chờ
            anh.with_value(|ds| {
                for (ma, c) in ds {
                    let url = m.duong(&format!("/tep?dong={}&o={ma}", r.code));
                    match c {
                        Chon::Anh(a) => hang.gui(url, a.da_chon(), goi.clone(), "Mở lại rồi thêm ảnh.", toasts, || ()),
                        Chon::Tep(t) => t.get_untracked().into_iter().for_each(|p| {
                            hang.gui(format!("{url}&ten={}", tham_so(&p.name)), vec![p], goi.clone(), "Mở lại rồi thêm file.", toasts, || ())
                        }),
                    }
                }
            });
            toasts.push(true, r.message);
            on_xong.run(());
        }
        Some(Ok(r)) => loi.set(Some(r.message)),
        Some(Err(e)) => loi.set(Some(err_text(&e))),
        None => {}
    });
    let dong = StoredValue::new(dong);
    let o = t.with_value(|t| {
        t.o.iter()
            .cloned()
            .map(|o| {
                let khi = o.khi.clone();
                let an = move || khi.as_ref().is_some_and(|k| gt.with(|d| !k.dung(d)));
                let rong = matches!(o.loai, LoaiO::ThietBi | LoaiO::Anh | LoaiO::Tep) || dai(&o);
                let picks = cac_anh.iter().find(|a| a.0 == o.ma).map(|a| a.1);
                view! { <div class=if rong { "md:col-span-2" } else { "" } class:hidden=an>{o_nhap(m, o, gt, picks, &thiet_bi, dong, dang)}</div> }
            })
            .collect_view()
    });
    let tinh = t.with_value(|t| t.tinh_dong.clone());
    view! {
        <form class="flex flex-col gap-3" data-testid="form-dong" on:submit=move |ev| { ev.prevent_default(); if !dang.get_untracked() { loi.set(None); luu.dispatch(()); } }>
            <div class="grid gap-3 md:grid-cols-2">{o}</div>
            {(!tinh.is_empty()).then(|| view! {
                <div class="flex flex-wrap gap-x-5 gap-y-1 rounded-lg bg-ui-chip-soft px-3 py-2 text-sm" data-testid="tu-tinh">
                    {tinh.into_iter().map(|x| {
                        let ten = x.ten.clone();
                        let so = move || t.with_value(|t| gt.with(|d| tinh_dong(t, &x, &de_tinh(t, d)))).map_or("–".to_string(), viet_so);
                        view! { <span><span class="text-ui-muted">{format!("{ten}: ")}</span><b>{so}</b></span> }
                    }).collect_view()}
                </div>
            })}
            <CauLoi loi />
            <DialogActions>
                {on_dong.map(|f| view! { <button type="button" class=NUT_PHU on:click=move |_| f.run(())>"Hủy"</button> })}
                <button type="submit" data-main="" class=format!("{NUT_MAU} mau-{}", m.khoa()) data-testid="luu-dong" disabled=move || dang.get() || (id > 0 && !doi.get() && !co_tep())>{move || if dang.get() { "Đang lưu…" } else { "Lưu" }}</button>
            </DialogActions>
        </form>
    }
}

/// Ô chữ hay viết dài thì cho nhiều dòng.
fn dai(o: &OThe) -> bool {
    let ten = o.ten.to_lowercase();
    o.loai == LoaiO::Chu && ["ghi chú", "nội dung", "mô tả", "nguyên nhân", "lý do", "công việc", "kết quả"].iter().any(|t| ten.contains(t))
}

fn o_nhap(m: DangMo, o: OThe, gt: RwSignal<Dong>, picks: Option<Chon>, thiet_bi: &[DeviceChoice], dong: StoredValue<Option<DongXem>>, khoa: Memo<bool>) -> AnyView {
    let id = format!("o-{}", o.ma);
    let ma = StoredValue::new(o.ma.clone());
    let nhan = format!("{}{}", o.ten, if o.bat_buoc { " *" } else { "" });
    let doc = move || ma.with_value(|k| gt.with(|d| d.get(k).cloned().unwrap_or_default()));
    let ghi = move |v: String| gt.update(|d| {
        if v.is_empty() {
            ma.with_value(|k| d.remove(k));
        } else {
            d.insert(ma.get_value(), v);
        }
    });
    let nhan_o = |id: &str, nhan: String| view! { <label for=id.to_string() class=NHAN>{nhan}</label> };
    match o.loai {
        LoaiO::Tick => view! {
            <label class="flex min-h-11 cursor-pointer items-center gap-2.5 rounded-lg border border-ui-line-strong px-3 text-sm md:mt-5">
                <input id=id type="checkbox" class="size-5 shrink-0" prop:checked=move || doc() == "1" on:change=move |e| ghi(if event_target_checked(&e) { "1".into() } else { String::new() }) />
                {nhan}
            </label>
        }.into_any(),
        LoaiO::Chon => view! {
            {nhan_o(&id, nhan)}
            <select id=id class=O on:change=move |e| ghi(event_target_value(&e))>
                <option value="" selected=move || doc().is_empty()>"Chọn"</option>
                {o.chon.into_iter().map(|c| { let (v, k) = (c.clone(), c.clone()); view! { <option value=k selected=move || doc() == v>{c}</option> } }).collect_view()}
            </select>
        }.into_any(),
        LoaiO::Ngay => {
            let v = RwSignal::new(doc());
            Effect::new(move |truoc: Option<String>| {
                let n = v.get();
                if truoc.is_some_and(|t| t != n) {
                    ghi(n.clone());
                }
                n
            });
            view! { {nhan_o(&id, nhan)}<DateInput value=v id=id.clone() /> }.into_any()
        }
        LoaiO::ThietBi => {
            let cu = doc();
            let chon = RwSignal::new(thiet_bi.iter().find(|d| chu_thiet_bi(d) == cu).cloned());
            Effect::new(move |truoc: Option<Option<DeviceChoice>>| {
                let n = chon.get();
                if truoc.is_some_and(|t| t != n) {
                    ghi(n.as_ref().map(chu_thiet_bi).unwrap_or_default());
                }
                n
            });
            view! { {nhan_o(&id, nhan)}<DevicePicker devices=thiet_bi.to_vec() chosen=chon id=id.clone() /> }.into_any()
        }
        LoaiO::Anh | LoaiO::Tep => {
            let Some(picks) = picks else { return ().into_any() };
            let co = RwSignal::new(dong.with_value(|d| d.as_ref().map(|d| cac_tep(d, &o.ma)).unwrap_or_default()));
            let max = TEP_TOI_DA.saturating_sub(co.with_untracked(|c| c.len()));
            let chon = match picks {
                Chon::Anh(picks) => view! { <AnhChon picks khoa max label=nhan lop_nhan=NHAN /> }.into_any(),
                Chon::Tep(picks) => view! { <TepChon picks max label=nhan /> }.into_any(),
            };
            view! { {chon}<DaCo m co anh={o.loai == LoaiO::Anh} /> }.into_any()
        }
        _ if dai(&o) => view! {
            {nhan_o(&id, nhan)}
            <textarea id=id rows="2" class="w-full rounded-lg border border-ui-line-strong bg-ui-surface px-3 py-2.5 text-sm text-ui-ink focus:outline-none focus:ring-2 focus:ring-ui-accent/30" prop:value=doc on:input=move |e| ghi(event_target_value(&e))></textarea>
        }.into_any(),
        l => {
            let (kieu, ban_phim) = match l {
                LoaiO::Gio => ("time", "text"),
                LoaiO::So => ("text", "decimal"),
                _ => ("text", "text"),
            };
            view! { {nhan_o(&id, nhan)}<input id=id type=kieu inputmode=ban_phim autocomplete="off" class=O prop:value=doc on:input=move |e| ghi(event_target_value(&e)) /> }.into_any()
        }
    }
}

/// Chọn file để gửi sau khi lưu.
#[component]
fn TepChon(picks: ChonTep, max: usize, label: String) -> impl IntoView {
    view! {
        <span class=NHAN>{label}</span>
        <ul class="m-0 flex list-none flex-col gap-1 p-0 text-sm">
            {move || picks.get().into_iter().enumerate().map(|(i, p)| view! {
                <li class="flex items-center gap-2"><span class="min-w-0 truncate">{p.name}</span><button type="button" class=NUT_NHO on:click=move |_| picks.update(|v| { v.remove(i); })>"Bỏ"</button></li>
            }).collect_view()}
        </ul>
        {move || (picks.with(|p| p.len()) < max).then(|| view! {
            <label class=format!("{NUT_PHU} mt-1 inline-flex w-fit cursor-pointer items-center")>
                "Chọn file"
                <input type="file" multiple class="hidden" accept=".pdf,.doc,.docx,.xls,.xlsx,.pptx,.csv,.txt,.jpg,.jpeg,.png"
                    on:change=move |ev| { let moi = doc_tep(ev); picks.update(|v| { v.extend(moi.into_iter().map(nguyen)); v.truncate(max); }) } />
            </label>
        })}
    }
}

/// Ảnh, file đã lưu của dòng đang sửa; bấm Xóa rồi xác nhận là xóa thật ngay.
#[component]
fn DaCo(m: DangMo, co: RwSignal<Vec<(String, String)>>, anh: bool) -> impl IntoView {
    let toasts = expect_context::<Toasts>();
    let hoi = RwSignal::new(String::new());
    let xoa = Action::new(move |id: &String| {
        let id = id.clone();
        async move { (id.clone(), the_moi_xoa_tep(m.so, id).await) }
    });
    Effect::new(move |_| {
        if let Some((id, r)) = xoa.value().get() {
            hoi.set(String::new());
            match r {
                Ok(r) => {
                    if r.ok {
                        co.update(|c| c.retain(|x| x.0 != id));
                    }
                    toasts.push(r.ok, r.message);
                }
                Err(e) => toasts.push(false, err_text(&e)),
            }
        }
    });
    let vat = if anh { "ảnh" } else { "file" };
    view! {
        <ul class="m-0 mt-2 flex list-none flex-wrap gap-2 p-0 text-sm">
            {move || co.get().into_iter().map(|(id, ten)| {
                let (url, id) = (tep_url(m, &id), StoredValue::new(id));
                let dang = move || id.with_value(|i| hoi.with(|h| h == i));
                view! {
                    <li class="flex flex-col items-start gap-1">
                        {if anh { view! { <img src=url alt="" class="size-16 rounded-lg object-cover" /> }.into_any() } else { view! { <a href=url target="_blank" rel="external noopener" class="text-ui-accent">{ten}</a> }.into_any() }}
                        {move || if dang() {
                            view! { <span class="flex gap-1"><button type="button" class=NUT_NHO on:click=move |_| { xoa.dispatch(id.get_value()); }>{format!("Xóa {vat} này")}</button><button type="button" class=NUT_NHO on:click=move |_| hoi.set(String::new())>"Không"</button></span> }.into_any()
                        } else {
                            view! { <button type="button" class=NUT_NHO on:click=move |_| hoi.set(id.get_value())>"Xóa"</button> }.into_any()
                        }}
                    </li>
                }
            }).collect_view()}
        </ul>
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::*;

    #[test]
    fn dien_san_va_doc_lai_so_le() {
        let mut the = (crate::the_tu_tao::mau::MAU[1].tao)();
        the.o.iter_mut().for_each(|o| o.bat_buoc = false);
        let ma = |t: &str| the.o.iter().find(|o| o.ten == t).unwrap().ma.clone();
        let (ngay, sl, nguoi) = (ma("Ngày"), ma("Số lượng"), ma("Người nhập"));
        let mau = MauNhap { the: the.clone(), toi: "Người A".into(), nay: "2026-12-26".into(), thiet_bi: vec![] };
        let d = ban_dau(&mau, None);
        assert_eq!((d[&ngay].as_str(), d[&nguoi].as_str(), d.len()), ("2026-12-26", "Người A", 2));
        // 1.234 lưu dạng máy là một phẩy hai ba bốn, mở ra sửa không được thành 1234
        let cu = DongXem { d: BTreeMap::from([(sl.clone(), "1.234".to_string())]), ..Default::default() };
        let d = ban_dau(&mau, Some(&cu));
        assert_eq!(the.doc_dong(&d).unwrap()[&sl], "1.234");
    }
}
