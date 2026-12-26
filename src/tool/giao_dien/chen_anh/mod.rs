//! Tool hỗ trợ › Chèn ảnh vào ô (`/tool/chen-anh`): chọn file, lấy ảnh, ghép ảnh với ô, xem trước rồi ghi.
//! Phần đã chốt: `docs/giao-dien/tool-chep-anh.md`.

mod ghep;
mod lay_anh;
mod lich_su;
mod noi_chen;

use leptos::prelude::*;

use super::super::api::*;
use super::super::ghep_anh::{goi_y, ke_hoach, thang_truoc, tu_chu, tu_exif, Anh, Cach, ChonGhep, Luc, ThuTu};
use super::super::kieu_chen_anh::*;
use super::chuyen_doi::{loi_view, Hoi, BANG, H2, NHAN, O_NHAP, VANG, XAM, XANH};
use super::{KHUNG, NUT_CHINH, NUT_PHU, TD, TH};
use crate::components::anh::nen;
use crate::components::equipment_table::{ErrorNotice, TableSkeleton};
use crate::components::toast::Toasts;
use crate::components::ui::{err_text, Dialog, NutAnHien, PhanTrang, CHON};

const TEP: &str = "/tool/chen-anh/tep";
const ANH: &str = "/tool/chen-anh/anh";
const TAI: &str = "/tool/chen-anh/tai";
const DUOI: &str = ".xlsx,.xlsm";
const BUOC: [&str; 4] = ["Chèn vào đâu", "Lấy ảnh ở đâu", "Ghép ảnh với ô", "Xem trước, ghi"];

/// Một ảnh đã nén và gửi lên.
#[derive(Clone, PartialEq)]
struct AnhChon {
    /// Mã ảnh trên máy chủ
    id: String,
    ten: String,
    /// Giờ chụp ghi trong ảnh
    exif: Option<Luc>,
    xem: String,
    /// Byte
    dai: usize,
    /// Thứ tự lúc chọn
    stt: usize,
    /// Ảnh lấy từ link của chính file đang chèn: ảnh thuộc dòng có link đó
    dong: Option<DongCua>,
}

/// Dòng (đếm từ 0) của một trang trong file đang mở.
#[derive(Clone, PartialEq)]
struct DongCua {
    tep: String,
    trang: String,
    dong: u32,
}

#[derive(Clone, Copy)]
struct Ctx {
    tep: RwSignal<Option<TepMo>>,
    trang: RwSignal<String>,
    bang: RwSignal<Option<BangXem>>,
    /// Dòng tiêu đề, cột nhận ảnh (đếm từ 0)
    tieu_de: RwSignal<usize>,
    cot: RwSignal<Option<usize>>,
    anh: RwSignal<Vec<AnhChon>>,
    /// Số ảnh còn chờ lấy ở lượt sau
    con: RwSignal<usize>,
    /// Ảnh (theo mã) → dòng người dùng tự chọn; `None` = bỏ ảnh
    tay: RwSignal<std::collections::BTreeMap<String, Option<u32>>>,
    chon: RwSignal<ChonGhep>,
    cao: RwSignal<u32>,
    /// 1 = bước 1 và 2, 3 = bước 3 và 4
    buoc: RwSignal<usize>,
    /// += 1 sau khi ghi, trả lại
    moi: RwSignal<u32>,
    toasts: Toasts,
}

/// Chọn sheet của file có nhiều sheet: hiện đủ tên để bấm, không tự lấy sheet đầu.
fn chon_sheet(cac: Vec<String>, nay: impl Fn() -> String + Copy + Send + Sync + 'static, khoa: impl Fn() -> bool + Copy + Send + Sync + 'static, chon: impl Fn(String) + Copy + Send + Sync + 'static) -> impl IntoView {
    let n = cac.len();
    view! {
        <div class="flex flex-col gap-2" role="group" aria-label="Chọn sheet" data-testid="chon-sheet">
            <span class="text-sm font-semibold">{move || if nay().is_empty() { format!("File có {n} sheet. Chọn sheet:") } else { "Sheet".to_string() }}</span>
            <div class="flex flex-wrap gap-2">
                {cac.into_iter().map(|x| {
                    let (a, b, c) = (x.clone(), x.clone(), x.clone());
                    view! {
                        <button type="button" disabled=khoa aria-pressed=move || (nay() == a).to_string()
                            class=move || format!("min-h-10 rounded-lg border px-4 py-2 text-sm font-semibold disabled:opacity-60 {}", if nay() == b { "border-2 border-ui-accent-2 bg-ui-accent-bg text-ui-accent" } else { "border-ui-line-strong bg-ui-surface text-ui-ink" })
                            on:click=move |_| if nay() != c { chon(c.clone()) }>{x}</button>
                    }
                }).collect_view()}
            </div>
        </div>
    }
}

/// File có một sheet thì mở luôn; nhiều sheet thì chờ người dùng chọn.
fn sheet_dau(cac: &[String]) -> String {
    match cac {
        [t] => t.clone(),
        _ => String::new(),
    }
}

/// Chữ cái của cột: 0 → A.
fn chu_cot(mut i: usize) -> String {
    let mut s = String::new();
    loop {
        s.insert(0, (b'A' + (i % 26) as u8) as char);
        if i < 26 {
            return s;
        }
        i = i / 26 - 1;
    }
}

/// Tên các cột: "F · Hình ảnh".
fn ten_cot(b: &BangXem, tieu_de: usize) -> Vec<String> {
    let rong = b.dong.iter().map(Vec::len).max().unwrap_or(0);
    // Thêm một cột trống ở cuối: ảnh có thể nằm ở cột chưa có gì
    (0..=rong)
        .map(|i| match b.dong.get(tieu_de).and_then(|d| d.get(i)).map(|s| s.trim()).filter(|s| !s.is_empty()) {
            Some(t) => format!("{} · {}", chu_cot(i), t.chars().take(40).collect::<String>()),
            None => chu_cot(i),
        })
        .collect()
}

/// Cột đầu tiên có tiêu đề chứa một trong các từ `tu` (chữ thường).
fn doan_cot(b: &BangXem, tieu_de: usize, tu: &[&str]) -> Option<usize> {
    doan_cot_loc(b, tieu_de, tu, &|_| true)
}

fn doan_cot_loc(b: &BangXem, tieu_de: usize, tu: &[&str], duoc: &dyn Fn(usize) -> bool) -> Option<usize> {
    let d = b.dong.get(tieu_de)?;
    tu.iter().find_map(|t| {
        d.iter().enumerate().position(|(i, c)| duoc(i) && {
            let c = c.to_lowercase();
            c.split(|x: char| !x.is_alphanumeric()).collect::<Vec<_>>().join(" ").split(' ').any(|w| w == *t) || (t.contains(' ') && c.contains(t))
        })
    })
}

impl Ctx {
    /// "sheet “DM TS CD”, cột H · HÌNH ẢNH": chỗ ảnh sẽ vào.
    fn noi_den(&self) -> String {
        let cot = self.bang.with(|b| b.as_ref().zip(self.cot.get()).and_then(|(b, c)| ten_cot(b, self.tieu_de.get()).get(c).cloned())).unwrap_or_default();
        format!("sheet “{}”, cột {cot}", self.trang.get())
    }

    /// Đoán cột nhận ảnh, cột ID, tên, ngày theo tiêu đề; người dùng đổi được.
    fn doan(&self) {
        let td = self.tieu_de.get_untracked();
        self.bang.with_untracked(|b| {
            let Some(b) = b else { return };
            // Cột "LINK HINH", "URL HÌNH" chứa link, không phải chỗ đặt ảnh
            let co_link = |i: &usize| b.dong.get(td).and_then(|d| d.get(*i)).is_some_and(|t| { let t = t.to_lowercase(); t.contains("link") || t.contains("url") || t.contains("đường dẫn") });
            self.cot.set(["ảnh", "hình", "hình ảnh", "hinh", "image", "photo", "picture", "anh"].iter().find_map(|t| doan_cot_loc(b, td, &[t], &|i| !co_link(&i))));
            let id = doan_cot(b, td, &["id", "mã", "code"]);
            let ten = doan_cot(b, td, &["tên", "hạng mục", "name"]);
            self.chon.update(|c| {
                c.id = id;
                c.ten = if id.is_none() { ten } else { None };
                (c.ngay, c.gio) = (None, None);
                c.cach = if id.is_some() || ten.is_some() { Cach::CanCu } else { Cach::TuChon };
            });
        });
    }

    /// Đọc lại trang đang chọn của file.
    async fn doc_bang(&self, giu: bool) -> Result<(), String> {
        let Some(id) = self.tep.with_untracked(|t| t.as_ref().map(|t| t.id.clone())) else { return Ok(()) };
        let b = tool_ca_bang(id, self.trang.get_untracked()).await.map_err(|e| err_text(&e))??;
        if !giu {
            self.tieu_de.set(b.tieu_de);
        }
        self.bang.set(Some(b));
        self.tay.update(|t| t.clear());
        if !giu {
            self.doan();
        }
        Ok(())
    }

    /// Dòng đã biết chắc của từng ảnh: người dùng tự chọn, không thì dòng có link của ảnh.
    fn dong_biet(&self) -> Vec<Option<Option<u32>>> {
        let (tep, trang) = (self.tep.with(|t| t.as_ref().map(|t| t.id.clone()).unwrap_or_default()), self.trang.get());
        let theo_link = |a: &AnhChon| a.dong.as_ref().filter(|d| d.tep == tep && d.trang == trang).map(|d| Some(d.dong));
        self.anh.with(|a| self.tay.with(|t| a.iter().map(|x| t.get(&x.id).copied().or_else(|| theo_link(x))).collect()))
    }

    /// Các ảnh kèm giờ chụp: ghi trong ảnh, không có thì đọc từ tên ảnh.
    fn anh_ghep(&self) -> Vec<Anh> {
        self.anh.with(|ds| {
            let thang = thang_truoc(ds.iter().map(|a| a.ten.as_str()));
            ds.iter().map(|a| Anh { ten: a.ten.clone(), luc: a.exif.or_else(|| tu_chu(&a.ten, thang)) }).collect()
        })
    }
}

#[component]
pub fn ChenAnhPage() -> impl IntoView {
    let ctx = Ctx {
        tep: RwSignal::new(None),
        trang: RwSignal::new(String::new()),
        bang: RwSignal::new(None),
        tieu_de: RwSignal::new(0),
        cot: RwSignal::new(None),
        anh: RwSignal::new(vec![]),
        con: RwSignal::new(0),
        tay: RwSignal::new(Default::default()),
        chon: RwSignal::new(ChonGhep { cach: Cach::CanCu, id: None, ten: None, ngay: None, gio: None, lech_phut: 60, thu_tu: ThuTu::Ten, thay: false }),
        cao: RwSignal::new(0),
        buoc: RwSignal::new(1),
        moi: RwSignal::new(0),
        toasts: expect_context::<Toasts>(),
    };
    let xong_1 = Memo::new(move |_| ctx.bang.with(Option::is_some) && ctx.cot.get().is_some());
    let co_anh = Memo::new(move |_| ctx.anh.with(|a| !a.is_empty()));
    let xong = move |b: usize| match b {
        1 => xong_1.get(),
        2 => co_anh.get(),
        _ => false,
    };
    let dang = move |b: usize| if ctx.buoc.get() == 1 { b == if xong_1.get() { 2 } else { 1 } } else { b == 3 };
    view! {
        <div class="flex flex-col gap-3 px-1 pt-2 text-ui-ink md:px-0 md:pt-3.5" data-testid="tool-chen-anh">
            <h1 class="m-0 text-2xl font-bold md:text-[1.75rem]">"Chèn ảnh vào ô"</h1>
            <p class="m-0 rounded-xl border border-ui-line bg-ui-surface p-6 text-center text-sm text-ui-muted md:hidden">"Tool hỗ trợ chỉ dùng trên máy tính."</p>
            <div class="flex flex-col gap-3 max-md:hidden">
                <ol class="m-0 flex list-none flex-wrap items-center gap-x-6 gap-y-2 p-0" aria-label="Các bước">
                    {(1..=4).map(|b| view! {
                        <li class="flex items-center gap-2 text-sm font-semibold" aria-current=move || dang(b).then_some("step")>
                            <span class=move || format!("inline-flex size-7 items-center justify-center rounded-full text-xs {}", if xong(b) { "bg-ui-ok text-ui-surface" } else if dang(b) { "bg-ui-accent-2 text-ui-surface" } else { "bg-ui-chip text-ui-ink-2" })>
                                {move || if xong(b) { "✓".to_string() } else { b.to_string() }}
                            </span>
                            {BUOC[b - 1]}
                        </li>
                    }).collect_view()}
                </ol>
                <div class=move || if ctx.buoc.get() == 1 { "flex flex-col gap-3" } else { "hidden" }>
                    <noi_chen::NoiChen ctx=ctx />
                    <lay_anh::LayAnh ctx=ctx />
                    <div class="flex items-center justify-end gap-3">
                        <span class="text-[0.8125rem] text-ui-muted">{move || if ctx.bang.with(Option::is_none) { "Chưa mở file" } else if ctx.cot.get().is_none() { "Chưa chọn cột nhận ảnh" } else if !co_anh.get() { "Chưa có ảnh" } else { "" }}</span>
                        <button type="button" class=NUT_CHINH data-testid="nut-tiep" disabled=move || !xong_1.get() || !co_anh.get() on:click=move |_| ctx.buoc.set(3)>"Tiếp ›"</button>
                    </div>
                </div>
                <Show when=move || ctx.buoc.get() == 3><ghep::Ghep ctx=ctx /></Show>
                <lich_su::LichSu ctx=ctx />
            </div>
        </div>
    }
}

/// Thẻ chọn lớn: tên và một dòng mô tả.
fn the_chon(ten: &'static str, mo_ta: &'static str, dang: impl Fn() -> bool + Copy + Send + Sync + 'static, bam: impl Fn() + 'static) -> impl IntoView {
    view! {
        <button type="button" aria-pressed=move || dang().to_string() on:click=move |_| bam()
            class=move || format!("flex flex-col gap-1 rounded-xl px-4 py-3 text-left {}", if dang() { "border-2 border-ui-accent-2 bg-ui-chip-soft" } else { "border border-ui-line-strong bg-ui-surface hover:bg-ui-chip-soft" })>
            <b class="text-sm font-semibold">{ten}</b>
            <span class="text-[0.8125rem] text-ui-muted">{mo_ta}</span>
        </button>
    }
}

/// Ô chọn cột. `trong`: chữ của lựa chọn "không chọn".
fn chon_cot(ctx: Ctx, nhan: &'static str, trong: &'static str, dang: impl Fn() -> Option<usize> + Copy + Send + Sync + 'static, doi: impl Fn(Option<usize>) + Copy + Send + Sync + 'static) -> impl IntoView {
    view! {
        <select class=CHON aria-label=nhan on:change=move |ev| doi(event_target_value(&ev).parse().ok())>
            {move || {
                let d = dang();
                let ten = ctx.bang.with(|b| b.as_ref().map(|b| ten_cot(b, ctx.tieu_de.get())).unwrap_or_default());
                view! {
                    <option value="" selected=d.is_none()>{trong}</option>
                    {ten.into_iter().enumerate().map(|(i, t)| view! { <option value=i.to_string() selected=d == Some(i)>{t}</option> }).collect_view()}
                }
            }}
        </select>
    }
}
