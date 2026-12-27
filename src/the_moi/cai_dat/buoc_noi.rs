//! Bước 3: dữ liệu lưu ở đâu. Gợi ý theo dữ liệu đang có; nơi nào có Google Sheet thì chọn tab và ghép cột.

use std::collections::BTreeMap;

use leptos::prelude::*;

use super::chung::*;
use crate::components::nhieu_bang::{ChonNhieuBang, DangDoc};
use crate::components::ui::err_text;
use crate::the_moi::api::{the_moi_doc_tab, the_moi_ds_db, the_moi_xem_tab};
use super::DUONG;
use crate::the_moi::giao_dien::chung::*;
use crate::the_tu_tao::tu_bang::tim_cot;
use crate::the_tu_tao::{KieuNoi, CHU_KY};

/// (kiểu, tên, hợp khi, cách lưu, cần gì)
const NOI: [(KieuNoi, &str, &str, &str, &str); 3] = [
    (KieuNoi::App, "Lưu trong app", "nhập trên điện thoại, nhiều người nhập, có ảnh.", "mỗi lần nhập một dòng, lưu ở database chọn bên dưới.", "không cần gì thêm. Cần file thì bấm Xuất Excel."),
    (KieuNoi::GhiSheet, "Lưu trong app + ghi ra Google Sheet", "có người chỉ quen xem Sheet.", "app là bản chính, mỗi dòng mới ghi thêm vào cuối Sheet. App không thêm cột, không sửa dòng cũ trên Sheet.", "link Sheet, chia sẻ quyền Người chỉnh sửa."),
    (KieuNoi::DocSheet, "Đọc từ Google Sheet", "mọi người vẫn nhập trên Sheet.", "app lấy về theo lịch, xem và tính trong app. Tạo thẻ xong thêm được nhiều nguồn khác ở nút của thẻ. Không nhập, không đính ảnh trong app.", "link Sheet, một hàng tiêu đề."),
];

fn goi_y(co: CoSan) -> KieuNoi {
    if co == CoSan::Sheet { KieuNoi::DocSheet } else { KieuNoi::App }
}

pub fn view(t: Tao) -> impl IntoView {
    let kieu = move || t.the(|t| t.noi.kieu);
    let nut = move |c: CoSan, ten: &'static str| view! {
        <button type="button" aria-pressed=move || t.d.with(|d| d.co == c).to_string() on:click=move |_| t.d.update(|d| { d.co = c; d.l.the.noi.kieu = goi_y(c); })
            class=move || format!("h-10 rounded-full px-4 text-sm font-semibold {}", if t.d.with(|d| d.co == c) { "bg-ui-accent-2 text-ui-surface" } else { "bg-ui-due-bg text-ui-ink" })>{ten}</button>
    };
    view! {
        <section class=KHUNG>
            <h3 class=TIEU_DE>"Dữ liệu này đang ở đâu, ai cần xem?"</h3>
            <div class="flex flex-wrap gap-2">{nut(CoSan::Chua, "Chưa có, nhập trong app")}{nut(CoSan::Sheet, "Đang có Google Sheet")}{nut(CoSan::Excel, "Đang có file Excel")}</div>
        </section>
        <div class="grid gap-3 md:grid-cols-3" data-testid="noi-luu">
            {NOI.map(|(k, ten, hop, luu, can)| view! {
                <button type="button" aria-pressed=move || (kieu() == k).to_string() on:click=move |_| t.sua(|t| t.noi.kieu = k)
                    class=move || format!("flex flex-col gap-2.5 rounded-xl border-2 p-4 text-left text-[0.8125rem] {}", if kieu() == k { "border-ui-accent-2 bg-ui-accent-bg-soft" } else { "border-ui-line bg-ui-surface hover:bg-ui-chip-soft" })>
                    <span class="flex flex-wrap items-center gap-2"><b class="text-[0.9375rem]">{ten}</b>{move || t.d.with(|d| goi_y(d.co) == k).then(|| view! { <span class="rounded-full bg-ui-beo-bg px-2 py-0.5 text-xs font-semibold text-ui-beo-ink">"Gợi ý cho thẻ này"</span> })}</span>
                    <span><b>"Hợp khi: "</b>{hop}</span><span><b>"Cách lưu: "</b>{luu}</span><span><b>"Cần: "</b>{can}</span>
                </button>
            }).collect_view()}
        </div>
        {move || if kieu() == KieuNoi::App {
            (t.d.with(|d| d.co != CoSan::Chua)).then(|| view! { <DuaVao t /> }).into_any()
        } else {
            view! { <GhepSheet t /> }.into_any()
        }}
            <section class=format!("{KHUNG} flex flex-wrap items-center gap-x-6 gap-y-2 text-sm")>
                <ChonDatabase t />
                <span><span class="text-ui-muted">"Giữ dữ liệu: "</span><b>"Mãi mãi"</b></span>
                <span class="text-ui-muted md:ml-auto">"Ước tính: 20 dòng/ngày ≈ 7.300 dòng/năm"</span>
            </section>
        {huong_dan(&[
            "Chọn dữ liệu đang ở đâu. App đánh dấu “Gợi ý cho thẻ này” ở cách hợp nhất.",
            "Có Google Sheet: dán link, tick đúng một tab, rồi xem từng ô đã khớp với cột nào.",
            "Có Excel cũ: chọn file, app đưa các dòng vào một lần khi tạo thẻ. Sau đó nhập tiếp trong app.",
            "Đổi cách lưu sau này được, ở Cài đặt dữ liệu › bấm tên thẻ › Sửa thẻ.",
        ])}
    }
}

/// Database giữ dòng, ảnh, file của thẻ. Thêm mới: admin gốc chọn database đang trống; thẻ đã có thì đổi ở Kết nối › D.
#[component]
fn ChonDatabase(t: Tao) -> impl IntoView {
    if let Some((db, goc)) = t.goc.with_value(|g| g.as_ref().map(|g| (g.db.clone(), g.goc))) {
        return view! {
            <span><span class="text-ui-muted">"Database: "</span><b>{db}</b>
                {goc.then(|| view! { <a class="ml-2 font-semibold text-ui-accent" href=format!("{DUONG}&o=cai-dat&muc=d")>"Đổi database"</a> })}
            </span>
        }
        .into_any();
    }
    let ds = LocalResource::new(the_moi_ds_db);
    view! {
        <label class="flex items-center gap-2"><span class="text-ui-muted">"Database:"</span>
            <select class=format!("{O} w-auto min-w-52") data-testid="chon-db" on:change=move |e| t.d.update(|d| d.l.db = event_target_value(&e))>
                <option value="">"Database chính"</option>
                {move || ds.get().and_then(|r| r.ok()).unwrap_or_default().into_iter().map(|(id, ten)| {
                    let chon = t.d.with_untracked(|d| d.l.db == id);
                    view! { <option value=id selected=chon>{ten}</option> }
                }).collect_view()}
            </select>
        </label>
    }
    .into_any()
}

/// Đưa dữ liệu cũ vào một lần lúc lưu thẻ: nhiều file, nhiều tab.
#[component]
fn DuaVao(t: Tao) -> impl IntoView {
    let doi = Callback::new(move |_| {
        let ds: Vec<_> = t.tep.da_chon().into_iter().map(|c| (c.link, c.tab.ten)).collect();
        t.d.update(|d| d.l.dua_vao = ds);
    });
    view! {
        <section class=KHUNG data-testid="dua-vao">
            <h3 class="m-0 text-base font-bold">"Đưa dữ liệu đang có vào app"</h3>
            <p class="m-0 mb-3 mt-1 text-[0.8125rem] text-ui-muted">"Cột trùng tên ô thì app tự nhận. Dòng đã có thì bỏ qua, đưa lại cùng file không ra hai lần."</p>
            <ChonNhieuBang n=t.tep doc=Callback::new(move |l| Box::pin(the_moi_xem_tab(t.so(), l)) as DangDoc) khi_doi=doi />
        </section>
    }
}

/// Chọn tab Google Sheet và ghép từng ô với một cột đang có.
#[component]
fn GhepSheet(t: Tao) -> impl IntoView {
    let loi = RwSignal::new(None::<String>);
    let doc = Action::new(move |_: &()| {
        let ds = t.tab.da_chon();
        async move {
            let [mot] = &ds[..] else { return Err("Tick đúng một tab.".to_string()) };
            the_moi_doc_tab(t.so(), mot.link.clone(), mot.tab.ten.clone()).await.map_err(|e| err_text(&e))
        }
    });
    Effect::new(move |_| match doc.value().get() {
        Some(Ok(x)) => {
            loi.set(None);
            t.d.update(|d| {
                let the = &mut d.l.the;
                (the.noi.link, the.noi.tab) = (x.the.noi.link, x.the.noi.tab);
                // Tự ghép theo tên ô; ô không có cột trùng tên thì để người dùng chọn
                let ten: BTreeMap<String, String> = the.o.iter().filter(|o| !o.loai.la_tep()).map(|o| (o.ma.clone(), o.ten.clone())).collect();
                let (co, _) = tim_cot(&ten, &x.cot);
                the.noi.ghep = co.into_iter().map(|(ma, i)| (ma, x.cot[i].clone())).collect();
                d.cot = x.cot;
            });
        }
        Some(Err(c)) => loi.set(Some(c)),
        None => {}
    });
    let ban = doc.pending();
    let hang = move || {
        let cot = t.d.with(|d| d.cot.clone());
        t.the(|x| x.o.iter().filter(|o| !o.loai.la_tep()).map(|o| {
            let (ma, dang) = (o.ma.clone(), x.noi.ghep.get(&o.ma).cloned().unwrap_or_default());
            view! {
                <label class="grid grid-cols-[minmax(0,1fr)_auto_minmax(0,1fr)] items-center gap-2 text-sm">
                    <span class="truncate font-semibold">{o.ten.clone()}</span><span class="text-ui-muted">"↔"</span>
                    <select class=O on:change=move |e| {
                        let v = event_target_value(&e);
                        t.sua(|t| if v.is_empty() { t.noi.ghep.remove(&ma); } else { t.noi.ghep.insert(ma.clone(), v); });
                    }>
                        <option value="" selected=dang.is_empty()>"Không ghép"</option>
                        {cot.iter().map(|c| view! { <option value=c.clone() selected=*c == dang>{c.clone()}</option> }).collect_view()}
                    </select>
                </label>
            }
        }).collect_view())
    };
    view! {
        <section class=KHUNG data-testid="ghep-sheet">
            <h3 class=TIEU_DE>"Google Sheet"</h3>
            <ChonNhieuBang n=t.tab excel=false doc=Callback::new(move |l| Box::pin(the_moi_xem_tab(t.so(), l)) as DangDoc) />
            <button type="button" class=format!("{NUT_PHU} mt-3") data-testid="dung-tab" disabled=move || ban.get() || t.tab.so_chon() == 0 on:click=move |_| { doc.dispatch(()); }>{move || if ban.get() { "Đang đọc…" } else { "Dùng tab này" }}</button>
            <div class="mt-3"><CauLoi loi /></div>
            {move || t.the(|t| (!t.noi.tab.is_empty()).then(|| t.noi.tab.clone())).map(|tab| view! {
                <p class="m-0 mb-2 text-sm font-semibold text-ui-beo-ink" data-testid="tab-dang">{format!("Tab đang dùng: {tab}")}</p>
                <div class="grid gap-2 md:grid-cols-2 md:gap-x-8">{hang}</div>
                <p class="m-0 mt-2 text-[0.8125rem] text-ui-muted">"Ô “Không ghép” chỉ có trong app. Ảnh và file không ghi ra Sheet."</p>
            })}
            {move || (t.the(|t| t.noi.kieu) == KieuNoi::DocSheet).then(|| view! {
                <label class="mt-3 block md:max-w-60"><span class=NHAN>"App đọc lại Sheet"</span>
                    <select class=O data-testid="chu-ky" on:change=move |e| { let v = event_target_value(&e).parse().unwrap_or(60); t.sua(|t| t.noi.phut = v) }>
                        {CHU_KY.map(|(p, ten)| view! { <option value=p selected=t.d.with_untracked(|d| d.l.the.noi.phut == p || (d.l.the.noi.phut == 0 && p == 60))>{ten}</option> }).collect_view()}
                    </select>
                </label>
            })}
        </section>
    }
}
