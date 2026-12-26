//! Bước 6: thẻ đứng ở đâu trên Trang chủ và menu, hiện số nào, ai được xem, ai được nhập.

use leptos::prelude::*;

use super::buoc_tinh::cach_doc;
use super::chung::*;
use crate::components::nav::{card_name, card_order};
use crate::components::ui::{CacSo, CardFrame, CardNote};
use crate::the_moi::giao_dien::chung::*;
use crate::the_tu_tao::{khoa, KieuNoi, TRANG_CHU_TOI_DA};

const VAI_TRO: [(&str, &str); 3] = [("ADMIN", "Admin"), ("EDITOR", "Người quản trị"), ("VIEWER", "Người theo dõi")];

pub fn view(t: Tao) -> impl IntoView {
    let minh = t.goc.with_value(|g| g.as_ref().map(|g| khoa(g.so)));
    let khac: Vec<&'static str> = card_order(&[]).into_iter().filter(|k| Some(*k) != minh.as_deref()).map(card_name).collect();
    let so_khac = khac.len();
    let cho = move |i: usize| t.d.with(|d| d.l.vi_tri.min(so_khac) == i);
    let vi_tri = std::iter::once("Đầu tiên".to_string()).chain(khac.into_iter().map(|k| format!("Sau {k}"))).enumerate().map(|(i, ten)| view! { <option value=i selected=move || cho(i)>{ten}</option> }).collect_view();
    let cac_so = move || t.the(|x| x.so.iter().enumerate().map(|(i, s)| {
        let day = !s.trang_chu && x.so.iter().filter(|s| s.trang_chu).count() >= TRANG_CHU_TOI_DA;
        view! {
            <label class="flex items-start gap-2.5 border-t border-ui-line-soft py-2 text-sm">
                <input type="checkbox" class="mt-0.5 size-5 shrink-0" prop:checked=s.trang_chu disabled=day on:change=move |e| { let c = event_target_checked(&e); t.sua(|t| t.so[i].trang_chu = c) } />
                <span class="min-w-0"><b class="block">{s.ten.clone()}</b><span class="block text-xs text-ui-muted">{cach_doc(x, s)}</span></span>
            </label>
        }
    }).collect_view());
    let xem = move || {
        let ds = t.dong_xem();
        let (ten, so) = t.the(|t| (t.ten.clone(), so_mau(t, &ds).into_iter().zip(&t.so).filter(|(_, s)| s.trang_chu).map(|((ten, v), _)| (ten, v, false)).collect::<Vec<_>>()));
        let mau = t.d.with(|d| crate::giao_dien::bien_mau(&d.l.mau)).unwrap_or_default();
        view! {
            <div style=mau class="max-w-md" data-testid="xem-the">
                <CardFrame title=ten scope="Tháng này">{if so.is_empty() { view! { <CardNote>"Mở để xem dữ liệu"</CardNote> }.into_any() } else { view! { <CacSo stats=so /> }.into_any() }}</CardFrame>
            </div>
        }
    };
    let quyen = VAI_TRO.map(|(ma, ten)| {
        let o = move |nhap: bool| {
            let co = move || t.d.with(|d| (if nhap { &d.l.vai_tro_nhap } else { &d.l.vai_tro }).iter().any(|v| v == ma));
            view! {
                <td class="px-2.5 py-2 text-center"><input type="checkbox" class="size-5" aria-label=format!("{ten}: {}", if nhap { "nhập" } else { "xem" }) data-quyen=format!("{ma}-{}", if nhap { "nhap" } else { "xem" })
                    disabled=move || ma == "ADMIN" || (nhap && t.the(|t| t.noi.kieu) == KieuNoi::DocSheet) prop:checked=co
                    on:change=move |e| { let c = event_target_checked(&e); t.d.update(|d| {
                        // Nhập được thì phải xem được
                        let xem = if nhap { c || d.l.vai_tro.iter().any(|v| v == ma) } else { c };
                        dat(&mut d.l.vai_tro, ma, xem);
                        if nhap || !c { dat(&mut d.l.vai_tro_nhap, ma, nhap && c); }
                    }) } /></td>
            }
        };
        view! { <tr class="border-t border-ui-line-soft"><td class="px-2.5 py-2 font-medium">{ten}</td>{o(false)}{o(true)}</tr> }
    }).collect_view();
    view! {
        <div class="grid items-start gap-4 lg:grid-cols-2">
            <section class=KHUNG>
                <h3 class=TIEU_DE>"Trang chủ và menu"</h3>
                <label class="mb-3 block"><span class=NHAN>"Đứng ở đâu"</span>
                    <select class=O data-testid="vi-tri" on:change=move |e| { let v = event_target_value(&e).parse().unwrap_or(0); t.d.update(|d| d.l.vi_tri = v) }>{vi_tri}</select>
                </label>
                <span class=NHAN>{format!("Số hiện trên Trang chủ, tối đa {TRANG_CHU_TOI_DA}")}</span>
                {move || if t.the(|t| t.so.is_empty()) { view! { <p class="m-0 text-sm text-ui-muted">"Chưa có số nào. Quay lại bước Tính toán để thêm."</p> }.into_any() } else { cac_so().into_any() }}
            </section>
            <section class=KHUNG><h3 class=TIEU_DE>"Xem trước thẻ ở Trang chủ"</h3>{xem}</section>
        </div>
        <section class=KHUNG>
            <h3 class=TIEU_DE>"Ai được dùng"</h3>
            <table class="w-full max-w-lg border-collapse text-sm" data-testid="quyen">
                <thead class="text-xs text-ui-muted"><tr><th scope="col" class="px-2.5 py-2 text-left font-semibold">"Vai trò"</th><th scope="col" class="px-2.5 py-2 font-semibold">"Xem"</th><th scope="col" class="px-2.5 py-2 font-semibold">"Nhập"</th></tr></thead>
                <tbody>{quyen}</tbody>
            </table>
            <p class="m-0 mt-2 text-[0.8125rem] text-ui-muted">"Người theo dõi sửa, xóa được dòng mình nhập tới 24h ngày hôm sau. Admin và Người quản trị sửa, xóa được mọi dòng. Cho riêng từng người thì vào Cài đặt giao diện."</p>
        </section>
        {huong_dan(&[
            "Chọn vị trí của thẻ, menu và Trang chủ dùng chung thứ tự này.",
            "Tick tối đa 3 số quan trọng nhất để thấy ngay ở Trang chủ.",
            "Tick ai được xem, ai được nhập, rồi bấm nút cuối cùng. Người đang mở app phải tải lại trang mới thấy thẻ mới.",
        ])}
    }
}

fn dat(ds: &mut Vec<String>, ma: &str, co: bool) {
    ds.retain(|v| v != ma);
    if co {
        ds.push(ma.into());
    }
}
