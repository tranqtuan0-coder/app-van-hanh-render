//! Ô vừa chọn vừa gõ: bấm vào là hiện hết các mục đã có (kể cả khi ô đang có chữ), gõ thì lọc dần, gõ mục mới cũng được.

use leptos::prelude::*;

use super::text_fold::fold;

/// Các mục hiện ra: chưa gõ gì từ lúc bấm vào ô thì hiện hết, gõ rồi thì chỉ mục có chứa chữ đó.
pub fn loc_muc(ds: &[String], chu: &str, da_go: bool) -> Vec<String> {
    let chu = fold(chu.trim());
    ds.iter().filter(|m| !da_go || fold(m).contains(&chu)).cloned().collect()
}

#[component]
pub fn OChonGo(
    #[prop(into)] gia_tri: Signal<String>,
    #[prop(into)] ds: Signal<Vec<String>>,
    on_doi: Callback<String>,
    #[prop(into)] nhan: String,
    lop: &'static str,
    #[prop(optional)] goi: &'static str,
    #[prop(default = 100)] toi_da: usize,
) -> impl IntoView {
    let mo = RwSignal::new(false);
    let da_go = RwSignal::new(false);
    let muc = Memo::new(move |_| if mo.get() { ds.with(|d| gia_tri.with(|g| loc_muc(d, g, da_go.get()))) } else { vec![] });
    let bam = move || {
        da_go.set(false);
        mo.set(true);
    };
    view! {
        <span class="relative block">
            <input type="text" class=lop aria-label=nhan placeholder=goi maxlength=toi_da.to_string() autocomplete="off" role="combobox" aria-expanded=move || mo.get().to_string()
                prop:value=move || gia_tri.get()
                on:focus=move |_| bam()
                on:click=move |_| if !mo.get_untracked() { bam() }
                // try_set: form có thể đã đóng khi ô mất con trỏ
                on:blur=move |_| { mo.try_set(false); }
                on:keydown=move |ev| if ev.key() == "Escape" && mo.get_untracked() { ev.stop_propagation(); mo.set(false) }
                on:input=move |ev| { da_go.set(true); mo.set(true); on_doi.run(event_target_value(&ev)) } />
            <Show when=move || muc.with(|m| !m.is_empty())>
                // mousedown: chọn trước khi ô mất con trỏ
                <ul role="listbox" class="absolute left-0 top-full z-30 m-0 mt-1 max-h-56 w-max min-w-full max-w-[80vw] list-none overflow-y-auto rounded-lg border border-ui-line-strong bg-ui-surface p-1 shadow-lg">
                    {move || muc.get().into_iter().map(|m| {
                        let (chon, v) = (gia_tri.with_untracked(|g| *g == m), m.clone());
                        view! {
                            <li role="option" aria-selected=chon.to_string() class="cursor-pointer rounded-md px-2.5 py-1.5 text-sm font-normal text-ui-ink hover:bg-ui-chip-soft" class:font-semibold=chon
                                on:mousedown=move |ev| { ev.prevent_default(); on_doi.run(v.clone()); mo.set(false) }>{m}</li>
                        }
                    }).collect_view()}
                </ul>
            </Show>
        </span>
    }
}

#[cfg(test)]
mod tests {
    use super::loc_muc;

    #[test]
    fn bam_vao_hien_het_go_thi_loc() {
        let ds: Vec<String> = ["Âm thanh", "Điện", "Nước"].map(String::from).to_vec();
        assert_eq!(loc_muc(&ds, "Điện", false), ds);
        assert_eq!(loc_muc(&ds, "am", true), ["Âm thanh"]);
        assert!(loc_muc(&ds, "Thang máy", true).is_empty());
    }
}
