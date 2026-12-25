//! Dải "Đang đưa lên Google": các file đã bấm Lưu nhưng bộ lập lịch chưa ghi xong lên Drive / Sheet. Tự hỏi lại khi còn
//! file đang chờ; xong thì danh sách bên dưới tự đọc lại.
//!
//! Hỏi lại KHÔNG qua `Resource`: `Resource` tải lại sẽ kéo `Suspense` bao ngoài (khung `Protected`) dựng lại cả trang (L050).

use leptos::prelude::*;
use leptos::task::spawn_local;
use std::time::Duration;
use crate::ho_so::api::*;

/// Đang có file gửi lên (chưa lỗi, hoặc vừa bấm Thử lại).
const DANG_GUI: Duration = Duration::from_secs(4);
/// Chỉ còn file lỗi, chờ tới lượt tự thử lại.
const DANG_LOI: Duration = Duration::from_secs(30);

/// `moi`: số tăng mỗi khi vừa lưu một form. `on_xong`: có file vừa lên Google xong.
#[component]
pub fn DaiChoGhi(huong_dan: bool, #[prop(into)] moi: Signal<u32>, on_xong: Callback<()>) -> impl IntoView {
    let dau = Resource::new(|| (), move |_| hoso_cho_ghi(huong_dan));
    view! {
        <Suspense fallback=|| ()>
            {move || dau.get().map(|r| view! { <Dai dau=r.unwrap_or_default() huong_dan=huong_dan moi=moi on_xong=on_xong /> })}
        </Suspense>
    }
}

/// Danh sách mới từ máy chủ, giữ câu lỗi cũ của file đang thử lại để dải không đổi chiều cao rồi đổi lại.
fn gop(cu: &[ChoGhi], mut moi: Vec<ChoGhi>, dang_thu: &[String]) -> Vec<ChoGhi> {
    for d in &mut moi {
        if d.loi.is_empty() && dang_thu.contains(&d.id) {
            if let Some(c) = cu.iter().find(|c| c.id == d.id) {
                d.loi.clone_from(&c.loi);
            }
        }
    }
    moi
}

#[component]
fn Dai(dau: Vec<ChoGhi>, huong_dan: bool, moi: Signal<u32>, on_xong: Callback<()>) -> impl IntoView {
    let ds = RwSignal::new(dau);
    let dang_thu = RwSignal::new(Vec::<String>::new());
    // Số lượt hỏi: hẹn giờ của lượt cũ tự bỏ khi đã có lượt mới
    let luot = StoredValue::new(0u32);
    let hoi = StoredValue::new(None::<Callback<()>>);
    let hen = move || {
        let Some(con) = ds.try_with_untracked(|d| d.iter().any(|x| !x.dung).then(|| d.iter().any(|x| x.loi.is_empty()))) else { return };
        let gui = dang_thu.try_with_untracked(|t| !t.is_empty()).unwrap_or(false);
        if con.is_none() && !gui {
            return;
        }
        let Some(so) = luot.try_get_value() else { return };
        let cho = if gui || con == Some(true) { DANG_GUI } else { DANG_LOI };
        set_timeout(
            move || {
                if luot.try_get_value() == Some(so) {
                    if let Some(Some(h)) = hoi.try_get_value() {
                        h.run(());
                    }
                }
            },
            cho,
        );
    };
    hoi.set_value(Some(Callback::new(move |_| {
        luot.update_value(|n| *n += 1);
        let so = luot.get_value();
        spawn_local(async move {
            let kq = hoso_cho_ghi(huong_dan).await;
            if luot.try_get_value() != Some(so) {
                return; // đã rời trang, hoặc có lượt hỏi mới hơn
            }
            if let Ok(m) = kq {
                let cu = ds.get_untracked();
                let xong = cu.iter().any(|c| !m.iter().any(|d| d.id == c.id));
                let thu = dang_thu.get_untracked();
                // Còn "đang thử" khi máy chủ chưa ghi lỗi mới
                let con_thu: Vec<String> = thu.iter().filter(|id| m.iter().any(|d| &d.id == *id && d.loi.is_empty())).cloned().collect();
                let gop = gop(&cu, m, &thu);
                if con_thu != thu {
                    dang_thu.set(con_thu);
                }
                if gop != cu {
                    ds.set(gop);
                }
                if xong {
                    on_xong.run(());
                }
            }
            hen();
        });
    })));
    let hoi_ngay = move || {
        if let Some(h) = hoi.get_value() {
            h.run(());
        }
    };
    Effect::new(move |truoc: Option<u32>| {
        let n = moi.get();
        if truoc.is_none() {
            hen();
        } else {
            hoi_ngay();
        }
        n
    });
    let lam = move |id: String, bo: bool| {
        dang_thu.update(|t| t.push(id.clone()));
        luot.update_value(|n| *n += 1);
        spawn_local(async move {
            let ok = hoso_cho_ghi_xu_ly(id.clone(), bo).await.is_ok();
            if luot.try_get_value().is_none() {
                return;
            }
            if bo || !ok {
                dang_thu.update(|t| t.retain(|x| x != &id));
            }
            hoi_ngay();
        });
    };
    view! {
        {move || {
            let ds = ds.get();
            (!ds.is_empty()).then(|| view! {
                <div class="hs-cho" role="status">
                    {ds.into_iter().map(|d| {
                        let hong = !d.loi.is_empty();
                        let (id1, id2) = (d.id.clone(), d.id.clone());
                        let id = StoredValue::new(d.id.clone());
                        let thu = move || dang_thu.with(|t| id.with_value(|id| t.contains(id)));
                        view! {
                            <div class=if hong { "hs-note err" } else { "hs-note info" }>
                                <b>{d.ten.clone()}</b>" · "{d.ten_file.clone()}
                                {if hong {
                                    format!(": chưa đưa lên Google được. {} {}", d.loi, if d.dung { "Bấm Thử lại sau khi sửa." } else { "App tự thử lại." })
                                } else {
                                    ": đã lưu, đang đưa lên Google Drive và Sheet…".to_string()
                                }}
                                {(hong && d.xu_ly_duoc).then(|| view! {
                                    <span class="hs-cho-nut">
                                        <button type="button" class="hs-btn" disabled=thu on:click=move |_| lam(id1.clone(), false)>
                                            {move || if thu() { "Đang gửi…" } else { "Thử lại" }}
                                        </button>
                                        <button type="button" class="hs-btn" disabled=thu on:click=move |_| lam(id2.clone(), true)>"Bỏ"</button>
                                    </span>
                                })}
                            </div>
                        }
                    }).collect_view()}
                </div>
            })
        }}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dong(id: &str, loi: &str) -> ChoGhi {
        ChoGhi { id: id.into(), ten: "a".into(), ten_file: "a.pdf".into(), loi: loi.into(), dung: false, xu_ly_duoc: true }
    }

    #[test]
    fn dang_thu_lai_thi_giu_cau_loi_cu() {
        let cu = [dong("1", "lỗi cũ"), dong("2", "lỗi 2")];
        let moi = vec![dong("1", ""), dong("2", "")];
        assert_eq!(gop(&cu, moi, &["1".into()]), vec![dong("1", "lỗi cũ"), dong("2", "")]);
        assert_eq!(gop(&cu, vec![dong("1", "lỗi mới")], &["1".into()]), vec![dong("1", "lỗi mới")]);
    }
}
