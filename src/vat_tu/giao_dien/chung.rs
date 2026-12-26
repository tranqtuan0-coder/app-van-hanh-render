//! Phần dùng chung của các trang Vật tư.

use leptos::prelude::*;

use crate::components::anh::AnhMuc;
use crate::components::toast::Toasts;
use crate::components::ui::{err_text, Dialog, DialogActions};
use crate::state::FeaturesContext;
use crate::vat_tu::api::{ten_viec, vattu_xoa_phieu, Phieu, VatTu};
use crate::vat_tu::logic::{viet_so, Muc};

pub const O: &str = "h-11 w-full rounded-lg border border-ui-line-strong bg-ui-surface px-3 text-sm text-ui-ink focus:outline-none focus:ring-2 focus:ring-ui-accent/30";
pub const NHAN: &str = "mb-1 block text-xs font-medium text-ui-ink-3";
pub const NUT_PHU: &str = "h-10 rounded-lg border border-ui-line-strong bg-ui-surface px-4 text-sm text-ui-ink hover:bg-ui-chip-soft";
pub const NUT_CHINH: &str = "h-10 whitespace-nowrap rounded-lg bg-ui-accent-2 px-4 text-sm font-semibold text-ui-surface disabled:cursor-not-allowed disabled:opacity-60";
pub const NUT_NHO: &str = "h-8 whitespace-nowrap rounded-lg border border-ui-line-strong bg-ui-surface px-2.5 text-xs text-ui-ink hover:bg-ui-chip-soft";
pub const NUT_XOA: &str = "h-10 rounded-lg border border-ui-count-3-ink/40 bg-ui-surface px-4 text-sm text-ui-count-3-ink hover:bg-ui-count-3-bg";
pub const TRONG: &str = "m-0 rounded-xl border border-ui-line bg-ui-surface p-8 text-center text-sm text-ui-muted";
pub const DAU_COT: &str = "border-b border-ui-line px-2.5 py-2.5 text-left font-semibold";
pub const O_BANG: &str = "px-2.5 py-2 [overflow-wrap:anywhere]";

pub fn anh_url(id: &str) -> String {
    format!("/vat-tu/anh/{id}")
}

pub fn so_con(con: Option<f64>) -> String {
    con.map_or("Chưa kiểm".into(), viet_so)
}

pub fn nhan_muc(con: Option<f64>, toi_thieu: Option<f64>) -> impl IntoView {
    let m = Muc::cua(con, toi_thieu);
    let mau = match m {
        Muc::Het => "bg-ui-late-bg text-ui-late-ink",
        Muc::SapHet => "bg-ui-warn-bg text-ui-warn-ink",
        Muc::Du => "bg-ui-beo-bg text-ui-beo-ink",
        Muc::ChuaKiem => "bg-ui-due-bg text-ui-ink-3",
    };
    view! { <span class=format!("inline-block whitespace-nowrap rounded-full px-2 py-0.5 text-xs font-semibold {mau}")>{m.ten()}</span> }
}

/// "Lệch −2": kiểm kê lệch chưa tìm ra, cộng các kho.
pub fn nhan_lech(v: &VatTu) -> Option<impl IntoView> {
    let l: Vec<String> = v.kho.iter().filter(|k| k.lech != 0.0).map(|k| chu_lech(Some(0.0), k.lech)).collect();
    (!l.is_empty()).then(|| view! { <span class="inline-block whitespace-nowrap rounded-full bg-ui-late-bg px-2 py-0.5 text-xs font-semibold text-ui-late-ink">{format!("Lệch {}", l.join(", "))}</span> })
}

pub fn nhan_viec(viec: &str) -> impl IntoView {
    let mau = match viec {
        "NHAP" => "bg-ui-beo-bg text-ui-beo-ink",
        "XUAT" => "bg-ui-warn-bg text-ui-warn-ink",
        "CHUYEN" => "bg-ui-accent-bg text-ui-accent",
        _ => "bg-ui-due-bg text-ui-ink-3",
    };
    view! { <span class=format!("inline-block whitespace-nowrap rounded-md px-2 py-0.5 text-xs font-semibold {mau}")>{ten_viec(viec)}</span> }
}

/// "+20", "−2", "10"
pub fn so_phieu(p: &Phieu) -> String {
    let dau = match p.viec.as_str() {
        "NHAP" => "+",
        "XUAT" => "−",
        _ => "",
    };
    format!("{dau}{} {}", viet_so(p.so_luong), p.dvt).trim_end().to_string()
}

pub fn kho_phieu(p: &Phieu) -> String {
    if p.kho_den.is_empty() { p.kho.clone() } else { format!("{} → {}", p.kho, p.kho_den) }
}

/// Lệch của một lần đếm: "Khớp", "−1", "+2"; rỗng khi không có số theo sổ.
pub fn chu_lech(theo_so: Option<f64>, dem: f64) -> String {
    match theo_so.map(|t| dem - t) {
        None => String::new(),
        Some(l) if l.abs() < 0.0005 => "Khớp".into(),
        Some(l) if l > 0.0 => format!("+{}", viet_so(l)),
        Some(l) => format!("−{}", viet_so(-l)),
    }
}

/// Hai nút chọn số để chốt khi đếm lệch (vật tư tính theo sổ). `chon` nhận DEM hoặc SO.
#[component]
pub fn ChonChot(dem: f64, theo_so: f64, #[prop(into)] ban: Signal<bool>, chon: Callback<&'static str>) -> impl IntoView {
    let nut = move |ma: &'static str, chu: String| view! { <button type="button" class=NUT_NHO data-chot=ma disabled=move || ban.get() on:click=move |_| chon.run(ma)>{chu}</button> };
    view! {
        <span class="inline-flex flex-wrap items-center gap-1.5" data-testid="chon-chot">
            {nut("DEM", format!("Chốt số đếm {}", viet_so(dem)))}
            {nut("SO", format!("Chốt số sổ {}", viet_so(theo_so)))}
        </span>
    }
}

/// Lần đếm lệch được chốt thế nào; rỗng khi khớp hoặc lấy số đếm.
pub fn chu_chot(chot: &str) -> &'static str {
    match chot {
        "SO" => "Chốt theo sổ",
        "THIEU" => "Giữ số sổ, cần tìm lại",
        _ => "",
    }
}

/// Cột "Dùng cho" của một dòng; kiểm kê thì ghi độ lệch.
pub fn noi_dung_phieu(p: &Phieu) -> String {
    let lech = if p.viec == "KIEM" { chu_lech(p.theo_so, p.so_luong) } else { String::new() };
    let lech = if lech.is_empty() || lech == "Khớp" { lech } else { format!("Lệch {lech}") };
    let chot = if p.viec == "KIEM" { chu_chot(&p.chot).to_string() } else { String::new() };
    [&lech, &chot, &p.dung_cho, &p.tinh_trang, &p.ghi_chu].into_iter().filter(|s| !s.is_empty()).cloned().collect::<Vec<_>>().join(" · ")
}

pub fn anh_phieu(p: &Phieu) -> Vec<AnhMuc> {
    p.anh.iter().map(|a| AnhMuc { url: anh_url(a), ten: format!("{} · {}", p.ten, p.luc), nhan: None }).collect()
}

/// Có đủ các quyền này (đọc trong Suspense).
pub async fn co_quyen(features: FeaturesContext, can: &[&str]) -> bool {
    matches!(features.0.await, Ok(k) if can.iter().all(|c| k.iter().any(|x| x == c)))
}

#[component]
pub fn CauLoi(#[prop(into)] loi: Signal<Option<String>>) -> impl IntoView {
    move || loi.get().map(|l| view! { <p role="alert" class="m-0 rounded-lg bg-ui-count-3-bg px-3 py-2 text-sm text-ui-count-3-ink">{l}</p> })
}

/// Hỏi lại trước khi xóa thật. `noi_dung` ghi rõ mất những gì.
#[component]
pub fn HoiXoa(
    #[prop(into)] tieu_de: String,
    #[prop(into)] noi_dung: String,
    #[prop(into)] ban: Signal<bool>,
    #[prop(into)] loi: Signal<Option<String>>,
    on_dong: Callback<()>,
    on_xoa: Callback<()>,
) -> impl IntoView {
    view! {
        <Dialog title=tieu_de on_close=on_dong narrow=true>
            <div class="flex flex-col gap-3 p-4 md:p-5">
                <p class="m-0 text-sm [overflow-wrap:anywhere]">{noi_dung}</p>
                <CauLoi loi />
                <DialogActions>
                    <button type="button" class=NUT_PHU on:click=move |_| on_dong.run(())>"Hủy"</button>
                    <button type="button" data-main="" data-testid="xoa-that" class="h-10 rounded-lg bg-ui-count-3-ink px-5 text-sm font-semibold text-ui-surface disabled:opacity-60" disabled=move || ban.get() on:click=move |_| on_xoa.run(())>
                        {move || if ban.get() { "Đang xóa…" } else { "Xóa" }}
                    </button>
                </DialogActions>
            </div>
        </Dialog>
    }
}

#[component]
pub fn XoaPhieu(p: Phieu, on_dong: Callback<()>, on_xong: Callback<()>) -> impl IntoView {
    let toasts = expect_context::<Toasts>();
    let loi = RwSignal::new(None::<String>);
    let id = p.id.clone();
    let xoa = Action::new(move |_: &()| vattu_xoa_phieu(id.clone()));
    Effect::new(move |_| match xoa.value().get() {
        Some(Ok(r)) if r.ok => {
            toasts.push(true, r.message);
            on_xong.run(());
        }
        Some(Ok(r)) => loi.set(Some(r.message)),
        Some(Err(e)) => loi.set(Some(err_text(&e))),
        None => {}
    });
    let anh = if p.anh.is_empty() { String::new() } else { format!(" và {} ảnh", p.anh.len()) };
    let noi_dung = format!("Xóa 1 dòng{anh}: {} · {} {} {}, {}. Số còn sẽ tính lại, không lấy lại được dòng này.", p.luc, ten_viec(&p.viec).to_lowercase(), so_phieu(&p).trim_start_matches(['+', '−']), p.ten, kho_phieu(&p));
    view! { <HoiXoa tieu_de=format!("Xóa lần {}", ten_viec(&p.viec).to_lowercase()) noi_dung ban=xoa.pending() loi on_dong on_xoa=Callback::new(move |_| { loi.set(None); xoa.dispatch(()); }) /> }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lech() {
        assert_eq!([chu_lech(Some(31.0), 30.0), chu_lech(Some(3.0), 3.0), chu_lech(Some(1.0), 3.5), chu_lech(None, 3.0)], ["−1", "Khớp", "+2,5", ""]);
    }
}
