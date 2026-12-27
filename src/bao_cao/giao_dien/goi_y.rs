//! Bước 2: bộ báo cáo gợi ý, mẫu đã lưu, điểm đáng đưa vào báo cáo.

use leptos::prelude::*;

use super::chung::*;
use super::trang_thai::{AnhSlide, Soan};
use crate::bao_cao::api::{baocao_goi_y, baocao_xoa_mau, MauLuu};
use crate::bao_cao::diem::{diem, DIEM_TU_CHON};
use crate::bao_cao::ket_hop::KetHop;
use crate::bao_cao::kieu::*;
use crate::components::ui::err_text;

/// Đổi cách hiển thị của slide gợi ý sang cách khác hợp với cùng số liệu.
fn cach_khac(mut slide: Vec<Slide>, lan: usize) -> Vec<Slide> {
    for s in &mut slide {
        let cac: &[Hien] = match (&s.gop, s.hien) {
            (_, Hien::Bia | Hien::TruocSau | Hien::KeHoach | Hien::OSo | Hien::Bang | Hien::Nhieu) => continue,
            (Gop::Cot(_), _) if !s.so_sanh => &[Hien::Tron, Hien::ThanhNgang, Hien::CotNhanXet],
            (Gop::Cot(_), _) => &[Hien::BangBieuDo, Hien::Cot],
            _ if s.so_sanh => &[Hien::Duong, Hien::BangBieuDo, Hien::Cot],
            _ => &[Hien::CotNhanXet, Hien::Vung, Hien::Duong],
        };
        let i = cac.iter().position(|h| *h == s.hien).unwrap_or(0);
        s.hien = cac[(i + lan) % cac.len()];
    }
    slide
}

#[component]
pub fn BuocGoiY(soan: Soan) -> impl IntoView {
    let tai = Action::new(|k: &(KyBaoCao, SoVoi, Vec<String>, KetHop)| baocao_goi_y(k.0, k.1, k.2.clone(), k.3.clone()));
    tai.dispatch(soan.noi.with_untracked(|n| (n.ky, n.so_voi, n.nguon.clone(), n.ket_hop.clone())));
    // (bộ đang chọn, lượt "Gợi ý khác")
    let bo = RwSignal::new(None::<(usize, usize)>);
    let dat = move |i: usize, lan: usize| {
        if let Some(Ok(v)) = tai.value().get_untracked() {
            if let Some(b) = v.get(i) {
                bo.set(Some((i, lan)));
                soan.dat_slide(cach_khac(b.slide.clone(), lan));
            }
        }
    };
    Effect::new(move |_| {
        // Báo cáo mới: lấy sẵn bộ đầu tiên. Đang có slide thì giữ, bấm chọn mới thay
        if tai.value().with(|v| matches!(v, Some(Ok(_)))) && soan.noi.with_untracked(|n| n.slide.is_empty()) {
            dat(0, 0);
        }
    });
    let trong = move || {
        bo.set(None);
        soan.dat_slide(vec![Slide { id: 1, hien: Hien::Bia, tieu_de: "Báo cáo vận hành".into(), phu: soan.noi.with_untracked(|n| n.ky.ten()), ..Default::default() }]);
        soan.buoc.set(2);
    };
    let the = "flex min-h-16 flex-col items-start justify-center gap-0.5 rounded-xl border px-4 py-2.5 text-left text-sm";
    let lop = move |c: bool| format!("{the} {}", if c { "border-2 border-ui-accent-2 bg-ui-accent-bg" } else { "border-ui-line-strong bg-ui-surface hover:bg-ui-chip-soft" });
    view! {
        <section class=KHOI>
            <div class="mb-3 flex items-center gap-3">
                <h2 class=format!("{TEN_KHOI} mr-auto")>"Bộ báo cáo gợi ý"</h2>
                {move || bo.get().map(|(i, lan)| view! { <button type="button" class=NUT_NHO on:click=move |_| dat(i, lan + 1)>"Gợi ý khác"</button> })}
            </div>
            {move || match tai.value().get() {
                None => view! { <p class="m-0 text-sm text-ui-ink-3" role="status">"Đang xem số liệu…"</p> }.into_any(),
                Some(Err(e)) => view! { <CauLoi loi=Signal::derive(move || Some(err_text(&e))) /> }.into_any(),
                Some(Ok(v)) => view! {
                    <div class="grid grid-cols-2 gap-3 md:grid-cols-3 xl:grid-cols-5">
                        {v.into_iter().enumerate().map(|(i, b)| {
                            let n = b.slide.len();
                            // Chỉ có bìa: kỳ này không có gì đáng nêu
                            let it = n < 2;
                            view! {
                                <button type="button" class=move || format!("{} disabled:opacity-50", lop(bo.get().is_some_and(|b| b.0 == i))) disabled=it on:click=move |_| dat(i, 0)>
                                    <b>{b.ten}</b><span class="text-xs text-ui-ink-3">{if it { "Không có trong kỳ này".to_string() } else { format!("{n} slide") }}</span>
                                </button>
                            }
                        }).collect_view()}
                        <button type="button" class=lop(false) on:click=move |_| trong()><b>"Tự tạo từ đầu"</b></button>
                    </div>
                }.into_any(),
            }}
        </section>
        {move || (!soan.mau.with(Vec::is_empty)).then(|| view! { <MauDaLuu soan bo /> })}
        <DiemDangNeu soan />
        {move || {
            let ids: Vec<u32> = soan.noi.with(|n| n.slide.iter().map(|s| s.id).collect());
            (!ids.is_empty()).then(|| view! {
                <section class=KHOI>
                    <h2 class=format!("{TEN_KHOI} mb-3")>{format!("{} slide", ids.len())}</h2>
                    <div class="grid grid-cols-3 gap-3 xl:grid-cols-4">
                        {ids.into_iter().map(|id| view! { <button type="button" class="cursor-pointer rounded-lg border border-ui-line p-0" aria-label=move || soan.lay(id, |s| s.tieu_de.clone()) on:click=move |_| { soan.chon.set(id); soan.buoc.set(2); }><AnhSlide soan id /></button> }).collect_view()}
                    </div>
                </section>
            })
        }}
    }
}

#[component]
fn MauDaLuu(soan: Soan, bo: RwSignal<Option<(usize, usize)>>) -> impl IntoView {
    let xoa = RwSignal::new(None::<MauLuu>);
    let bo_mau = Action::new(|id: &String| baocao_xoa_mau(id.clone()));
    Effect::new(move |_| {
        if let Some(Ok(m)) = bo_mau.value().get() {
            xoa.set(None);
            soan.mau.set(m);
        }
    });
    let loi = Signal::derive(move || bo_mau.value().get().and_then(Result::err).map(|e| err_text(&e)));
    let dung = move |m: &MauLuu| {
        bo.set(None);
        let mut moi = m.noi.clone();
        let (ky, so_voi, ten) = soan.noi.with_untracked(|n| (n.ky, n.so_voi, n.ten.clone()));
        moi.doi_ky(ky, so_voi);
        moi.ten = ten;
        soan.chon.set(moi.slide.get(1).or(moi.slide.first()).map_or(0, |s| s.id));
        soan.noi.set(moi);
    };
    view! {
        <section class=KHOI>
            <h2 class=format!("{TEN_KHOI} mb-3")>"Mẫu đã lưu"</h2>
            <div class="flex flex-wrap gap-2">
                {move || soan.mau.get().into_iter().map(|m| {
                    let (m1, m2) = (m.clone(), m.clone());
                    view! {
                        <span class="inline-flex items-center rounded-lg border border-ui-line-strong bg-ui-surface text-sm">
                            <button type="button" class="h-10 px-3 font-semibold" on:click=move |_| dung(&m1)>{format!("{} · {} slide", m.ten, m.noi.slide.len())}</button>
                            <button type="button" class="h-10 border-l border-ui-line px-3 text-ui-count-3-ink" aria-label=format!("Xóa mẫu {}", m2.ten) on:click=move |_| xoa.set(Some(m2.clone()))>"×"</button>
                        </span>
                    }
                }).collect_view()}
            </div>
            {move || xoa.get().map(|m| view! { <HoiXoa tieu_de="Xóa mẫu" noi_dung=format!("Xóa 1 mẫu “{}”? Báo cáo đã tạo từ mẫu này vẫn còn.", m.ten) ban=bo_mau.pending() loi on_dong=Callback::new(move |_| xoa.set(None)) on_xoa=Callback::new(move |_| { bo_mau.dispatch(m.id.clone()); }) /> })}
        </section>
    }
}

/// Các câu đưa lên slide Ô số. Không đổi gì thì câu tự tính lại theo kỳ; tick, sửa, thêm thì giữ đúng câu đã chọn.
#[component]
fn DiemDangNeu(soan: Soan) -> impl IntoView {
    let id = Memo::new(move |_| soan.noi.with(|n| n.slide.iter().find(|s| s.hien == Hien::OSo).map(|s| s.id)));
    let tat_ca = Memo::new(move |_| soan.noi.with(|n| soan.kq.with(|k| diem(n, k))));
    let da_chon = move || id.get().and_then(|id| soan.lay(id, |s| s.nhan_xet.clone())).unwrap_or_else(|| tat_ca.with(|t| t.iter().take(DIEM_TU_CHON).cloned().collect()));
    let sua = move |f: &dyn Fn(&mut Vec<String>)| {
        let mut v = untrack(da_chon);
        f(&mut v);
        if let Some(id) = id.get_untracked() {
            soan.sua(id, |s| (s.nhan_xet, s.xem_lai) = (Some(v), false));
        }
    };
    let them = RwSignal::new(String::new());
    let ghi_them = move || {
        let t = them.get_untracked().trim().to_string();
        if !t.is_empty() {
            sua(&|v| v.push(t.clone()));
            them.set(String::new());
        }
    };
    let mo = RwSignal::new(false);
    move || {
        id.get()?;
        let chon = da_chon();
        // Câu đang chọn trước, rồi các câu tính được mà chưa chọn
        let cac: Vec<(String, bool)> = chon.iter().map(|c| (c.clone(), true)).chain(tat_ca.get().into_iter().filter(|c| !chon.contains(c)).map(|c| (c, false))).collect();
        let day = chon.len() >= 8;
        let con = cac.len() - chon.len();
        let cac = if mo.get() { cac } else { cac.into_iter().filter(|c| c.1).collect() };
        Some(view! {
            <section class=KHOI>
                <div class="mb-2 flex items-center gap-3">
                    <h2 class=format!("{TEN_KHOI} mr-auto")>"Điểm đáng đưa vào báo cáo"</h2>
                    {(con > 0).then(|| view! { <button type="button" class=NUT_NHO aria-expanded=mo.get().to_string() on:click=move |_| mo.update(|m| *m = !*m)>{if mo.get() { "Ẩn ▴".to_string() } else { format!("Hiện {con} điểm khác ▾") }}</button> })}
                </div>
                <ul class="m-0 flex list-none flex-col gap-1.5 p-0">
                    {cac.into_iter().enumerate().map(|(i, (c, co))| {
                        let (c1, c2) = (c.clone(), c.clone());
                        view! {
                            <li class="flex items-center gap-2.5">
                                <input type="checkbox" class="size-4 shrink-0" aria-label=c.clone() disabled=!co && day prop:checked=co on:change=move |_| sua(&|v| if co { v.retain(|x| *x != c1) } else { v.push(c1.clone()) }) />
                                {if co {
                                    view! { <input class="h-9 min-w-0 flex-1 rounded-lg border border-ui-line bg-ui-surface px-2.5 text-sm" maxlength="300" aria-label=format!("Điểm {}", i + 1) prop:value=c2 on:change=move |e| { let t = event_target_value(&e); sua(&|v| if let Some(x) = v.get_mut(i) { *x = t.clone() }); } /> }.into_any()
                                } else {
                                    view! { <span class="px-2.5 text-sm text-ui-ink-3">{c2}</span> }.into_any()
                                }}
                            </li>
                        }
                    }).collect_view()}
                </ul>
                <div class="mt-2 flex gap-2 pl-[1.625rem]">
                    <input class="h-9 min-w-0 flex-1 rounded-lg border border-ui-line-strong bg-ui-surface px-2.5 text-sm" maxlength="300" placeholder="Thêm điểm" aria-label="Thêm điểm" disabled=day prop:value=them on:input=move |e| them.set(event_target_value(&e)) on:keydown=move |e| if e.key() == "Enter" { ghi_them() } />
                    <button type="button" class=NUT_NHO disabled=day on:click=move |_| ghi_them()>"+ Thêm"</button>
                </div>
            </section>
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn goi_y_khac_xoay_vong_va_giu_bia_bang() {
        let s = |hien, gop, so_sanh| Slide { hien, gop, so_sanh, ..Default::default() };
        let v = vec![s(Hien::Bia, Gop::Ngay, false), s(Hien::CotNhanXet, Gop::Ngay, false), s(Hien::Tron, Gop::Cot("A".into()), false), s(Hien::Bang, Gop::Ngay, false)];
        let h = |l| cach_khac(v.clone(), l).into_iter().map(|s| s.hien).collect::<Vec<_>>();
        assert_eq!(h(1), [Hien::Bia, Hien::Vung, Hien::ThanhNgang, Hien::Bang]);
        assert_eq!(h(3), h(0));
    }
}
