//! Bước 3 và 4: ghép ảnh với ô, xem trước, ghi.

use super::*;

/// Kết quả từng ảnh: các (sheet thứ mấy, dòng), hoặc lý do chưa chèn.
type KeHoach = Vec<Result<Vec<(usize, u32)>, String>>;

/// Ghi xong một file: (lời nhắn, link mở file, link tải file)
#[derive(Clone, PartialEq)]
struct Xong(String, String, String);

/// Các ảnh sẽ ghi trong lượt này: từng file, từng sheet của file.
#[derive(Clone, PartialEq)]
struct SeGhi {
    tep: TepMo,
    noi: Vec<(usize, Vec<(String, u32)>)>,
}

impl SeGhi {
    fn so(&self) -> usize {
        self.noi.iter().map(|n| n.1.len()).sum()
    }
}

const LECH: [(i64, &str); 4] = [(15, "15 phút"), (60, "1 giờ"), (180, "3 giờ"), (1440, "Trong ngày")];
const CAO: [(u32, &str); 4] = [(0, "Giữ nguyên"), (60, "Cao ít nhất 80 px"), (90, "Cao ít nhất 120 px"), (150, "Cao ít nhất 200 px")];

#[component]
pub(super) fn Ghep(ctx: Chung) -> impl IntoView {
    let anh = Memo::new(move |_| ctx.anh_ghep());
    let kh = Memo::new(move |_| -> KeHoach {
        let ds = anh.get();
        let ma = ctx.dong_biet();
        let cac = ctx.cac.get();
        let bang: Vec<_> = cac.iter().map(|c| (c.bang.read(), c.chon.read(), c.ten())).collect();
        let noi: Vec<Noi> = cac.iter().zip(&bang).filter_map(|(c, (b, k, ten))| Some(Noi { ten: ten.clone(), bang: b.as_ref()?, tieu_de: c.tieu_de.get(), cot: c.cot.get()?, chon: k })).collect();
        // Đang đọc lại một sheet thì chờ: số thứ tự sheet phải đúng với danh sách
        if noi.len() != cac.len() || noi.is_empty() || ma.len() != ds.len() { vec![] } else { ke_hoach_nhieu(&noi, &ds, &ma, ctx.vao_het.get()) }
    });
    let khop = Memo::new(move |_| kh.with(|k| k.iter().filter(|x| x.is_ok()).count()));
    let con = Memo::new(move |_| kh.with(|k| k.len()) - khop.get());
    let nhieu = Memo::new(move |_| ctx.cac.with(|v| v.len() > 1));
    // Mỗi file một lần ghi, cộng dồn chưa quá dung lượng và số ảnh của một lượt
    let se_ghi = Memo::new(move |_| {
        let cac = ctx.cac.get();
        ctx.tep.get().into_iter().filter_map(|tep| {
            let (mut tong, mut so, mut day) = (0, 0, false);
            let mut noi: Vec<(usize, Vec<(String, u32)>)> = cac.iter().enumerate().filter(|(_, c)| c.tep.with(|t| t.id == tep.id)).map(|(j, _)| (j, vec![])).collect();
            ctx.anh.with(|a| kh.with(|k| for (a, k) in a.iter().zip(k) {
                let Ok(k) = k else { continue };
                for (j, d) in k {
                    let Some(n) = noi.iter_mut().find(|n| n.0 == *j) else { continue };
                    tong += a.dai;
                    so += 1;
                    day |= tong > MB_ANH * 1024 * 1024 || so > ANH_TOI_DA;
                    if !day { n.1.push((a.id.clone(), *d)); }
                }
            }));
            noi.retain(|n| !n.1.is_empty());
            (!noi.is_empty()).then_some(SeGhi { tep, noi })
        }).collect::<Vec<_>>()
    });
    let so = Memo::new(move |_| se_ghi.with(|v| v.iter().map(SeGhi::so).sum::<usize>()));
    let can = Memo::new(move |_| kh.with(|k| k.iter().flatten().map(Vec::len).sum::<usize>()));
    let xong = RwSignal::new(Vec::<Xong>::new());
    let hoi = RwSignal::new(false);
    let dang = RwSignal::new(String::new());
    let (mo_o, loi) = (RwSignal::new(None::<usize>), RwSignal::new(Vec::<String>::new()));
    let ghi = Action::new(move |_: &()| {
        let (viec, cac) = (se_ghi.get_untracked(), ctx.cac.get_untracked());
        let (thay, cao) = (untrack(|| ctx.chung(|c| c.thay)).unwrap_or_default(), ctx.cao.get_untracked());
        // Ảnh vào nhiều chỗ: còn chỗ chưa ghi thì chưa bỏ
        let mut cho: std::collections::BTreeMap<String, std::collections::BTreeSet<(String, String)>> = Default::default();
        ctx.anh.with_untracked(|a| kh.with_untracked(|k| for (a, k) in a.iter().zip(k) {
            for (j, _) in k.iter().flatten() {
                let Some(c) = cac.get(*j) else { continue };
                cho.entry(a.id.clone()).or_default().insert((c.tep.with_untracked(|t| t.id.clone()), c.trang.get_value()));
            }
        }));
        loi.set(vec![]);
        xong.set(vec![]);
        async move {
            let tong = viec.len();
            for (i, v) in viec.into_iter().enumerate() {
                if tong > 1 { dang.set(format!("Đang ghi file {}/{tong}: {}", i + 1, v.tep.ten)); }
                let mut sau = cho.clone();
                let trang: Vec<TrangChen> = v.noi.iter().map(|(j, ds)| {
                    let c = cac[*j];
                    let t = c.trang.get_value();
                    for (a, _) in ds {
                        if let Some(x) = sau.get_mut(a) { x.remove(&(v.tep.id.clone(), t.clone())); }
                    }
                    TrangChen { trang: t, anh: ds.iter().map(|(a, d)| AnhVaoO { anh: a.clone(), dong: *d, cot: c.cot.get_untracked().unwrap_or_default() as u32 }).collect() }
                }).collect();
                let giu: Vec<String> = trang.iter().flat_map(|t| &t.anh).filter(|a| sau.get(&a.anh).is_some_and(|x| !x.is_empty())).map(|a| a.anh.clone()).collect();
                let y = YeuCau { tep: v.tep.id.clone(), trang, thay, cao, giu };
                match tool_ca_ghi(y).await {
                    Ok(k) if k.ok => {
                        let link = v.tep.link.clone();
                        let tai = if link.is_empty() { format!("{TAI}?lan={}", k.ma) } else { String::new() };
                        xong.update(|x| x.push(Xong(k.message, link, tai)));
                        cho = sau;
                        for (j, _) in &v.noi {
                            if let Err(e) = cac[*j].doc_bang(true).await {
                                loi.update(|l| l.push(format!("{}: {e}", v.tep.ten)));
                            }
                        }
                    }
                    Ok(k) => loi.update(|l| l.push(if tong > 1 { format!("{}: {}", v.tep.ten, k.message) } else { k.message })),
                    Err(e) => loi.update(|l| l.push(if tong > 1 { format!("{}: {}", v.tep.ten, err_text(&e)) } else { err_text(&e) })),
                }
            }
            ctx.anh.update(|v| v.retain(|a| cho.get(&a.id).is_none_or(|x| !x.is_empty())));
            dang.set(String::new());
            ctx.moi.update(|m| *m += 1);
        }
    });
    let ban = ghi.pending();
    // Xếp lần lượt: app không có gì để biết ảnh đúng thiết bị, người dùng phải tự xem
    let da_xem = RwSignal::new(false);
    Effect::new(move |_| { ctx.cac.with(|v| for c in v { c.chon.track(); }); ctx.anh.track(); da_xem.set(false); });
    let cach = Memo::new(move |_| ctx.chung(|k| k.cach).unwrap_or(Cach::TuChon));
    let can_xem = Memo::new(move |_| cach.get() == Cach::LanLuot && so.get() > 0);
    let the = move |c: Cach, ten: &'static str, mo_ta: &'static str| the_chon(ten, mo_ta, move || cach.get() == c, move || { ctx.moi_noi(|k| k.cach = c); ctx.tay.update(|t| t.clear()); });
    // Căn cứ: bấm bật, tắt; bật thì chọn cột
    let can_cu = move |ctx: Ctx, ten: &'static str, lay: fn(&ChonGhep) -> Option<usize>, dat: fn(&mut ChonGhep, Option<usize>), tu: &'static [&'static str]| {
        let chon = ctx.chon;
        view! {
            <div class="flex items-center gap-2">
                <label class="flex min-w-44 cursor-pointer items-center gap-2 text-sm font-semibold">
                    <input type="checkbox" class="size-4" prop:checked=move || chon.with(lay).is_some()
                        on:change=move |ev| { let c = event_target_checked(&ev).then(|| ctx.bang.with_untracked(|b| b.as_ref().and_then(|b| doan_cot(b, ctx.tieu_de.get_untracked(), tu))).unwrap_or(0)); chon.update(|k| dat(k, c)); } />
                    {ten}
                </label>
                <Show when=move || chon.with(lay).is_some()>
                    <span class="text-[0.8125rem] text-ui-muted">"cột"</span>
                    {chon_cot(ctx, ten, "Không dùng", move || chon.with(lay), move |c| chon.update(|k| dat(k, c)))}
                </Show>
            </div>
        }
    };
    let mot_noi = move |c: Ctx| {
        let chon = c.chon;
        // Nhiều sheet thì mỗi sheet một dòng tóm tắt, bấm Hiện mới đổi được
        let mo = RwSignal::new(false);
        let tom = move || {
            let (k, ten) = (chon.get(), c.bang.with(|b| b.as_ref().map(|b| ten_cot(b, c.tieu_de.get())).unwrap_or_default()));
            let v: Vec<String> = [("ID", k.id), ("Tên", k.ten), ("Ngày", k.ngay)].into_iter().filter_map(|(n, i)| Some(format!("{n}: cột {}", ten.get(i?)?))).collect();
            if v.is_empty() { "Chưa chọn căn cứ".to_string() } else { v.join(", ") }
        };
        view! {
            <div class="flex flex-col gap-2 rounded-lg border border-ui-line-soft px-3 py-2.5" data-testid="can-cu">
                <Show when=move || nhieu.get()>
                    <div class="flex flex-wrap items-center gap-3 text-sm"><b>{move || c.ten()}</b><span class="flex-1 text-[0.8125rem] text-ui-muted">{tom}</span><NutAnHien mo=mo /></div>
                </Show>
                <Show when=move || mo.get() || !nhieu.get()>
                    {can_cu(c, "ID trong tên ảnh", |k| k.id, |k, c| k.id = c, &["id", "mã", "code"])}
                    {can_cu(c, "Tên trong tên ảnh", |k| k.ten, |k, c| k.ten = c, &["tên", "hạng mục", "nội dung", "name"])}
                    {can_cu(c, "Thời gian chụp", |k| k.ngay, |k, c| k.ngay = c, &["ngày", "thời gian", "date", "time"])}
                    <Show when=move || chon.with(|k| k.ngay.is_some())>
                        <div class="flex flex-wrap items-center gap-2 pl-6 text-[0.8125rem]">
                            "Giờ nằm ở cột riêng"
                            {chon_cot(c, "Cột giờ", "Không có", move || chon.with(|k| k.gio), move |c| chon.update(|k| k.gio = c))}
                            "Lệch tối đa"
                            <select class=CHON aria-label="Lệch tối đa" on:change=move |ev| chon.update(|k| k.lech_phut = event_target_value(&ev).parse().unwrap_or(60))>
                                {LECH.map(|(v, t)| view! { <option value=v.to_string() selected=chon.with_untracked(|k| k.lech_phut == v)>{t}</option> }).collect_view()}
                            </select>
                        </div>
                    </Show>
                </Show>
            </div>
        }
    };
    // "File › sheet, cột H · HÌNH ẢNH: 12 ảnh"
    let vao_dau = move || {
        let cac = ctx.cac.get();
        se_ghi.get().into_iter().flat_map(|v| v.noi.into_iter().map(move |(j, ds)| (j, ds.len()))).filter_map(|(j, n)| cac.get(j).map(|c| format!("{}, cột {}: {n} ảnh", c.ten_du(), c.ten_cot_nhan()))).collect::<Vec<_>>()
    };
    view! {
        {move || xong.get().into_iter().map(|Xong(m, link, tai)| view! {
            <div class="flex flex-wrap items-center justify-between gap-3 rounded-xl border border-ui-line bg-ui-beo-bg px-4 py-3 text-sm text-ui-beo-ink" role="status" data-testid="da-chen">
                <b>{m}</b>
                {if link.is_empty() {
                    view! { <a href=tai download="" class=format!("{NUT_CHINH} inline-flex items-center no-underline") data-testid="nut-tai-file">"Tải file mới về"</a> }.into_any()
                } else {
                    view! { <a href=link target="_blank" rel="noopener" class=format!("{NUT_CHINH} inline-flex items-center no-underline") data-testid="nut-mo-lai">"Mở file"</a> }.into_any()
                }}
            </div>
        }).collect_view()}
        <section class=KHUNG data-testid="ghep">
            <h2 class=H2>"3. Ghép ảnh với ô"</h2>
            <div class="grid grid-cols-3 gap-3">
                {the(Cach::CanCu, "Theo ID, tên, thời gian chụp", "Ví dụ ảnh TB-001.jpg vào dòng có mã TB-001")}
                {the(Cach::LanLuot, "Lần lượt từ trên xuống", "App không biết ảnh nào của thiết bị nào, chỉ xếp theo thứ tự")}
                {the(Cach::TuChon, "Tự chọn từng ô", "Bấm Chọn ô ở từng ảnh")}
            </div>
            {move || match cach.get() {
                Cach::CanCu => view! {
                    <span class="text-[0.8125rem] text-ui-muted">"Chọn một hay nhiều căn cứ. Chọn nhiều thì ảnh phải đúng tất cả."</span>
                    <For each=move || ctx.cac.get() key=|c| (c.tep.with_untracked(|t| t.id.clone()), c.trang.get_value()) children=mot_noi />
                }.into_any(),
                Cach::LanLuot => view! {
                    <label class="flex items-center gap-2 text-sm font-semibold">"Thứ tự ảnh"
                        <select class=CHON aria-label="Thứ tự ảnh" on:change=move |ev| { let v = match event_target_value(&ev).as_str() { "gio" => ThuTu::Gio, "chon" => ThuTu::Chon, _ => ThuTu::Ten }; ctx.moi_noi(|k| k.thu_tu = v); }>
                            <option value="ten" selected=untrack(|| ctx.chung(|k| k.thu_tu)) == Some(ThuTu::Ten)>"Theo tên ảnh"</option>
                            <option value="gio" selected=untrack(|| ctx.chung(|k| k.thu_tu)) == Some(ThuTu::Gio)>"Chụp trước đứng trước"</option>
                            <option value="chon" selected=untrack(|| ctx.chung(|k| k.thu_tu)) == Some(ThuTu::Chon)>"Thứ tự lúc chọn"</option>
                        </select>
                    </label>
                }.into_any(),
                Cach::TuChon => ().into_any(),
            }}
            <div class="flex flex-wrap items-center gap-x-4 gap-y-2 text-sm font-semibold">
                <span>"Ảnh trong ô: "<span class="font-normal">"vừa ô, giữ tỷ lệ, nằm giữa"</span></span>
                <label class="flex items-center gap-2">"Chiều cao dòng"
                    <select class=CHON aria-label="Chiều cao dòng" on:change=move |ev| ctx.cao.set(event_target_value(&ev).parse().unwrap_or(0))>
                        {CAO.map(|(v, t)| view! { <option value=v.to_string() selected=ctx.cao.get_untracked() == v>{t}</option> }).collect_view()}
                    </select>
                </label>
                <label class="flex items-center gap-2">"Ô đã có ảnh"
                    <select class=CHON aria-label="Ô đã có ảnh" on:change=move |ev| { let v = event_target_value(&ev) == "thay"; ctx.moi_noi(|k| k.thay = v); }>
                        <option value="" selected=untrack(|| ctx.chung(|k| !k.thay)).unwrap_or(true)>"Bỏ qua"</option>
                        <option value="thay" selected=untrack(|| ctx.chung(|k| k.thay)).unwrap_or_default()>"Thay ảnh mới"</option>
                    </select>
                </label>
                <Show when=move || nhieu.get() && cach.get() == Cach::CanCu>
                    <label class="flex items-center gap-2">"Ảnh hợp ở nhiều sheet"
                        <select class=CHON aria-label="Ảnh hợp ở nhiều sheet" on:change=move |ev| ctx.vao_het.set(event_target_value(&ev) == "het")>
                            <option value="" selected=!ctx.vao_het.get_untracked()>"Để tôi chọn"</option>
                            <option value="het" selected=ctx.vao_het.get_untracked()>"Chèn vào tất cả"</option>
                        </select>
                    </label>
                </Show>
            </div>
        </section>
        <section class=KHUNG data-testid="xem-truoc">
            <div class="flex flex-wrap items-center gap-2">
                <h2 class=H2>"4. Xem trước"</h2>
                <Show when=move || !nhieu.get()><span class="text-sm font-semibold" data-testid="noi-den">{move || ctx.cac.with(|v| v.first().map(|c| format!("Ảnh vào sheet “{}”, cột {}", c.trang.get_value(), c.ten_cot_nhan())))}</span></Show>
                <span class=format!("{NHAN} {XANH}") data-testid="se-chen">{move || format!("{} ảnh sẽ chèn", khop.get())}</span>
                <Show when=move || so.get().lt(&can.get())><span class="text-[0.8125rem] text-ui-muted">{move || format!("Lượt này ghi {} ô, phần còn lại ghi ở lượt sau.", so.get())}</span></Show>
                <Show when=move || con.get().gt(&0)><span class=format!("{NHAN} {VANG}") data-testid="chua-khop">{move || format!("{} ảnh chưa khớp", con.get())}</span></Show>
            </div>
            <Show when=move || nhieu.get() && so.get().gt(&0)>
                <ul class="m-0 list-none p-0 text-sm" data-testid="vao-dau">{move || vao_dau().into_iter().map(|t| view! { <li class="py-0.5">{t}</li> }).collect_view()}</ul>
            </Show>
            <BangGhep ctx=ctx anh=anh kh=kh mo_o=mo_o />
        </section>
        {move || loi.with(|l| !l.is_empty()).then(|| view! { <ul class="m-0 list-none rounded-lg bg-ui-late-bg px-3 py-2 text-[0.8125rem] text-ui-late-ink [overflow-wrap:anywhere]" role="alert">{loi.get().into_iter().map(|l| view! { <li>{l}</li> }).collect_view()}</ul> })}
        {move || Some(dang.get()).filter(|d| !d.is_empty()).map(|d| view! { <p class="m-0 text-[0.8125rem] text-ui-muted" role="status">{d}</p> })}
        <Show when=move || can_xem.get()>
            <label class="flex cursor-pointer items-center gap-2 rounded-xl border border-ui-line bg-ui-late-bg px-4 py-3 text-sm font-semibold text-ui-late-ink" data-testid="phai-xem">
                <input type="checkbox" class="size-4" prop:checked=move || da_xem.get() on:change=move |ev| da_xem.set(event_target_checked(&ev)) />
                "Ảnh đang xếp theo thứ tự, có thể sai thiết bị. Tôi đã xem từng dòng ở bảng trên, ảnh đúng với tên."
            </label>
        </Show>
        <div class="rounded-xl border border-ui-line bg-ui-warn-bg px-4 py-3 text-sm text-ui-warn-ink">
            <b>"Trước khi ghi, app giữ một bản file gốc trong 30 ngày."</b>" Chèn sai thì bấm “Trả lại như cũ” ở Lịch sử."
        </div>
        <div class="flex items-center justify-between">
            <button type="button" class=format!("{NUT_PHU} h-9!") disabled=move || ban.get() on:click=move |_| ctx.buoc.set(1)>"‹ Quay lại"</button>
            <button type="button" class=NUT_CHINH data-testid="nut-chen" disabled=move || ban.get() || so.get() == 0 || (can_xem.get() && !da_xem.get())
                on:click=move |_| if se_ghi.with_untracked(|v| v.iter().any(|v| !v.tep.link.is_empty())) { hoi.set(true) } else { ghi.dispatch(()); }>
                {move || if ban.get() { "Đang chèn…".to_string() } else { match se_ghi.with(Vec::len) { 0 | 1 => format!("Chèn {} ảnh vào file", so.get()), n => format!("Chèn {} ảnh vào {n} file", so.get()) } }}
            </button>
        </div>
        {move || hoi.get().then(|| {
            let sheet = se_ghi.with_untracked(|v| v.iter().any(|v| v.tep.sheet));
            view! {
                <Hoi tieu_de="Ghi vào file trên Google Drive?" nut="Chèn ảnh" on_close=Callback::new(move |_| hoi.set(false)) on_ok=Callback::new(move |_| { hoi.set(false); ghi.dispatch(()); })>
                    <ul class="m-0 max-h-60 list-none overflow-y-auto p-0 text-sm font-semibold">{untrack(vao_dau).into_iter().map(|t| view! { <li class="py-0.5">{t}</li> }).collect_view()}</ul>
                    <p class="m-0 text-sm">"Link giữ nguyên."</p>
                    <p class="m-0 text-sm">"Ai đang sửa file thì nhờ họ dừng lại cho tới khi chèn xong."</p>
                    {sheet.then(|| view! { <p class="m-0 text-sm font-semibold text-ui-warn-ink">"Với Google Sheet, toàn bộ nội dung được thay bằng bản đã chèn ảnh. Apps Script, bộ lọc, ô đã khóa có thể mất."</p> })}
                </Hoi>
            }
        })}
        {move || mo_o.get().map(|i| view! { <ChonO ctx=ctx i=i kh=kh dong=Callback::new(move |_| mo_o.set(None)) /> })}
    }
}

/// Vài ô đầu có chữ của một dòng, trừ cột nhận ảnh.
fn tom_tat(b: &BangXem, d: u32, cot: Option<usize>) -> String {
    b.dong.get(d as usize).map(|r| r.iter().enumerate().filter(|(i, s)| Some(*i) != cot && !s.trim().is_empty()).take(4).map(|x| x.1.trim().chars().take(60).collect::<String>()).collect::<Vec<_>>().join(" · ")).unwrap_or_default()
}

#[component]
fn BangGhep(ctx: Chung, anh: Memo<Vec<Anh>>, kh: Memo<KeHoach>, mo_o: RwSignal<Option<usize>>) -> impl IntoView {
    const MOI_TRANG: usize = 100;
    let (trang, chi_con) = (RwSignal::new(1usize), RwSignal::new(false));
    let loc = Memo::new(move |_| kh.with(|k| (0..k.len()).filter(|i| !chi_con.get() || k[*i].is_err()).collect::<Vec<_>>()));
    let tong = move || loc.with(Vec::len).div_ceil(MOI_TRANG).max(1);
    let cac = move || {
        let t = trang.get().min(tong());
        ctx.anh.with(|a| loc.with(|l| l.iter().skip((t - 1) * MOI_TRANG).take(MOI_TRANG).filter_map(|i| Some((*i, a.get(*i)?.clone()))).collect::<Vec<(usize, AnhChon)>>()))
    };
    view! {
        <Show when=move || ctx.anh.with(|a| !a.is_empty()) fallback=move || view! { <p class="m-0 py-4 text-center text-sm text-ui-muted">{move || match ctx.con.get() { 0 => "Không còn ảnh nào chờ chèn. Bấm Quay lại để lấy thêm ảnh.".to_string(), n => format!("Còn {n} ảnh chưa lấy. Bấm Quay lại, rồi bấm Lấy tiếp.") }}</p> }>
            <label class="flex cursor-pointer items-center gap-2 text-[0.8125rem] font-semibold">
                <input type="checkbox" class="size-4" prop:checked=move || chi_con.get() on:change=move |ev| { chi_con.set(event_target_checked(&ev)); trang.set(1); } />
                "Chỉ xem ảnh chưa khớp"
            </label>
            <div class="bang-cuon max-h-[70vh] overflow-auto"><table class=BANG data-testid="bang-ghep">
                <thead><tr>{["Ô", "Nội dung dòng", "Ảnh", "Tên ảnh", "Giờ chụp", "Kết quả", ""].map(|c| view! { <th class=format!("{TH} sticky top-0 bg-ui-surface")>{c}</th> }).collect_view()}</tr></thead>
                <tbody>
                    <For each=cac key=|(i, a)| (*i, a.id.clone()) children=move |(i, a)| {
                        let k = Memo::new(move |_| kh.with(|v| v.get(i).cloned()));
                        // Từng ô ảnh sẽ vào: (tên sheet, ô, nội dung dòng)
                        let cac_o = Memo::new(move |_| {
                            let v = ctx.cac.get();
                            k.get().and_then(Result::ok).unwrap_or_default().into_iter().filter_map(|(j, d)| {
                                let c = v.get(j)?;
                                let cot = c.cot.get();
                                Some((if v.len() > 1 { c.ten() } else { String::new() }, format!("{}{}", chu_cot(cot?), d + 1), c.bang.with(|b| b.as_ref().map(|b| tom_tat(b, d, cot)).unwrap_or_default())))
                            }).collect::<Vec<_>>()
                        });
                        view! { <tr>
                            <td class=format!("{TD} font-semibold")>{move || { let v = cac_o.get(); if v.is_empty() { "–".into_any() } else { v.into_iter().map(|(t, o, _)| view! { <div>{(!t.is_empty()).then(|| view! { <span class="text-xs font-normal text-ui-muted">{t}" "</span> })}{o}</div> }).collect_view().into_any() } }}</td>
                            <td class=TD>{move || cac_o.get().into_iter().map(|(_, _, t)| view! { <div>{t}</div> }).collect_view()}</td>
                            <td class=TD><img src=a.xem.clone() alt="" class="h-16 w-24 rounded-lg border border-ui-line bg-ui-chip-soft object-contain" /></td>
                            <td class=format!("{TD} max-w-56 break-words")>{a.ten.clone()}</td>
                            <td class=format!("{TD} whitespace-nowrap")>{move || anh.with(|v| v.get(i).and_then(|a| a.luc).map(|l| l.chu()).unwrap_or_else(|| "–".into()))}</td>
                            <td class=TD>{move || match k.get() {
                                Some(Ok(_)) => view! { <span class=format!("{NHAN} {XANH}")>"Sẽ chèn"</span> }.into_any(),
                                Some(Err(e)) => view! { <span class="rounded-md bg-ui-count-2-bg px-2 py-1 text-xs font-semibold text-ui-count-2-ink">{e}</span> }.into_any(),
                                None => ().into_any(),
                            }}</td>
                            <td class=format!("{TD} text-right")><button type="button" class=NUT_PHU on:click=move |_| mo_o.set(Some(i))>{move || if matches!(k.get(), Some(Ok(_))) { "Đổi ô" } else { "Chọn ô" }}</button></td>
                        </tr> }
                    } />
                </tbody>
            </table></div>
            {move || view! { <PhanTrang trang=trang.get().min(tong()) as i64 tong=tong() as i64 on_toi=Callback::new(move |t: i64| trang.set(t.max(1) as usize)) /> }}
        </Show>
    }
}

#[component]
fn ChonO(ctx: Chung, i: usize, kh: Memo<KeHoach>, dong: Callback<()>) -> impl IntoView {
    const VE: usize = 100;
    let Some(a) = ctx.anh.with_untracked(|v| v.get(i).cloned()).filter(|_| ctx.cac.with_untracked(|v| !v.is_empty())) else { return ().into_any() };
    let id = StoredValue::new(a.id);
    let tim = RwSignal::new(String::new());
    let cac = ctx.cac.get_untracked();
    // Dòng gợi ý của từng sheet, đứng đầu bảng
    let goi_het = StoredValue::new(cac.iter().map(|c| c.bang.with_untracked(|b| b.as_ref().map(|b| c.chon.with_untracked(|k| goi_y(b, c.tieu_de.get_untracked(), &a.ten, k))).unwrap_or_default())).collect::<Vec<Vec<u32>>>());
    // Mở ở sheet ảnh đang vào, không thì sheet có dòng gợi ý
    let dau = kh.with_untracked(|k| k.get(i).and_then(|k| k.as_ref().ok()).and_then(|v| v.first()).map(|x| x.0)).or_else(|| goi_het.with_value(|g| g.iter().position(|v| !v.is_empty()))).unwrap_or(0);
    let o_sheet = RwSignal::new(dau);
    let cac = StoredValue::new(cac);
    let nay = move || cac.with_value(|v| v[o_sheet.get().min(v.len() - 1)]);
    let bo = move || { ctx.tay.update(|t| { t.insert(id.get_value(), None); }); dong.run(()); };
    let dat = move |d: u32| {
        let c = untrack(nay);
        ctx.tay.update(|t| { t.insert(id.get_value(), Some(DongCua { tep: c.tep.with_untracked(|t| t.id.clone()), trang: c.trang.get_value(), dong: d })); });
        dong.run(());
    };
    // Ô nào đang có ảnh sắp chèn
    let da: std::collections::HashSet<(usize, u32)> = kh.with_untracked(|k| k.iter().flatten().flatten().copied().collect());
    let da = StoredValue::new(da);
    let la_goi = move |d: u32| goi_het.with_value(|g| g.get(o_sheet.get()).is_some_and(|v| v.contains(&d)));
    let ds = move || {
        let t = tim.get().to_lowercase();
        let (ctx, j) = (nay(), o_sheet.get());
        let cot = ctx.cot.get();
        ctx.bang.with(|b| b.as_ref().map(|b| {
            let mut v: Vec<(u32, String, &'static str)> = Vec::new();
            let goi = goi_het.with_value(|g| g.get(j).cloned().unwrap_or_default());
            for d in goi.iter().map(|d| *d as usize).chain((ctx.tieu_de.get() + 1..b.dong.len()).filter(|d| !goi.contains(&(*d as u32)))) {
                if d >= b.dong.len() { continue; }
                if v.len() > VE { break; }
                let khop = if t.is_empty() { b.dong[d].iter().any(|c| !c.trim().is_empty()) } else { (d + 1).to_string() == t || b.dong[d].iter().any(|c| c.to_lowercase().contains(&t)) };
                if khop {
                    let co = b.anh.iter().any(|a| a.dong as usize == d && Some(a.cot as usize) == cot);
                    v.push((d as u32, tom_tat(b, d as u32, cot), if co { "Đã có ảnh" } else if da.with_value(|x| x.contains(&(j, d as u32))) { "Sắp chèn" } else { "" }));
                }
            }
            v
        }).unwrap_or_default())
    };
    view! {
        <Dialog title="Chọn ô cho ảnh" on_close=dong size=crate::components::ui::DialogSize::Wide>
            <div class="flex flex-col gap-3 px-5 pb-5 pt-4 text-ui-ink" data-testid="chon-o">
                <div class="flex items-center gap-3">
                    <img src=a.xem alt="" class="h-24 w-36 rounded-lg border border-ui-line bg-ui-chip-soft object-contain" />
                    <span class="break-words text-sm font-semibold">{a.ten}</span>
                </div>
                {(cac.with_value(Vec::len) > 1).then(|| view! {
                    <label class="flex items-center gap-2 text-sm font-semibold">"Sheet"
                        <select class=CHON aria-label="Sheet" on:change=move |ev| o_sheet.set(event_target_value(&ev).parse().unwrap_or(0))>
                            {cac.with_value(|v| v.iter().enumerate().map(|(j, c)| view! { <option value=j.to_string() selected=j == dau>{untrack(|| c.ten())}</option> }).collect_view())}
                        </select>
                    </label>
                })}
                <div class="flex items-center gap-2">
                    <input type="search" class=format!("{O_NHAP} flex-1") aria-label="Tìm dòng" placeholder="Tìm theo số dòng hoặc nội dung" prop:value=move || tim.get() on:input=move |ev| tim.set(event_target_value(&ev)) />
                    <button type="button" class=format!("{NUT_PHU} h-9!") on:click=move |_| bo()>"Bỏ ảnh này"</button>
                </div>
                <div class="bang-cuon max-h-[50vh] overflow-auto"><table class=BANG><tbody>
                    {move || { let v = ds(); let nhieu = v.len() > VE; let trong = v.is_empty(); view! {
                        {v.into_iter().take(VE).map(|(d, t, n)| view! { <tr class=if la_goi(d) { "bg-ui-accent-bg" } else { "" }>
                            <td class=format!("{TD} font-semibold")>{nay().cot.get().map(chu_cot).unwrap_or_default()}{d + 1}</td>
                            <td class=TD>{t}</td>
                            <td class=format!("{TD} whitespace-nowrap")>{la_goi(d).then(|| view! { <span class=format!("{NHAN} {XANH} mr-1") data-testid="goi-y">"Gợi ý"</span> })}{(!n.is_empty()).then(|| view! { <span class=format!("{NHAN} {XAM}")>{n}</span> })}</td>
                            <td class=format!("{TD} text-right")><button type="button" class=NUT_PHU aria-label=format!("Chọn dòng {}", d + 1) on:click=move |_| dat(d)>"Chọn"</button></td>
                        </tr> }).collect_view()}
                        {nhieu.then(|| view! { <tr><td colspan="4" class="p-2 text-[0.8125rem] text-ui-muted">"Còn dòng nữa, gõ để tìm."</td></tr> })}
                        {trong.then(|| view! { <tr><td colspan="4" class="p-2 text-[0.8125rem] text-ui-muted">"Không có dòng nào."</td></tr> })}
                    } }}
                </tbody></table></div>
            </div>
        </Dialog>
    }.into_any()
}
