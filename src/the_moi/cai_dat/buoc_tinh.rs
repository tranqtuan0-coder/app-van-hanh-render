//! Bước 4: phép tính. Gợi ý theo các ô đã tạo, số lấy từ thẻ khác, xem trước ngay với dữ liệu mẫu.

use leptos::prelude::*;

use super::chung::*;
use super::tu_tinh::TuTinh;
use crate::components::ui::OSo;
use crate::the_moi::giao_dien::chung::*;
use crate::the_tu_tao::mau::{goi_y_tinh, goi_y_trang_khac};
use crate::the_tu_tao::{Cach, TheTuTao, TinhSo};

const HIEN: usize = 6;

/// "Cộng Số giờ · Tháng đang chọn"
pub fn cach_doc(t: &TheTuTao, s: &TinhSo) -> String {
    if let Some(k) = s.trang_khac {
        return format!("Lấy từ {} · Tháng đang chọn", crate::components::nav::card_name(k.the().0));
    }
    let dk = s.khi.as_ref().map(|k| format!("{} = {}", t.ten_o(&k.o), if k.la == "1" { "có" } else { &k.la }));
    let cach = match s.cach {
        Cach::Dem | Cach::TyLe => s.cach.ten().to_string(),
        c => format!("{} {}", c.ten(), t.ten_o(&s.o)),
    };
    [Some(cach), dk, Some(s.ky.ten().to_string())].into_iter().flatten().collect::<Vec<_>>().join(" · ")
}

pub fn view(t: Tao) -> impl IntoView {
    let mo_tu = RwSignal::new(false);
    let het = RwSignal::new(false);
    let da = move || t.the(|x| {
        let dong = x.tinh_dong.iter().cloned().map(|d| {
            let cach = format!("Mỗi dòng: {} {} {}", x.ten_o(&d.a), d.phep.dau(), x.ten_o(&d.b));
            dong_goi_y(d.ten, cach, da_them(move || t.sua(|t| bo_tinh(t, &d.ma)))).into_any()
        });
        let so = x.so.iter().cloned().enumerate().filter(|(_, s)| s.trang_khac.is_none()).map(|(i, s)| dong_goi_y(s.ten.clone(), cach_doc(x, &s), da_them(move || t.sua(|t| { t.so.remove(i); }))).into_any());
        let gom = (!x.gom.is_empty()).then(|| dong_goi_y(format!("Bảng theo {}", x.ten_o(&x.gom)), "Mỗi mục một dòng ở Tổng quan".into(), da_them(move || t.sua(|t| t.gom.clear()))).into_any());
        dong.chain(so).chain(gom).collect_view()
    });
    let goi_y = move || {
        let ds = t.the(goi_y_tinh);
        let con = ds.len().saturating_sub(HIEN);
        let n = if het.get() { ds.len() } else { HIEN };
        view! {
            {ds.into_iter().take(n).map(|g| { let g = StoredValue::new(g); let (ten, cach) = g.with_value(|g| (g.ten.clone(), g.cach.clone())); dong_goi_y(ten, cach, nut_them(move || t.sua(|t| g.with_value(|g| g.them(t))))) }).collect_view()}
            {(con > 0 && !het.get()).then(|| view! { <li class="border-t border-ui-line pt-2.5"><button type="button" class=NUT_NHO on:click=move |_| het.set(true)>{format!("Xem thêm {con} gợi ý")}</button></li> })}
        }
    };
    let khac = move || t.the(|x| {
        let da = x.so.iter().enumerate().filter_map(|(i, s)| Some((i, s.clone(), s.trang_khac?))).map(|(i, s, _)| dong_goi_y(s.ten.clone(), cach_doc(x, &s), da_them(move || t.sua(|t| { t.so.remove(i); }))).into_any());
        let con = goi_y_trang_khac(x).into_iter().map(|k| {
            let cach = format!("Lấy từ {}, theo tháng đang chọn", crate::components::nav::card_name(k.the().0));
            dong_goi_y(k.ten().into(), cach, nut_them(move || t.sua(|t| t.so.push(TinhSo { ten: k.ten().into(), trang_khac: Some(k), ..Default::default() })))).into_any()
        });
        da.chain(con).collect_view()
    });
    let xem = move || {
        let ds = t.dong_xem();
        t.the(|t| {
            let so = so_mau(t, &ds);
            let gom = (!t.gom.is_empty()).then(|| gom_mau(t, &ds));
            view! {
                {(!t.tinh_dong.is_empty()).then(|| bang_mau(t, &ds))}
                {if so.is_empty() { view! { <p class="m-0 py-2 text-sm text-ui-muted">"Chưa có số nào ở Tổng quan. Bấm + Thêm ở gợi ý phía trên."</p> }.into_any() } else { view! { <div class="mt-3 grid grid-cols-2 gap-2 md:grid-cols-4 md:gap-3">{so.into_iter().map(|(ten, s)| view! { <OSo label=ten chu=s /> }).collect_view()}</div> }.into_any() }}
                {gom.map(|(cot, hang)| view! {
                    <div class="mt-3 overflow-x-auto"><table class="w-full border-collapse text-[0.8125rem]">
                        <thead class="text-xs text-ui-muted"><tr>{cot.into_iter().map(|c| view! { <th scope="col" class="border-b border-ui-line px-2.5 py-2 text-left font-semibold">{c}</th> }).collect_view()}</tr></thead>
                        <tbody>{hang.into_iter().map(|h| view! { <tr class="border-t border-ui-line-soft">{h.into_iter().map(|c| view! { <td class="px-2.5 py-2">{c}</td> }).collect_view()}</tr> }).collect_view()}</tbody>
                    </table></div>
                })}
            }
        })
    };
    view! {
        <div class="grid items-start gap-4 lg:grid-cols-2">
            <section class=KHUNG_GOI_Y data-testid="goi-y-tinh"><h3 class=TIEU_DE>"Gợi ý theo các ô đã tạo"</h3><ul class="m-0 list-none p-0">{da}{goi_y}</ul></section>
            <section class=KHUNG_XANH data-testid="trang-khac"><h3 class=TIEU_DE>"Kết hợp số liệu từ trang khác"</h3><ul class="m-0 list-none p-0">{khac}</ul>
                <p class="m-0 border-t border-ui-line pt-2.5 text-[0.8125rem] text-ui-muted">"Hiện ở Tổng quan của thẻ này, có ngay cả khi chưa nhập dòng nào. Ai không được xem trang đó thì thấy dấu –."</p>
            </section>
        </div>
        <section class=KHUNG data-testid="xem-truoc">
            <h3 class=TIEU_DE>{move || if t.d.with(|d| d.that.is_empty()) { "Xem trước với dữ liệu mẫu" } else { "Xem trước với vài dòng đầu của file" }}</h3>
            {xem}
            <button type="button" class=format!("{NUT_PHU} mt-4") data-testid="tu-tinh" on:click=move |_| mo_tu.set(true)>"+ Tự tạo phép tính"</button>
        </section>
        {huong_dan(&[
            "Bấm “+ Thêm” ở phép tính cần dùng, nhìn phần Xem trước xem ra số đúng ý chưa.",
            "“Mỗi dòng” là số tính ngay khi nhập, ví dụ Số giờ. Các mục còn lại là số ở trang Tổng quan của tháng đang chọn.",
            "Không thấy phép tính cần: bấm “+ Tự tạo phép tính”, chọn ô và cách tính.",
            "Không cần tính gì thì bấm Tiếp.",
        ])}
        {move || mo_tu.get().then(|| view! { <TuTinh t on_dong=Callback::new(move |_| mo_tu.set(false)) /> })}
    }
}

/// Bỏ ô tự tính và các số dùng ô đó.
fn bo_tinh(t: &mut TheTuTao, ma: &str) {
    t.tinh_dong.retain(|x| x.ma != ma);
    t.so.retain(|s| s.o != ma);
}
