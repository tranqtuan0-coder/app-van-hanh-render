//! Khung "Google Sheet và app có khớp không" ở trang Đổi ID thiết bị: file bao nhiêu dòng, app nhận bao nhiêu, dòng nào chưa vào và vì sao,
//! sửa ID ngay tại chỗ (người dùng, 30/12/2026).

use std::collections::BTreeMap;

use leptos::prelude::*;

use super::super::api::*;
use super::super::kieu::KetQua;
use super::super::kieu_doi_ma::*;
use super::chuyen_doi::{Hoi, BANG, DO, H2, NHAN, O_NHAP, VANG, XANH};
use super::doi_ma::dau_bang;
use super::{KHUNG, NUT_CHINH, NUT_LOC, NUT_PHU, TD};
use crate::components::equipment_table::ErrorNotice;
use crate::components::ui::{err_text, NutAnHien, PhanTrang};

const MOI_TRANG: usize = 50;
const LOC: [(&str, &str); 4] = [("", "Tất cả"), ("trung", "Trùng ID"), ("trong", "Chưa có ID"), ("khac", "Lỗi khác")];

fn loai(d: &DongThieu) -> &'static str {
    match (d.sua, d.ma.is_empty()) {
        (true, false) => "trung",
        (true, true) => "trong",
        _ => "khac",
    }
}

fn khop(t: &TrangThieu) -> bool {
    !t.nguon.is_empty() && t.dong.is_empty() && t.chi_app.is_empty() && t.nguon.iter().all(|n| n.loi.is_empty() && n.moi + n.khac == 0)
}

#[component]
pub(super) fn Thieu(so: Signal<i64>, dau: Memo<String>, admin: Signal<bool>, xong: Callback<Result<KetQua, ServerFnError>, bool>) -> impl IntoView {
    let mo = RwSignal::new(false);
    // Tới từ "Xem và sửa ID": mở sẵn khung này
    Effect::new(move |_| {
        if window().location().hash().is_ok_and(|h| h == "#chua-vao-app") {
            mo.set(true);
        }
    });
    let kq = RwSignal::new(None::<Result<TrangThieu, String>>);
    // ID mới của từng dòng: (nguồn, dòng) → chữ đang ở ô
    let moi = RwSignal::new(BTreeMap::<(String, usize), String>::new());
    let (loc, trang) = (RwSignal::new(""), RwSignal::new(1usize));
    let hoi = RwSignal::new(false);
    let kiem = Action::new(move |_: &()| async move {
        let r = tool_dm_thieu(dau.get_untracked()).await.map_err(|e| err_text(&e));
        moi.set(r.iter().flat_map(|t| &t.dong).filter(|d| !d.ma_moi.is_empty()).map(|d| ((d.nguon.clone(), d.dong), d.ma_moi.clone())).collect());
        (loc.set(""), trang.set(1));
        kq.set(Some(r));
    });
    let ghi = Action::new(move |ds: &Vec<DongThieu>| {
        let f = tool_dm_thieu_ghi(ds.clone());
        async move {
            xong.run(f.await);
            kiem.dispatch(());
        }
    });
    let ban = Signal::derive(move || kiem.pending().get() || ghi.pending().get());
    let se_ghi = Memo::new(move |_| {
        kq.with(|k| match k {
            Some(Ok(t)) => moi.with(|m| {
                t.dong.iter().filter(|d| d.sua).filter_map(|d| m.get(&(d.nguon.clone(), d.dong)).filter(|x| !x.trim().is_empty()).map(|x| DongThieu { ma_moi: x.trim().to_uppercase(), ..d.clone() })).collect::<Vec<_>>()
            }),
            _ => vec![],
        })
    });
    view! {
        <section class=KHUNG id="chua-vao-app" data-testid="chua-vao-app">
            <div class="flex items-center gap-2">
                <h2 class=H2>"Google Sheet và app có khớp không"</h2>
                <Show when=move || so.get().gt(&0)><span class=format!("{NHAN} {DO}") data-testid="so-chua-vao">{move || format!("{} dòng chưa vào app", so.get())}</span></Show>
                <NutAnHien mo=mo />
            </div>
            <Show when=move || mo.get()>
                <div class="flex flex-wrap items-center gap-2">
                    <button type="button" class=NUT_PHU data-testid="nut-kiem-sheet" disabled=ban on:click=move |_| { kiem.dispatch(()); }>
                        {move || if kiem.pending().get() { "Đang kiểm tra…" } else { "Kiểm tra dữ liệu" }}
                    </button>
                </div>
                {move || match kq.get() {
                    None => ().into_any(),
                    Some(Err(m)) => view! { <ErrorNotice title="Không kiểm tra được." message=m /> }.into_any(),
                    Some(Ok(t)) if t.nguon.is_empty() => view! { <p class="m-0 text-sm text-ui-muted">"Chưa có nguồn Google Sheet nào cho Danh sách thiết bị."</p> }.into_any(),
                    Some(Ok(t)) => {
                        let ok = khop(&t);
                        let chi_app = t.chi_app.clone();
                        let mo_app = RwSignal::new(false);
                        view! {
                            <div class="flex flex-col gap-1.5 text-sm" data-testid="doi-chieu">
                                {t.nguon.iter().map(|n| if n.loi.is_empty() {
                                    let bo = t.dong.iter().filter(|d| d.nguon == n.id).count();
                                    let mut y = vec![format!("Sheet {} dòng", n.tong), format!("app nhận được {}", n.nhan), format!("chưa nhận được {bo}")];
                                    if n.moi > 0 { y.push(format!("{} dòng chờ đồng bộ vào app", n.moi)); }
                                    if n.khac > 0 { y.push(format!("{} dòng có nội dung khác app", n.khac)); }
                                    view! { <p class="m-0"><b>{n.ten.clone()}</b>": "{y.join(" · ")}</p> }.into_any()
                                } else {
                                    view! { <ErrorNotice title="Không đọc được Google Sheet." message=format!("{}: {}", n.ten, n.loi) /> }.into_any()
                                }).collect_view()}
                                <div class="flex flex-wrap items-center gap-2">
                                    <span class=format!("{NHAN} {}", if ok { XANH } else { VANG }) data-testid="ket-luan">{if ok { "✓ Hai bên khớp" } else { "⚠ Hai bên chưa khớp" }}</span>
                                    {(!chi_app.is_empty()).then(|| view! { <span class="inline-flex items-center gap-1.5">{format!("{} thiết bị chỉ có trong app", chi_app.len())}<NutAnHien mo=mo_app /></span> })}
                                </div>
                                <Show when=move || mo_app.get()><ul class="m-0 max-h-60 overflow-y-auto pl-5 text-[0.8125rem]">{chi_app.iter().map(|x| view! { <li>{x.clone()}</li> }).collect_view()}</ul></Show>
                            </div>
                        }.into_any()
                    }
                }}
                <Show when=move || kq.with(|k| matches!(k, Some(Ok(t)) if !t.dong.is_empty()))>
                    <div class="flex flex-wrap items-center justify-between gap-2">
                        <div class="flex flex-wrap items-center gap-1.5">{LOC.map(|(k, ten)| {
                            let n = move || kq.with(|q| match q { Some(Ok(t)) => t.dong.iter().filter(|d| k.is_empty() || loai(d) == k).count(), _ => 0 });
                            view! {
                                <button type="button" aria-pressed=move || (loc.get() == k).to_string() on:click=move |_| { loc.set(k); trang.set(1); }
                                    class=move || format!("{NUT_LOC} {}", if loc.get() == k { "border-ui-accent-2 bg-ui-accent-2 text-ui-surface" } else { "border-ui-line-strong bg-ui-surface text-ui-ink" })>
                                    {move || format!("{ten} {}", n())}
                                </button>
                            }
                        }).collect_view()}</div>
                        <Show when=move || admin.get() fallback=|| view! { <span class="text-[0.8125rem] text-ui-muted">"Admin bấm ghi"</span> }>
                            <button type="button" class=NUT_CHINH data-testid="nut-ghi-id" disabled=move || ban.get() || se_ghi.with(|d| d.is_empty()) on:click=move |_| hoi.set(true)>
                                {move || if ghi.pending().get() { "Đang ghi…".to_string() } else { format!("Ghi {} ID lên Google Sheet", se_ghi.with(|d| d.len())) }}
                            </button>
                        </Show>
                    </div>
                    {move || kq.with(|k| match k {
                        Some(Ok(t)) => {
                            let l = loc.get();
                            let ds: Vec<DongThieu> = t.dong.iter().filter(|d| l.is_empty() || loai(d) == l).cloned().collect();
                            let so_trang = ds.len().div_ceil(MOI_TRANG);
                            let link: BTreeMap<String, String> = t.nguon.iter().map(|n| (n.id.clone(), format!("https://docs.google.com/spreadsheets/d/{}/edit{}", n.sheet_id, n.gid.map(|g| format!("#gid={g}&range=")).unwrap_or_default()))).collect();
                            let co_gid: BTreeMap<String, bool> = t.nguon.iter().map(|n| (n.id.clone(), n.gid.is_some())).collect();
                            view! {
                                <div class="bang-cuon overflow-x-auto"><table class=BANG data-testid="bang-chua-vao">
                                    {dau_bang(&["Dòng", "ID trên Sheet", "Thiết bị", "Vì sao chưa vào", "ID mới"])}
                                    <tbody>{ds.into_iter().skip((trang.get() - 1) * MOI_TRANG).take(MOI_TRANG).map(|d| {
                                        let khoa = (d.nguon.clone(), d.dong);
                                        let (k1, k2) = (khoa.clone(), khoa);
                                        let gia_tri = moi.with_untracked(|m| m.get(&k1).cloned()).unwrap_or_default();
                                        let mut href = link.get(&d.nguon).cloned().unwrap_or_default();
                                        if co_gid.get(&d.nguon) == Some(&true) { href.push_str(&format!("{0}:{0}", d.dong)); }
                                        view! { <tr>
                                            <td class=format!("{TD} whitespace-nowrap")><a class="text-ui-accent-2 underline" href=href target="_blank" rel="noopener noreferrer" title="Mở dòng này trên Google Sheet">{d.dong}</a></td>
                                            <td class=format!("{TD} whitespace-nowrap font-mono")>{if d.ma.is_empty() { "(trống)".to_string() } else { d.ma.clone() }}</td>
                                            <td class=TD><div>{d.ten.clone()}</div><div class="text-xs text-ui-muted">{[d.nhom.clone(), d.vi_tri.clone()].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(" · ")}</div></td>
                                            <td class=TD>{d.ly_do.clone()}</td>
                                            <td class=TD>{if d.sua {
                                                view! { <input type="text" maxlength="64" class=format!("{O_NHAP} w-52 font-mono uppercase placeholder:font-sans placeholder:normal-case") aria-label=format!("ID mới của dòng {}", d.dong)
                                                    placeholder=if d.ma.is_empty() { "Để trống" } else { "Giữ ID này" } disabled=move || !admin.get() || ban.get() prop:value=gia_tri
                                                    on:change=move |ev| moi.update(|m| { m.insert(k2.clone(), event_target_value(&ev)); }) /> }.into_any()
                                            } else {
                                                view! { <span class="text-xs text-ui-muted">"Sửa trên Google Sheet"</span> }.into_any()
                                            }}</td>
                                        </tr> }
                                    }).collect_view()}</tbody>
                                </table></div>
                                <PhanTrang trang=trang.get() as i64 tong=so_trang as i64 on_toi=Callback::new(move |t: i64| trang.set(t.max(1) as usize)) />
                            }.into_any()
                        }
                        _ => ().into_any(),
                    })}
                </Show>
            </Show>
            {move || hoi.get().then(|| view! {
                <Hoi tieu_de="Ghi ID lên Google Sheet?" nut="Đồng ý ghi" on_close=Callback::new(move |_| hoi.set(false)) on_ok=Callback::new(move |_| { hoi.set(false); ghi.dispatch(se_ghi.get_untracked()); })>
                    <p class="m-0 text-sm">{format!("Ghi {} ID mới vào cột ID của đúng các dòng này, rồi đồng bộ vào app. Các ô khác trên Google Sheet giữ nguyên.", se_ghi.with_untracked(|d| d.len()))}</p>
                    <ul class="m-0 max-h-60 overflow-y-auto pl-5 text-[0.8125rem]">{se_ghi.get_untracked().into_iter().map(|d| view! { <li>{format!("Dòng {} · {} · ", d.dong, d.ten)}<b class="font-mono">{d.ma_moi}</b></li> }).collect_view()}</ul>
                </Hoi>
            })}
        </section>
    }
}
