//! Bước 3 và 4: ghép ảnh với ô, xem trước, ghi.

use super::*;

/// Đã ghi xong: (lời nhắn, link mở file, link tải file)
type Xong = (String, String, String);

const LECH: [(i64, &str); 4] = [(15, "15 phút"), (60, "1 giờ"), (180, "3 giờ"), (1440, "Trong ngày")];
const CAO: [(u32, &str); 4] = [(0, "Giữ nguyên"), (60, "Cao ít nhất 80 px"), (90, "Cao ít nhất 120 px"), (150, "Cao ít nhất 200 px")];

#[component]
pub(super) fn Ghep(ctx: Ctx) -> impl IntoView {
    let chon = ctx.chon;
    let anh = Memo::new(move |_| ctx.anh_ghep());
    let kh = Memo::new(move |_| {
        let ds = anh.get();
        let ma = ctx.dong_biet();
        ctx.bang.with(|b| match (b, ctx.cot.get()) {
            (Some(b), Some(c)) if ma.len() == ds.len() => chon.with(|k| ke_hoach(b, ctx.tieu_de.get(), c, &ds, &ma, k)),
            _ => vec![],
        })
    });
    let khop = Memo::new(move |_| kh.with(|k| k.iter().filter(|x| x.is_ok()).count()));
    let con = Memo::new(move |_| kh.with(|k| k.len()) - khop.get());
    // Ảnh ghi trong lượt này: ảnh khớp, cộng dồn chưa quá dung lượng của một lượt
    let se_ghi = move || {
        let mut tong = 0;
        ctx.anh.with(|a| kh.with(|k| a.iter().zip(k).filter_map(|(a, k)| Some((a, *k.as_ref().ok()?))).take_while(|(a, _)| { tong += a.dai; tong <= MB_ANH * 1024 * 1024 }).map(|(a, d)| (a.id.clone(), d)).collect::<Vec<_>>()))
    };
    let so = Memo::new(move |_| se_ghi().len());
    let xong = RwSignal::new(None::<Xong>);
    let hoi = RwSignal::new(false);
    let (mo_o, loi) = (RwSignal::new(None::<usize>), RwSignal::new(String::new()));
    let ghi = Action::new(move |_: &()| {
        let y = YeuCau {
            tep: ctx.tep.with_untracked(|t| t.as_ref().map(|t| t.id.clone()).unwrap_or_default()),
            trang: ctx.trang.get_untracked(),
            anh: untrack(se_ghi).into_iter().filter_map(|(anh, dong)| Some(AnhVaoO { anh, dong, cot: ctx.cot.get_untracked()? as u32 })).collect(),
            thay: chon.with_untracked(|c| c.thay),
            cao: ctx.cao.get_untracked(),
        };
        loi.set(String::new());
        async move {
            let da: std::collections::BTreeSet<String> = y.anh.iter().map(|a| a.anh.clone()).collect();
            match tool_ca_ghi(y).await {
                Ok(k) if k.ok => {
                    let link = ctx.tep.with_untracked(|t| t.as_ref().map(|t| t.link.clone()).unwrap_or_default());
                    let tai = if link.is_empty() { format!("{TAI}?lan={}", k.ma) } else { String::new() };
                    xong.set(Some((k.message, link, tai)));
                    ctx.anh.update(|v| v.retain(|a| !da.contains(&a.id)));
                    if let Err(e) = ctx.doc_bang(true).await {
                        loi.set(e);
                    }
                }
                Ok(k) => loi.set(k.message),
                Err(e) => loi.set(err_text(&e)),
            }
            ctx.moi.update(|m| *m += 1);
        }
    });
    let ban = ghi.pending();
    // Xếp lần lượt: app không có gì để biết ảnh đúng thiết bị, người dùng phải tự xem
    let da_xem = RwSignal::new(false);
    Effect::new(move |_| { chon.track(); ctx.anh.track(); da_xem.set(false); });
    let can_xem = Memo::new(move |_| chon.with(|k| k.cach == Cach::LanLuot) && so.get() > 0);
    let the = move |c: Cach, ten: &'static str, mo_ta: &'static str| the_chon(ten, mo_ta, move || chon.with(|k| k.cach == c), move || { chon.update(|k| k.cach = c); ctx.tay.update(|t| t.clear()); });
    // Căn cứ: bấm bật, tắt; bật thì chọn cột
    let can_cu = move |ten: &'static str, lay: fn(&ChonGhep) -> Option<usize>, dat: fn(&mut ChonGhep, Option<usize>), tu: &'static [&'static str]| {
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
    view! {
        {move || xong.get().map(|(m, link, tai)| view! {
            <div class="flex flex-wrap items-center justify-between gap-3 rounded-xl border border-ui-line bg-ui-beo-bg px-4 py-3 text-sm text-ui-beo-ink" role="status" data-testid="da-chen">
                <b>{m}</b>
                {if link.is_empty() {
                    view! { <a href=tai download="" class=format!("{NUT_CHINH} inline-flex items-center no-underline") data-testid="nut-tai-file">"Tải file mới về"</a> }.into_any()
                } else {
                    view! { <a href=link target="_blank" rel="noopener" class=format!("{NUT_CHINH} inline-flex items-center no-underline") data-testid="nut-mo-lai">"Mở file"</a> }.into_any()
                }}
            </div>
        })}
        <section class=KHUNG data-testid="ghep">
            <h2 class=H2>"3. Ghép ảnh với ô"</h2>
            <div class="grid grid-cols-3 gap-3">
                {the(Cach::CanCu, "Theo ID, tên, thời gian chụp", "Ví dụ ảnh TB-001.jpg vào dòng có mã TB-001")}
                {the(Cach::LanLuot, "Lần lượt từ trên xuống", "App không biết ảnh nào của thiết bị nào, chỉ xếp theo thứ tự")}
                {the(Cach::TuChon, "Tự chọn từng ô", "Bấm Chọn ô ở từng ảnh")}
            </div>
            {move || match chon.with(|k| k.cach) {
                Cach::CanCu => view! {
                    <div class="flex flex-col gap-2 rounded-lg border border-ui-line-soft px-3 py-2.5" data-testid="can-cu">
                        <span class="text-[0.8125rem] text-ui-muted">"Chọn một hay nhiều căn cứ. Chọn nhiều thì ảnh phải đúng tất cả."</span>
                        {can_cu("ID trong tên ảnh", |k| k.id, |k, c| k.id = c, &["id", "mã", "code"])}
                        {can_cu("Tên trong tên ảnh", |k| k.ten, |k, c| k.ten = c, &["tên", "hạng mục", "nội dung", "name"])}
                        {can_cu("Thời gian chụp", |k| k.ngay, |k, c| k.ngay = c, &["ngày", "thời gian", "date", "time"])}
                        <Show when=move || chon.with(|k| k.ngay.is_some())>
                            <div class="flex flex-wrap items-center gap-2 pl-6 text-[0.8125rem]">
                                "Giờ nằm ở cột riêng"
                                {chon_cot(ctx, "Cột giờ", "Không có", move || chon.with(|k| k.gio), move |c| chon.update(|k| k.gio = c))}
                                "Lệch tối đa"
                                <select class=CHON aria-label="Lệch tối đa" on:change=move |ev| chon.update(|k| k.lech_phut = event_target_value(&ev).parse().unwrap_or(60))>
                                    {LECH.map(|(v, t)| view! { <option value=v.to_string() selected=chon.with_untracked(|k| k.lech_phut == v)>{t}</option> }).collect_view()}
                                </select>
                            </div>
                        </Show>
                    </div>
                }.into_any(),
                Cach::LanLuot => view! {
                    <label class="flex items-center gap-2 text-sm font-semibold">"Thứ tự ảnh"
                        <select class=CHON aria-label="Thứ tự ảnh" on:change=move |ev| chon.update(|k| k.thu_tu = match event_target_value(&ev).as_str() { "gio" => ThuTu::Gio, "chon" => ThuTu::Chon, _ => ThuTu::Ten })>
                            <option value="ten" selected=chon.with_untracked(|k| k.thu_tu == ThuTu::Ten)>"Theo tên ảnh"</option>
                            <option value="gio" selected=chon.with_untracked(|k| k.thu_tu == ThuTu::Gio)>"Chụp trước đứng trước"</option>
                            <option value="chon" selected=chon.with_untracked(|k| k.thu_tu == ThuTu::Chon)>"Thứ tự lúc chọn"</option>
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
                    <select class=CHON aria-label="Ô đã có ảnh" on:change=move |ev| chon.update(|k| k.thay = event_target_value(&ev) == "thay")>
                        <option value="" selected=chon.with_untracked(|k| !k.thay)>"Bỏ qua"</option>
                        <option value="thay" selected=chon.with_untracked(|k| k.thay)>"Thay ảnh mới"</option>
                    </select>
                </label>
            </div>
        </section>
        <section class=KHUNG data-testid="xem-truoc">
            <div class="flex flex-wrap items-center gap-2">
                <h2 class=H2>"4. Xem trước"</h2>
                <span class="text-sm font-semibold" data-testid="noi-den">{move || format!("Ảnh vào {}", ctx.noi_den())}</span>
                <span class=format!("{NHAN} {XANH}") data-testid="se-chen">{move || format!("{} ảnh sẽ chèn", khop.get())}</span>
                <Show when=move || so.get().lt(&khop.get())><span class="text-[0.8125rem] text-ui-muted">{move || format!("Lượt này ghi {} ảnh, phần còn lại ghi ở lượt sau.", so.get())}</span></Show>
                <Show when=move || con.get().gt(&0)><span class=format!("{NHAN} {VANG}") data-testid="chua-khop">{move || format!("{} ảnh chưa khớp", con.get())}</span></Show>
            </div>
            <BangGhep ctx=ctx anh=anh kh=kh mo_o=mo_o />
        </section>
        {loi_view(loi)}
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
                on:click=move |_| if ctx.tep.with_untracked(|t| t.as_ref().is_some_and(|t| !t.link.is_empty())) { hoi.set(true) } else { ghi.dispatch(()); }>
                {move || if ban.get() { "Đang chèn…".to_string() } else { format!("Chèn {} ảnh vào file", so.get()) }}
            </button>
        </div>
        {move || hoi.get().then(|| {
            let (ten, sheet) = ctx.tep.with_untracked(|t| t.as_ref().map(|t| (t.ten.clone(), t.sheet)).unwrap_or_default());
            view! {
                <Hoi tieu_de="Ghi vào file trên Google Drive?" nut="Chèn ảnh" on_close=Callback::new(move |_| hoi.set(false)) on_ok=Callback::new(move |_| { hoi.set(false); ghi.dispatch(()); })>
                    <p class="m-0 text-sm">{format!("Chèn {} ảnh vào {ten}, {}. Link giữ nguyên.", so.get_untracked(), untrack(|| ctx.noi_den()))}</p>
                    <p class="m-0 text-sm">"Ai đang sửa file này thì nhờ họ dừng lại cho tới khi chèn xong."</p>
                    {sheet.then(|| view! { <p class="m-0 text-sm font-semibold text-ui-warn-ink">"Đây là Google Sheet: toàn bộ nội dung được thay bằng bản đã chèn ảnh. Apps Script, bộ lọc, ô đã khóa có thể mất."</p> })}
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
fn BangGhep(ctx: Ctx, anh: Memo<Vec<Anh>>, kh: Memo<Vec<Result<u32, String>>>, mo_o: RwSignal<Option<usize>>) -> impl IntoView {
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
                        view! { <tr>
                            <td class=format!("{TD} font-semibold")>{move || match (k.get(), ctx.cot.get()) { (Some(Ok(d)), Some(c)) => format!("{}{}", chu_cot(c), d + 1), _ => "–".into() }}</td>
                            <td class=TD>{move || match k.get() { Some(Ok(d)) => ctx.bang.with(|b| b.as_ref().map(|b| tom_tat(b, d, ctx.cot.get())).unwrap_or_default()), _ => String::new() }}</td>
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
fn ChonO(ctx: Ctx, i: usize, kh: Memo<Vec<Result<u32, String>>>, dong: Callback<()>) -> impl IntoView {
    const VE: usize = 100;
    let Some(a) = ctx.anh.with_untracked(|v| v.get(i).cloned()) else { return ().into_any() };
    let id = StoredValue::new(a.id);
    let tim = RwSignal::new(String::new());
    let dat = move |d: Option<u32>| {
        ctx.tay.update(|t| { t.insert(id.get_value(), d); });
        dong.run(());
    };
    // Ô nào đang có ảnh sắp chèn
    let da: std::collections::HashSet<u32> = kh.with_untracked(|k| k.iter().filter_map(|x| x.clone().ok()).collect());
    let da = StoredValue::new(da);
    // Dòng gợi ý đứng đầu bảng
    let goi = StoredValue::new(ctx.bang.with_untracked(|b| b.as_ref().map(|b| ctx.chon.with_untracked(|c| goi_y(b, ctx.tieu_de.get_untracked(), &a.ten, c))).unwrap_or_default()));
    let ds = move || {
        let t = tim.get().to_lowercase();
        let cot = ctx.cot.get();
        ctx.bang.with(|b| b.as_ref().map(|b| {
            let mut v: Vec<(u32, String, &'static str)> = Vec::new();
            let goi = goi.get_value();
            for d in goi.iter().map(|d| *d as usize).chain((ctx.tieu_de.get() + 1..b.dong.len()).filter(|d| !goi.contains(&(*d as u32)))) {
                if d >= b.dong.len() { continue; }
                if v.len() > VE { break; }
                let khop = if t.is_empty() { b.dong[d].iter().any(|c| !c.trim().is_empty()) } else { (d + 1).to_string() == t || b.dong[d].iter().any(|c| c.to_lowercase().contains(&t)) };
                if khop {
                    let co = b.anh.iter().any(|a| a.dong as usize == d && Some(a.cot as usize) == cot);
                    v.push((d as u32, tom_tat(b, d as u32, cot), if co { "Đã có ảnh" } else if da.with_value(|x| x.contains(&(d as u32))) { "Sắp chèn" } else { "" }));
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
                <div class="flex items-center gap-2">
                    <input type="search" class=format!("{O_NHAP} flex-1") aria-label="Tìm dòng" placeholder="Tìm theo số dòng hoặc nội dung" prop:value=move || tim.get() on:input=move |ev| tim.set(event_target_value(&ev)) />
                    <button type="button" class=format!("{NUT_PHU} h-9!") on:click=move |_| dat(None)>"Bỏ ảnh này"</button>
                </div>
                <div class="bang-cuon max-h-[50vh] overflow-auto"><table class=BANG><tbody>
                    {move || { let v = ds(); let nhieu = v.len() > VE; let trong = v.is_empty(); view! {
                        {v.into_iter().take(VE).map(|(d, t, n)| view! { <tr class=if goi.with_value(|g| g.contains(&d)) { "bg-ui-accent-bg" } else { "" }>
                            <td class=format!("{TD} font-semibold")>{ctx.cot.get().map(chu_cot).unwrap_or_default()}{d + 1}</td>
                            <td class=TD>{t}</td>
                            <td class=format!("{TD} whitespace-nowrap")>{goi.with_value(|g| g.contains(&d)).then(|| view! { <span class=format!("{NHAN} {XANH} mr-1") data-testid="goi-y">"Gợi ý"</span> })}{(!n.is_empty()).then(|| view! { <span class=format!("{NHAN} {XAM}")>{n}</span> })}</td>
                            <td class=format!("{TD} text-right")><button type="button" class=NUT_PHU aria-label=format!("Chọn dòng {}", d + 1) on:click=move |_| dat(Some(d))>"Chọn"</button></td>
                        </tr> }).collect_view()}
                        {nhieu.then(|| view! { <tr><td colspan="4" class="p-2 text-[0.8125rem] text-ui-muted">"Còn dòng nữa, gõ để tìm."</td></tr> })}
                        {trong.then(|| view! { <tr><td colspan="4" class="p-2 text-[0.8125rem] text-ui-muted">"Không có dòng nào."</td></tr> })}
                    } }}
                </tbody></table></div>
            </div>
        </Dialog>
    }.into_any()
}
