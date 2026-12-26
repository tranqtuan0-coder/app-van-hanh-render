//! Hộp thêm, sửa một ô: tên, kiểu (có ví dụ), các mục chọn, bắt buộc, điều kiện hiện.

use leptos::prelude::*;

use super::chung::Tao;
use crate::components::ui::{Dialog, DialogActions};
use crate::the_moi::giao_dien::chung::*;
use crate::the_tu_tao::{Khi, LoaiO, TheTuTao, O as OThe, TEN_DAI};

/// (mã ô, tên, các giá trị so được) của những ô dùng làm điều kiện được.
pub fn o_dieu_kien(t: &TheTuTao, truoc: Option<&str>) -> Vec<(String, String, Vec<(String, String)>)> {
    let het = t.o.iter().take_while(|o| truoc != Some(o.ma.as_str()));
    het.filter_map(|o| match o.loai {
        LoaiO::Chon => Some((o.ma.clone(), o.ten.clone(), o.chon.iter().map(|c| (c.clone(), c.clone())).collect())),
        LoaiO::Tick => Some((o.ma.clone(), o.ten.clone(), vec![("1".into(), "Có tick".into())])),
        _ => None,
    })
    .collect()
}

/// Hai ô chọn "ô nào" và "= giá trị nào". Rỗng = không có điều kiện.
#[component]
pub fn ChonDieuKien(ds: Vec<(String, String, Vec<(String, String)>)>, khi: RwSignal<Option<Khi>>, #[prop(into)] khong: String) -> impl IntoView {
    let ds = StoredValue::new(ds);
    let o_dang = move || khi.with(|k| k.as_ref().map(|k| k.o.clone()).unwrap_or_default());
    let dat_o = move |o: String| khi.set(ds.with_value(|ds| ds.iter().find(|d| d.0 == o).and_then(|d| Some(Khi { o: d.0.clone(), la: d.2.first()?.0.clone() }))));
    view! {
        <div class="grid grid-cols-2 gap-2">
            <select class=O aria-label="Ô điều kiện" data-testid="khi-o" on:change=move |e| dat_o(event_target_value(&e))>
                <option value="" selected=move || o_dang().is_empty()>{khong}</option>
                {ds.get_value().into_iter().map(|(ma, ten, _)| { let m = ma.clone(); view! { <option value=ma selected=move || o_dang() == m>{ten}</option> } }).collect_view()}
            </select>
            {move || {
                let o = o_dang();
                ds.with_value(|ds| ds.iter().find(|d| d.0 == o).map(|d| d.2.clone())).map(|muc| view! {
                    <select class=O aria-label="Bằng" data-testid="khi-la" on:change=move |e| { let v = event_target_value(&e); khi.update(|k| if let Some(k) = k { k.la = v }) }>
                        {muc.into_iter().map(|(v, ten)| { let c = khi.with_untracked(|k| k.as_ref().is_some_and(|k| k.la == v)); view! { <option value=v selected=c>{format!("= {ten}")}</option> } }).collect_view()}
                    </select>
                })
            }}
        </div>
    }
}

/// `ma` rỗng = thêm ô mới.
#[component]
pub fn SuaO(t: Tao, ma: String, on_dong: Callback<()>) -> impl IntoView {
    let cu = t.d.with_untracked(|d| d.l.the.o(&ma).cloned());
    let moi = cu.is_none();
    // Ô đã có dữ liệu thì không đổi kiểu được: dữ liệu cũ không còn đúng kiểu
    let khoa_kieu = t.goc.with_value(|g| g.as_ref().is_some_and(|g| g.co_du_lieu.contains(&ma)));
    let cu = cu.unwrap_or_default();
    let ten = RwSignal::new(cu.ten.clone());
    let loai = RwSignal::new(cu.loai);
    let chon = RwSignal::new(cu.chon.join("\n"));
    let bat_buoc = RwSignal::new(cu.bat_buoc);
    let khi = RwSignal::new(cu.khi.clone());
    let loi = RwSignal::new(None::<String>);
    let dk = t.d.with_untracked(|d| o_dieu_kien(&d.l.the, (!moi).then_some(ma.as_str())));
    let ma = StoredValue::new(ma);
    let xong = move || {
        let o = OThe {
            ma: ma.get_value(),
            ten: ten.get_untracked().trim().to_string(),
            loai: loai.get_untracked(),
            bat_buoc: bat_buoc.get_untracked() && !loai.get_untracked().la_tep(),
            chon: if loai.get_untracked() == LoaiO::Chon { chon.get_untracked().lines().map(|c| c.trim().to_string()).filter(|c| !c.is_empty()).collect() } else { vec![] },
            khi: khi.get_untracked(),
        };
        if o.ten.is_empty() {
            return loi.set(Some("Đặt tên cột.".into()));
        }
        if o.loai == LoaiO::Chon && o.chon.is_empty() {
            return loi.set(Some("Ghi các mục để chọn, mỗi dòng một mục.".into()));
        }
        if t.d.with_untracked(|d| d.l.the.o.iter().any(|c| c.ma != o.ma && c.ten.to_lowercase() == o.ten.to_lowercase())) {
            return loi.set(Some(format!("Đã có cột tên \"{}\".", o.ten)));
        }
        if moi {
            t.them_o(o);
        } else {
            t.sua(|t| {
                let doi_kieu = t.o(&o.ma).is_some_and(|c| c.loai != o.loai || c.chon.iter().any(|m| !o.chon.contains(m)));
                if doi_kieu {
                    // Phép tính dùng kiểu cũ, mục chọn cũ không còn đúng: bỏ những cái đó, giữ ô ở nguyên vị trí
                    don_theo(t, &o);
                }
                if let Some(c) = t.o.iter_mut().find(|c| c.ma == o.ma) {
                    *c = o;
                }
            });
        }
        on_dong.run(());
    };
    view! {
        <Dialog title=if moi { "Thêm cột" } else { "Sửa cột" } on_close=on_dong>
            <form class="flex flex-col gap-3 p-3 md:p-5" data-testid="form-o" on:submit=move |e| { e.prevent_default(); xong(); }>
                <label><span class=NHAN>"Tên cột"</span><input type="text" class=O maxlength=TEN_DAI data-testid="ten-o" prop:value=move || ten.get() on:input=move |e| ten.set(event_target_value(&e)) /></label>
                <fieldset class="m-0 border-0 p-0"><legend class=NHAN>{if khoa_kieu { "Kiểu (đã có dữ liệu nên không đổi được)" } else { "Kiểu" }}</legend>
                    <div class="flex flex-wrap gap-1.5" role="radiogroup">
                        {LoaiO::HET.map(|l| view! {
                            <button type="button" role="radio" aria-checked=move || (loai.get() == l).to_string() disabled=khoa_kieu data-loai=l.ten() on:click=move |_| loai.set(l)
                                class=move || format!("h-9 rounded-full px-3.5 text-[0.8125rem] font-medium disabled:cursor-not-allowed {}", if loai.get() == l { "bg-ui-accent-2 text-ui-surface" } else { "bg-ui-due-bg text-ui-ink" })>{l.ten()}</button>
                        }).collect_view()}
                    </div>
                    <p class="m-0 mt-1.5 text-[0.8125rem] text-ui-muted">{move || loai.get().vi_du()}</p>
                </fieldset>
                {move || (loai.get() == LoaiO::Chon).then(|| view! {
                    <label><span class=NHAN>"Các mục, mỗi dòng một mục"</span>
                        <textarea rows="4" class="w-full rounded-lg border border-ui-line-strong bg-ui-surface px-3 py-2.5 text-sm text-ui-ink" data-testid="muc-chon" placeholder="Xong\nChưa xong" prop:value=move || chon.get() on:input=move |e| chon.set(event_target_value(&e))></textarea>
                    </label>
                })}
                {move || (!loai.get().la_tep()).then(|| view! {
                    <label class="flex items-center gap-2.5 text-sm"><input type="checkbox" class="size-5" prop:checked=move || bat_buoc.get() on:change=move |e| bat_buoc.set(event_target_checked(&e)) />"Bắt buộc nhập"</label>
                })}
                {(!dk.is_empty()).then(|| view! { <div><span class=NHAN>"Chỉ hiện khi"</span><ChonDieuKien ds=dk khi khong="Luôn hiện" /></div> })}
                <CauLoi loi />
                <DialogActions>
                    <button type="button" class=NUT_PHU on:click=move |_| on_dong.run(())>"Hủy"</button>
                    <button type="submit" data-main="" class=NUT_CHINH data-testid="xong-o">{if moi { "Thêm" } else { "Xong" }}</button>
                </DialogActions>
            </form>
        </Dialog>
    }
}

/// Bỏ phép tính, điều kiện không còn hợp với ô `o` sau khi đổi kiểu hoặc bớt mục chọn.
fn don_theo(t: &mut TheTuTao, o: &OThe) {
    let hop = |k: &Khi| k.o != o.ma || (o.loai == LoaiO::Chon && o.chon.contains(&k.la)) || (o.loai == LoaiO::Tick && k.la == "1");
    let doi_loai = t.o(&o.ma).is_some_and(|c| c.loai != o.loai);
    if doi_loai {
        let bo: Vec<String> = t.tinh_dong.iter().filter(|x| x.a == o.ma || x.b == o.ma).map(|x| x.ma.clone()).collect();
        t.tinh_dong.retain(|x| !bo.contains(&x.ma));
        t.so.retain(|s| s.trang_khac.is_some() || (s.o != o.ma && !bo.contains(&s.o)));
        if t.gom == o.ma && !matches!(o.loai, LoaiO::Nguoi | LoaiO::Chon | LoaiO::ThietBi) {
            t.gom.clear();
        }
    }
    t.so.retain(|s| s.khi.as_ref().is_none_or(hop));
    for c in &mut t.o {
        if c.khi.as_ref().is_some_and(|k| !hop(k)) {
            c.khi = None;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn doi_kieu_bo_phep_tinh_cu() {
        for m in crate::the_tu_tao::mau::MAU {
            let goc = (m.tao)();
            for o in &goc.o {
                for l in LoaiO::HET {
                    let mut t = goc.clone();
                    let moi = OThe { loai: l, chon: if l == LoaiO::Chon { vec!["Mục".into()] } else { vec![] }, khi: None, ..o.clone() };
                    don_theo(&mut t, &moi);
                    *t.o.iter_mut().find(|c| c.ma == o.ma).unwrap() = moi;
                    if t.o.iter().any(|o| !o.loai.la_tep()) {
                        t.sach().unwrap_or_else(|e| panic!("{} · {} → {}: {e}", m.ten, o.ten, l.ten()));
                    }
                }
            }
        }
    }
}
