#![recursion_limit = "256"]

// KHỐI ỨNG DỤNG: ráp khối nền (`src/nen.rs`), khối thẻ (`src/the.rs`, `src/the_hai.rs`), khối hỗ trợ (`src/ho_tro.rs`) và khối báo cáo (`src/khoi_bao_cao.rs`) thành app.
pub use khoi_nen::{apps, browser, giao_dien, state, the_tu_tao};
pub use khoi_bao_cao::bao_cao;
pub use khoi_ho_tro::tool;
pub use khoi_the::{event_visual, ho_so, nang_luong};
pub use khoi_the_hai::{sua_chua, the_moi, vat_tu};

pub mod app;
pub mod home;
pub mod pages;

pub mod api {
    pub use khoi_nen::api::*;

    pub mod bong_bong;
    pub mod can_xu_ly;
    pub mod qr_thiet_bi;
    pub mod zalo;
}

pub mod components {
    pub use khoi_nen::components::*;

    pub mod settings;
    pub mod sheet_sync_modal;
    pub mod theo_doi_bong_bong;
}

// Code chỉ chạy phía server (database, đăng nhập...) nằm trong module này
#[cfg(feature = "ssr")]
pub mod server {
    pub use khoi_ho_tro::server::{chen_anh, chuyen_doi, doi_ma, ma_qr};
    pub use khoi_the::server::*;

    pub mod anh_trong_o;
    pub mod bong_bong;
    pub mod can_xu_ly;
    pub mod scheduler;
    pub mod zalo;
}

#[cfg(feature = "hydrate")]
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn hydrate() {
    use crate::app::*;
    // Panic hook first, so a panic during hydration is also caught
    std::panic::set_hook(Box::new(|info| {
        console_error_panic_hook::hook(info);
        crate::browser::reload_after_crash();
    }));
    // Tên, màu Admin đã đặt: phải có trước khi dựng trang
    crate::giao_dien::nap_tu_trang();
    leptos::mount::hydrate_body(App);
    crate::browser::mark_hydrated();
    crate::browser::watch_sticky_heads();
}