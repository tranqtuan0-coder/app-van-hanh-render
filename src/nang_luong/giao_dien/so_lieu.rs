//! Bốn trang số liệu (Điện, Nước thủy cục, Điện W Cafe, Nước thải): cùng một khung, khác cột (`cot.rs`).
//! Máy tính: bảng, mỗi ngày một dòng, mới nhất trên cùng. Điện thoại: mỗi ngày một thẻ (bản vẽ `NangLuong_*`, `MNangLuong_Dien`).

use leptos::prelude::*;

use super::nhap::{DangCho, FormNgay, Mo};
use super::so_sanh::{chenh_text, dong_trung_binh, nguoi_nhap};
use crate::components::ui::{errors_visible, use_period_query, ExportButtons, LoadError, NutAnHien, PeriodSelect};
use crate::nang_luong::api::{nangluong_dien, nangluong_nuoc_cap, nangluong_nuoc_thai, nangluong_w_cafe, Ngay, SoLieu};
use crate::nang_luong::cot::{Cot, FileNangLuong, So, DIEN, FILES, SO_LINE, NUOC_CAP, NUOC_THAI, W_CAFE};
use crate::nang_luong::logic::viet_so;
use crate::state::{FeaturesContext, UserContext};

type DuLieu = Resource<Result<Option<SoLieu>, ServerFnError>>;

#[component]
pub fn DienPage() -> impl IntoView {
    let q = use_period_query();
    khung(DIEN, Resource::new(move || q.get(), |q| nangluong_dien(q.ky.map(|k| k.param()), q.nam)))
}

#[component]
pub fn NuocThuyCucPage() -> impl IntoView {
    let q = use_period_query();
    khung(NUOC_CAP, Resource::new(move || q.get(), |q| nangluong_nuoc_cap(q.ky.map(|k| k.param()), q.nam)))
}

#[component]
pub fn DienWCafePage() -> impl IntoView {
    let q = use_period_query();
    khung(W_CAFE, Resource::new(move || q.get(), |q| nangluong_w_cafe(q.ky.map(|k| k.param()), q.nam)))
}

#[component]
pub fn NuocThaiPage() -> impl IntoView {
    let q = use_period_query();
    khung(NUOC_THAI, Resource::new(move || q.get(), |q| nangluong_nuoc_thai(q.ky.map(|k| k.param()), q.nam)))
}

/// `data` tạo ở thân trang (quy tắc hydrate, TASK-157).
fn khung(file: usize, data: DuLieu) -> impl IntoView {
    let f = &FILES[file];
    let user = expect_context::<UserContext>();
    let query = use_period_query();
    // Ở thân trang: đổi kỳ không làm bảng đang mở bị thu lại; mở trang thì thu gọn
    let mo = RwSignal::new(false);
    let features = expect_context::<FeaturesContext>();
    let cua_so = RwSignal::new(None::<Mo>);
    let tu_lich = RwSignal::new((String::new(), Vec::new()));
    let tai_lai = Callback::new(move |_: ()| data.refetch());
    let on_sua = Callback::new(move |n: Ngay| {
        let (tu_lich, bo_o) = tu_lich.get_untracked();
        cua_so.set(Some(Mo { sua: Some(n), hom_nay: String::new(), tu_lich, bo_o }))
    });
    let xuat = Signal::derive(move || {
        let q = query.get();
        let mut s = format!("loai={}", f.slug);
        if let Some(k) = q.ky {
            s.push_str(&format!("&ky={}", k.param()));
        }
        if let Some(n) = q.nam {
            s.push_str(&format!("&nam={n}"));
        }
        s
    });
    view! {
        <div class="flex flex-col gap-3 px-1 pt-2 text-ui-ink md:gap-4 md:px-0 md:pt-3.5">
            <header class="flex flex-col gap-2.5 md:flex-row md:flex-wrap md:items-center md:gap-3">
                <h1 class="m-0 text-2xl font-bold md:mr-auto md:text-[1.75rem]">{crate::giao_dien::ten_muc(&format!("/nang-luong/{}", f.slug), f.ten)}</h1>
                // Điện thoại: Xuất ở bên phải, trên hai ô chọn kỳ
                <div class="flex items-center justify-end gap-2 md:order-last">
                    <ExportButtons query=xuat feature="nangluong.export" path="/nang-luong/xuat" />
                    <Transition fallback=|| ()>
                        {move || Suspend::new(async move {
                            let duoc = matches!(features.0.await, Ok(k) if k.iter().any(|k| k == "nangluong.nhap"));
                            let d = data.await.ok().flatten().filter(|_| duoc)?;
                            if !d.nhap {
                                let admin = matches!(user.0.await, Ok(Some(u)) if u.is_admin());
                                return Some(if admin {
                                    view! { <a href="/settings?tab=sources&o=nang-luong" data-testid="noi-nguon" class="inline-flex h-9 items-center whitespace-nowrap rounded-lg bg-ui-warn-bg px-4 text-sm font-semibold text-ui-warn-ink no-underline">{format!("{} · Cài đặt", d.vi_sao)}</a> }.into_any()
                                } else {
                                    view! { <span data-testid="chua-nhap-duoc" class="rounded-lg bg-ui-warn-bg px-3 py-1.5 text-sm text-ui-warn-ink">{d.vi_sao}</span> }.into_any()
                                });
                            }
                            let (hom_nay, tu, bo_o) = (d.hom_nay, d.tu_lich, d.thieu.o);
                            Some(view! {
                                <button type="button" data-testid="them-ngay" class="h-9 whitespace-nowrap rounded-lg bg-ui-accent-2 px-4 text-sm font-semibold text-ui-surface" on:click=move |_| cua_so.set(Some(Mo { sua: None, hom_nay: hom_nay.clone(), tu_lich: tu.clone(), bo_o: bo_o.clone() }))>"+ Thêm ngày"</button>
                            }.into_any())
                        })}
                    </Transition>
                </div>
                <PeriodSelect app="nangluong" />
            </header>
            <Transition fallback=|| view! { <div class="h-[20rem] rounded-xl border border-ui-line bg-ui-surface" aria-busy="true"></div> }>
                {move || Suspend::new(async move {
                    let d = data.await;
                    let nhap = matches!(&d, Ok(Some(d)) if d.nhap) && matches!(features.0.await, Ok(k) if k.iter().any(|k| k == "nangluong.nhap"));
                    let cho = d.as_ref().ok().and_then(|d| d.as_ref()).map(|d| d.cho.clone()).unwrap_or_default();
                    let dau_trang = view! {
                        {(!cho.is_empty()).then(|| view! { <DangCho cho nhap tai_lai /> })}
                    };
                    let than = match d {
                        Ok(Some(d)) if d.ngay.is_empty() => {
                            let chu = if d.co_nguon { format!("{} chưa có số liệu", d.ky) } else { "Chưa có số liệu".to_string() };
                            view! { <p class="m-0 rounded-xl border border-ui-line bg-ui-surface p-8 text-center text-sm text-ui-muted">{chu}</p> }.into_any()
                        }
                        Ok(Some(d)) => {
                            tu_lich.set((d.tu_lich.clone(), d.thieu.o.clone()));
                            let bo = d.thieu.bo.clone();
                            let sua = (nhap && d.ngay.iter().any(|n| n.editable)).then_some(on_sua);
                            let dau = format!("{} · {} ngày có số liệu", d.ky, d.ngay.len());
                            view! {
                                <div class="flex flex-col gap-1.5 rounded-xl border border-ui-line bg-ui-surface px-4 py-2 text-sm">
                                    <div class="flex items-center justify-between gap-2">
                                        <span class="font-semibold">{dau}</span>
                                        <NutAnHien mo/>
                                    </div>
                                    {dong_trung_binh(&d.trung_binh, f.don_vi)}
                                </div>
                                {move || mo.get().then(|| view! {
                                    {bang(f, &d.ngay, sua, &bo)}
                                    <div class="flex flex-col gap-2.5 md:hidden">{d.ngay.iter().map(|n| the_ngay(f, n, sua, &bo)).collect_view()}</div>
                                })}
                            }
                            .into_any()
                        }
                        Ok(None) => view! { <p class="text-sm text-ui-muted">"Bạn không có quyền xem trang này."</p> }.into_any(),
                        Err(e) => {
                            let show = errors_visible(user).await;
                            view! { <LoadError show=show title="Không tải được số liệu." message=crate::components::ui::err_text(&e) /> }.into_any()
                        }
                    };
                    view! { {dau_trang} <div class="flex flex-col gap-3">{than}</div> }
                })}
            </Transition>
            {move || cua_so.get().map(|m| view! { <FormNgay f sua=m.sua hom_nay=m.hom_nay tu_lich=m.tu_lich bo_o=m.bo_o on_close=Callback::new(move |_| cua_so.set(None)) on_saved=Callback::new(move |_| { cua_so.set(None); tai_lai.run(()); }) /> })}
        </div>
    }
}

fn gia_tri(n: &Ngay, k: usize, c: &Cot) -> String {
    n.so.get(k).copied().flatten().map(|v| viet_so(v, c.so)).unwrap_or_default()
}

fn line_sanh(n: &Ngay) -> String {
    n.line.map(|v| viet_so(v, So::Luong)).unwrap_or_default()
}

fn nut_sua(n: &Ngay, on_sua: Callback<Ngay>) -> impl IntoView {
    let n = StoredValue::new(n.clone());
    view! {
        <button type="button" class="h-7 rounded-lg border border-ui-line-strong bg-ui-surface px-2.5 text-xs text-ui-ink hover:bg-ui-chip-soft" aria-label=n.with_value(|n| format!("Sửa ngày {}", n.ngay)) on:click=move |_| on_sua.run(n.get_value())>"Sửa"</button>
    }
}

fn bang(f: &'static FileNangLuong, ngay: &[Ngay], on_sua: Option<Callback<Ngay>>, bo: &[usize]) -> impl IntoView {
    // Hàng tên cột và cột Ngày đứng yên khi cuộn; màn hẹp hơn bảng thì giữ chuột kéo ngang (`keo-bang.js`)
    const DAU: &str = "sticky top-0 z-10 border-b border-ui-line bg-ui-surface px-1 py-2 align-bottom 2xl:px-1.5 font-semibold";
    const O: &str = "border-t border-ui-line-soft px-1 py-2 2xl:px-1.5";
    let dau = |ten: &'static str, phai: bool| view! { <th scope="col" class=format!("{DAU} {}", if phai { "text-right" } else { "text-left" })>{ten}</th> };
    let hang = ngay
        .iter()
        .map(|n| {
            let so = f
                .so
                .iter()
                .enumerate()
                .filter(|(k, _)| !bo.contains(k))
                .map(|(k, c)| {
                    let dam = if k == f.tong || Some(k) == f.tien { "font-semibold" } else { "" };
                    let chenh = n.so.get(k).copied().flatten().filter(|_| k == f.tong).map(|v| view! { <div class="text-[0.6875rem] font-normal [&_span]:whitespace-normal">{chenh_text(v, n.muc)}</div> });
                    view! { <td class=format!("{O} whitespace-nowrap text-right tabular-nums {dam}")>{gia_tri(n, k, c)}{chenh}</td> }
                })
                .collect_view();
            view! {
                <tr>
                    <td class=format!("{O} sticky left-0 z-[5] whitespace-nowrap bg-ui-surface pl-3 font-semibold")>{n.ngay.clone()}</td>
                    <td class=format!("{O} min-w-14 [overflow-wrap:anywhere]")>{n.su_kien.clone()}</td>
                    {so}
                    {(!f.co_su_kien).then(|| view! { <td class=format!("{O} whitespace-nowrap text-right tabular-nums")>{line_sanh(n)}</td> })}
                    <td class=format!("{O} hidden min-w-20 [overflow-wrap:anywhere] xl:table-cell")>{nguoi_nhap(&n.nguoi_nhap)}</td>
                    {on_sua.map(|s| view! { <td class=format!("{O} sticky right-0 z-[5] bg-ui-surface text-right")>{n.editable.then(|| nut_sua(n, s))}</td> })}
                </tr>
            }
        })
        .collect_view();
    view! {
        <div class="hidden max-h-[calc(100dvh-13.25rem)] min-h-64 overflow-auto rounded-xl border border-ui-line bg-ui-surface md:block" data-keo="" tabindex="0" role="region" aria-label=format!("Bảng {}", f.ten)>
            <table class="w-full border-separate border-spacing-0 text-xs">
                <thead class="text-[0.6875rem] text-ui-muted">
                    <tr>
                        <th scope="col" class=format!("{DAU} left-0 z-20! pl-3 text-left")>"Ngày"</th>
                        {dau("Sự kiện", false)}
                        {f.so.iter().enumerate().filter(|(k, _)| !bo.contains(k)).map(|(_, c)| dau(c.ten, true)).collect_view()}
                        {(!f.co_su_kien).then(|| dau("Số line sảnh", true))}
                        <th scope="col" class=format!("{DAU} hidden text-left xl:table-cell")>"User nhập"</th>
                        {on_sua.map(|_| view! { <th class=format!("{DAU} right-0 z-20!")></th> })}
                    </tr>
                </thead>
                <tbody>{hang}</tbody>
            </table>
        </div>
    }
}

/// Bảng nhỏ trong thẻ Điện: 3 khung giờ, vị trí cột trong `FILES[DIEN].so`.
const KHUNG_GIO: [(&str, [usize; 3]); 3] = [("Chỉ số", [0, 1, 2]), ("Tiêu thụ (Kw)", [3, 4, 5]), ("Tiền (đ)", [7, 8, 9])];

fn the_ngay(f: &'static FileNangLuong, n: &Ngay, on_sua: Option<Callback<Ngay>>, bo: &[usize]) -> impl IntoView {
    let la_dien = f.co_su_kien;
    let to = |k: usize| {
        let c = &f.so[k];
        let v = gia_tri(n, k, c);
        let don_vi = if c.so == So::Tien { "đ" } else { f.don_vi };
        let so = if v.is_empty() {
            view! { <div class="text-sm text-ui-muted">"Chưa có số liệu"</div> }.into_any()
        } else {
            let chenh = n.so.get(k).copied().flatten().filter(|_| k == f.tong).map(|v| view! { <div class="text-xs">{chenh_text(v, n.muc)}</div> });
            view! { <div class="text-xl font-bold">{v}" "<span class="text-xs font-medium text-ui-ink-3">{don_vi}</span></div>{chenh} }.into_any()
        };
        view! { <div class="min-w-0"><div class="text-xs text-ui-muted">{c.ten}</div>{so}</div> }
    };
    let phan_con_lai = if la_dien {
        let hang = KHUNG_GIO
            .iter()
            .filter(|(_, cot)| !cot.iter().all(|k| bo.contains(k)))
            .map(|(ten, cot)| {
                view! {
                    <tr class="border-t border-ui-line-soft">
                        <td class="py-1 pr-1.5 text-ui-muted">{*ten}</td>
                        {cot.iter().map(|k| view! { <td class="px-1.5 py-1 text-right tabular-nums">{gia_tri(n, *k, &f.so[*k])}</td> }).collect_view()}
                    </tr>
                }
            })
            .collect_view();
        view! {
            <table class="w-full border-collapse text-xs text-ui-ink-2">
                <thead class="text-ui-muted">
                    <tr><th></th>{["Thấp điểm", "Bình thường", "Cao điểm"].map(|t| view! { <th scope="col" class="px-1.5 py-1 text-right font-semibold">{t}</th> }).collect_view()}</tr>
                </thead>
                <tbody>{hang}</tbody>
            </table>
        }
        .into_any()
    } else {
        let dong = f
            .so
            .iter()
            .enumerate()
            .filter(|(k, _)| *k != f.tong && Some(*k) != f.tien && !bo.contains(k))
            .map(|(k, c)| {
                view! { <div class="flex justify-between gap-3 border-t border-ui-line-soft py-1"><dt class="text-ui-muted">{c.ten}</dt><dd class="m-0 tabular-nums">{gia_tri(n, k, c)}</dd></div> }
            })
            .collect_view();
        view! { <dl class="m-0 text-xs text-ui-ink-2">{dong}</dl> }.into_any()
    };
    let so_line = Some(if la_dien { gia_tri(n, SO_LINE, &f.so[SO_LINE]) } else { line_sanh(n) }).filter(|v| !v.is_empty());
    view! {
        <article class="the-noi flex flex-col gap-2 rounded-xl border border-ui-line bg-ui-surface px-3.5 py-3">
            <div class="flex flex-wrap items-center gap-2">
                <b class="text-[0.9375rem]">{n.ngay.clone()}</b>
                {(!n.su_kien.is_empty()).then(|| view! { <span class="rounded-md bg-ui-accent-bg px-2 py-0.5 text-xs font-bold text-ui-accent">{n.su_kien.clone()}</span> })}
                {so_line.map(|v| view! { <span class="ml-auto text-xs text-ui-ink-3">{format!("{v} line sảnh")}</span> })}
            </div>
            <div class="grid grid-cols-2 gap-2">{to(f.tong)}{f.tien.filter(|k| !bo.contains(k)).map(to)}</div>
            {phan_con_lai}
            <div class="flex items-center justify-between gap-2 empty:hidden">
                {(!n.nguoi_nhap.is_empty()).then(|| view! { <span class="text-xs text-ui-muted">"User nhập: "{nguoi_nhap(&n.nguoi_nhap)}</span> })}
                {on_sua.filter(|_| n.editable).map(|s| view! { <span class="ml-auto">{nut_sua(n, s)}</span> })}
            </div>
        </article>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn khung_gio_dung_cot() {
        let ten = |k: usize| FILES[DIEN].so[k].ten;
        assert_eq!(KHUNG_GIO[0].1.map(ten), ["Chỉ số thấp điểm", "Chỉ số bình thường", "Chỉ số cao điểm"]);
        assert_eq!(KHUNG_GIO[1].1.map(ten), ["Chỉ số tiêu thụ thấp điểm", "Chỉ số tiêu thụ bình thường", "Chỉ số tiêu thụ cao điểm"]);
        assert_eq!(KHUNG_GIO[2].1.map(ten), ["Tổng tiền thấp điểm", "Tổng tiền bình thường", "Tổng tiền cao điểm"]);
        assert_eq!(ten(SO_LINE), "Số line sảnh");
    }
}
