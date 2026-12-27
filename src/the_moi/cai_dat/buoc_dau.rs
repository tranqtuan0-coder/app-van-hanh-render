//! Bước 1: chọn mẫu gần giống việc cần theo dõi, hoặc đưa file đang có; đặt tên, màu.

use leptos::prelude::*;

use super::chung::*;
use crate::api::nhieu_bang::{cung_cot, DAU_TAM};
use crate::components::nhieu_bang::{ChonNhieuBang, DangDoc};
use crate::components::ui::err_text;
use crate::giao_dien::MAU_THE_MOI;
use crate::the_moi::api::{the_moi_doc_tab, the_moi_xem_tab};
use crate::the_moi::giao_dien::chung::*;
use crate::the_tu_tao::mau::MAU;
use crate::the_tu_tao::tu_bang::tim_cot;
use crate::the_tu_tao::{LoaiO, TheTuTao, O as OThe, TEN_DAI};

const FILE: &str = "Đã có sẵn file";
const TU_DAU: &str = "Tự tạo từ đầu";

pub fn view(t: Tao) -> impl IntoView {
    let sua = t.dang_sua();
    let chon = move |ten: &'static str, the: TheTuTao| t.d.update(|d| {
        if d.mau != ten {
            d.mau = ten.into();
            d.l.the = the;
            d.l.dua_vao.clear();
            d.that.clear();
            d.cot.clear();
            d.co = CoSan::Chua;
        }
    });
    let the = move |ten: &'static str, mo_ta: &'static str, bam: Callback<()>| {
        let dang = move || t.d.with(|d| d.mau == ten);
        view! {
            <button type="button" aria-pressed=move || dang().to_string() on:click=move |_| bam.run(())
                class=move || format!("flex flex-col gap-1.5 rounded-xl border-2 p-4 text-left {}", if dang() { "border-ui-accent-2 bg-ui-accent-bg-soft" } else { "border-ui-line bg-ui-surface hover:bg-ui-chip-soft" })>
                <b class="text-[0.9375rem]">{ten}</b><span class="text-[0.8125rem] text-ui-muted">{mo_ta}</span>
            </button>
        }
    };
    let co_file = move || t.d.with(|d| d.mau == FILE);
    view! {
        <section class=KHUNG>
            {(!sua).then(|| view! {
                <h3 class=TIEU_DE>"Bạn muốn theo dõi việc gì?"</h3>
                <div class="mb-4 grid gap-3 md:grid-cols-3" data-testid="chon-mau">
                    {MAU.iter().map(|m| the(m.ten, m.mo_ta, Callback::new(move |_| chon(m.ten, (m.tao)())))).collect_view()}
                    {the(FILE, "Đưa Google Sheet hoặc Excel, app tự nhận các cột", Callback::new(move |_| chon(FILE, TheTuTao::default())))}
                </div>
                {move || co_file().then(|| view! { <TuFile t /> })}
            })}
            <div class="flex flex-wrap items-end gap-3">
                <label class="min-w-0 flex-1 md:max-w-80"><span class=NHAN>"Tên thẻ"</span>
                    <input type="text" class=O maxlength=TEN_DAI data-testid="ten-the" prop:value=move || t.the(|t| t.ten.clone()) on:input=move |e| { let v = event_target_value(&e); t.sua(|t| t.ten = v) } />
                </label>
                <label class="min-w-0 flex-1 md:max-w-52"><span class=NHAN>"Gọi mỗi dòng là"</span>
                    <input type="text" class=O maxlength=TEN_DAI placeholder="báo cáo, phiếu" data-testid="goi" prop:value=move || t.the(|t| t.goi.clone()) on:input=move |e| { let v = event_target_value(&e); t.sua(|t| t.goi = v) } />
                </label>
                <fieldset class="m-0 border-0 p-0"><legend class=NHAN>"Màu"</legend>
                    <div class="flex h-11 items-center gap-1.5">
                        {MAU_THE_MOI.map(|m| view! {
                            <button type="button" aria-label=format!("Màu {m}") aria-pressed=move || t.d.with(|d| d.l.mau == m).to_string() style=format!("background:{m}")
                                class=move || format!("size-7 rounded-lg {}", if t.d.with(|d| d.l.mau == m) { "outline-2 outline-offset-2 outline-ui-ink" } else { "" }) on:click=move |_| t.d.update(|d| d.l.mau = m.into())></button>
                        }).collect_view()}
                        <input type="color" class="ml-1 size-8 cursor-pointer rounded-lg border border-ui-line-strong bg-ui-surface p-0.5" aria-label="Màu khác" prop:value=move || t.d.with(|d| d.l.mau.clone()) on:change=move |e| { let v = event_target_value(&e); t.d.update(|d| d.l.mau = v) } />
                    </div>
                </fieldset>
                {(!sua).then(|| view! {
                    <button type="button" class=format!("{NUT_PHU} md:ml-auto") data-testid="tu-dau" on:click=move |_| {
                        let mut moi = TheTuTao { ten: t.the(|t| t.ten.clone()), goi: "dòng".into(), ..Default::default() };
                        moi.them_o(OThe { ten: "Ngày".into(), loai: LoaiO::Ngay, bat_buoc: true, ..Default::default() });
                        moi.them_o(OThe { ten: "Nội dung".into(), loai: LoaiO::Chu, bat_buoc: true, ..Default::default() });
                        chon(TU_DAU, moi);
                    }>{TU_DAU}</button>
                })}
            </div>
            {move || t.d.with(|d| d.mau == TU_DAU).then(|| view! { <p class="m-0 mt-3 text-[0.8125rem] text-ui-muted">"Đã có sẵn ô Ngày và Nội dung. Bấm Tiếp để thêm ô khác."</p> })}
        </section>
        {huong_dan(if sua { &["Đổi tên, màu của thẻ. Dữ liệu đã nhập giữ nguyên.", "“Gọi mỗi dòng là” dùng cho menu và nút: “báo cáo” thì menu ghi “Danh sách báo cáo”, “Nhập báo cáo”."] } else { &[
            "Chọn mẫu gần giống việc của bạn nhất. Bước sau sửa tên ô, thêm, bớt được.",
            "Đang có Google Sheet hoặc Excel thì chọn “Đã có sẵn file”: app đọc hàng tiêu đề và tạo ô theo từng cột.",
            "“Gọi mỗi dòng là” dùng cho menu và nút: “báo cáo” thì menu ghi “Danh sách báo cáo”, “Nhập báo cáo”.",
        ] })}
    }
}

/// Đưa file: chọn một hoặc nhiều tab cùng cột, app dựng thẻ theo tab đầu.
#[component]
fn TuFile(t: Tao) -> impl IntoView {
    let loi = RwSignal::new(None::<String>);
    let nhan_cot = Action::new(move |_: &()| {
        let ds = t.tep.da_chon();
        async move {
            let Some(dau) = ds.first() else { return Err("Tick một tab để lấy các cột.".to_string()) };
            if !cung_cot(ds.iter().map(|c| &c.tab)) {
                return Err("Các tab đã tick khác cột nhau. Một thẻ chỉ lấy các tab có cùng cột; tab khác thì tạo thẻ riêng.".to_string());
            }
            let d = the_moi_doc_tab(0, dau.link.clone(), dau.tab.ten.clone()).await.map_err(|e| err_text(&e))?;
            Ok((d, ds))
        }
    });
    Effect::new(move |_| match nhan_cot.value().get() {
        Some(Ok((d, ds))) => {
            loi.set(None);
            let (cot, _) = tim_cot(&d.the.noi.ghep, &d.cot);
            let mut sai = Default::default();
            let that = d.mau.iter().filter_map(|h| d.the.tu_hang(&cot, h, &mut sai)).collect();
            t.d.update(|x| {
                x.co = if ds[0].link.starts_with(DAU_TAM) { CoSan::Excel } else { CoSan::Sheet };
                x.l.dua_vao = ds.iter().map(|c| (c.link.clone(), c.tab.ten.clone())).collect();
                x.l.the = d.the;
                x.cot = d.cot;
                x.that = that;
            });
        }
        Some(Err(c)) => loi.set(Some(c)),
        None => {}
    });
    let ban = nhan_cot.pending();
    view! {
        <div class="mb-4 flex flex-col gap-3 rounded-xl border border-ui-line p-3 md:p-4" data-testid="tu-file">
            <ChonNhieuBang n=t.tep doc=Callback::new(|l| Box::pin(the_moi_xem_tab(0, l)) as DangDoc) />
            <CauLoi loi />
            <button type="button" class=format!("{NUT_CHINH} w-fit") data-testid="nhan-cot" disabled=move || ban.get() || t.tep.so_chon() == 0 on:click=move |_| { nhan_cot.dispatch(()); }>{move || if ban.get() { "Đang đọc…" } else { "Nhận các cột" }}</button>
            {move || t.d.with(|d| (!d.l.dua_vao.is_empty()).then(|| format!("Đã nhận {} cột: {}", d.l.the.o.len(), d.l.the.o.iter().map(|o| o.ten.as_str()).collect::<Vec<_>>().join(", "))))
                .map(|c| view! { <p class="m-0 text-[0.8125rem] font-semibold text-ui-beo-ink" data-testid="da-nhan">{c}</p> })}
        </div>
    }
}
