//! Ô chọn ảnh dùng chung: ô thêm, ô đang xử lý, ảnh xem trước. Không ghi sẵn chữ "Tối đa N ảnh", chỉ báo khi chọn quá (D6).
//! Máy tính: kéo thả và dán (Ctrl+V) được vào form có ô ảnh.

use leptos::prelude::*;
use leptos::task::spawn_local;
use super::{nen, KhoTep, AnhMuc, AnhNho, AnhPhongTo, Picked, PhongTo, Tep, CO_ANH};

/// Ảnh của một form: ảnh đã nén, số ảnh đang nén, câu báo. Tạo ở form (không ở `AnhChon`) để đổi ô vẫn giữ ảnh.
#[derive(Clone, Copy)]
pub struct AnhForm {
    ds: RwSignal<Vec<Picked>, KhoTep>,
    dang: RwSignal<usize>,
    bao: RwSignal<String>,
}

impl AnhForm {
    #[allow(clippy::new_without_default)]
    pub fn new() -> Self {
        Self { ds: RwSignal::new_with_storage(Vec::new()), dang: RwSignal::new(0), bao: RwSignal::new(String::new()) }
    }

    /// Số ảnh đã nén xong.
    pub fn so(self) -> usize {
        self.ds.with(Vec::len)
    }

    /// Ảnh đã nén xong, lấy ngay không chờ.
    pub fn da_chon(self) -> Vec<Picked> {
        self.ds.try_get_untracked().unwrap_or_default()
    }

    fn them(self, tep: Vec<Tep>, max: usize) {
        if tep.is_empty() {
            return;
        }
        let cho = max.saturating_sub(self.ds.with_untracked(Vec::len) + self.dang.get_untracked());
        self.bao.set(String::new());
        self.dang.update(|n| *n += tep.len().min(cho));
        spawn_local(async move {
            let m = nen::nen_loat(tep, cho, nen::CANH, move |p| {
                if let Some(p) = p {
                    let _ = self.ds.try_update(|v| v.push(p));
                }
                let _ = self.dang.try_update(|n| *n -= 1);
            })
            .await;
            if !m.is_empty() {
                let _ = self.bao.try_set(m);
            }
        });
    }

    /// Ảnh để gửi, chờ nén xong nếu đang nén. `Err` = chưa gửi được: câu báo ảnh vừa hỏng hoặc quá số, để hiện cạnh nút Gửi
    /// (trống = form đã đóng).
    pub async fn lay(self) -> Result<Vec<Picked>, String> {
        let dang = move || self.dang.try_get_untracked().ok_or_else(String::new);
        let phai_cho = dang()? > 0;
        while dang()? > 0 {
            nen::cho(60).await;
        }
        let bao = self.bao.try_get_untracked().unwrap_or_default();
        if phai_cho && !bao.is_empty() {
            return Err(bao);
        }
        self.ds.try_get_untracked().ok_or_else(String::new)
    }
}

/// Ô nét đứt "Thêm ảnh", một kiểu cho mọi nơi. `nhan`: tên đầy đủ cho máy đọc màn hình.
#[component]
pub fn OThemAnh(
    on_tep: Callback<Vec<Tep>>,
    #[prop(default = "Thêm ảnh")] nhan: &'static str,
    #[prop(optional)] nhieu: bool,
    #[prop(default = CO_ANH)] co: &'static str,
) -> impl IntoView {
    view! {
        <label class=format!("{co} relative flex shrink-0 cursor-pointer flex-col items-center justify-center gap-1 rounded-lg border-2 border-dashed border-ui-faint bg-ui-surface text-xs font-semibold text-ui-accent hover:bg-ui-accent-bg active:bg-ui-accent-bg has-focus-visible:ring-2 has-focus-visible:ring-ui-accent-2")>
            <span class="text-xl leading-none" aria-hidden="true">"📷"</span>
            "Thêm ảnh"
            // `sr-only` chứ không `hidden`: phím Tab tới được
            <input type="file" accept="image/*" multiple=nhieu class="sr-only" aria-label=nhan on:change=move |ev| on_tep.run(nen::tep_tu_o(&ev)) />
        </label>
    }
}

/// Ô giữ chỗ cho ảnh đang nén hoặc đang gửi.
#[component]
pub fn ODangXuLy(#[prop(default = CO_ANH)] co: &'static str) -> impl IntoView {
    view! {
        <div class=format!("{co} flex shrink-0 items-center justify-center rounded-lg border border-ui-line bg-ui-chip-soft") role="status" aria-label="Đang xử lý ảnh">
            <span class="size-6 animate-spin rounded-full border-[0.1875rem] border-ui-line-strong border-t-ui-accent-2"></span>
        </div>
    }
}

/// `lop_nhan`: lớp chữ của nhãn (để khớp form của thẻ). `khoa`: form đang gửi, không thêm (cả dán, thả), không bỏ ảnh.
#[component]
pub fn AnhChon(picks: AnhForm, max: usize, #[prop(into)] label: String, lop_nhan: &'static str, #[prop(into)] khoa: Signal<bool>) -> impl IntoView {
    let nhan = move |t| if khoa.try_get_untracked() == Some(false) { picks.them(t, max) };
    let pt = PhongTo::new();
    let ds = Signal::derive(move || picks.ds.with(|v| v.iter().map(|p| AnhMuc { url: p.xem(), ten: p.name.clone(), nhan: None }).collect::<Vec<_>>()));
    let con_cho = Memo::new(move |_| picks.so() + picks.dang.get() < max);
    let khung = NodeRef::new();
    #[cfg(feature = "hydrate")]
    Effect::new(move |_| nghe_dan_tha(khung, nhan));
    view! {
        <div node_ref=khung data-anh-chon="">
            <span class=lop_nhan>{label}</span>
            // Câu báo ở trên ảnh: ở dưới thì bị hàng nút dính đáy cửa sổ che
            {move || { let n = picks.bao.get(); (!n.is_empty()).then(|| view! { <p class="m-0 mb-2 rounded-lg bg-ui-late-bg px-2.5 py-1.5 text-xs text-ui-late-ink" role="alert">{n}</p> }) }}
            <fieldset class="m-0 flex min-w-0 flex-wrap gap-2.5 border-0 p-0 disabled:opacity-60" disabled=khoa>
                <For each=move || ds.get() key=|a| a.url.clone() let:a>
                    {
                        let (i, bo) = (a.url.clone(), a.url.clone());
                        let i = Signal::derive(move || ds.with(|v| v.iter().position(|x| x.url == i).unwrap_or(0)));
                        view! {
                            <div class="relative">
                                <AnhNho pt i src=a.url ten=a.ten />
                                <button type="button" aria-label="Bỏ ảnh" class="group absolute -right-2 -top-2 flex size-9 items-center justify-center rounded-full"
                                    on:click=move |_| picks.ds.update(|v| v.retain(|p| p.xem() != bo))>
                                    <span class="flex size-6 items-center justify-center rounded-full bg-ui-ink text-base leading-none text-ui-surface group-hover:bg-ui-bar-late" aria-hidden="true">"×"</span>
                                </button>
                            </div>
                        }
                    }
                </For>
                {move || (0..picks.dang.get()).map(|_| view! { <ODangXuLy /> }).collect_view()}
                {move || con_cho.get().then(|| view! { <OThemAnh nhieu=true on_tep=Callback::new(nhan) /> })}
            </fieldset>
            <AnhPhongTo pt anh=ds />
        </div>
    }
}

/// Dán, thả ảnh ở bất cứ đâu trong trang khi chỉ có một ô chọn ảnh; có nhiều ô (form QR) thì phải thả đúng ô.
#[cfg(feature = "hydrate")]
fn nghe_dan_tha(khung: NodeRef<leptos::html::Div>, nhan: impl Fn(Vec<Tep>) + Copy + 'static) {
    use leptos::ev;
    use wasm_bindgen::JsCast;
    let cua_toi = move |e: &web_sys::Event| {
        let dich = e.target().and_then(|t| t.dyn_into::<web_sys::Node>().ok());
        khung.get_untracked().is_some_and(|k| k.contains(dich.as_ref()))
            || document().query_selector_all("[data-anh-chon]").is_ok_and(|l| l.length() == 1)
    };
    let nghe = [
        window_event_listener(ev::paste, move |e| {
            let Some(d) = e.clipboard_data() else { return };
            // Chép chữ từ Word, Excel có kèm ảnh: để ô nhập nhận chữ như thường
            let tep = nen::tep(d.files());
            if !tep.is_empty() && d.get_data("text/plain").unwrap_or_default().is_empty() && cua_toi(&e) {
                e.prevent_default();
                nhan(tep);
            }
        }),
        // Không chặn thì thả trượt ra ngoài là trình duyệt mở ảnh, mất form đang điền
        window_event_listener(ev::dragover, |e| {
            if e.data_transfer().is_some_and(|d| d.types().includes(&"Files".into(), 0)) {
                e.prevent_default();
            }
        }),
        window_event_listener(ev::drop, move |e| {
            let tep = nen::tep(e.data_transfer().and_then(|d| d.files()));
            if !tep.is_empty() {
                e.prevent_default();
                if cua_toi(&e) {
                    nhan(tep);
                }
            }
        }),
    ];
    on_cleanup(move || nghe.into_iter().for_each(|h| h.remove()));
}

#[cfg(all(test, feature = "ssr"))]
mod tests {
    use super::*;

    /// Máy chủ dựng form trên nhiều luồng: dọn ô ảnh ở luồng khác luồng tạo thì không được hỏng (L074).
    #[test]
    fn don_o_anh_o_luong_khac_khong_hong() {
        let chu = Owner::new();
        let anh = chu.with(AnhForm::new);
        assert!(anh.da_chon().is_empty());
        assert!(std::thread::spawn(move || drop(chu)).join().is_ok());
    }
}
