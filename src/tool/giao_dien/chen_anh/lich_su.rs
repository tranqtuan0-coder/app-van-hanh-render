//! Các lần đã chèn: tải file trước, sau; trả lại như cũ.

use super::*;

const LAN_MOI_TRANG: i64 = 20;

#[component]
pub(super) fn LichSu(ctx: Chung) -> impl IntoView {
    let (mo, trang) = (RwSignal::new(false), RwSignal::new(1i64));
    let ds = LocalResource::new(move || {
        ctx.moi.track();
        let (m, t) = (mo.get(), trang.get());
        async move { if m { Some(tool_ca_lich_su(t).await) } else { None } }
    });
    // Lần đang hỏi, và lời cảnh báo khi file đã bị sửa thêm
    let hoi = RwSignal::new(None::<(LanChen, String)>);
    let tra = Action::new(move |(l, van): &(LanChen, bool)| {
        let (l, van) = (l.clone(), *van);
        async move {
            match tool_ca_tra_lai(l.id.clone(), van).await {
                Ok(k) if k.canh_bao => hoi.set(Some((l, k.message))),
                Ok(k) => {
                    ctx.toasts.push(k.ok, k.message);
                    let mo = ctx.tep.with_untracked(|v| v.iter().find(|t| !t.link.is_empty() && t.link == l.link).map(|t| t.id.clone()));
                    if let Some(id) = mo.filter(|_| k.ok) {
                        // File đang mở vừa đổi: mở lại mới chèn tiếp được
                        ctx.bo_tep(&id);
                        ctx.buoc.set(1);
                    }
                }
                Err(e) => ctx.toasts.push(false, err_text(&e)),
            }
            ctx.moi.update(|m| *m += 1);
        }
    });
    let ban = tra.pending();
    view! {
        <section class=KHUNG data-testid="lich-su-chen">
            <div class="flex items-center gap-2"><h2 class=H2>"Lịch sử"</h2><NutAnHien mo=mo /></div>
            <Show when=move || mo.get()>
                {move || match ds.get().flatten() {
                    None => view! { <TableSkeleton /> }.into_any(),
                    Some(Err(e)) => view! { <ErrorNotice title="Không tải được lịch sử." message=err_text(&e) /> }.into_any(),
                    Some(Ok((0, _))) => view! { <p class="m-0 text-[0.8125rem] text-ui-muted">"Chưa chèn lần nào."</p> }.into_any(),
                    Some(Ok((tong, v))) => view! {
                        <div class="bang-cuon overflow-x-auto"><table class=BANG data-testid="bang-lan-chen">
                            <thead><tr>{["Lúc", "Người chèn", "File", "Trang", "Số ảnh", "", ""].map(|c| view! { <th class=TH>{c}</th> }).collect_view()}</tr></thead>
                            <tbody>{v.into_iter().map(|l| {
                                let tai = |goc: bool, ten: &'static str| view! { <a href=format!("{TAI}?lan={}{}", l.id, if goc { "&goc=true" } else { "" }) download="" class=format!("{NUT_PHU} ml-1.5 inline-flex items-center no-underline")>{ten}</a> };
                                let nut_tra = !l.link.is_empty() && l.con_goc && l.da_tra_lai.is_empty();
                                let (l2, tra_luc) = (l.clone(), l.da_tra_lai.clone());
                                view! { <tr>
                                    <td class=format!("{TD} whitespace-nowrap")>{l.luc.clone()}</td><td class=TD>{l.nguoi.clone()}</td>
                                    <td class=TD>{if l.link.is_empty() { l.ten.clone().into_any() } else { view! { <a href=l.link.clone() target="_blank" rel="noopener" class="text-ui-accent-2">{l.ten.clone()}</a> }.into_any() }}</td>
                                    <td class=TD>{l.trang.clone()}</td><td class=TD>{l.so_anh}</td>
                                    <td class=TD>{if !tra_luc.is_empty() { view! { <span class=format!("{NHAN} {XAM}")>{format!("Đã trả lại {tra_luc}")}</span> }.into_any() } else if l.do_dang { view! { <span class=format!("{NHAN} {VANG}")>"Chưa rõ Google đã nhận"</span> }.into_any() } else { view! { <span class=format!("{NHAN} {XANH}")>"Xong"</span> }.into_any() }}</td>
                                    <td class=format!("{TD} whitespace-nowrap text-right")>
                                        {l.con_goc.then(|| tai(true, "Tải file gốc"))}
                                        {(l.con_goc && l.link.is_empty()).then(|| tai(false, "Tải file đã chèn"))}
                                        {nut_tra.then(|| view! { <button type="button" class=format!("{NUT_PHU} ml-1.5") disabled=move || ban.get() on:click=move |_| hoi.set(Some((l2.clone(), String::new())))>"Trả lại như cũ"</button> })}
                                    </td>
                                </tr> }
                            }).collect_view()}</tbody>
                        </table></div>
                        <PhanTrang trang=trang.get_untracked() tong=(tong + LAN_MOI_TRANG - 1) / LAN_MOI_TRANG on_toi=Callback::new(move |t: i64| trang.set(t.max(1))) />
                    }.into_any(),
                }}
            </Show>
            {move || hoi.get().map(|(l, nhac)| {
                let van = !nhac.is_empty();
                let chu = if van { nhac } else { format!("File {} quay về như trước lần chèn lúc {}. Link giữ nguyên.", l.ten, l.luc) };
                view! {
                    <Hoi tieu_de="Trả lại như cũ?" nut=if van { "Vẫn trả lại" } else { "Trả lại" } on_close=Callback::new(move |_| hoi.set(None)) on_ok=Callback::new(move |_| { hoi.set(None); tra.dispatch((l.clone(), van)); })>
                        <p class="m-0 text-sm">{chu}</p>
                    </Hoi>
                }
            })}
        </section>
    }
}
