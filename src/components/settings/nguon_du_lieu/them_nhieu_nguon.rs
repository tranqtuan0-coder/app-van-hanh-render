//! Thêm nhiều nguồn một lượt: dán nhiều Google Sheet, tick các tab, đặt tên, mỗi tab thành một nguồn đồng bộ.
//! Sửa một nguồn đã có: `form_nguon.rs`; tự ghép cột của Dữ liệu chung: `o_du_lieu_chung/them_nguon.rs`.

use std::collections::BTreeMap;

use leptos::prelude::*;

use crate::components::ui::OGhepCot;
use super::chung::{interval_label, kind_label, CANCEL_CLASS, INPUT_CLASS, INTERVAL_CHOICES, LABEL_CLASS, SUBMIT_CLASS};
use crate::api::du_lieu_chung::{dlc_luu_nguon, dlc_xem_tab, dlc_xem_truoc, DanhSach, NguonInput, XemTruoc};
use crate::api::equipment::MutationResult;
use crate::api::ghep_cot::{Ghep, GhepXem};
use crate::api::nhieu_bang::TabChon;
use crate::api::sheet_sources::{create_sheet_source, sheet_source_tabs, SheetSourceInput, VAT_TU, VT_KIEM_KE, VT_NHAP_XUAT};
use crate::components::format::fmt_int;
use crate::components::modal::Modal;
use crate::components::nhieu_bang::{ChonNhieuBang, DangDoc, NhieuBang};
use crate::components::toast::Toasts;
use crate::components::ui::err_text;
use crate::vat_tu::api::vattu_nguon_tab;

const TEN_DAI: usize = 60;

#[derive(Clone)]
pub(super) enum LoaiNguon {
    /// `kind` của Bảo trì, Lịch tiệc, Năng Lượng, Vật tư, thẻ tự tạo
    DongBo(String),
    DungChung(DanhSach),
}

/// Các cột của tab do máy chủ đọc được (`kem.cot`); Dữ liệu chung ghép cột riêng nên không có.
fn cot_cua(t: &TabChon) -> Option<GhepXem> {
    leptos::serde_json::from_str(t.tab.kem.get("cot")?).ok()
}

/// "Tên file - Tên tab", cắt ở tên file để tên tab còn đủ.
fn ten_goi_y(t: &TabChon) -> String {
    let tab: String = t.tab.ten.chars().take(TEN_DAI).collect();
    let con = TEN_DAI.saturating_sub(tab.chars().count() + 3);
    let tep: String = t.tep.chars().take(con).collect();
    if tep.trim().is_empty() { tab } else { format!("{} - {tab}", tep.trim()) }
}

fn ket(r: Result<MutationResult, ServerFnError>) -> Result<String, String> {
    match r {
        Ok(r) if r.ok => Ok(r.message),
        Ok(r) => Err(r.message),
        Err(e) => Err(err_text(&e)),
    }
}

fn tom_tat(x: XemTruoc) -> Result<String, String> {
    if !x.ok {
        return Err(x.message);
    }
    let so = |n: usize| fmt_int(n as i64);
    let mut c = vec![format!("Đọc {} dòng, sẽ thêm {} mục", so(x.dong_doc), so(x.se_them))];
    c.extend(x.trung.iter().map(|(ten, n)| format!("{} mã trùng với {ten}", fmt_int(*n))));
    // Dòng bị bỏ và dòng vẫn lấy nhưng có ô sai là hai việc khác nhau
    let ke = |muc: &str| x.loi.iter().filter(|i| i.line > 0 && i.severity == muc).map(|i| format!("dòng {}: {}", i.line, i.message)).collect::<Vec<_>>();
    let vai = |ds: &[String], tong: usize| format!("{}{}", ds.iter().take(5).cloned().collect::<Vec<_>>().join("; "), if tong > ds.len().min(5) { "; …" } else { "" });
    if x.dong_loi > 0 {
        c.push(format!("{} dòng không lấy được ({})", so(x.dong_loi), vai(&ke("ERROR"), x.dong_loi)));
    }
    let nhac = ke("WARNING");
    if !nhac.is_empty() {
        c.push(format!("Cần xem lại: {}", vai(&nhac, nhac.len())));
    }
    Ok(c.join(". "))
}

#[component]
pub(super) fn ThemNhieuNguon(
    loai: LoaiNguon,
    on_close: Callback<()>,
    on_saved: Callback<()>,
    /// Đã thêm được một phần, cửa sổ còn mở
    on_doi: Callback<()>,
) -> impl IntoView {
    let toasts = expect_context::<Toasts>();
    let n = NhieuBang::default();
    let ten = RwSignal::new(BTreeMap::<(String, String), String>::new());
    let ghep = RwSignal::new(BTreeMap::<(String, String), Ghep>::new());
    let phut = RwSignal::new(0i32);
    let da_xem = RwSignal::new(false);
    let ten_cua = move |t: &TabChon| ten.with(|m| m.get(&(t.link.clone(), t.tab.ten.clone())).cloned()).unwrap_or_else(|| ten_goi_y(t));
    let ghep_cua = move |t: &TabChon| ghep.with(|m| m.get(&(t.link.clone(), t.tab.ten.clone())).cloned()).or_else(|| cot_cua(t).map(|x| x.ghep)).unwrap_or_default();
    let con_thieu = Memo::new(move |_| n.da_chon().iter().any(|t| cot_cua(t).is_some_and(|x| !x.thieu(&ghep_cua(t)).is_empty())));
    let (chung, ten_loai) = match &loai {
        LoaiNguon::DongBo(k) => (false, kind_label(k).to_string()),
        LoaiNguon::DungChung(d) => (true, d.ten.clone()),
    };
    let loai = StoredValue::new(loai);
    let doc = Callback::new(move |l: String| match loai.get_value() {
        LoaiNguon::DongBo(k) if k == VAT_TU || k == VT_NHAP_XUAT => Box::pin(vattu_nguon_tab(l, false)) as DangDoc,
        LoaiNguon::DongBo(k) if k == VT_KIEM_KE => Box::pin(vattu_nguon_tab(l, true)) as DangDoc,
        LoaiNguon::DongBo(k) => Box::pin(sheet_source_tabs(k, l)) as DangDoc,
        LoaiNguon::DungChung(d) => Box::pin(dlc_xem_tab(d.id, l)) as DangDoc,
    });
    let dlc = move |t: &TabChon| {
        let danh_sach_id = match loai.get_value() { LoaiNguon::DungChung(d) => d.id, LoaiNguon::DongBo(_) => String::new() };
        NguonInput {
            danh_sach_id,
            ten: untrack(|| ten_cua(t)),
            link: t.link.clone(),
            tab: t.tab.ten.clone(),
            hang_tieu_de: t.tab.hang as i32,
            tu_dong_bo: phut.get_untracked(),
            ghep: t.tab.kem.get("ghep").and_then(|g| leptos::serde_json::from_str(g).ok()).unwrap_or_default(),
            ..Default::default()
        }
    };
    let xem_truoc = move |_| {
        leptos::task::spawn_local(async move {
            let (xong, _) = n.lam_tung_tab(false, move |t| {
                let v = dlc(&t);
                async move { dlc_xem_truoc(v).await.map_err(|e| err_text(&e)).and_then(tom_tat) }
            }).await;
            da_xem.set(xong > 0);
        });
    };
    let luu = move |_| {
        leptos::task::spawn_local(async move {
            let (xong, hong) = n.lam_tung_tab(true, move |t| {
                let k = loai.get_value();
                let (v, ten) = (dlc(&t), untrack(|| ten_cua(&t)));
                let cach = cot_cua(&t).and_then(|_| leptos::serde_json::to_string(&untrack(|| ghep_cua(&t))).ok()).unwrap_or_default();
                async move {
                    ket(match k {
                        LoaiNguon::DungChung(_) => dlc_luu_nguon(v).await,
                        LoaiNguon::DongBo(kind) => create_sheet_source(SheetSourceInput {
                            // Mục của Vật tư chỉ để chia nhóm trên màn hình
                            kind: if kind == VT_KIEM_KE || kind == VT_NHAP_XUAT { VAT_TU.into() } else { kind },
                            label: ten,
                            sheet_input: t.link,
                            sheet_range: t.tab.kem.get("vung").cloned().unwrap_or_default(),
                            header_row: t.tab.hang as i32,
                            ghep_cot: cach,
                        }).await,
                    })
                }
            }).await;
            if hong == 0 {
                toasts.push(true, format!("Đã thêm {xong} nguồn."));
                leptos::task::spawn_local(crate::api::giao_dien::nap_lai_cot());
                on_saved.run(());
            } else if xong > 0 {
                on_doi.run(());
            }
        });
    };
    let o_ten = Callback::new(move |t: TabChon| {
        let khoa = StoredValue::new((t.link.clone(), t.tab.ten.clone()));
        let (dau, nhan) = (untrack(|| ten_cua(&t)), format!("Tên nguồn của tab {}", t.ten()));
        let cot = cot_cua(&t).map(|x| {
            let t = StoredValue::new(t.clone());
            view! { <OGhepCot xem=x ghep=Signal::derive(move || t.with_value(ghep_cua)) khoa_lai=n.ban on_doi=Callback::new(move |g| ghep.update(|m| { m.insert(khoa.get_value(), g); })) /> }
        });
        view! { <input type="text" maxlength="60" class="h-9 w-full rounded-lg border border-ui-line-strong bg-ui-surface px-2 text-[0.8125rem] text-ui-ink sm:w-64" aria-label=nhan disabled=move || n.ban.get()
            prop:value=dau on:input=move |e| ten.update(|m| { m.insert(khoa.get_value(), event_target_value(&e)); }) /> {cot} }.into_any()
    });
    let so = move || n.so_chon();
    view! {
        <Modal title=format!("Thêm nguồn: {ten_loai}") on_close=on_close wide=true>
            <div class="space-y-4" data-testid="them-nhieu-nguon">
                <ChonNhieuBang n=n excel=false doc=doc kem=o_ten khi_doi=Callback::new(move |()| da_xem.set(false)) />
                {chung.then(|| view! {
                    <label class="block">
                        <span class=LABEL_CLASS>"Tự đồng bộ (áp dụng cho mọi tab đã tick)"</span>
                        <select class=INPUT_CLASS on:change=move |e| phut.set(event_target_value(&e).parse().unwrap_or(0))>
                            <option value="0">"Chỉ khi bấm"</option>
                            {INTERVAL_CHOICES.iter().map(|m| view! { <option value=m.to_string()>{interval_label(*m)}</option> }).collect_view()}
                        </select>
                    </label>
                })}
            </div>
            <div class="mt-6 flex flex-wrap justify-end gap-2">
                <button type="button" class=CANCEL_CLASS on:click=move |_| on_close.run(())>"Đóng"</button>
                {move || if chung && !da_xem.get() {
                    view! { <button type="button" class=SUBMIT_CLASS data-testid="nhieu-xem" disabled=move || n.ban.get() || so() == 0 on:click=xem_truoc>{move || if n.ban.get() { "Đang đọc…".to_string() } else { format!("Xem trước {} tab", so()) }}</button> }.into_any()
                } else {
                    view! { <button type="button" class=SUBMIT_CLASS data-testid="nhieu-luu" disabled=move || n.ban.get() || so() == 0 || con_thieu.get() on:click=luu>{move || if n.ban.get() { "Đang lưu…".to_string() } else if chung { format!("Lưu và đồng bộ {} nguồn", so()) } else { format!("Thêm {} nguồn", so()) }}</button> }.into_any()
                }}
            </div>
        </Modal>
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::api::nhieu_bang::TabXem;

    #[test]
    fn ten_goi_y_vua_60_ky_tu() {
        let t = |tep: &str, tab: &str| ten_goi_y(&TabChon { link: String::new(), tep: tep.into(), tab: TabXem { ten: tab.into(), ..Default::default() } });
        assert_eq!(t("Kho 2026", "Tháng 1"), "Kho 2026 - Tháng 1");
        let dai = t(&"Tệp ".repeat(30), "Tháng 1");
        assert!(dai.chars().count() <= TEN_DAI && dai.ends_with(" - Tháng 1"), "{dai}");
        assert_eq!(t("Kho", &"x".repeat(80)).chars().count(), TEN_DAI);
    }

    #[test]
    fn tom_tat_tach_dong_bo_va_dong_nhac() {
        let l = |line, severity: &str, message: &str| crate::api::import::IssueDto { line, severity: severity.into(), message: message.into(), ..Default::default() };
        let x = XemTruoc { ok: true, dong_doc: 3, se_them: 2, dong_loi: 1, loi: vec![l(2, "WARNING", "ngày sai"), l(4, "ERROR", "thiếu mã")], ..Default::default() };
        assert_eq!(tom_tat(x).unwrap(), "Đọc 3 dòng, sẽ thêm 2 mục. 1 dòng không lấy được (dòng 4: thiếu mã). Cần xem lại: dòng 2: ngày sai");
    }
}
