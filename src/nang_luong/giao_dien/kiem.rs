//! Khung "Điều kiện kiểm tra" ở Cài đặt › Cài đặt dữ liệu › Năng Lượng (bản vẽ `NguonDuLieu_NangLuong`).

use leptos::prelude::*;

use crate::components::toast::Toasts;
use crate::components::ui::{err_text, CongTac, DateInput, NutAnHien};
use crate::nang_luong::api::{nangluong_kiem, nangluong_kiem_luu, KiemCaiDat, KiemLuu, Nguong};
use crate::nang_luong::cot::{So, FILES};
use crate::nang_luong::logic::{tron, viet_so};

const O_SO: &str = "h-9 w-20 rounded-lg border border-ui-line-strong bg-ui-surface px-2 text-right text-sm text-ui-ink tabular-nums";
const HANG: &str = "flex flex-wrap items-center gap-x-4 gap-y-2 border-t border-ui-line-soft py-2.5 text-sm";
const H3: &str = "m-0 mb-1.5 text-sm font-semibold";

#[component]
pub fn DieuKienKiem() -> impl IntoView {
    let mo = RwSignal::new(false);
    let du_lieu = Resource::new(|| (), |_| nangluong_kiem());
    let sau_luu = Callback::new(move |_: ()| du_lieu.refetch());
    view! {
        <section class="rounded-xl border border-ui-line bg-ui-surface px-4 py-3 text-ui-ink" data-testid="dieu-kien-kiem">
            <div class="flex items-center justify-between gap-3">
                <h2 class="m-0 text-base font-bold">"Điều kiện kiểm tra"</h2>
                <NutAnHien mo/>
            </div>
            <Transition fallback=|| ()>
                {move || Suspend::new(async move {
                    let d = du_lieu.await;
                    move || mo.get().then(|| match d.clone() {
                        Ok(d) => view! { <Than d sau_luu/> }.into_any(),
                        Err(e) => view! { <p class="m-0 mt-2 text-sm text-ui-count-3-ink">{err_text(&e)}</p> }.into_any(),
                    })
                })}
            </Transition>
        </section>
    }
}

#[derive(Clone, Copy)]
struct ONguong {
    bat: RwSignal<bool>,
    cao: RwSignal<String>,
    thap: RwSignal<String>,
}

fn dao(s: RwSignal<bool>) -> Callback<()> {
    Callback::new(move |_| s.update(|v| *v = !*v))
}

fn o_so(s: RwSignal<String>, nhan: String) -> impl IntoView {
    view! { <input type="text" inputmode="numeric" autocomplete="off" aria-label=nhan class=O_SO prop:value=move || s.get() on:input=move |ev| s.set(event_target_value(&ev)) /> }
}

#[component]
fn Than(d: KiemCaiDat, sau_luu: Callback<()>) -> impl IntoView {
    let toasts = expect_context::<Toasts>();
    let cu = d.luu.clone();
    let tu_ngay = RwSignal::new(cu.tu_ngay.clone());
    let (doi_su_kien, doi_line) = (RwSignal::new(cu.doi_su_kien), RwSignal::new(cu.doi_line));
    let lech = RwSignal::new(cu.lech_line.to_string());
    let nguong: Vec<ONguong> = cu.nguong.iter().map(|n| ONguong { bat: RwSignal::new(n.bat), cao: RwSignal::new(n.cao.to_string()), thap: RwSignal::new(n.thap.to_string()) }).collect();
    let nguong = StoredValue::new(nguong);
    let cu = StoredValue::new(cu);
    // `None` = có ô chưa phải số
    let dang_go = move || -> Option<KiemLuu> {
        let so = |s: RwSignal<String>| s.get().trim().parse::<i32>().ok();
        let nguong = nguong.with_value(|v| v.iter().map(|o| Some(Nguong { bat: o.bat.get(), cao: so(o.cao)?, thap: so(o.thap)? })).collect::<Option<Vec<_>>>())?;
        Some(KiemLuu { tu_ngay: tu_ngay.get(), doi_su_kien: doi_su_kien.get(), doi_line: doi_line.get(), lech_line: so(lech)?, nguong })
    };
    let doi = Memo::new(move |_| dang_go().is_none_or(|g| cu.with_value(|c| *c != g)));
    let huy = move |_| {
        cu.with_value(|c| {
            tu_ngay.set(c.tu_ngay.clone());
            doi_su_kien.set(c.doi_su_kien);
            doi_line.set(c.doi_line);
            lech.set(c.lech_line.to_string());
            nguong.with_value(|v| {
                for (o, n) in v.iter().zip(&c.nguong) {
                    o.bat.set(n.bat);
                    o.cao.set(n.cao.to_string());
                    o.thap.set(n.thap.to_string());
                }
            });
        });
    };
    let ban = RwSignal::new(false);
    let luu = move |_| {
        let Some(g) = dang_go() else {
            toasts.push(false, "Các ô phần trăm và số line phải là số nguyên.");
            return;
        };
        ban.set(true);
        leptos::task::spawn_local(async move {
            match nangluong_kiem_luu(g).await {
                Ok(r) => {
                    toasts.push(r.ok, r.message);
                    if r.ok {
                        sau_luu.run(());
                    }
                }
                Err(e) => toasts.push(false, err_text(&e)),
            }
            let _ = ban.try_set(false);
        });
    };
    let bang = d
        .trung_binh
        .into_iter()
        .map(|t| {
            view! {
                <tr class="border-t border-ui-line-soft">
                    <th scope="row" class="px-2 py-2 text-left font-semibold">{t.ten}</th>
                    {t.file.into_iter().zip(&FILES).map(|(m, f)| {
                        let viet = |v: f64| format!("{} {}", viet_so(tron(v), So::Luong), f.don_vi);
                        let so = if m.ngay == 0 { "–".to_string() } else { m.mot_line.map_or_else(|| format!("{}/ngày", viet(m.mot_ngay)), |l| format!("{}/line", viet(l))) };
                        view! { <td class="px-2 py-2 text-right tabular-nums"><div>{so}</div><div class="text-xs text-ui-muted">{format!("{} ngày", m.ngay)}</div></td> }
                    }).collect_view()}
                </tr>
            }
        })
        .collect_view();
    let hang_nguong = FILES
        .iter()
        .zip(nguong.get_value())
        .map(|(f, o)| {
            view! {
                <div class=HANG>
                    <span class="w-32 font-semibold">{f.ten}</span>
                    <CongTac on=o.bat busy=ban on_click=dao(o.bat) label=format!("Kiểm tra {}", f.ten) />
                    <label class="flex items-center gap-1.5">"Cao >"{o_so(o.cao, format!("{}: mức cao, %", f.ten))}"%"</label>
                    <label class="flex items-center gap-1.5">"Thấp <"{o_so(o.thap, format!("{}: mức thấp, %", f.ten))}"%"</label>
                </div>
            }
        })
        .collect_view();
    view! {
        <div class="mt-3 flex flex-col gap-5">
            <div>
                <h3 class=H3>{format!("Trung bình theo loại ngày · {}", d.ky)}</h3>
                <div class="overflow-x-auto">
                    <table class="w-full min-w-[34rem] border-collapse text-[0.8125rem]">
                        <thead class="text-xs text-ui-muted"><tr><th></th>{FILES.iter().map(|f| view! { <th scope="col" class="px-2 py-1.5 text-right font-semibold">{f.ten}</th> }).collect_view()}</tr></thead>
                        <tbody>{bang}</tbody>
                    </table>
                </div>
            </div>
            <div>
                <h3 class=H3>"Báo bất thường khi so với trung bình cùng loại ngày"</h3>
                {hang_nguong}
            </div>
            <div>
                <h3 class=H3>"Lịch tiệc"</h3>
                <div class=HANG>
                    <span>"Tự lấy Sự kiện, Số line sảnh từ ngày"</span>
                    <div class="w-40"><DateInput value=tu_ngay id="kiem-tu-ngay" /></div>
                </div>
                <div class=HANG>
                    <span class="w-32 font-semibold">"Sự kiện"</span>
                    <CongTac on=doi_su_kien busy=ban on_click=dao(doi_su_kien) label="Đối chiếu Sự kiện với Lịch tiệc" />
                    <span>"Báo khi chữ gõ tay lệch Lịch tiệc"</span>
                </div>
                <div class=HANG>
                    <span class="w-32 font-semibold">"Số line sảnh"</span>
                    <CongTac on=doi_line busy=ban on_click=dao(doi_line) label="Đối chiếu Số line sảnh với Lịch tiệc" />
                    <label class="flex items-center gap-1.5">"Báo khi lệch quá"{o_so(lech, "Số line được lệch".into())}"line"</label>
                </div>
            </div>
            <div class="flex justify-end gap-2">
                <button type="button" class="h-10 rounded-lg border border-ui-line-strong bg-ui-surface px-4 text-sm text-ui-ink disabled:opacity-60" disabled=move || ban.get() || !doi.get() on:click=huy>"Hủy"</button>
                <button type="button" data-testid="kiem-luu" class="h-10 rounded-lg bg-ui-accent-2 px-5 text-sm font-semibold text-ui-surface disabled:cursor-not-allowed disabled:opacity-60" disabled=move || ban.get() || !doi.get() on:click=luu>"Lưu"</button>
            </div>
        </div>
    }
}
