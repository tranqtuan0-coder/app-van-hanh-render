//! Bước 3: thứ tự slide, thêm, bỏ, đổi nội dung từng slide.

use leptos::prelude::*;

use super::chung::*;
use super::sua_slide::SuaSlide;
use super::trang_thai::{AnhSlide, Soan};
use crate::bao_cao::kieu::con_tu;
use crate::bao_cao::kieu::*;

#[component]
pub fn BuocNoiDung(soan: Soan) -> impl IntoView {
    let ids = Memo::new(move |_| soan.noi.with(|n| n.slide.iter().map(|s| s.id).collect::<Vec<_>>()));
    let keo = RwSignal::new(None::<u32>);
    let them = move |hien: Hien| {
        let chon = soan.chon.get_untracked();
        let bo = soan.noi.with_untracked(|n| n.nguon.first().cloned()).and_then(|k| soan.bo_so(&k)).or_else(|| soan.bo.with_untracked(|b| b.iter().find(|b| b.so_dong > 0).cloned()));
        let mut moi = 0;
        soan.noi.update(|n| {
            moi = n.id_moi();
            let mut s = Slide { id: moi, hien, ..Default::default() };
            if hien == Hien::Bia {
                (s.tieu_de, s.phu) = ("Tên phần".into(), n.ky.ten());
            } else if hien == Hien::Nhieu {
                // Lấy sẵn bốn biểu đồ đầu của báo cáo
                s.tieu_de = "Trang tổng hợp".into();
                s.o = n.slide.iter().find(|s| s.hien == Hien::OSo).map(|s| s.o.iter().take(5).cloned().collect()).unwrap_or_default();
                s.con = con_tu(&n.slide, 4);
            } else if let Some(b) = &bo {
                s.dung_bo(b, n.ky.la_thang());
            }
            let i = n.slide.iter().position(|s| s.id == chon).map_or(n.slide.len(), |i| i + 1);
            n.slide.insert(i, s);
            n.danh_so_con();
        });
        soan.chon.set(moi);
    };
    let day = move || ids.with(Vec::len) >= SLIDE_TOI_DA;
    view! {
        <div class="grid grid-cols-[15rem_minmax(0,1fr)] items-start gap-4 xl:grid-cols-[17rem_minmax(0,1fr)_22rem]">
            <section class=format!("{KHOI} max-h-[calc(100dvh-13rem)] overflow-y-auto")>
                <div class="mb-2 flex flex-wrap gap-2">
                    <button type="button" class=NUT_NHO disabled=day on:click=move |_| them(Hien::CotNhanXet)>"+ Slide"</button>
                    <button type="button" class=NUT_NHO disabled=day on:click=move |_| them(Hien::Nhieu)>"+ Nhiều biểu đồ"</button>
                    <button type="button" class=NUT_NHO disabled=day on:click=move |_| them(Hien::Bia)>"+ Bìa phần"</button>
                </div>
                <ol class="m-0 flex list-none flex-col gap-2 p-0" data-testid="ds-slide">
                    <For each=move || ids.get() key=|id| *id let:id>
                        <MotSlide soan id ids keo />
                    </For>
                </ol>
            </section>
            {move || {
                let id = soan.chon.get();
                ids.with(|v| v.contains(&id)).then(|| view! {
                    <section class="flex min-w-0 flex-col gap-3">
                        <div class="overflow-hidden rounded-xl border border-ui-line"><AnhSlide soan id /></div>
                    </section>
                    <section class=format!("{KHOI} max-xl:col-start-2")><SuaSlide soan id /></section>
                })
            }}
        </div>
    }
}

#[component]
fn MotSlide(soan: Soan, id: u32, ids: Memo<Vec<u32>>, keo: RwSignal<Option<u32>>) -> impl IntoView {
    let vi_tri = Memo::new(move |_| ids.with(|v| v.iter().position(|x| *x == id).unwrap_or(0)));
    let xoa = move || {
        let i = vi_tri.get_untracked();
        soan.noi.update(|n| n.slide.retain(|s| s.id != id));
        if soan.chon.get_untracked() == id {
            soan.chon.set(ids.with_untracked(|v| v.get(i).or(v.last()).copied().unwrap_or(0)));
        }
    };
    let nut = "flex size-7 items-center justify-center rounded-md border border-ui-line-strong bg-ui-surface text-xs disabled:opacity-40";
    view! {
        <li
            draggable="true"
            class=move || format!("cursor-grab rounded-lg border-2 p-1 {}", if soan.chon.get() == id { "border-ui-accent-2" } else { "border-ui-line" })
            on:dragstart=move |_| keo.set(Some(id))
            on:dragover=move |e| e.prevent_default()
            on:drop=move |e| {
                e.prevent_default();
                if let Some(k) = keo.get_untracked() {
                    soan.doi_cho(k, vi_tri.get_untracked());
                }
                keo.set(None);
            }
        >
            <button type="button" class="block w-full cursor-pointer text-left" on:click=move |_| soan.chon.set(id)>
                <AnhSlide soan id />
                <span class="mt-1 block truncate px-0.5 text-xs">{move || format!("{}. {}", vi_tri.get() + 1, soan.lay(id, |s| s.tieu_de.clone()))}</span>
            </button>
            <div class="mt-1 flex gap-1">
                <button type="button" class=nut aria-label="Đưa lên" disabled=move || vi_tri.get() == 0 on:click=move |_| soan.doi_cho(id, vi_tri.get_untracked() - 1)>"↑"</button>
                <button type="button" class=nut aria-label="Đưa xuống" disabled={move || vi_tri.get() + 1 >= ids.with(Vec::len)} on:click=move |_| soan.doi_cho(id, vi_tri.get_untracked() + 1)>"↓"</button>
                {move || soan.lay(id, |s| s.xem_lai).then(|| view! { <span class="self-center rounded-full bg-ui-warn-bg px-2 text-xs font-semibold text-ui-warn-ink">"Cần xem lại"</span> })}
                <button type="button" class=format!("{nut} ml-auto text-ui-count-3-ink") aria-label="Bỏ slide" disabled=move || ids.with(Vec::len) == 1 on:click=move |_| xoa()>"×"</button>
            </div>
        </li>
    }
}
