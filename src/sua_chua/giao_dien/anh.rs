//! Ảnh của phiếu sửa chữa: gửi ảnh, khối ảnh ở cửa sổ Chi tiết. Phần chọn/nén/phóng to dùng khung chung `components::anh`.

use leptos::prelude::*;
use leptos::task::spawn_local;
use crate::sua_chua::api::*;
use crate::sua_chua::logic;
use crate::components::anh::{self, AnhMuc, DaiAnh, HangGuiAnh, ODangXuLy, OThemAnh, Picked, Tep};
use crate::components::toast::Toasts;

/// Gửi ảnh phía sau, form đóng ngay (`stage` = REQUEST | RESULT | UPDATE; ảnh UPDATE không có chỗ thêm lại ở Chi tiết).
pub(super) fn gui_anh_ngam(hang: HangGuiAnh, toasts: Toasts, repair_id: &str, stage: &str, picks: Vec<Picked>, ten: &str) {
    let url = format!("/sua-chua/anh?repair={}&stage={stage}", anh::nen::tham_so(repair_id));
    let goi_y = if stage == "UPDATE" { "" } else { "Mở Chi tiết phiếu và bấm “Thêm ảnh”." };
    hang.gui(url, picks, ten.to_string(), goi_y, toasts);
}

fn anh_muc(photos: Vec<PhotoItem>) -> Vec<AnhMuc> {
    photos
        .into_iter()
        .map(|p| AnhMuc { url: format!("/sua-chua/anh/{}", p.id), ten: p.name, nhan: p.pending.then(|| "chờ tải lên Drive".to_string()) })
        .collect()
}

/// Dải ảnh của phiếu (ảnh chưa lên Drive có nhãn "chờ tải lên Drive").
#[component]
pub(super) fn PhotoStrip(photos: Vec<PhotoItem>) -> impl IntoView {
    view! { <DaiAnh anh=anh_muc(photos) /> }
}

/// Ảnh tình trạng / ảnh kết quả; `them`: người xem được thêm ảnh. Còn chỗ mới hiện ô thêm; chọn là gửi luôn.
#[component]
pub(super) fn PhotoBlock(item: RepairItem, photos: Vec<PhotoItem>, stage: &'static str, title: &'static str, them: bool) -> impl IntoView {
    let toasts = expect_context::<Toasts>();
    let hang = expect_context::<HangGuiAnh>();
    // Ảnh đang nén hoặc đang gửi; gửi xong thì cửa sổ Chi tiết đọc lại phiếu và dựng lại khối này
    let dang = RwSignal::new(0usize);
    let da_co = photos.len();
    let con = move || logic::MAX_PHOTOS_PER_STAGE.saturating_sub(da_co + dang.get());
    let phieu = StoredValue::new((item.id, item.code));
    let chon = Callback::new(move |tep: Vec<Tep>| {
        let cho = untrack(con);
        let (id, code) = phieu.get_value();
        dang.update(|n| *n += tep.len().min(cho));
        spawn_local(async move {
            let mut ds = Vec::new();
            let bao = anh::nen::nen_loat(tep, cho, anh::nen::CANH, |p| match p {
                Some(p) => ds.push(p),
                None => { let _ = dang.try_update(|n| *n -= 1); }
            })
            .await;
            if !bao.is_empty() {
                toasts.push(false, bao);
            }
            // Đóng cửa sổ giữa chừng thì ảnh đã chọn vẫn được gửi
            gui_anh_ngam(hang, toasts, &id, stage, ds, &code);
        });
    });
    let anh = anh_muc(photos);
    (them || !anh.is_empty()).then(|| view! {
        <div>
            <p class="mb-1 text-xs text-slate-500">{title}</p>
            <DaiAnh anh>
                {move || (0..dang.get()).map(|_| view! { <ODangXuLy /> }).collect_view()}
                {move || (them && con() > 0).then(|| view! { <OThemAnh nhieu=true nhan=if stage == "RESULT" { "Thêm ảnh kết quả" } else { "Thêm ảnh tình trạng" } on_tep=chon /> })}
            </DaiAnh>
        </div>
    })
}
