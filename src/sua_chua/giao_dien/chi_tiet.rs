//! Cửa sổ "Chi tiết" phiếu sửa chữa.

use leptos::prelude::*;
use crate::sua_chua::api::*;
use crate::sua_chua::logic;
use crate::components::anh::PhongTo;
use crate::components::equipment_table::ErrorNotice;
use crate::components::modal::Modal;
use super::chung::{FOOTER, GHOST_BTN, PhanHoi, dash, priority_pill, status_pill};
use super::anh::{DangGui, PhotoBlock, PhotoStrip};

/// Chi tiết một phiếu. Tên cửa sổ = tên hạng mục (`title`, trống thì dùng chữ chung); cuối cửa sổ chỉ có nút Đóng,
/// mọi thao tác nằm ở nút chính trên thẻ phiếu (sua-chua.md mục 2). Còn ô thêm ảnh tình trạng / ảnh kết quả.
#[component]
pub(super) fn DetailModal(id: String, title: String, on_close: Callback<()>) -> impl IntoView {
    let hang = expect_context::<crate::components::anh::HangGuiAnh>();
    let data = Resource::new({ let id = id.clone(); move || (id.clone(), hang.theo_doi()) }, |(id, _)| suachua_detail(id));
    // Giữ ngoài phần đọc lại: gửi ảnh xong mà ảnh lớn đang xem không đóng, lượt gửi sau không mất ô chờ.
    // `pts`: 0 ảnh tình trạng, 1 ảnh kết quả, còn lại theo thứ tự dòng thời gian (chỉ thêm ở cuối)
    let (gui_tt, gui_kq) = (DangGui::new(), DangGui::new());
    let (chu, pts) = (Owner::current().expect("đang dựng component"), StoredValue::new(Vec::<PhongTo>::new()));
    let pt = StoredValue::new(move |i: usize| {
        pts.update_value(|v| while v.len() <= i { v.push(chu.with(PhongTo::new)) });
        pts.with_value(|v| v[i])
    });
    let pt = move |i| pt.with_value(|f| f(i));
    let title = if title.trim().is_empty() { "Chi tiết yêu cầu sửa chữa".to_string() } else { title };

    view! {
        <Modal title=title on_close=on_close wide=true>
            // Transition: thêm ảnh xong đọc lại phiếu mà cửa sổ không nhảy về đầu
            <Transition fallback=|| view! { <p class="text-sm text-slate-400">"Đang tải…"</p> }>
                {move || data.get().map(|r| match r {
                    Err(e) => view! { <ErrorNotice message=crate::components::ui::err_text(&e) /> }.into_any(),
                    Ok(None) => view! { <p class="text-sm text-slate-300">"Không tìm thấy yêu cầu (có thể bạn không có quyền xem)."</p> }.into_any(),
                    Ok(Some(d)) => {
                        let a = d.allowed;
                        let req_photos: Vec<PhotoItem> = d.photos.iter().filter(|p| p.stage == "REQUEST").cloned().collect();
                        let res_photos: Vec<PhotoItem> = d.photos.iter().filter(|p| p.stage == "RESULT").cloned().collect();
                        let it = d.item.clone();
                        view! {
                            <div class="space-y-4">
                                <div class="flex flex-wrap items-center gap-2">
                                    <span class=priority_pill(&it.priority)>{logic::priority_label(&it.priority)}</span>
                                    <span class="font-mono text-sm text-slate-300">{it.code.clone()}</span>
                                    <span class=status_pill(&it.status, it.confirm_status.as_deref())>{logic::status_text(&it.status, it.confirm_status.as_deref(), it.pending.as_deref())}</span>
                                </div>
                                <h3 class="text-lg font-semibold text-white">{it.target.clone()}</h3>
                                <dl class="grid grid-cols-2 gap-x-6 gap-y-2 text-sm sm:grid-cols-3">
                                    <div><dt class="text-xs text-slate-500">"Hạng mục"</dt><dd class="text-slate-200">{dash(&it.category)}</dd></div>
                                    <div><dt class="text-xs text-slate-500">"Vị trí"</dt><dd class="text-slate-200">{dash(&it.location)}</dd></div>
                                    <div><dt class="text-xs text-slate-500">"Số lượng"</dt><dd class="text-slate-200">{format!("{} {}", it.quantity, it.unit)}</dd></div>
                                    <div><dt class="text-xs text-slate-500">"Bộ phận · người yêu cầu"</dt><dd class="text-slate-200">{format!("{} · {}", dash(&it.department), dash(&it.requester))}</dd></div>
                                    <div><dt class="text-xs text-slate-500">"Báo lúc"</dt><dd class="text-slate-200">{it.reported_at.clone()}</dd></div>
                                    <div><dt class="text-xs text-slate-500">"Người nhận sửa"</dt><dd class="text-slate-200">{match (&it.claimer, &it.claimed_at) { (Some(c), Some(t)) => format!("{c}{} · {t}", it.assigner.as_ref().map(|a| format!(" (bởi {a})")).unwrap_or_default()), _ => "—".to_string() }}</dd></div>
                                    {it.closed_at.clone().map(|t| view! { <div><dt class="text-xs text-slate-500">"Kết thúc lúc"</dt><dd class="text-slate-200">{t}</dd></div> })}
                                </dl>
                                {d.device.clone().map(|dv| view! {
                                    <div class="rounded-xl border border-white/10 bg-white/[0.03] p-3 text-sm">
                                        <p class="text-xs text-slate-500">"Thiết bị trong danh sách"</p>
                                        <p class="text-slate-200"><b>{dv.code.clone()}</b>" · "{dv.name.clone()}" · "{dv.group_name.clone()}{dv.out_of_service.then(|| " · NGƯNG SỬ DỤNG")}</p>
                                        <p class="text-xs text-slate-400">
                                            <span class="block sm:inline">"Bảo trì gần nhất: "{dash(dv.last_maintenance.as_deref().unwrap_or(""))}</span>
                                            <span class="hidden sm:inline">" · "</span>
                                            <span class="block sm:inline">"Sửa chữa gần nhất: "{dash(dv.last_repair.as_deref().unwrap_or(""))}</span>
                                        </p>
                                        <a class="mt-1 inline-block text-xs text-cyan-300 underline" href=format!("/sua-chua?thiet-bi={}", dv.id)>"Lịch sử sửa chữa của thiết bị này"</a>
                                    </div>
                                })}
                                <div>
                                    <p class="text-xs text-slate-500">"Mô tả tình trạng"</p>
                                    <p class="whitespace-pre-wrap text-sm text-slate-200">{it.description.clone()}</p>
                                </div>
                                <PhotoBlock item=it.clone() photos=req_photos stage="REQUEST" title="Hình ảnh tình trạng" them=a.attach_request gui=gui_tt pt=pt(0) />
                                {d.confirm_note.clone().map(|n| {
                                    // Phiếu đang chờ bổ sung: "Cần bổ sung thông tin"; phiếu cũ còn ghi chú lúc xác nhận
                                    let need = it.status == "OPEN" && it.confirm_status.as_deref() == Some("NEED_INFO");
                                    view! { <div><p class="text-xs text-slate-500">{if need { "Cần bổ sung thông tin" } else { "Ghi chú của kỹ thuật khi xác nhận" }}</p><p class="whitespace-pre-wrap text-sm text-amber-100">{n}</p></div> }
                                })}

                                {(it.status == "PENDING_APPROVAL").then(|| it.reply.clone()).flatten().map(|r| view! { <PhanHoi reply=r /> })}
                                {(d.vendor_reply.is_some() || d.reason.is_some() || !d.parts.is_empty() || d.follow_until.is_some()).then(|| view! {
                                    <div class="rounded-xl border border-white/10 bg-white/[0.03] p-3 text-sm">
                                        <p class="text-xs text-slate-500">"Kết quả / phản hồi của kỹ thuật"</p>
                                        {d.follow_until.clone().map(|f| view! { <p class="text-cyan-200">{format!("Đang theo dõi đến {f} (hết hạn tự chuyển Hoàn thành)")}</p> })}
                                        {d.reason.clone().map(|r| view! { <p class="whitespace-pre-wrap text-slate-200">{r}</p> })}
                                        {d.vendor_reply.clone().map(|v| view! {
                                            <p class="whitespace-pre-wrap text-slate-200">"Nhà thầu: "{v}</p>
                                            {d.vendor_date.clone().map(|t| view! { <p class="text-xs text-slate-400">"Ngày nhà thầu hẹn: "{t}</p> })}
                                        })}
                                        {(!d.parts.is_empty()).then(|| view! {
                                            <ul class="mt-1 list-disc pl-5 text-slate-200">
                                                {d.parts.iter().map(|p| view! { <li>{format!("{} × {} ({}){}", p.name, p.quantity, if p.kind == "THIET_BI" { "thiết bị" } else { "vật tư" }, if p.have { " · Đã có" } else { "" })}</li> }).collect_view()}
                                            </ul>
                                            <p class="text-xs text-slate-400">"Dự kiến có: "{dash(d.parts_eta.as_deref().unwrap_or(""))}</p>
                                        })}
                                    </div>
                                })}

                                <PhotoBlock item=it.clone() photos=res_photos stage="RESULT" title="Hình ảnh kết quả" them=a.attach_result gui=gui_kq pt=pt(1) />

                                <div>
                                    <p class="mb-1 text-xs text-slate-500">"Dòng thời gian"</p>
                                    <ol class="space-y-1.5 border-l border-white/10 pl-3">
                                        {d.events.iter().enumerate().map(|(i, e)| view! {
                                            <li class="text-sm">
                                                <span class="text-slate-500">{e.at.clone()}</span>" · "<b class="text-slate-200">{event_label(&e.kind)}</b>" · "<span class="text-slate-400">{e.user.clone()}</span>
                                                {e.note.clone().map(|n| view! { <p class="whitespace-pre-wrap text-slate-300">{n}</p> })}
                                                {(!e.photos.is_empty()).then(|| view! { <div class="mt-1"><PhotoStrip photos=e.photos.clone() pt=pt(i + 2) /></div> })}
                                            </li>
                                        }).collect_view()}
                                    </ol>
                                </div>

                                <div class=FOOTER>
                                    <button type="button" class=format!("{GHOST_BTN} w-full sm:w-auto") on:click=move |_| on_close.run(())>"Đóng"</button>
                                </div>
                            </div>
                        }.into_any()
                    }
                })}
            </Transition>
        </Modal>
    }
}

// ================================================================ Ghi kết quả
