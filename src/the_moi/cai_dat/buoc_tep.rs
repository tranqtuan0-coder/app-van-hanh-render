//! Bước 5: thẻ có ảnh, file không, và lưu ở đâu.

use leptos::prelude::*;

use super::chung::*;
use crate::the_tu_tao::{KieuNoi, LoaiO, O as OThe, TEP_TOI_DA};

pub fn view(t: Tao) -> impl IntoView {
    let muc = move |l: LoaiO, ten: &'static str, hop: &'static str, cach: String| {
        let cac = move || t.the(|t| t.o.iter().filter(|o| o.loai == l).map(|o| (o.ma.clone(), o.ten.clone())).collect::<Vec<_>>());
        view! {
            <section class=KHUNG data-testid=if l == LoaiO::Anh { "muc-anh" } else { "muc-file" }>
                <h3 class="m-0 text-base font-bold">{ten}</h3>
                <p class="m-0 mt-2 text-[0.8125rem]"><b>"Hợp khi: "</b>{hop}</p>
                <p class="m-0 mb-3 mt-1 text-[0.8125rem]"><b>"Cách lưu: "</b>{cach}</p>
                <ul class="m-0 list-none p-0">
                    {move || {
                        let ds = cac();
                        if ds.is_empty() {
                            let o = OThe { ten: if l == LoaiO::Anh { "Ảnh".into() } else { "File đính kèm".to_string() }, loai: l, ..Default::default() };
                            dong_goi_y(o.ten.clone(), "Thẻ chưa có ô này".into(), nut_them(move || t.them_o(o.clone()))).into_any()
                        } else {
                            ds.into_iter().map(|(ma, ten)| dong_goi_y(ten, String::new(), da_them(move || t.sua(|t| t.bo_o(&ma))))).collect_view().into_any()
                        }
                    }}
                </ul>
            </section>
        }
    };
    view! {
        {move || (t.the(|t| t.noi.kieu) == KieuNoi::DocSheet).then(|| view! { <p class="m-0 rounded-lg bg-ui-warn-bg px-3 py-2 text-sm text-ui-warn-ink">"Thẻ đọc từ Google Sheet không nhận ảnh, file trong app. Cần ảnh thì quay lại bước Nơi lưu, chọn “Lưu trong app”."</p> })}
        <div class="grid items-start gap-4 md:grid-cols-2">
            {muc(LoaiO::Anh, "Ảnh", "chụp hiện trường, trước và sau khi làm.", format!("app thu nhỏ ảnh trước khi gửi, lưu trong Database, tối đa {TEP_TOI_DA} ảnh mỗi ô. Rê chuột hoặc bấm vào để xem lớn."))}
            {muc(LoaiO::Tep, "File", "phiếu ký, báo giá, hướng dẫn.", format!("PDF, Word, Excel, PowerPoint, CSV, tối đa 10 MB mỗi file, {TEP_TOI_DA} file mỗi ô. Lưu trong Database."))}
        </div>
        {huong_dan(&[
            "Cần ảnh hoặc file thì bấm “+ Thêm”. Không cần thì bấm Tiếp.",
            "Người nhập bấm Lưu là xong phần chữ, ảnh gửi tiếp phía sau nên không phải chờ.",
        ])}
    }
}
