//! Bước 2: các ô (cột) của thẻ, kèm gợi ý ô nên có thêm.

use leptos::prelude::*;

use super::chung::*;
use super::sua_o::SuaO;
use crate::the_moi::giao_dien::chung::*;
use crate::the_tu_tao::mau::goi_y_o;

pub fn view(t: Tao) -> impl IntoView {
    let mo = RwSignal::new(false);
    // Mã ô đang sửa; rỗng = thêm ô mới
    let sua = RwSignal::new(None::<String>);
    let doi_cho = move |i: usize, len: bool| t.sua(|t| {
        let j = if len { i.checked_sub(1) } else { (i + 1 < t.o.len()).then_some(i + 1) };
        if let Some(j) = j {
            t.o.swap(i, j);
        }
    });
    let hang = move || t.the(|x| x.o.iter().cloned().enumerate().map(|(i, o)| {
        let (ma, ma2) = (o.ma.clone(), o.ma.clone());
        let phu = [Some(format!("Kiểu {}", o.loai.ten())), o.bat_buoc.then(|| "bắt buộc".to_string()), o.khi.as_ref().map(|k| format!("chỉ hiện khi {} = {}", x.ten_o(&k.o), if k.la == "1" { "có" } else { &k.la })), (!o.chon.is_empty()).then(|| o.chon.join(", "))];
        let phu = phu.into_iter().flatten().collect::<Vec<_>>().join(" · ");
        view! {
            <li class="flex flex-wrap items-center gap-2 border-t border-ui-line-soft py-2 text-sm" data-testid="hang-o">
                <span class="mr-auto min-w-0"><b>{o.ten.clone()}</b><span class="block text-xs text-ui-muted">{phu}</span></span>
                <button type="button" class=NUT_NHO aria-label=format!("Đưa {} lên", o.ten) on:click=move |_| doi_cho(i, true)>"↑"</button>
                <button type="button" class=NUT_NHO aria-label=format!("Đưa {} xuống", o.ten) on:click=move |_| doi_cho(i, false)>"↓"</button>
                <button type="button" class=NUT_NHO on:click=move |_| sua.set(Some(ma.clone()))>"Sửa"</button>
                <button type="button" class=NUT_NHO on:click=move |_| t.sua(|t| t.bo_o(&ma2))>"Bỏ"</button>
            </li>
        }
    }).collect_view());
    view! {
        <section class=KHUNG>
            <h3 class="m-0 text-base font-bold">{move || if t.d.with(|d| d.that.is_empty()) { "Bảng dữ liệu gợi ý" } else { "Bảng dữ liệu từ file của bạn" }}</h3>
            <p class="m-0 mb-2 mt-1 text-[0.8125rem] text-ui-muted">"Mỗi cột là một ô khi nhập. Sửa tên, bỏ bớt hoặc thêm cột."</p>
            {move || { let ds = t.dong_xem(); t.the(|t| bang_mau(t, &ds)) }}
            <div class="mt-3 flex gap-2">
                <button type="button" class=NUT_PHU data-testid="them-cot" on:click=move |_| sua.set(Some(String::new()))>"+ Thêm cột"</button>
                <button type="button" class=NUT_PHU data-testid="sua-cot" aria-expanded=move || mo.get().to_string() on:click=move |_| mo.update(|m| *m = !*m)>{move || if mo.get() { "Sửa cột ▴" } else { "Sửa cột ▾" }}</button>
            </div>
            {move || mo.get().then(|| view! { <ul class="m-0 mt-3 list-none p-0">{hang}</ul> })}
        </section>
        {move || {
            let ds = t.the(goi_y_o);
            (!ds.is_empty()).then(|| view! {
                <section class=KHUNG_GOI_Y data-testid="goi-y-o">
                    <h3 class=TIEU_DE>"Gợi ý thêm"</h3>
                    <ul class="m-0 list-none p-0">
                        {ds.into_iter().map(|g| { let o = g.o.clone(); dong_goi_y(g.o.ten, g.vi_sao, nut_them(move || t.them_o(o.clone()))) }).collect_view()}
                    </ul>
                </section>
            })
        }}
        {huong_dan(&[
            "Nhìn bảng ví dụ: khi nhập sẽ điền đúng các ô này.",
            "Bấm “Sửa cột” để đổi tên, đổi kiểu, sửa các mục chọn, đổi thứ tự.",
            "Ô hay gõ giống nhau (Tình trạng, Khu vực) nên dùng kiểu “Chọn danh sách”: nhập nhanh và đếm được.",
            "Muốn cộng, tính trung bình thì dùng kiểu Số; muốn ra số giờ làm thì dùng hai ô Giờ.",
        ])}
        {move || sua.get().map(|ma| view! { <SuaO t ma on_dong=Callback::new(move |_| sua.set(None)) /> })}
    }
}
