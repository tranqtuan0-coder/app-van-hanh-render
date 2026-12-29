//! Trang Danh sách (`/the/<khóa>`): bảng dữ liệu theo kỳ, tìm, xuất file, tình trạng Google Sheet.

use leptos::prelude::*;
use leptos_router::components::A;

use super::bang::{bang_dong, theo_doi_anh, HopDong, MoDong};
use super::chung::*;
use crate::components::anh::nen::tham_so;
use crate::components::format::fmt_int;
use crate::components::ui::{err_text, errors_visible, giu_loc, loc_dau, use_period_query, ExportButtons, LoadError, NutAnHien, PeriodSelect, PhanTrang, TheoQuyen};
use crate::state::UserContext;
use crate::the_moi::api::*;
use crate::the_tu_tao::KieuNoi;

/// Tên mục như trên menu.
fn ten(duong: String, goc: &'static str) -> &'static str {
    let duong = crate::giao_dien::giu(&duong);
    crate::giao_dien::ten_muc(duong, crate::components::nav::muc_goc(duong).unwrap_or(goc))
}

#[component]
pub fn DanhSachPage() -> impl IntoView {
    theo_the(trang)
}

fn trang(m: DangMo) -> impl IntoView {
    let user = expect_context::<UserContext>();
    let ky = use_period_query();
    let tim = RwSignal::new(loc_dau("tim"));
    let go = RwSignal::new(tim.get_untracked());
    let trang = RwSignal::new(1usize);
    let mo = RwSignal::new(!loc_dau("mo").is_empty() || tim.with_untracked(|t| !t.is_empty()));
    giu_loc(vec![("mo", Signal::derive(move || if mo.get() { "1".to_string() } else { String::new() })), ("tim", tim.into())]);
    // Đợi gõ xong mới tìm
    Effect::new(move |_| {
        let v = go.get();
        if let Ok(h) = set_timeout_with_handle(
            move || {
                if tim.try_get_untracked().is_some_and(|t| t != v) {
                    tim.set(v);
                    trang.set(1);
                    mo.set(true);
                }
            },
            std::time::Duration::from_millis(300),
        ) {
            on_cleanup(move || h.clear());
        }
    });
    Effect::new(move |truoc: Option<_>| {
        let k = ky.get();
        if truoc.is_some_and(|t| t != k) {
            trang.set(1);
        }
        k
    });
    let moi = RwSignal::new(0u32);
    let anh = theo_doi_anh();
    let data = Resource::new(move || (ky.get(), tim.get(), trang.get(), moi.get(), anh()), move |(k, tim, trang, ..)| the_moi_danh_sach(m.so, k.ky.map(|k| k.param()), k.nam, tim, trang));
    let hop = MoDong::new(m);
    let xuat = Signal::derive(move || {
        let k = ky.get();
        let mut s = format!("tim={}", tham_so(&tim.get()));
        if let Some(k) = k.ky {
            s.push_str(&format!("&ky={}", k.param()));
        }
        if let Some(n) = k.nam {
            s.push_str(&format!("&nam={n}"));
        }
        s
    });
    let giu = crate::giao_dien::giu;
    view! {
        <div class=format!("mau-{} flex flex-col gap-3 px-1 pt-2 text-ui-ink md:gap-4 md:px-0 md:pt-3.5", m.khoa())>
            <div class="dau-co-dinh flex flex-col gap-3 md:gap-4">
            <header class="flex flex-wrap items-center gap-2 md:gap-3">
                <h1 class="m-0 mr-auto text-2xl font-bold md:text-[1.75rem]">{ten(m.duong(""), "Danh sách")}</h1>
                <ExportButtons query=xuat feature=m.tinh_nang("export") path=giu(&m.duong("/xuat")) />
                <TheoQuyen feature=m.tinh_nang("nhap")><A href=m.duong("/nhap") attr:class=NUT_MAU>{format!("+ {}", ten(m.duong("/nhap"), "Nhập"))}</A></TheoQuyen>
            </header>
            <div class="flex flex-col gap-2 md:flex-row md:items-center">
                <PeriodSelect app=m.khoa() />
                <input type="search" class="h-11 min-w-0 rounded-lg border border-ui-line-strong bg-ui-surface px-3 text-sm text-ui-ink md:w-72" aria-label="Tìm" placeholder="Tìm" prop:value=move || go.get() on:input=move |e| go.set(event_target_value(&e)) />
            </div>
            </div>
            <Transition fallback=|| view! { <div class="h-[20rem] rounded-xl border border-ui-line bg-ui-surface" aria-busy="true"></div> }>
                {move || Suspend::new(async move {
                    match data.await {
                        Ok(Some(t)) => than(t, hop, mo, trang).into_any(),
                        Ok(None) => view! { <p class=TRONG>"Bạn không có quyền xem trang này."</p> }.into_any(),
                        Err(e) => {
                            let show = errors_visible(user).await;
                            view! { <LoadError show=show title="Không tải được danh sách." message=err_text(&e) /> }.into_any()
                        }
                    }
                })}
            </Transition>
            <HopDong mo=hop on_doi=Callback::new(move |_| moi.update(|n| *n += 1)) />
        </div>
    }
}

fn than(t: TrangDong, hop: MoDong, mo: RwSignal<bool>, trang: RwSignal<usize>) -> impl IntoView {
    let sheet = tinh_trang(&t);
    let noi_dung = if t.dong.is_empty() {
        let chu = if t.co_dong { format!("{}: không có dòng nào", t.ky) } else { "Chưa có dữ liệu".into() };
        view! { <p class=TRONG>{chu}</p> }.into_any()
    } else {
        let dau = if t.so_trang > 1 { format!("{} dòng · Trang {}/{}", fmt_int(t.tong as i64), t.trang, t.so_trang) } else { format!("{} dòng", fmt_int(t.tong as i64)) };
        let (so_trang, trang_nay) = (t.so_trang, t.trang);
        let t = StoredValue::new(t);
        view! {
            <div class="flex items-center justify-between gap-2 rounded-xl border border-ui-line bg-ui-surface px-4 py-2 text-sm"><span class="font-semibold">{dau}</span><NutAnHien mo/></div>
            {move || mo.get().then(|| view! {
                <div class="md:rounded-xl md:border md:border-ui-line md:bg-ui-surface md:px-1.5 md:pb-1.5">{t.with_value(|t| bang_dong(hop, &t.the, t.dong.clone()))}</div>
                <PhanTrang trang=trang_nay as i64 tong=so_trang as i64 on_toi=Callback::new(move |n: i64| trang.set(n.max(1) as usize)) />
            })}
        }.into_any()
    };
    view! { {sheet}{noi_dung} }
}

/// Dòng báo tình trạng Google Sheet của thẻ; thẻ chỉ lưu trong app thì không có.
fn tinh_trang(t: &TrangDong) -> Option<impl IntoView + use<>> {
    let s = &t.sheet;
    let chu = match t.the.noi.kieu {
        KieuNoi::App => return None,
        _ if !s.loi.is_empty() => format!("Google Sheet: {}", s.loi),
        KieuNoi::DocSheet if s.luc.is_empty() => "Chưa đọc Google Sheet lần nào".into(),
        KieuNoi::DocSheet => format!("Đọc từ Google Sheet lúc {}. Sửa số liệu trên Sheet.", s.luc),
        KieuNoi::GhiSheet if s.cho > 0 => format!("{} dòng đang chờ ghi lên Google Sheet", s.cho),
        KieuNoi::GhiSheet => return None,
    };
    let mau = if s.loi.is_empty() { "bg-ui-due-bg text-ui-ink-3" } else { "bg-ui-late-bg text-ui-late-ink" };
    Some(view! { <p class=format!("m-0 rounded-lg px-3 py-2 text-[0.8125rem] {mau}") data-testid="tinh-trang-sheet">{chu}</p> })
}
