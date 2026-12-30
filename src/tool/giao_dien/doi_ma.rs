//! Tool hỗ trợ › Đổi ID thiết bị (`/tool/doi-ma`): soạn bảng ID mới, tên mới (gợi ý, Excel, Google Sheet, sửa tay), xem trước,
//! đổi một lượt, lịch sử, trả lại như cũ. Phần đã chốt: `docs/giao-dien/tool-ho-tro.md` mục 4.

use std::collections::BTreeMap;

use leptos::prelude::*;

use super::super::api::*;
use super::super::kieu::KetQua;
use super::super::kieu_doi_ma::*;
use super::chuyen_doi::{Hoi, TaiKhoanGoogle, BANG, DO, H2, NHAN, O_NHAP, VANG, XAM, XANH};
use super::{KHUNG, NUT_CHINH, NUT_LOC, NUT_PHU, TD, TH};
use crate::api::export::build;
use crate::api::nhieu_bang::TabChon;
use crate::components::equipment_table::{ErrorNotice, TableSkeleton};
use crate::components::nhieu_bang::{ChonNhieuBang, DangDoc, NhieuBang};
use crate::components::toast::Toasts;
use crate::components::ui::o_chon_go::OChonGo;
use crate::components::ui::{err_text, Dialog, DialogActions, ExportButtons, NutAnHien, PhanTrang, CHON};
use crate::state::UserContext;

const XUAT: &str = "/tool/doi-ma/xuat";
const O_DAU_MA: &str = "h-9 w-28 rounded-lg border border-ui-line-strong bg-ui-surface px-2.5 font-mono text-sm uppercase text-ui-ink";
const LAN_MOI_TRANG: i64 = 20;
const XEM: [(&str, &str); 3] = [("", "Tất cả"), ("doi", "Có thay đổi"), ("loi", "Lỗi")];

#[derive(Clone, Copy)]
struct Ctx {
    loc: RwSignal<LocDoi>,
    /// Trang đang xem; giữ nguyên trong lúc tải lại để không mất chỗ đang gõ
    bang: RwSignal<Option<Result<TrangDoi, String>>>,
    moi: RwSignal<u32>,
    toasts: Toasts,
}

impl Ctx {
    fn xong(&self, k: Result<KetQua, ServerFnError>) -> bool {
        let ok = matches!(&k, Ok(k) if k.ok);
        match k {
            Ok(k) if k.message.is_empty() => {}
            Ok(k) => self.toasts.push(k.ok, k.message),
            Err(e) => self.toasts.push(false, err_text(&e)),
        }
        self.moi.update(|m| *m += 1);
        ok
    }
    fn dem(&self, f: fn(&TrangDoi) -> usize) -> usize {
        self.bang.with(|b| b.as_ref().and_then(|b| b.as_ref().ok()).map(f).unwrap_or_default())
    }
}

pub(super) fn dau_bang(cot: &'static [&'static str]) -> impl IntoView {
    view! { <thead><tr>{cot.iter().map(|c| view! { <th class=TH>{*c}</th> }).collect_view()}</tr></thead> }
}

#[component]
pub fn DoiMaPage() -> impl IntoView {
    let ctx = Ctx { loc: RwSignal::new(LocDoi { trang: 1, ..Default::default() }), bang: RwSignal::new(None), moi: RwSignal::new(0), toasts: expect_context::<Toasts>() };
    let tai = LocalResource::new(move || { ctx.moi.track(); tool_dm_trang(ctx.loc.get()) });
    Effect::new(move |_| {
        if let Some(r) = tai.get() {
            ctx.bang.set(Some(r.map_err(|e| err_text(&e))));
        }
    });
    let nguoi = expect_context::<UserContext>().0;
    let la_admin = LocalResource::new(move || async move { matches!(nguoi.await, Ok(Some(u)) if u.role == "ADMIN") });
    let admin = Signal::derive(move || la_admin.get().unwrap_or(false));
    // Nguồn đang mở: "" | "excel" | "sheet"
    let them = RwSignal::new("");
    let (hoi_bo, hoi_doi) = (RwSignal::new(false), RwSignal::new(false));
    // Đầu mã của ID gợi ý: chưa gõ thì theo đầu mã đang dùng nhiều nhất
    let dau_go = RwSignal::new(None::<String>);
    let dau_ma = Memo::new(move |_| dau_go.get().unwrap_or_else(|| ctx.bang.with(|b| match b { Some(Ok(t)) => t.dau_ma.clone(), _ => String::new() })));
    let dau_ma_ds = Memo::new(move |_| ctx.bang.with(|b| match b { Some(Ok(t)) => t.dau_ma_ds.clone(), _ => vec![] }));
    let goi_y = Action::new(move |_: &()| async move { ctx.xong(tool_dm_goi_y(ctx.loc.get_untracked(), dau_ma.get_untracked()).await); });
    let bo_het = Action::new(move |_: &()| async move { ctx.xong(tool_dm_bo_het().await); });
    let lam_tiep = Action::new(move |_: &()| async move { ctx.xong(tool_dm_lam_tiep().await); });
    let mo_them = move |k: &'static str| them.update(|t| *t = if *t == k { "" } else { k });
    let dong_them = Callback::new(move |_| { them.set(""); ctx.moi.update(|m| *m += 1); });
    view! {
        <div class="flex flex-col gap-3 px-1 pt-2 text-ui-ink md:px-0 md:pt-3.5" data-testid="tool-doi-ma">
            <h1 class="m-0 text-2xl font-bold md:text-[1.75rem]">"Đổi ID thiết bị"</h1>
            <p class="m-0 rounded-xl border border-ui-line bg-ui-surface p-6 text-center text-sm text-ui-muted md:hidden">"Tool hỗ trợ chỉ dùng trên máy tính."</p>
            <div class="flex flex-col gap-3 max-md:hidden">
                <Show when=move || ctx.bang.with(|b| matches!(b, Some(Ok(t)) if t.do_dang))>
                    <div class="flex items-center justify-between gap-3 rounded-xl border border-ui-line bg-ui-warn-bg px-4 py-3 text-sm text-ui-warn-ink" role="alert" data-testid="do-dang">
                        "Lần đổi trước bị ngắt giữa chừng. Đồng bộ Google Sheet đang tạm dừng cho tới khi làm xong."
                        <Show when=move || admin.get()><button type="button" class=NUT_CHINH disabled=move || lam_tiep.pending().get() on:click=move |_| { lam_tiep.dispatch(()); }>"Làm tiếp"</button></Show>
                    </div>
                </Show>
                <section class=KHUNG>
                    <div class="flex flex-wrap items-center justify-between gap-2">
                        <div class="flex flex-wrap items-center gap-1.5">
                            <label class="flex items-center gap-1.5 text-[0.8125rem] font-semibold">"Đầu mã"
                                <OChonGo nhan="Đầu mã" lop=O_DAU_MA toi_da=12 gia_tri=dau_ma ds=dau_ma_ds on_doi=Callback::new(move |v| dau_go.set(Some(v))) />
                            </label>
                            <button type="button" class=NUT_CHINH disabled=move || goi_y.pending().get() || dau_ma.with(|d| d.trim().is_empty()) on:click=move |_| { goi_y.dispatch(()); }>{move || if goi_y.pending().get() { "Đang gợi ý…" } else { "Gợi ý ID" }}</button>
                            <button type="button" class=NUT_PHU aria-expanded=move || (them.get() == "excel").to_string() on:click=move |_| mo_them("excel")>"Đưa file Excel"</button>
                            <button type="button" class=NUT_PHU aria-expanded=move || (them.get() == "sheet").to_string() on:click=move |_| mo_them("sheet")>"Đưa Google Sheet"</button>
                            <button type="button" class=NUT_PHU disabled=move || ctx.dem(|t| t.so_doi) == 0 on:click=move |_| hoi_bo.set(true)>"Bỏ bảng đang soạn"</button>
                        </div>
                        <ExportButtons path=XUAT feature="tool.doi_ma" query=Signal::stored(String::new()) />
                    </div>
                    <Show when=move || them.get() == "excel"><NhanBang sheet=false ctx=ctx xong=dong_them /></Show>
                    <Show when=move || them.get() == "sheet"><NhanBang sheet=true ctx=ctx xong=dong_them /></Show>
                    <BoLoc ctx=ctx />
                    <BangSoan ctx=ctx />
                    <div class="flex flex-wrap items-center justify-end gap-2">
                        <Show when=move || ctx.dem(|t| t.so_loi).gt(&0)><button type="button" class=format!("{NHAN} {DO} cursor-pointer") data-testid="toi-dong-loi" on:click=move |_| ctx.loc.update(|l| (l.xem, l.trang) = ("loi".into(), 1))>{move || format!("{} dòng lỗi chưa đổi, xem và sửa", ctx.dem(|t| t.so_loi))}</button></Show>
                        <Show when=move || admin.get() && ctx.bang.with(|b| matches!(b, Some(Ok(t)) if t.so_doi == 0))><span class="text-[0.8125rem] text-ui-muted">"Chưa có ID hoặc tên mới nào"</span></Show>
                        <Show when=move || !admin.get()><span class="text-[0.8125rem] text-ui-muted">"Admin bấm đổi"</span></Show>
                        <button type="button" class=NUT_CHINH data-testid="nut-xem-truoc" disabled=move || !admin.get() || ctx.dem(|t| t.so_doi - t.so_loi) == 0 on:click=move |_| hoi_doi.set(true)>
                            {move || match ctx.dem(|t| t.so_doi - t.so_loi) { 0 => "Xem trước và đổi".to_string(), n => format!("Xem trước và đổi {n} thiết bị") }}
                        </button>
                    </div>
                </section>
                <super::thieu::Thieu so=Signal::derive(move || ctx.bang.with(|b| match b { Some(Ok(t)) => t.thieu, _ => 0 })) dau=dau_ma admin=admin xong=Callback::new(move |k| ctx.xong(k)) />
                <super::khac_ten::KhacTen moi=ctx.moi admin=admin xong=Callback::new(move |k| ctx.xong(k)) />
                <LichSu ctx=ctx admin=admin />
            </div>
            {move || hoi_bo.get().then(|| view! {
                <Hoi tieu_de="Bỏ bảng đang soạn?" nut="Bỏ bảng" on_close=Callback::new(move |_| hoi_bo.set(false)) on_ok=Callback::new(move |_| { hoi_bo.set(false); bo_het.dispatch(()); })>
                    <p class="m-0 text-sm">"Xóa mọi ID mới, tên mới đang soạn. Thiết bị giữ nguyên."</p>
                </Hoi>
            })}
            {move || hoi_doi.get().then(|| view! { <XemTruoc ctx=ctx mo=hoi_doi /> })}
        </div>
    }
}

#[component]
fn BoLoc(ctx: Ctx) -> impl IntoView {
    let loc = ctx.loc;
    // Ô lọc: (khóa tên cột trong file, tên gốc, nhãn "tất cả", các mục, chỗ giữ giá trị). Cột đang lọc được ghép vào ID gợi ý.
    type Cua = fn(&mut LocDoi) -> &mut String;
    type Muc = fn(&TrangDoi) -> &Vec<String>;
    let o_loc: [(&'static str, &'static str, &'static str, Muc, Cua); 3] = [
        (crate::giao_dien::NHOM, "Nhóm thiết bị", "Mọi nhóm", |t| &t.nhom, |l| &mut l.nhom),
        (crate::giao_dien::LOAI, "Loại", "Mọi loại", |t| &t.loai, |l| &mut l.loai),
        (crate::giao_dien::VI_TRI, "Vị trí", "Mọi vị trí", |t| &t.vi_tri, |l| &mut l.vi_tri),
    ];
    let so = move |k: &str| match k { "" => ctx.dem(|t| t.tat_ca), "doi" => ctx.dem(|t| t.so_doi), _ => ctx.dem(|t| t.so_loi) };
    view! {
        <div class="flex flex-wrap items-center gap-1.5">
            {XEM.map(|(k, ten)| view! {
                <button type="button" aria-pressed=move || loc.with(|l| l.xem == k).to_string() on:click=move |_| loc.update(|l| (l.xem, l.trang) = (k.into(), 1))
                    class=move || format!("{NUT_LOC} {}", if loc.with(|l| l.xem == k) { "border-ui-accent-2 bg-ui-accent-2 text-ui-surface" } else { "border-ui-line-strong bg-ui-surface text-ui-ink" })>
                    {move || format!("{ten} {}", so(k))}
                </button>
            }).collect_view()}
            <input type="search" class=O_NHAP placeholder="Tìm ID, tên, vị trí" aria-label="Tìm" on:change=move |ev| loc.update(|l| (l.tim, l.trang) = (event_target_value(&ev), 1)) />
            {o_loc.map(|(cot, goc, het, muc, cua)| {
                let ds = Memo::new(move |_| ctx.bang.with(|b| match b { Some(Ok(t)) => muc(t).clone(), _ => vec![] }));
                let dang = move || loc.with(|l| cua(&mut l.clone()).clone());
                view! {
                    <select class=format!("{CHON} max-w-56") aria-label=crate::giao_dien::ten_cot(cot, goc) on:change=move |ev| loc.update(|l| { *cua(l) = event_target_value(&ev); l.trang = 1; })>
                        <option value="">{crate::giao_dien::tat_ca(cot, het)}</option>
                        {move || ds.get().into_iter().map(|n| { let c = untrack(dang) == n; view! { <option value=n.clone() selected=c>{n.clone()}</option> } }).collect_view()}
                    </select>
                }
            }).collect_view()}
        </div>
    }
}

/// Ô có chữ mới: nền xanh là sẽ áp dụng, viền đỏ là đang lỗi nên chưa đổi.
fn mau_moi(trong: bool, dung: bool) -> &'static str {
    match (trong, dung) {
        (true, _) => "",
        (_, true) => "!bg-ui-count-1-bg font-semibold",
        _ => "!border-ui-count-3-ink",
    }
}

#[component]
fn BangSoan(ctx: Ctx) -> impl IntoView {
    let sua = Action::new(move |(id, ma, ten): &(String, String, String)| {
        let f = tool_dm_sua(id.clone(), ma.clone(), ten.clone());
        async move { ctx.xong(f.await); }
    });
    // Khóa theo thiết bị: lưu một ô thì chỉ đổi chữ trong dòng, con trỏ vẫn ở ô đang gõ
    let khoa = Memo::new(move |_| ctx.bang.with(|b| match b { Some(Ok(t)) => t.dong.iter().map(|d| d.id.clone()).collect::<Vec<_>>(), _ => vec![] }));
    let trang_thai = Memo::new(move |_| ctx.bang.with(|b| match b { None => 0, Some(Err(_)) => 1, Some(Ok(t)) if t.dong.is_empty() => 2, _ => 3 }));
    let tong = Memo::new(move |_| ctx.dem(|t| t.tong));
    move || match trang_thai.get() {
        0 => view! { <TableSkeleton /> }.into_any(),
        1 => { let m = ctx.bang.with(|b| match b { Some(Err(m)) => m.clone(), _ => String::new() }); view! { <ErrorNotice title="Không tải được danh sách thiết bị." message=m /> }.into_any() }
        2 => view! { <p class="m-0 py-4 text-center text-sm text-ui-muted">"Không có thiết bị nào."</p> }.into_any(),
        _ => view! {
            <div class="bang-cuon overflow-x-auto"><table class=BANG data-testid="bang-doi-ma">
                {dau_bang(&["ID đang dùng", "Tên đang dùng", "ID mới (sẽ áp dụng)", "Tên mới (sẽ áp dụng)", ""])}
                <tbody><For each=move || khoa.get() key=|id| id.clone() children=move |id| {
                    let k = id.clone();
                    let d = Memo::new(move |truoc: Option<&DongDoi>| ctx.bang.with(|b| match b { Some(Ok(t)) => t.dong.iter().find(|x| x.id == k).cloned(), _ => None }).or_else(|| truoc.cloned()).unwrap_or_default());
                    let id = StoredValue::new(id);
                    let khong_doi = d.get_untracked();
                    view! { <tr>
                        <td class=move || format!("{TD} whitespace-nowrap font-mono {}", if d.with(|d| d.ma_moi.is_empty()) { "" } else { "text-ui-muted line-through" })>{move || d.with(|d| d.ma.clone())}</td>
                        <td class=TD><div class=move || if d.with(|d| d.ten_moi.is_empty()) { "" } else { "text-ui-muted line-through" }>{khong_doi.ten.clone()}</div><div class="text-xs text-ui-muted">{[khong_doi.nhom.clone(), khong_doi.vi_tri.clone()].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(" · ")}</div></td>
                        <td class=TD><input type="text" maxlength="32" class=move || format!("{O_NHAP} {} w-48 font-mono uppercase placeholder:font-sans placeholder:normal-case", mau_moi(d.with(|d| d.ma_moi.is_empty()), d.with(|d| d.loi.is_empty()))) aria-label=format!("ID mới của {}", khong_doi.ma) placeholder="Giữ nguyên"
                            prop:value=move || d.with(|d| d.ma_moi.clone()) on:change=move |ev| { sua.dispatch((id.get_value(), event_target_value(&ev), d.with_untracked(|d| d.ten_moi.clone()))); } /></td>
                        <td class=TD><input type="text" maxlength="200" class=move || format!("{O_NHAP} {} w-full min-w-56", mau_moi(d.with(|d| d.ten_moi.is_empty()), d.with(|d| d.loi.is_empty()))) aria-label=format!("Tên mới của {}", khong_doi.ma) placeholder="Giữ nguyên"
                            prop:value=move || d.with(|d| d.ten_moi.clone()) on:change=move |ev| { sua.dispatch((id.get_value(), d.with_untracked(|d| d.ma_moi.clone()), event_target_value(&ev))); } /></td>
                        <td class=format!("{TD} min-w-44 text-xs")>{move || d.with(|d| (!d.loi.is_empty()).then(|| view! { <span class="rounded-md bg-ui-count-3-bg px-2 py-1 font-semibold text-ui-count-3-ink" role="alert">{d.loi.clone()}</span> }))}</td>
                    </tr> }
                } /></tbody>
            </table></div>
            {move || view! { <PhanTrang trang=ctx.loc.with(|l| l.trang.max(1)) as i64 tong=tong.get().div_ceil(MOI_TRANG) as i64 on_toi=Callback::new(move |t: i64| ctx.loc.update(|l| l.trang = t.max(1) as usize)) /> }}
        }.into_any(),
    }
}

const COT_CAN: &str = "Tick tab rồi chọn cột. Ô trống thì giữ nguyên.";

fn doc_kem<T: serde::de::DeserializeOwned + Default>(t: &TabChon, khoa: &str) -> T {
    t.tab.kem.get(khoa).and_then(|j| leptos::serde_json::from_str(j).ok()).unwrap_or_default()
}

/// Đưa bảng ID từ nhiều tab của nhiều Google Sheet hoặc nhiều file vào bảng đang soạn.
#[component]
fn NhanBang(sheet: bool, ctx: Ctx, xong: Callback<()>) -> impl IntoView {
    let n = NhieuBang::default();
    // Cột đã chọn của từng tab; chưa đụng tới thì theo cột app đoán
    let cot = RwSignal::new(BTreeMap::<(String, String), CotDoi>::new());
    let cot_cua = move |t: &TabChon| cot.with(|c| c.get(&(t.link.clone(), t.tab.ten.clone())).cloned()).unwrap_or_else(|| doc_kem(t, KEM_DOAN));
    let chon_cot = Callback::new(move |t: TabChon| {
        let t = StoredValue::new(t);
        let ds: Vec<OCot> = t.with_value(|t| doc_kem(t, KEM_COT));
        let o = |ten: &'static str, lay: fn(&mut CotDoi) -> &mut Option<OCot>| {
            let ds2 = ds.clone();
            let dang = untrack(|| t.with_value(cot_cua));
            let dang = lay(&mut { dang }).as_ref().map(|c| c.o);
            view! {
                <label class="flex min-w-0 flex-col gap-1 text-xs font-semibold">{ten}
                    <select class=format!("{CHON} w-full !max-w-none font-normal") aria-label=format!("Cột {ten} của tab {}", t.with_value(|t| t.tab.ten.clone())) disabled=move || n.ban.get()
                        on:change=move |e| {
                            let v = event_target_value(&e).parse::<usize>().ok().and_then(|o| ds2.iter().find(|c| c.o == o).cloned());
                            let mut c = untrack(|| t.with_value(cot_cua));
                            *lay(&mut c) = v;
                            cot.update(|m| { m.insert(t.with_value(|t| (t.link.clone(), t.tab.ten.clone())), c); });
                        }>
                        <option value="" selected=dang.is_none()>"Chọn cột"</option>
                        {ds.iter().map(|c| { let vd = c.mau.iter().find(|m| !m.is_empty()).map(|m| format!(" (ví dụ: {})", m.chars().take(24).collect::<String>())).unwrap_or_default(); view! { <option value=c.o.to_string() selected=dang == Some(c.o)>{format!("{}{vd}", c.ten)}</option> } }).collect_view()}
                    </select>
                </label>
            }
        };
        view! {
            <div class="flex w-full flex-col gap-1.5 pl-6" data-testid="chon-cot-doi">
                <div class="grid grid-cols-3 gap-2">{o("ID đang dùng", |c| &mut c.cu)}{o("ID mới (sẽ áp dụng)", |c| &mut c.moi)}{o("Tên mới (sẽ áp dụng)", |c| &mut c.ten)}</div>
                {move || { let c = t.with_value(cot_cua); let v = c.vi_du(); c.thieu().is_empty().then(|| if v.is_empty() {
                    view! { <p class="m-0 text-xs text-ui-muted">"Mấy dòng đầu của file chưa có ID mới, tên mới."</p> }.into_any()
                } else {
                    view! { <ul class="m-0 flex list-none flex-col gap-1 p-0 text-xs" data-testid="vi-du-doi">{v.into_iter().map(|(cu, moi, ten)| view! { <li class="flex flex-wrap items-center gap-1.5 [overflow-wrap:anywhere]">
                        {if moi.is_empty() || moi == cu { view! { <span class="font-mono">{cu}</span><span class="text-ui-muted">"giữ ID"</span> }.into_any() } else { view! { <s class="font-mono text-ui-muted">{cu}</s>"→"<span class=format!("{NHAN} {XANH} font-mono")>{moi}</span> }.into_any() }}
                        {(!ten.is_empty()).then(|| view! { <span>"tên mới: "<b>{ten}</b></span> })}
                    </li> }).collect_view()}</ul> }.into_any()
                }) }}
                {move || Some(t.with_value(cot_cua).thieu()).filter(|m| !m.is_empty()).map(|m| view! { <p class="m-0 text-xs font-semibold text-ui-count-2-ink" role="status">{m}</p> })}
            </div>
        }.into_any()
    });
    let du = move || n.so_chon() > 0 && n.da_chon().iter().all(|t| cot_cua(t).thieu().is_empty());
    let nhan = move |_| {
        leptos::task::spawn_local(async move {
            // File có dòng bị bỏ qua thì để khung mở cho người dùng đọc lý do
            let bo_qua = StoredValue::new(false);
            let (duoc, hong) = n.lam_tung_tab(true, |t| async move {
                let cot = untrack(|| cot_cua(&t));
                match tool_dm_nhan(t.link, t.tab.ten, cot).await {
                    Ok(k) if k.ok => {
                        if k.message.contains("Bỏ qua") { bo_qua.set_value(true); }
                        Ok(k.message)
                    }
                    Ok(k) => Err(k.message),
                    Err(e) => Err(err_text(&e)),
                }
            }).await;
            if hong == 0 {
                ctx.toasts.push(true, format!("Đã đưa {duoc} tab vào bảng đang soạn."));
            }
            if hong == 0 && !bo_qua.get_value() {
                xong.run(());
            } else {
                ctx.moi.update(|m| *m += 1);
            }
        });
    };
    view! {
        <div class=KHUNG data-testid=if sheet { "doi-ma-sheet" } else { "doi-ma-excel" }>
            <p class="m-0 text-[0.8125rem]">{COT_CAN}</p>
            {sheet.then(|| view! { <TaiKhoanGoogle /> })}
            <ChonNhieuBang n=n sheet=sheet excel=!sheet doc=Callback::new(|l| Box::pin(tool_dm_xem_tab(l)) as DangDoc) kem=chon_cot />
            <Show when=move || n.tep.with(|t| !t.is_empty())>
                <div><button type="button" class=NUT_CHINH data-testid="nhan-tab" disabled=move || n.ban.get() || !du() on:click=nhan>{move || if n.ban.get() { "Đang đọc…".to_string() } else { format!("Đưa {} tab vào bảng", n.so_chon()) }}</button></div>
            </Show>
        </div>
    }
}

#[component]
fn XemTruoc(ctx: Ctx, mo: RwSignal<bool>) -> impl IntoView {
    let xem = LocalResource::new(tool_dm_xem);
    let chay = Action::new(move |dau: &String| {
        let f = tool_dm_chay(dau.clone());
        async move { if ctx.xong(f.await) { mo.set(false); } else { xem.refetch(); } }
    });
    let ban = chay.pending();
    let dong = |ten: &'static str, so: String| view! { <div class="flex items-baseline justify-between gap-4 border-b border-ui-line-soft py-1.5"><span>{ten}</span><b class="text-right">{so}</b></div> };
    view! {
        <Dialog title="Đổi ID, tên thiết bị?" on_close=Callback::new(move |_| if !ban.get_untracked() { mo.set(false) })>
            <div class="flex flex-col gap-3 px-5 pb-5 pt-4 text-sm text-ui-ink" data-testid="xem-truoc-doi-ma">
                {move || match xem.get() {
                    None => view! { <TableSkeleton /> }.into_any(),
                    Some(Err(e)) => view! { <ErrorNotice title="Không xem trước được." message=err_text(&e) /> }.into_any(),
                    Some(Ok(x)) => {
                        let (chan, dau) = (x.chan.clone(), x.dau.clone());
                        let (ds, con) = (x.dong.clone(), x.so_tb.saturating_sub(x.dong.len()));
                        let khong_chan = chan.is_empty();
                        view! {
                            {(!ds.is_empty()).then(|| view! {
                                <div class="bang-cuon max-h-64 overflow-auto"><table class=BANG data-testid="xem-cu-moi">
                                    {dau_bang(&["Đang dùng", "Sẽ đổi thành"])}
                                    <tbody>{ds.into_iter().map(|d| { let (ma, ten) = (d.ma_cu != d.ma_moi, d.ten_cu != d.ten_moi); view! { <tr>
                                        <td class=TD><div class="font-mono">{d.ma_cu}</div><div>{d.ten_cu}</div></td>
                                        <td class=TD><div class=if ma { "font-mono font-bold text-ui-count-1-ink" } else { "font-mono text-ui-muted" }>{d.ma_moi}</div><div class=if ten { "font-bold text-ui-count-1-ink" } else { "text-ui-muted" }>{d.ten_moi}</div></td>
                                    </tr> } }).collect_view()}</tbody>
                                </table></div>
                                {(con > 0).then(|| view! { <p class="m-0 text-[0.8125rem] text-ui-muted">{format!("Còn {con} thiết bị nữa.")}</p> })}
                            })}
                            <div>
                                {dong("Đổi ID", format!("{} thiết bị", x.so_ma))}
                                {dong("Đổi tên", format!("{} thiết bị", x.so_ten))}
                                {(x.so_loi > 0).then(|| dong("Dòng lỗi, chưa đổi", format!("{} thiết bị", x.so_loi)))}
                                {dong("Lịch sử bảo trì theo ID mới", format!("{} lần", x.bao_tri))}
                                {dong("Lịch sử sửa chữa theo ID mới", format!("{} lần", x.sua_chua))}
                                {dong("Ảnh thiết bị", x.anh.to_string())}
                                {dong("Mã QR (tem cũ vẫn quét được)", x.qr.to_string())}
                                {dong("Google Sheet sẽ ghi theo", if x.sheet.is_empty() { "Không có".into() } else { x.sheet.join(", ") })}
                            </div>
                            {(!khong_chan).then(|| view! { <p class="m-0 rounded-lg bg-ui-late-bg px-3 py-2 text-[0.8125rem] text-ui-late-ink" role="alert">{chan}</p> })}
                            <DialogActions>
                                <button type="button" class=NUT_PHU disabled=move || ban.get() on:click=move |_| mo.set(false)>"Đóng"</button>
                                <button type="button" class=NUT_CHINH data-testid="nut-dong-y" disabled=move || ban.get() || !khong_chan on:click=move |_| { chay.dispatch(dau.clone()); }>{move || if ban.get() { "Đang đổi…" } else { "Đồng ý và đổi" }}</button>
                            </DialogActions>
                        }.into_any()
                    }
                }}
            </div>
        </Dialog>
    }
}

#[component]
fn LichSu(ctx: Ctx, admin: Signal<bool>) -> impl IntoView {
    let (mo, trang, lan) = (RwSignal::new(false), RwSignal::new(1i64), RwSignal::new(None::<LanDoi>));
    let ds = LocalResource::new(move || { ctx.moi.track(); tool_dm_lich_su(trang.get()) });
    let hoi = RwSignal::new(None::<LanDoi>);
    let tra = Action::new(move |id: &String| { let f = tool_dm_tra_lai(id.clone()); async move { ctx.xong(f.await); } });
    view! {
        <section class=KHUNG data-testid="lich-su-doi-ma">
            <div class="flex items-center gap-2"><h2 class=H2>"Lịch sử"</h2><NutAnHien mo=mo /></div>
            <Show when=move || mo.get()>
                {move || match ds.get() {
                    None => view! { <TableSkeleton /> }.into_any(),
                    Some(Err(e)) => view! { <ErrorNotice title="Không tải được lịch sử." message=err_text(&e) /> }.into_any(),
                    Some(Ok((0, _))) => view! { <p class="m-0 text-[0.8125rem] text-ui-muted">"Chưa đổi lần nào."</p> }.into_any(),
                    Some(Ok((tong, v))) => view! {
                        <div class="bang-cuon overflow-x-auto"><table class=BANG data-testid="bang-lan-doi-ma">
                            {dau_bang(&["Lúc", "Người đổi", "Đổi ID", "Đổi tên", "", ""])}
                            <tbody>{v.into_iter().map(|l| {
                                let (l1, l2) = (l.clone(), l.clone());
                                let nut_tra = l.xong && !l.tra_lai && !l.da_tra_lai;
                                view! { <tr>
                                    <td class=format!("{TD} whitespace-nowrap")>{l.luc.clone()}</td><td class=TD>{l.nguoi.clone()}</td>
                                    <td class=TD>{l.so_ma}</td><td class=TD>{l.so_ten}</td>
                                    <td class=TD>
                                        {if !l.xong { view! { <span class=format!("{NHAN} {VANG}")>"Dở dang"</span> } } else if l.tra_lai { view! { <span class=format!("{NHAN} {VANG}")>"Trả lại như cũ"</span> } } else if l.da_tra_lai { view! { <span class=format!("{NHAN} {XAM}")>"Đã trả lại"</span> } } else { view! { <span class=format!("{NHAN} {XANH}")>"Xong"</span> } }}
                                    </td>
                                    <td class=format!("{TD} whitespace-nowrap text-right")>
                                        <button type="button" class=NUT_PHU on:click=move |_| lan.set(Some(l1.clone()))>"Xem"</button>
                                        <Show when=move || nut_tra && admin.get()>{ let l = l2.clone(); view! { <button type="button" class=format!("{NUT_PHU} ml-1.5") disabled=move || tra.pending().get() on:click=move |_| hoi.set(Some(l.clone()))>"Trả lại như cũ"</button> } }</Show>
                                    </td>
                                </tr> }
                            }).collect_view()}</tbody>
                        </table></div>
                        <PhanTrang trang=trang.get_untracked() tong=(tong + LAN_MOI_TRANG - 1) / LAN_MOI_TRANG on_toi=Callback::new(move |t: i64| trang.set(t.max(1))) />
                    }.into_any(),
                }}
            </Show>
            {move || lan.get().map(|l| view! { <MotLan l=l dong=Callback::new(move |_| lan.set(None)) /> })}
            {move || hoi.get().map(|l| { let id = l.id.clone(); view! {
                <Hoi tieu_de="Trả lại như cũ?" nut="Trả lại" on_close=Callback::new(move |_| hoi.set(None)) on_ok=Callback::new(move |_| { hoi.set(None); tra.dispatch(id.clone()); })>
                    <p class="m-0 text-sm">{format!("ID, tên của lần đổi lúc {} quay về như trước. Thiết bị đã đổi tiếp sau đó thì giữ nguyên.", l.luc)}</p>
                </Hoi>
            } })}
        </section>
    }
}

#[component]
fn MotLan(l: LanDoi, dong: Callback<()>) -> impl IntoView {
    let id = l.id.clone();
    let ds = LocalResource::new(move || tool_dm_mot_lan(id.clone()));
    let q = build(&[("lan", l.id.clone())]);
    // Lần đổi lớn: chỉ vẽ phần đầu, tải file để xem hết
    const VE: usize = 200;
    let giu = || view! { <span class="font-sans text-ui-muted">"Giữ nguyên"</span> }.into_any();
    view! {
        <Dialog title=format!("Lần đổi lúc {}", l.luc) on_close=dong size=crate::components::ui::DialogSize::Wide>
            <div class="flex flex-col gap-2 px-5 pb-5 pt-4 text-ui-ink">
                <div class="flex justify-end"><ExportButtons path=XUAT feature="tool.doi_ma" query=Signal::stored(q) /></div>
                {move || match ds.get() {
                    None => view! { <TableSkeleton /> }.into_any(),
                    Some(Err(e)) => view! { <ErrorNotice title="Không tải được." message=err_text(&e) /> }.into_any(),
                    Some(Ok(v)) => { let con = v.len().saturating_sub(VE); view! {
                        <div class="bang-cuon max-h-[60vh] overflow-auto"><table class=BANG data-testid="mot-lan-doi-ma">
                            {dau_bang(&["ID cũ", "ID mới", "Tên cũ", "Tên mới"])}
                            <tbody>{v.into_iter().take(VE).map(|d| { let (ma, ten) = (d.ma_cu != d.ma_moi, d.ten_cu != d.ten_moi); view! { <tr>
                                <td class=format!("{TD} font-mono")>{d.ma_cu}</td><td class=format!("{TD} font-mono")>{if ma { view! { <b>{d.ma_moi}</b> }.into_any() } else { giu() }}</td>
                                <td class=TD>{d.ten_cu}</td><td class=TD>{if ten { view! { <b>{d.ten_moi}</b> }.into_any() } else { giu() }}</td>
                            </tr> } }).collect_view()}</tbody>
                        </table></div>
                        {(con > 0).then(|| view! { <p class="m-0 text-[0.8125rem] text-ui-muted">{format!("Còn {con} dòng, tải Excel để xem hết.")}</p> })}
                    }.into_any() }
                }}
            </div>
        </Dialog>
    }
}
