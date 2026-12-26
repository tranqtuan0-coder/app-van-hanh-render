//! "▲ 3,8%" / "▼ 1,9%": tăng màu cam đậm, giảm màu xanh lá (bản vẽ NangLuong).

use std::cmp::Ordering;

use leptos::prelude::*;

use crate::nang_luong::api::MucKy;
use crate::nang_luong::cot::So;
use crate::nang_luong::logic::{chenh_muc, tron, viet_so};

/// Phần trăm so với kỳ khác; `None` = kỳ kia chưa có số để so.
#[component]
pub fn SoSanhText(phan_tram: Option<f64>) -> impl IntoView {
    let (class, text) = match phan_tram {
        None => ("text-ui-muted", "chưa có số để so".to_string()),
        Some(0.0) => ("text-ui-ink-3", "không đổi".to_string()),
        Some(p) => {
            let so = format!("{:.1}%", p.abs()).replace('.', ",");
            if p > 0.0 { ("text-ui-danger", format!("▲ {so}")) } else { ("text-ui-ok", format!("▼ {so}")) }
        }
    };
    view! { <span class=format!("whitespace-nowrap {class}")>{text}</span> }
}

/// "▲ 38% (+1.200)" so với mức trung bình của ngày; trống = không có mức để so.
pub(super) fn chenh_text(so: f64, muc: Option<f64>) -> impl IntoView {
    chenh_muc(so, muc).map(|(o, chu)| {
        let mau = match o {
            Ordering::Greater => "text-ui-danger",
            Ordering::Less => "text-ui-ok",
            Ordering::Equal => "text-ui-ink-3",
        };
        view! { <span class=format!("whitespace-nowrap {mau}")>{chu}</span> }
    })
}

/// Người nhập là email thì hiện phần trước "@", rê chuột thấy đủ.
pub(super) fn nguoi_nhap(n: &str) -> impl IntoView {
    view! { <span title=n.to_string()>{n.split('@').next().unwrap_or_default().to_string()}</span> }
}

/// Trung bình từng loại ngày trong kỳ đang lọc: "Event 84 Kw/line · 3.100 Kw/ngày (12 ngày)".
pub(super) fn dong_trung_binh(ds: &[MucKy], don_vi: &str) -> impl IntoView {
    let viet = |v: f64| viet_so(tron(v), So::Luong);
    let o = ds
        .iter()
        .map(|m| {
            let line = m.mot_line.map(|l| view! { <b>{format!("{} {don_vi}/line", viet(l))}</b>" · " });
            let ngay = format!("{} {don_vi}/ngày", viet(m.mot_ngay));
            let thieu = m.ngay - m.ngay_line;
            let dem = if m.mot_line.is_some() && thieu > 0 { format!(" ({} ngày, {thieu} ngày chưa có số line)", m.ngay) } else { format!(" ({} ngày)", m.ngay) };
            let dam = if m.mot_line.is_none() { "font-bold" } else { "" };
            view! {
                <span><span class="mr-1.5 rounded-md bg-ui-chip-soft px-1.5 py-0.5 font-semibold">{m.ten.clone()}</span>{line}<span class=dam>{ngay}</span><span class="text-ui-muted">{dem}</span></span>
            }
        })
        .collect_view();
    (!ds.is_empty()).then(|| view! { <div class="flex flex-wrap items-center gap-x-4 gap-y-1.5 text-xs text-ui-ink-2" data-testid="trung-binh"><span class="font-semibold">"Trung bình"</span>{o}</div> })
}
