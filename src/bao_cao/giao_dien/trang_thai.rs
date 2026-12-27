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
    /// Phần đang chọn trên slide: số của phần tự thêm, `CHINH` = khung nội dung chính
    pub phan: RwSignal<Option<u32>>,
    /// Bản đã lưu và giờ lưu
    pub da_luu: RwSignal<Option<(NoiDung, String)>>,
    lich_su: RwSignal<LichSu>,
}

/// Khung nội dung chính của slide.
pub const CHINH: u32 = 0;

/// Các bản trước để hoàn tác; `vi` là bản đang dùng.
#[derive(Default)]
struct LichSu {
    ban: Vec<NoiDung>,
    vi: usize,
}

const LUI_TOI_DA: usize = 60;

impl LichSu {
    fn ghi(&mut self, n: &NoiDung) {
        if self.ban.get(self.vi) == Some(n) {
            return;
        }
        self.ban.truncate(self.vi + 1);
        self.ban.push(n.clone());
        if self.ban.len() > LUI_TOI_DA {
            self.ban.remove(0);
        }
        self.vi = self.ban.len() - 1;
    }
    fn di(&mut self, toi: bool) -> Option<NoiDung> {
        let i = if toi { self.vi + 1 } else { self.vi.checked_sub(1)? };
        let n = self.ban.get(i)?.clone();
        self.vi = i;
        Some(n)
    }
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
        let buoc = if noi.slide.is_empty() { 0 } else { 4 };
        let da_luu = d.bao_cao.as_ref().map(|b| (b.noi.clone(), String::new()));
        let (noi, so) = (RwSignal::new(noi), RwSignal::new(so));
        let kq = Memo::new(move |_| {
            noi.with(|n| {
                so.with(|so| {
                    let mut v: Vec<KetQua> = n
                        .slide
                        .iter()
                        .map(|s| match so.get(&s.id) {
                            Some((k, kq)) if *k == khoa(n, s) => kq.clone(),
                            _ if s.khong_so() => KetQua::default(),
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
            phan: RwSignal::new(None),
            da_luu: RwSignal::new(da_luu),
            lich_su: RwSignal::new(LichSu::default()),
        };
        s.tu_tinh();
        s.tu_ghi();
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
                    let slide: Vec<Slide> = n.slide.iter().filter(|s| !s.khong_so() && so.get(&s.id).map_or(true, |(k, _)| *k != khoa(n, s))).cloned().collect();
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

    /// Ghi lại bản trước mỗi khi dừng tay, để hoàn tác.
    fn tu_ghi(self) {
        Effect::new(move |_| {
            self.noi.track();
            if let Ok(h) = set_timeout_with_handle(move || self.ghi(), Duration::from_millis(500)) {
                on_cleanup(move || h.clear());
            }
        });
    }

    fn ghi(self) {
        if let Some(n) = self.noi.try_get_untracked().filter(|n| !n.slide.is_empty()) {
            self.lich_su.try_update(|l| l.ghi(&n));
        }
    }

    pub fn di_duoc(self, toi: bool) -> bool {
        let khac = self.noi.with(|n| self.lich_su.with(|l| l.ban.get(l.vi) != Some(n)));
        self.lich_su.with(|l| if toi { !khac && l.vi + 1 < l.ban.len() } else { l.vi > 0 || (khac && !l.ban.is_empty()) })
    }

    /// Hoàn tác, làm lại.
    pub fn di(self, toi: bool) {
        self.ghi();
        if let Some(n) = self.lich_su.try_update(|l| l.di(toi)).flatten() {
            let chon = self.chon.get_untracked();
            if !n.slide.iter().any(|s| s.id == chon) {
                self.chon.set(n.slide.first().map_or(0, |s| s.id));
            }
            self.phan.set(None);
            self.noi.set(n);
        }
    }

    /// Số vừa đọc lại từ các thẻ sau khi bấm Cập nhật số liệu.
    pub fn nhan_so(self, noi: &NoiDung, kq: &[KetQua]) {
        self.so.set(noi.slide.iter().zip(kq).map(|(s, k)| (s.id, (khoa(noi, s), k.clone()))).collect());
    }

    /// Bộ số có số liệu, nguồn đã chọn trước. `nhom` = cần cột chữ để gộp, không thì cần cột ngày.
    pub fn bo_hop(self, nhom: bool) -> Option<BoSo> {
        let nguon = self.noi.with_untracked(|n| n.nguon.clone());
        self.bo.with_untracked(|b| {
            let hop = |b: &&BoSo| b.so_dong > 0 && if nhom { !b.gia_tri.is_empty() } else { b.cot.iter().any(|c| c.1 == LoaiCot::Ngay) };
            b.iter().filter(|b| nguon.contains(&b.khoa)).find(hop).or_else(|| b.iter().find(hop)).or_else(|| b.iter().find(|b| b.so_dong > 0)).cloned()
        })
    }

    pub fn bo_slide(self, id: u32) {
        let Some(i) = self.noi.with_untracked(|n| n.slide.iter().position(|s| s.id == id)) else { return };
        self.noi.update(|n| {
            n.slide.remove(i);
        });
        if self.chon.get_untracked() == id {
            self.chon.set(self.noi.with_untracked(|n| n.slide.get(i).or(n.slide.last()).map_or(0, |s| s.id)));
        }
    }

    pub fn nhan_doi(self, id: u32) {
        let mut moi = 0;
        self.noi.update(|n| {
            if let Some(i) = n.slide.iter().position(|s| s.id == id) {
                let s = n.slide[i].nhan_doi();
                n.slide.insert(i + 1, s);
                n.danh_so();
                moi = n.slide[i + 1].id;
            }
        });
        if moi > 0 {
            self.chon.set(moi);
        }
    }

    /// Sửa một phần tự thêm của slide đang chọn.
    pub fn sua_phan(self, id: u32, f: impl FnOnce(&mut PhanThem)) {
        self.noi.update(|n| {
            if let Some(p) = n.slide.iter_mut().flat_map(|s| &mut s.phan).find(|p| p.id == id) {
                f(p);
            }
        });
    }

    pub fn lay_phan<T: Default>(self, id: u32, f: impl FnOnce(&PhanThem) -> T) -> T {
        self.noi.with(|n| n.slide.iter().flat_map(|s| &s.phan).find(|p| p.id == id).map(f).unwrap_or_default())
    }

    pub fn sua(self, id: u32, f: impl FnOnce(&mut Slide)) {
        self.noi.update(|n| {
            if let Some(s) = n.tim_mut(id) {
                f(s);
                n.danh_so();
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hoan_tac_va_lam_lai() {
        let n = |t: &str| NoiDung { ten: t.into(), ky: KyBaoCao::tu_ma("t11", 2026).unwrap(), so_voi: SoVoi::KyTruoc, nguon: vec![], ket_hop: Default::default(), kieu: 1, mau: None, kieu_loai: Default::default(), slide: vec![] };
        let mut l = LichSu::default();
        for t in ["a", "a", "b", "c"] {
            l.ghi(&n(t));
        }
        assert_eq!(l.ban.len(), 3, "không đổi thì không ghi");
        let ten = |x: Option<NoiDung>| x.map(|x| x.ten);
        assert_eq!((ten(l.di(false)), ten(l.di(false)), ten(l.di(false))), (Some("b".into()), Some("a".into()), None));
        assert_eq!(ten(l.di(true)), Some("b".into()));
        l.ghi(&n("d"));
        assert_eq!((ten(l.di(true)), l.ban.len()), (None, 3), "sửa sau khi lùi thì bỏ các bản phía sau");
        (0..200).for_each(|i| l.ghi(&n(&i.to_string())));
        assert_eq!(l.ban.len(), LUI_TOI_DA);
    }
}
