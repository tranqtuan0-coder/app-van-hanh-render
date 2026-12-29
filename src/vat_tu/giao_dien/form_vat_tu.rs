//! Cửa sổ Thêm, Sửa vật tư.

use leptos::prelude::*;

use super::chung::{anh_url, CauLoi, NHAN, NUT_CHINH, NUT_PHU, O};
use crate::components::anh::{AnhChon, AnhForm, HangGuiAnh};
use crate::components::toast::Toasts;
use crate::components::ui::{err_text, Dialog, DialogActions};
use crate::vat_tu::api::*;
use crate::vat_tu::logic::viet_so;

/// `sua` = `None` là thêm mới. `on_xong` nhận id vật tư.
#[component]
pub fn FormVatTu(
    sua: Option<VatTu>,
    /// Có quyền `vattu.sua`: thấy ô Cách tính tồn
    du: bool,
    on_dong: Callback<()>,
    on_xong: Callback<String>,
) -> impl IntoView {
    let toasts = expect_context::<Toasts>();
    let hang = expect_context::<HangGuiAnh>();
    let la_sua = sua.is_some();
    let cu = sua.unwrap_or_else(|| VatTu { loai: "VT".into(), ..Default::default() });
    let (id, ban_cu) = (StoredValue::new(cu.id.clone()), cu.ban);
    let o = |v: &str| RwSignal::new(v.to_string());
    let (ma, ten, quy_cach, nhom, loai, dvt, ghi_chu) = (o(&cu.ma), o(&cu.ten), o(&cu.quy_cach), o(&cu.nhom), o(&cu.loai), o(&cu.dvt), o(&cu.ghi_chu));
    let cach = o(&cu.cach);
    let toi_thieu = RwSignal::new(cu.toi_thieu.map(viet_so).unwrap_or_default());
    let (dang_co, kho) = (o(""), o(""));
    let anh = AnhForm::new();
    let anh_cu = RwSignal::new(cu.anh.clone());
    let co_anh_cu = cu.anh.is_some();
    let loi = RwSignal::new(None::<String>);
    let chon = LocalResource::new(vattu_lua_chon);
    let lua = move || chon.get().and_then(|r| r.ok()).unwrap_or_default();
    let luu = Action::new_unsync(move |_: &()| {
        let v = LuuVatTu {
            id: id.get_value(),
            ban: ban_cu,
            ma: ma.get_untracked(),
            ten: ten.get_untracked(),
            quy_cach: quy_cach.get_untracked(),
            nhom: nhom.get_untracked(),
            loai: loai.get_untracked(),
            dvt: dvt.get_untracked(),
            toi_thieu: toi_thieu.get_untracked(),
            ghi_chu: ghi_chu.get_untracked(),
            so_dang_co: dang_co.get_untracked(),
            kho: kho.get_untracked(),
            cach: cach.get_untracked(),
        };
        let bo_cu = co_anh_cu && anh_cu.with_untracked(|a| a.is_none());
        async move {
            // Ảnh đang nén dở thì chờ, để không mất ảnh vừa chọn
            let bo_anh = anh.lay().await.map_err(ServerFnError::new)?.is_empty() && bo_cu;
            let r = vattu_luu(v).await?;
            if r.ok && bo_anh {
                let x = vattu_xoa_anh(r.id.clone()).await?;
                if !x.ok {
                    return Ok(DaLuu { message: x.message, ..Default::default() });
                }
            }
            Ok::<_, ServerFnError>(r)
        }
    });
    let ban = luu.pending();
    let doi = crate::components::ui::da_doi(move || ([ma, ten, quy_cach, nhom, loai, dvt, toi_thieu, ghi_chu, cach].map(|s| s.get()), anh_cu.get()));
    Effect::new(move |_| match luu.value().get() {
        Some(Ok(r)) if r.ok => {
            hang.gui(format!("/vat-tu/anh?vat_tu={}", r.id), anh.da_chon(), ten.get_untracked(), "Mở lại rồi thêm ảnh.", toasts, || ());
            toasts.push(true, r.message);
            on_xong.run(r.id);
        }
        Some(Ok(r)) => loi.set(Some(r.message)),
        Some(Err(e)) => loi.set(Some(err_text(&e))),
        None => {}
    });
    let chu = move |id: &'static str, nhan: &'static str, v: RwSignal<String>, goi_y: &'static str, so: bool, ds: &'static str| {
        view! {
            <div class="min-w-0">
                <label for=id class=NHAN>{nhan}</label>
                <input id=id type="text" class=O autocomplete="off" inputmode=if so { "decimal" } else { "text" } placeholder=goi_y list=(!ds.is_empty()).then_some(ds) prop:value=move || v.get() on:input=move |e| v.set(event_target_value(&e)) />
            </div>
        }
    };
    let goi = move |id: &'static str, lay: fn(LuaChon) -> Vec<String>| view! { <datalist id=id>{move || lay(lua()).into_iter().map(|x| view! { <option value=x></option> }).collect_view()}</datalist> };
    view! {
        <Dialog title=if la_sua { "Sửa vật tư" } else { "Thêm vật tư" } on_close=on_dong>
            <form class="flex flex-col gap-3 p-3 md:p-5" data-testid="form-vat-tu" on:submit=move |ev| { ev.prevent_default(); if !ban.get_untracked() { loi.set(None); luu.dispatch(()); } }>
                {chu("vt-ten", crate::giao_dien::them(crate::giao_dien::cot_vt("TÊN VẬT TƯ", "Tên"), " *"), ten, "", false, "")}
                <div class="grid grid-cols-2 gap-3">
                    {chu("vt-ma", if la_sua { crate::giao_dien::them(crate::giao_dien::cot_vt("ID HANG", "Mã"), " *") } else { crate::giao_dien::cot_vt("ID HANG", "Mã") }, ma, if la_sua { "" } else { "Để trống: tự đặt mã" }, false, "")}
                    <div>
                        <label for="vt-loai" class=NHAN>"Loại *"</label>
                        <select id="vt-loai" class=O on:change=move |e| loai.set(event_target_value(&e))>
                            {LOAI.map(|(k, t)| view! { <option value=k selected=loai.with_untracked(|l| l == k)>{t}</option> }).collect_view()}
                        </select>
                    </div>
                    {chu("vt-qc", crate::giao_dien::cot_vt("QUY CÁCH", "Quy cách"), quy_cach, "", false, "")}
                    {chu("vt-nhom", crate::giao_dien::cot_vt("NHÓM", "Nhóm"), nhom, "", false, "vt-ds-nhom")}
                    {chu("vt-dvt", crate::giao_dien::cot_vt("DVT", "Đơn vị tính"), dvt, "", false, "vt-ds-dvt")}
                    {chu("vt-min", "Mức tối thiểu", toi_thieu, "Báo Sắp hết", true, "")}
                    {(!la_sua).then(|| view! {
                        {chu("vt-co", "Số đang có", dang_co, "Để trống: chưa kiểm", true, "")}
                        <div>
                            <label for="vt-kho-co" class=NHAN>"Ở kho"</label>
                            <select id="vt-kho-co" class=O on:change=move |e| kho.set(event_target_value(&e))>
                                <option value="">"Chọn kho"</option>
                                {move || lua().kho.into_iter().map(|k| view! { <option value=k.id>{k.ten}</option> }).collect_view()}
                            </select>
                        </div>
                    })}
                </div>
                {du.then(|| view! { <div>
                    <label for="vt-cach" class=NHAN>"Cách tính tồn"</label>
                    <select id="vt-cach" class=O on:change=move |e| cach.set(event_target_value(&e))>
                        <option value="" selected=cach.with_untracked(|c| c.is_empty())>"Theo loại, nhóm"</option>
                        {CACH.map(|(k, t, _)| view! { <option value=k selected=cach.with_untracked(|c| c == k)>{t}</option> }).collect_view()}
                    </select>
                    <p class="m-0 mt-1 text-xs text-ui-muted">{move || cach.with(|c| CACH.iter().find(|x| x.0 == c).map(|x| x.2))}</p>
                </div> })}
                {goi("vt-ds-nhom", |l| l.nhom)}
                {goi("vt-ds-dvt", |l| l.dvt)}
                {chu("vt-ghi-chu", crate::giao_dien::cot_vt("GHI CHÚ", "Ghi chú"), ghi_chu, "", false, "")}
                {move || anh_cu.get().map(|a| view! {
                    <div>
                        <span class=NHAN>"Ảnh đang có"</span>
                        <div class="flex items-center gap-3"><img src=anh_url(&a) alt="Ảnh đang có" class="size-16 rounded-lg border border-ui-line object-cover" /><button type="button" class="text-sm text-ui-count-3-ink" on:click=move |_| anh_cu.set(None)>"Xóa ảnh"</button></div>
                    </div>
                })}
                <AnhChon picks=anh khoa=ban max=1 label=if co_anh_cu { "Đổi ảnh" } else { "Ảnh" } lop_nhan=NHAN />
                <CauLoi loi />
                <DialogActions>
                    <button type="button" class=NUT_PHU on:click=move |_| on_dong.run(())>"Hủy"</button>
                    <button type="submit" data-main="" class=NUT_CHINH disabled=move || ban.get() || (la_sua && !doi.get() && anh.so() == 0) data-testid="luu-vat-tu">{move || if ban.get() { "Đang lưu…" } else { "Lưu" }}</button>
                </DialogActions>
            </form>
        </Dialog>
    }
}
