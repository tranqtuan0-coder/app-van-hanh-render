//! Báo cáo đang soạn: nội dung, số đã tính của từng slide, và việc tự tính lại slide vừa đổi.

use std::collections::HashMap;
use std::time::Duration;

use leptos::prelude::*;
use leptos::task::spawn_local;

use crate::bao_cao::api::{baocao_tinh, BangMauLuu, MauLuu, MoDau};
use crate::bao_cao::diem::dat_diem;
use crate::bao_cao::ket_hop::KetHop;
use crate::bao_cao::kieu::*;
use crate::components::ui::err_text;

/// Phần quyết định số của một slide: giống nhau thì không phải tính lại.
type Khoa = (KyBaoCao, SoVoi, Slide, KetHop);

#[derive(Clone, Copy)]
pub struct Soan {
    pub noi: RwSignal<NoiDung>,
    so: RwSignal<HashMap<u32, (Khoa, KetQua)>>,
    /// Số của từng slide theo thứ tự, đã ghép nhận xét cho slide Ô số
    pub kq: Memo<Vec<KetQua>>,
    pub dang_tinh: RwSignal<bool>,
    pub buoc: RwSignal<u8>,
    /// Slide đang chọn
    pub chon: RwSignal<u32>,
    pub bo: RwSignal<Vec<BoSo>>,
    pub mau: RwSignal<Vec<MauLuu>>,
    pub bang_mau: RwSignal<Vec<BangMauLuu>>,
}

impl Soan {
    pub fn moi(d: &MoDau) -> Self {
        let ky = KyBaoCao { loai: LoaiKy::Thang(d.hom_nay.month), nam: d.hom_nay.year };
        let noi = d.bao_cao.as_ref().map_or_else(
            || NoiDung { ten: format!("Báo cáo vận hành {}", ky.ten()), ky, so_voi: SoVoi::KyTruoc, nguon: vec![], ket_hop: Default::default(), kieu: 1, mau: None, kieu_loai: Default::default(), slide: vec![] },
            |b| b.noi.clone(),
        );
        let so: HashMap<u32, (Khoa, KetQua)> = d.bao_cao.iter().flat_map(|b| b.noi.slide.iter().zip(&b.kq)).map(|(s, k)| (s.id, (khoa(&noi, s), k.clone()))).collect();
        let chon = noi.slide.get(1).or(noi.slide.first()).map_or(0, |s| s.id);
        let buoc = if noi.slide.is_empty() { 0 } else { 2 };
        let (noi, so) = (RwSignal::new(noi), RwSignal::new(so));
        let kq = Memo::new(move |_| {
            noi.with(|n| {
                so.with(|so| {
                    let mut v: Vec<KetQua> = n
                        .slide
                        .iter()
                        .map(|s| match so.get(&s.id) {
                            Some((k, kq)) if *k == khoa(n, s) => kq.clone(),
                            _ if s.hien == Hien::Bia => KetQua::default(),
                            _ => KetQua { trong: "Đang tính…".into(), ..Default::default() },
                        })
                        .collect();
                    dat_diem(n, &mut v);
                    v
                })
            })
        });
        let s = Self {
            noi,
            so,
            kq,
            dang_tinh: RwSignal::new(false),
            buoc: RwSignal::new(buoc),
            chon: RwSignal::new(chon),
            bo: RwSignal::new(vec![]),
            mau: RwSignal::new(d.mau.clone()),
            bang_mau: RwSignal::new(d.bang_mau.clone()),
        };
        s.tu_tinh();
        s
    }

    /// Slide nào đổi nguồn, cách gộp, cách tính… thì tính lại slide đó. Mỗi lúc một lượt; đang gõ thì đợi dừng tay.
    fn tu_tinh(self) {
        Effect::new(move |_| {
            if self.buoc.get() == 0 || self.dang_tinh.get() {
                return;
            }
            let can = self.noi.with(|n| {
                self.so.with(|so| {
                    let slide: Vec<Slide> = n.slide.iter().filter(|s| s.hien != Hien::Bia && so.get(&s.id).map_or(true, |(k, _)| *k != khoa(n, s))).cloned().collect();
                    (!slide.is_empty()).then(|| NoiDung { slide, ..n.clone() })
                })
            });
            let Some(can) = can else { return };
            let gui = move || {
                if self.dang_tinh.try_set(true).is_some() {
                    return;
                }
                spawn_local(async move {
                    let khoa: Vec<(u32, Khoa)> = can.slide.iter().map(|s| (s.id, khoa(&can, s))).collect();
                    let n = khoa.len();
                    // Lỗi thì ghi lý do vào slide, không gọi lại liên tục
                    let kq = baocao_tinh(can).await.unwrap_or_else(|e| vec![KetQua { trong: err_text(&e), ..Default::default() }; n]);
                    self.so.try_update(|so| so.extend(khoa.into_iter().zip(kq).map(|((id, k), q)| (id, (k, q)))));
                    self.dang_tinh.try_set(false);
                });
            };
            if let Ok(h) = set_timeout_with_handle(gui, Duration::from_millis(250)) {
                on_cleanup(move || h.clear());
            }
        });
    }

    pub fn sua(self, id: u32, f: impl FnOnce(&mut Slide)) {
        self.noi.update(|n| {
            if let Some(s) = n.tim_mut(id) {
                f(s);
                n.danh_so_con();
            }
        });
    }

    /// `id`: slide, hoặc biểu đồ con trong slide Nhiều biểu đồ.
    pub fn lay<T: Default>(self, id: u32, f: impl FnOnce(&Slide) -> T) -> T {
        self.noi.with(|n| n.tim(id).map(f).unwrap_or_default())
    }

    /// Thay cả danh sách slide (chọn gợi ý, chọn mẫu).
    pub fn dat_slide(self, slide: Vec<Slide>) {
        self.chon.set(slide.get(1).or(slide.first()).map_or(0, |s| s.id));
        self.noi.update(|n| n.slide = slide);
    }

    pub fn doi_cho(self, id: u32, toi: usize) {
        self.noi.update(|n| {
            if let Some(i) = n.slide.iter().position(|s| s.id == id) {
                let s = n.slide.remove(i);
                n.slide.insert(toi.min(n.slide.len()), s);
            }
        });
    }

    pub fn bo_so(self, khoa: &str) -> Option<BoSo> {
        self.bo.with(|b| b.iter().find(|b| b.khoa == khoa).cloned())
    }
}

fn khoa(n: &NoiDung, s: &Slide) -> Khoa {
    (n.ky, n.so_voi, s.phan_so(), n.phan_ket_hop(s))
}

/// Ảnh của một slide đang soạn, tự vẽ lại khi nội dung hoặc số đổi.
#[component]
pub fn AnhSlide(soan: Soan, id: u32, /// Vẽ thử kiểu này thay cho kiểu đang chọn
    #[prop(optional)] kieu: Option<u8>) -> impl IntoView {
    let anh = Memo::new(move |_| {
        soan.noi.with(|n| {
            soan.kq.with(|kq| {
                let Some(i) = n.slide.iter().position(|s| s.id == id) else { return String::new() };
                let (s, k) = (&n.slide[i], kq.get(i).cloned().unwrap_or_default());
                match kieu {
                    Some(so) => super::chung::anh(n, &Slide { kieu: Some(so), ..s.clone() }, &k, i + 1),
                    None => super::chung::anh(n, s, &k, i + 1),
                }
            })
        })
    });
    view! { <div class="overflow-hidden rounded-md bg-ui-surface" aria-hidden="true" inner_html=move || anh.get()></div> }
}
