//! Cài đặt → Cài đặt dữ liệu → Lịch tiệc, phần Mail và Ghép (ADMIN): tự quét, quét mail mới, lần gần nhất, ghép tay.
//! Quyền vẫn do server kiểm (chỉ ADMIN).

use leptos::form::ActionForm;
use leptos::prelude::*;

use super::api::{mail_quet_dat, mail_quet_xem, match_overview, LanQuetMail, PartyMatchSummary, QuetMailView, ScanMail};
use super::giao_dien::MatchSheet;
use crate::components::ui::{err_text, DateInput, NutAnHien};

const KHUNG: &str = "rounded-2xl border border-white/10 bg-slate-900/60 p-5";
const LABEL_CLASS: &str = "mb-1.5 block text-xs font-medium text-slate-300";
const NUT_CHINH: &str = "h-10 whitespace-nowrap rounded-xl bg-cyan-400 px-5 text-sm font-semibold text-slate-950 transition hover:bg-cyan-300 disabled:cursor-not-allowed disabled:opacity-60";
const NUT_PHU: &str = "h-10 whitespace-nowrap rounded-xl border border-white/10 px-5 text-sm text-slate-200 transition hover:bg-white/5 hover:text-white disabled:cursor-not-allowed disabled:opacity-60";
const NUT_NHO: &str = "min-h-8 whitespace-nowrap rounded-lg border border-white/10 px-3 text-xs text-slate-200 transition hover:bg-white/5 hover:text-white";
const ERROR_CLASS: &str = "rounded-xl border border-rose-400/30 bg-rose-400/10 px-3.5 py-2.5 text-sm text-rose-200";
/// Chu kỳ tự quét (phút), khớp `server::quet_lich::CHU_KY`.
const CHU_KY: i32 = 15;

/// Số liệu của hai khung Mail và Ghép. Trang Cài đặt dữ liệu tạo cùng chỗ với các Resource khác của trang rồi đưa qua
/// context: tạo trong khung thì số thứ tự Resource giữa máy chủ và trình duyệt lệch nhau, trang không bấm được (L003, L004).
#[derive(Clone, Copy)]
pub struct LichTiecNguon {
    quet: Resource<Option<Result<QuetMailView, ServerFnError>>>,
    ghep: Resource<Option<Result<PartyMatchSummary, ServerFnError>>>,
    rev: RwSignal<u32>,
}

impl LichTiecNguon {
    /// `dang_mo`: đang ở ô Lịch tiệc (ô khác thì không hỏi máy chủ).
    pub fn new(dang_mo: Signal<bool>) -> Self {
        let rev = RwSignal::new(0u32);
        Self {
            quet: Resource::new(move || (rev.get(), dang_mo.get()), |(_, mo)| async move { if mo { Some(mail_quet_xem().await) } else { None } }),
            ghep: Resource::new(move || (rev.get(), dang_mo.get()), |(_, mo)| async move { if mo { Some(match_overview(None, None).await) } else { None } }),
            rev,
        }
    }

    fn tai_lai(self) {
        self.rev.update(|n| *n += 1);
    }
}

fn dang_tai() -> AnyView {
    view! { <p class="text-sm text-slate-400">"Đang tải…"</p> }.into_any()
}

fn lan_gan_nhat(lan: Option<LanQuetMail>, ghi_chu_mo: RwSignal<bool>) -> AnyView {
    let Some(lan) = lan else {
        return view! { <p class="text-sm text-slate-400">"Chưa quét lần nào"</p> }.into_any();
    };
    let ai = if lan.tu_dong { "tự quét".to_string() } else { lan.nguoi };
    let luc = format!("{} · {ai}", lan.luc);
    let Some(r) = lan.ket_qua else {
        return view! {
            <p class="text-sm text-slate-300">{luc}</p>
            <p class=format!("mt-1.5 {ERROR_CLASS}") role="alert">{lan.loi}</p>
        }
        .into_any();
    };
    let n = r.messages.len();
    view! {
        <p class="text-sm text-slate-300">{luc}</p>
        <p class="mt-0.5 text-sm text-slate-200" data-testid="mail-ket-qua">
            {format!(
                "Mail tìm thấy: {} · PDF đã đọc: {} · Thêm mới: {} · Ghi đè: {} · Bỏ qua (phiếu cũ hơn): {}",
                r.mails_found, r.pdfs_read, r.inserted, r.updated, r.skipped_older,
            )}
        </p>
        {(n > 0).then(|| view! {
            <div class="mt-1.5 flex items-center gap-2">
                <span class="rounded-full bg-amber-400/15 px-2.5 py-0.5 text-xs font-medium text-amber-200">{format!("⚠ {n} ghi chú")}</span>
                <NutAnHien mo=ghi_chu_mo />
            </div>
            <ul class=move || if ghi_chu_mo.get() { "mt-2 list-disc space-y-1 pl-5 text-xs text-slate-400" } else { "hidden" }>
                {r.messages.into_iter().map(|m| view! { <li class="break-words">{m}</li> }).collect_view()}
            </ul>
        })}
    }
    .into_any()
}

#[component]
pub fn MailScanPanel() -> impl IntoView {
    let toasts = expect_context::<crate::components::toast::Toasts>();
    let scan = ServerAction::<ScanMail>::new();
    let dat = Action::new(|phut: &i32| mail_quet_dat(*phut));
    let ctx = expect_context::<LichTiecNguon>();
    let busy = scan.pending();
    let since = RwSignal::new(String::new());
    // Ngày gõ sai thì khóa nút: để trống nghĩa là "quét mail mới", không được hiểu nhầm
    let since_bad = RwSignal::new(false);
    let (ghi_chu_mo, quet_lai_mo) = (RwSignal::new(false), RwSignal::new(false));
    Effect::new(move |_| match dat.value().get() {
        Some(r) => {
            match r {
                Ok(()) => toasts.push(true, "Đã lưu lịch tự quét mail."),
                Err(e) => toasts.push(false, err_text(&e)),
            }
            ctx.tai_lai();
        }
        None => {}
    });
    Effect::new(move |_| match scan.value().get() {
        Some(r) => {
            match r {
                Ok(r) => toasts.push(true, format!("Quét xong: {} phiếu mới, {} ghi đè.", r.inserted, r.updated)),
                Err(e) => toasts.push(false, err_text(&e)),
            }
            ctx.tai_lai();
        }
        None => {}
    });
    let than = move |v: QuetMailView| {
        let co = !v.hop_thu.is_empty();
        view! {
            <div class="grid gap-4 md:grid-cols-[minmax(0,1fr)_13rem_minmax(0,1.6fr)_auto] md:items-start">
                <div class="min-w-0">
                    <h3 class="text-sm font-semibold text-white">"Mail phiếu BEO"</h3>
                    <p class="mt-1 break-words text-xs text-slate-400">
                        {if co { format!("{} · {}", v.hop_thu, v.tien_to) } else { "Chưa cấu hình mail".to_string() }}
                    </p>
                </div>
                <div>
                    <label class=LABEL_CLASS for="mail-tu-quet">"Tự quét"</label>
                    <select
                        id="mail-tu-quet"
                        class="h-10 w-full rounded-lg border border-white/10 bg-slate-950/60 px-2.5 text-sm text-white disabled:opacity-60"
                        disabled=move || !co || dat.pending().get()
                        on:change=move |ev| { dat.dispatch(event_target_value(&ev).parse().unwrap_or(0)); }
                    >
                        <option value="0" selected=v.phut.is_none()>"Chỉ khi bấm"</option>
                        <option value=CHU_KY.to_string() selected=v.phut.is_some()>{format!("Mỗi {CHU_KY} phút")}</option>
                    </select>
                    {v.ngung.then(|| view! {
                        <p class="mt-1.5 text-xs text-ui-danger" role="alert">"Đang ngừng tự quét: hộp thư từ chối đăng nhập. Sửa cấu hình mail để chạy lại."</p>
                    })}
                </div>
                <div class="min-w-0">
                    <p class=LABEL_CLASS>"Lần gần nhất"</p>
                    {lan_gan_nhat(v.lan, ghi_chu_mo)}
                </div>
                <ActionForm action=scan attr:class="md:pt-5">
                    <input type="hidden" name="since" value="" />
                    <button type="submit" class=NUT_CHINH disabled=move || !co || busy.get()>
                        {move || if busy.get() { "Đang quét…" } else { "Quét mail mới" }}
                    </button>
                </ActionForm>
            </div>
        }
    };
    view! {
        <div class=KHUNG data-testid="mail-quet">
            <Transition fallback=|| view! { <p class="text-sm text-slate-400">"Đang tải…"</p> }>
                {move || ctx.quet.get().map(|r| match r {
                    None => dang_tai(),
                    Some(Ok(v)) => than(v).into_any(),
                    Some(Err(e)) => view! { <p class=ERROR_CLASS role="alert">{err_text(&e)}</p> }.into_any(),
                })}
            </Transition>
            <div class="mt-4 flex items-center gap-2 border-t border-white/10 pt-3">
                <span class="text-sm text-slate-300">"Quét lại từ ngày"</span>
                <NutAnHien mo=quet_lai_mo />
            </div>
            <div class=move || if quet_lai_mo.get() { "mt-3" } else { "hidden" }>
                <ActionForm action=scan attr:class="flex flex-wrap items-end gap-3">
                    <div>
                        <label class=LABEL_CLASS for="mail-since">"Từ ngày"</label>
                        <DateInput value=since invalid=since_bad id="mail-since" name="since" />
                    </div>
                    <button type="submit" class=NUT_PHU disabled=move || busy.get() || since_bad.get() || since.get().is_empty()>
                        "Quét lại"
                    </button>
                </ActionForm>
            </div>
        </div>
    }
}

/// Khung "Ghép Banquet ↔ phiếu BEO": tiệc của tháng hiện tại chưa có phiếu, ghép tay ngay tại đây.
#[component]
pub fn MatchPanel() -> impl IntoView {
    let ctx = expect_context::<LichTiecNguon>();
    let mo = RwSignal::new(false);
    let cua_so = RwSignal::new(None::<String>);
    let tai_lai = Callback::new(move |_: ()| ctx.tai_lai());
    view! {
        <div class=format!("mt-4 {KHUNG}") data-testid="ghep-beo">
            <h3 class="text-sm font-semibold text-white">"Ghép Banquet ↔ phiếu BEO"</h3>
            <p class="mb-3 mt-1 text-xs text-slate-400">"Tự ghép khi trên 80% · Giờ 20 · Sảnh 30 · Tên 50"</p>
            <Transition fallback=|| view! { <p class="text-sm text-slate-400">"Đang tải…"</p> }>
                {move || ctx.ghep.get().map(|r| match r {
                    None => dang_tai(),
                    Some(Err(e)) => view! { <p class="text-sm text-rose-300">{err_text(&e)}</p> }.into_any(),
                    Some(Ok(m)) => {
                        let thieu = m.unmatched.len();
                        let dau = if thieu > 0 { "⚠ " } else { "" };
                        let dong = m.unmatched.into_iter().map(|p| {
                            let key = p.key.clone();
                            view! {
                                <li class="flex items-center justify-between gap-3 py-1.5 text-sm text-slate-300">
                                    <span class="min-w-0 break-words">
                                        <span class="text-slate-400">{format!("{:02}/{:02} · {} · {} · ", p.day, m.month, p.time_text, p.hall_label)}</span>
                                        {p.name}
                                    </span>
                                    <button type="button" class=NUT_NHO on:click=move |_| cua_so.set(Some(key.clone()))>"Ghép tay"</button>
                                </li>
                            }
                        }).collect_view();
                        view! {
                            <div class="flex items-center gap-2">
                                <p class="text-sm font-semibold text-slate-200">
                                    {format!("{dau}Tháng {}/{}: {thieu} / {} tiệc chưa có BEO", m.month, m.year, m.total)}
                                </p>
                                {(thieu > 0).then(|| view! { <NutAnHien mo=mo /> })}
                            </div>
                            <ul class=move || if mo.get() { "mt-2 divide-y divide-white/5" } else { "hidden" }>{dong}</ul>
                        }
                        .into_any()
                    }
                })}
            </Transition>
            {move || cua_so.get().map(|key| view! {
                <div class="event-visual"><MatchSheet key=key sheet=cua_so refetch=tai_lai /></div>
            })}
        </div>
    }
}
