//! Cửa sổ Nhập, Xuất, Chuyển kho, Kiểm kê một vật tư.

use std::time::Duration;

use leptos::prelude::*;

use super::chung::{so_con, ChonChot, CauLoi, NHAN, NUT_CHINH, NUT_PHU, O};
use crate::components::anh::{AnhChon, AnhForm, HangGuiAnh};
use crate::components::toast::Toasts;
use crate::components::ui::{err_text, Dialog, DialogActions};
use crate::sua_chua::api::{suachua_list, RepairFilter, TAB_IN_PROGRESS, TAB_OPEN};
use crate::vat_tu::api::*;
use crate::vat_tu::logic::{doc_so, viet_so};

/// Đang mở cửa sổ nào, sẵn vật tư nào, kho nào.
#[derive(Clone, Default)]
pub struct MoPhieu {
    pub viec: &'static str,
    pub vat_tu: Option<VatTu>,
    pub kho: String,
    /// Sửa lượt này; `None` = ghi lượt mới
    pub sua: Option<Phieu>,
}

impl MoPhieu {
    pub fn sua(p: Phieu) -> Self {
        let viec = VIEC.into_iter().find(|v| *v == p.viec).unwrap_or("KIEM");
        let vat_tu = VatTu { id: p.vat_tu_id.clone(), ma: p.ma.clone(), ten: p.ten.clone(), dvt: p.dvt.clone(), ..Default::default() };
        MoPhieu { viec, vat_tu: Some(vat_tu), kho: p.kho_id.clone(), sua: Some(p) }
    }
}

const VIEC: [&str; 4] = ["NHAP", "XUAT", "CHUYEN", "KIEM"];

/// Ô tìm vật tư: gõ mã hoặc tên, chọn trong danh sách.
#[component]
fn ChonVatTu(chon: RwSignal<Option<VatTu>>, khoa: bool) -> impl IntoView {
    let go = RwSignal::new(String::new());
    let tim = RwSignal::new(String::new());
    // Đợi gõ xong mới tìm
    Effect::new(move |_| {
        let v = go.get();
        if let Ok(h) = set_timeout_with_handle(move || { let _ = tim.try_set(v); }, Duration::from_millis(250)) {
            on_cleanup(move || h.clear());
        }
    });
    let kq = LocalResource::new(move || {
        let tim = tim.get();
        async move { vattu_danh_sach(Loc { tim, ..Default::default() }).await }
    });
    let dong = move || match kq.get() {
        None => view! { <p class="m-0 px-3 py-2 text-sm text-ui-muted">"Đang tìm…"</p> }.into_any(),
        Some(Err(e)) => view! { <p class="m-0 px-3 py-2 text-sm text-ui-count-3-ink">{err_text(&e)}</p> }.into_any(),
        Some(Ok(t)) if t.dong.is_empty() => view! { <p class="m-0 px-3 py-2 text-sm text-ui-muted">"Không tìm thấy"</p> }.into_any(),
        Some(Ok(t)) => {
            let con = t.tong.saturating_sub(30);
            view! {
                {t.dong.into_iter().take(30).map(|v| {
                    let chu = format!("{} · {}", v.ma, v.ten);
                    let phu = [v.quy_cach.clone(), format!("còn {}", so_con(v.con))].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(" · ");
                    view! {
                        <button type="button" class="block w-full border-t border-ui-line-soft px-3 py-2 text-left text-sm first:border-t-0 hover:bg-ui-chip-soft" on:click=move |_| chon.set(Some(v.clone()))>
                            <span class="font-semibold">{chu}</span><span class="block text-xs text-ui-muted">{phu}</span>
                        </button>
                    }
                }).collect_view()}
                {(con > 0).then(|| view! { <p class="m-0 border-t border-ui-line-soft px-3 py-2 text-xs text-ui-muted">{format!("Còn {con} kết quả khác, gõ thêm để tìm")}</p> })}
            }
            .into_any()
        }
    };
    view! {
        <div>
            <label for="vt-tim" class=NHAN>"Vật tư *"</label>
            {move || match chon.get() {
                Some(v) => view! {
                    <div class="flex items-center justify-between gap-2 rounded-lg border border-ui-line-strong px-3 py-2 text-sm">
                        <span class="min-w-0 font-semibold [overflow-wrap:anywhere]">{format!("{} · {}", v.ma, v.ten)}</span>
                        {(!khoa).then(|| view! { <button type="button" class="shrink-0 text-sm font-semibold text-ui-accent" on:click=move |_| chon.set(None)>"Đổi"</button> })}
                    </div>
                }.into_any(),
                None => view! {
                    <input id="vt-tim" type="search" class=O placeholder="Tìm mã, tên, quy cách" autocomplete="off" prop:value=move || go.get() on:input=move |e| go.set(event_target_value(&e)) />
                    <div class="mt-1 max-h-56 overflow-y-auto rounded-lg border border-ui-line" data-testid="ket-qua-tim">{dong}</div>
                }.into_any(),
            }}
        </div>
    }
}

#[component]
pub fn FormPhieu(mo: MoPhieu, on_dong: Callback<()>, on_xong: Callback<()>) -> impl IntoView {
    let toasts = expect_context::<Toasts>();
    let hang = expect_context::<HangGuiAnh>();
    let viec = mo.viec;
    let kiem = viec == "KIEM";
    let chon = RwSignal::new(mo.vat_tu);
    let kho = RwSignal::new(mo.kho);
    let cu = mo.sua;
    let la_sua = cu.is_some();
    let id_sua = StoredValue::new(cu.as_ref().map(|p| p.id.clone()).unwrap_or_default());
    let o = |lay: fn(&Phieu) -> String| RwSignal::new(cu.as_ref().map(lay).unwrap_or_default());
    let (kho_den, so, dung_cho, tinh_trang, ghi_chu) = (o(|p| p.kho_den_id.clone()), o(|p| viet_so(p.so_luong)), o(|p| p.dung_cho.clone()), o(|p| p.tinh_trang.clone()), o(|p| p.ghi_chu.clone()));
    let anh = AnhForm::new();
    let loi = RwSignal::new(None::<String>);
    let ds_kho = LocalResource::new(vattu_lua_chon);
    let cac_kho = move || ds_kho.get().and_then(|r| r.ok()).map(|l| l.kho).unwrap_or_default();
    // Gợi ý phiếu sửa đang mở; ai không xem được MAINTENANCE REQUIRED thì gõ tay
    let phieu_sua = LocalResource::new(move || async move {
        let mut ra = Vec::new();
        if viec == "XUAT" {
            for tab in [TAB_IN_PROGRESS, TAB_OPEN] {
                let f = RepairFilter { tab: tab.into(), category_id: String::new(), equipment_id: String::new(), search: String::new(), page: 1, page_size: 50, ky: None, nam: None };
                if let Ok(r) = suachua_list(f).await {
                    ra.extend(r.items.into_iter().map(|i| format!("{} · {}", i.code, i.target)));
                }
            }
        }
        ra
    });
    // Số còn đọc lại khi chọn vật tư: danh sách đang mở có thể đã cũ
    let con_kho = LocalResource::new(move || {
        let id = chon.with(|c| c.as_ref().map(|v| v.id.clone()));
        async move {
            match id {
                Some(id) if !la_sua => vattu_chi_tiet(id).await.ok().flatten().map(|c| c.vat_tu),
                _ => None,
            }
        }
    });
    let nhac_con = move || {
        let v = con_kho.get().flatten()?;
        let k = kho.get();
        if k.is_empty() {
            return None;
        }
        let chu = if v.con.is_none() { "Vật tư này chưa kiểm kê lần nào".to_string() } else { format!("Theo sổ kho này còn {} {}", viet_so(v.kho.iter().find(|x| x.kho_id == k).map_or(0.0, |x| x.con)), v.dvt) };
        Some(view! { <p class="m-0 mt-1 text-xs text-ui-muted" data-testid="con-kho">{chu}</p> })
    };
    // Vật tư tính theo sổ mà đếm lệch: số theo sổ, chờ chọn số để chốt
    let hoi_chot = RwSignal::new(None::<f64>);
    let chot = RwSignal::new("");
    let luu = Action::new_unsync(move |_: &()| {
        let p = LuuPhieu {
            viec: viec.into(),
            vat_tu: chon.with_untracked(|c| c.as_ref().map(|v| v.id.clone()).unwrap_or_default()),
            so_luong: so.get_untracked(),
            kho: kho.get_untracked(),
            kho_den: kho_den.get_untracked(),
            dung_cho: dung_cho.get_untracked(),
            tinh_trang: tinh_trang.get_untracked(),
            ghi_chu: ghi_chu.get_untracked(),
            chot: chot.get_untracked().into(),
        };
        async move {
            // Ảnh đang nén dở thì chờ, để không mất ảnh vừa chọn
            anh.lay().await.map_err(ServerFnError::new)?;
            let id = id_sua.get_value();
            if !id.is_empty() { vattu_sua_phieu(id, p).await } else if kiem { vattu_ghi_kiem(p).await } else { vattu_ghi_phieu(p).await }
        }
    });
    let ban = luu.pending();
    let doi = crate::components::ui::da_doi(move || [kho, kho_den, so, dung_cho, tinh_trang, ghi_chu].map(|s| s.get()));
    Effect::new(move |_| match luu.value().get() {
        Some(Ok(r)) if r.ok => {
            let ten = chon.with_untracked(|c| c.as_ref().map(|v| v.ten.clone()).unwrap_or_default());
            hang.gui(format!("/vat-tu/anh?phieu={}", r.id), anh.da_chon(), ten, "Mở lại rồi thêm ảnh.", toasts, || ());
            toasts.push(true, r.message);
            on_xong.run(());
        }
        Some(Ok(r)) => {
            hoi_chot.set(r.theo_so);
            loi.set(Some(r.message));
        }
        Some(Err(e)) => loi.set(Some(err_text(&e))),
        None => {}
    });
    let o_kho = move |id: &'static str, nhan: &'static str, v: RwSignal<String>| {
        view! {
            <div>
                <label for=id class=NHAN>{nhan}</label>
                <select id=id class=O on:change=move |e| v.set(event_target_value(&e))>
                    <option value="" selected=move || v.with(|v| v.is_empty())>"Chọn kho"</option>
                    {move || cac_kho().into_iter().map(|k| { let i = k.id.clone(); view! { <option value=k.id selected=move || v.with(|v| *v == i)>{k.ten}</option> } }).collect_view()}
                </select>
            </div>
        }
    };
    let ten = match viec {
        "NHAP" if la_sua => "Sửa lần nhập",
        "XUAT" if la_sua => "Sửa lần xuất",
        "CHUYEN" if la_sua => "Sửa lần chuyển kho",
        _ if la_sua => "Sửa lần kiểm kê",
        "NHAP" => "Nhập vật tư",
        "XUAT" => "Xuất vật tư",
        "CHUYEN" => "Chuyển kho",
        _ => "Kiểm kê",
    };
    view! {
        <Dialog title=ten on_close=on_dong>
            <form class="flex flex-col gap-3 p-3 md:p-5" data-testid="form-phieu" on:submit=move |ev| { ev.prevent_default(); if !ban.get_untracked() { loi.set(None); hoi_chot.set(None); chot.set(""); luu.dispatch(()); } }>
                <ChonVatTu chon khoa=la_sua />
                {(!(kiem && la_sua)).then(|| view! {
                    <div>
                        {o_kho("vt-kho", if viec == "CHUYEN" { "Từ kho *" } else { "Kho *" }, kho)}
                        {nhac_con}
                    </div>
                })}
                {(viec == "CHUYEN").then(|| o_kho("vt-kho-den", "Đến kho *", kho_den))}
                <div>
                    <label for="vt-so" class=NHAN>{move || {
                        let dvt = chon.with(|c| c.as_ref().map(|v| v.dvt.clone()).filter(|d| !d.is_empty()));
                        format!("{}{} *", if kiem { "Đếm được" } else { "Số lượng" }, dvt.map(|d| format!(" ({d})")).unwrap_or_default())
                    }}</label>
                    <input id="vt-so" type="text" inputmode="decimal" autocomplete="off" class=O prop:value=move || so.get() on:input=move |e| so.set(event_target_value(&e)) />
                </div>
                {kiem.then(|| view! {
                    <div>
                        <label for="vt-tt" class=NHAN>"Tình trạng"</label>
                        <select id="vt-tt" class=O on:change=move |e| tinh_trang.set(event_target_value(&e))>
                            <option value="">"Chọn tình trạng"</option>
                            {TINH_TRANG.map(|t| view! { <option value=t selected=tinh_trang.with_untracked(|c| c == t)>{t}</option> }).collect_view()}
                        </select>
                    </div>
                })}
                {(viec == "XUAT" || viec == "NHAP").then(|| view! {
                    <div>
                        <label for="vt-dung" class=NHAN>{if viec == "XUAT" { "Dùng cho" } else { "Nguồn nhập" }}</label>
                        <input id="vt-dung" type="text" class=O autocomplete="off" list="vt-phieu-sua" placeholder=if viec == "XUAT" { "Phiếu sửa, khu vực" } else { "Mua mới, trả lại kho" } prop:value=move || dung_cho.get() on:input=move |e| dung_cho.set(event_target_value(&e)) />
                        <datalist id="vt-phieu-sua">{move || phieu_sua.get().unwrap_or_default().into_iter().map(|p| view! { <option value=p></option> }).collect_view()}</datalist>
                    </div>
                })}
                <div>
                    <label for="vt-ghi" class=NHAN>"Ghi chú"</label>
                    <input id="vt-ghi" type="text" class=O autocomplete="off" prop:value=move || ghi_chu.get() on:input=move |e| ghi_chu.set(event_target_value(&e)) />
                </div>
                {(!la_sua).then(|| view! { <AnhChon picks=anh khoa=ban max=4 label="Ảnh" lop_nhan=NHAN /> })}
                <CauLoi loi />
                {move || hoi_chot.get().zip(so.with(|s| doc_so(s))).map(|(theo_so, dem)| view! { <ChonChot dem theo_so ban chon=Callback::new(move |c| { chot.set(c); loi.set(None); hoi_chot.set(None); luu.dispatch(()); }) /> })}
                <DialogActions>
                    <button type="button" class=NUT_PHU on:click=move |_| on_dong.run(())>"Hủy"</button>
                    <button type="submit" data-main="" class=NUT_CHINH disabled=move || ban.get() || (la_sua && !doi.get()) data-testid="luu-phieu">{move || if ban.get() { "Đang lưu…" } else { "Lưu" }}</button>
                </DialogActions>
            </form>
        </Dialog>
    }
}
