//! Ảnh nền của giao diện theo mùa: ảnh chụp thật (public/xem/mua/anh, nguồn ghi ở `docs/giao-dien/nguon-anh-mua.md`), tông nền đi kèm.

pub struct Scene {
    pub key: &'static str,
    /// Địa danh trong ảnh; rỗng = ảnh không phải địa danh
    pub place: &'static str,
    /// Màu menu và màu nền trang, lấy từ tông ảnh
    pub side: &'static str,
    pub page: &'static str,
    /// Chỗ chính của ảnh nằm ở bao nhiêu % chiều cao
    pub focus: u8,
    /// Mặt nước bắt đầu ở bao nhiêu % chiều cao (0 = không có nước): gợn sóng
    pub water: u8,
    /// Đèn đêm lấp lánh
    pub night: bool,
    /// Sương trôi
    pub mist: bool,
    /// Chỗ đặt câu chúc sáng màu: dùng chữ đậm
    pub dark_text: bool,
}

impl Scene {
    /// Tên trong ô chọn ảnh của Admin.
    pub fn name(&self) -> &'static str {
        match self.key {
            "tinh_nhan" => "Hoa hồng",
            "phu_nu" => "Hoa tulip",
            "le_lon" => "Cờ đỏ sao vàng",
            "thieu_nhi" => "Khinh khí cầu",
            "halloween" => "Bí ngô",
            "hoi_an_dem" => "Phố cổ Hội An về đêm",
            "chap_25" => "Ruộng bậc thang mùa vàng",
            _ => self.place,
        }
    }
}

pub const SCENES: &[Scene] = &[
    Scene { key: "ong_tao", place: "Chùa Trấn Quốc, Hà Nội", side: "#192e29", page: "#edf5f3", focus: 36, water: 60, night: false, mist: false, dark_text: false },
    Scene { key: "chap_24", place: "Phố cổ Hội An", side: "#2e2019", page: "#f5f0ed", focus: 45, water: 0, night: false, mist: false, dark_text: false },
    Scene { key: "chap_25", place: "Ruộng bậc thang", side: "#192e20", page: "#edf5f0", focus: 55, water: 0, night: false, mist: false, dark_text: false },
    Scene { key: "chap_26", place: "Chợ nổi Cần Thơ", side: "#282e19", page: "#f3f5ed", focus: 45, water: 0, night: false, mist: false, dark_text: false },
    Scene { key: "chap_27", place: "Đại nội Huế", side: "#192a2e", page: "#edf4f5", focus: 50, water: 0, night: false, mist: false, dark_text: false },
    Scene { key: "chap_28", place: "TP.HCM", side: "#2e191a", page: "#f5eded", focus: 55, water: 0, night: false, mist: false, dark_text: false },
    Scene { key: "giao_thua", place: "Pháo hoa bên sông Sài Gòn", side: "#272321", page: "#f2f1f0", focus: 26, water: 84, night: true, mist: false, dark_text: false },
    Scene { key: "mung_1", place: "Ngọ Môn, Huế", side: "#19212e", page: "#edf0f5", focus: 29, water: 0, night: false, mist: false, dark_text: false },
    Scene { key: "mung_2", place: "Tháp Rùa, Hồ Gươm", side: "#2e1f19", page: "#f5efed", focus: 36, water: 66, night: false, mist: false, dark_text: false },
    Scene { key: "mung_3", place: "Bánh chưng ngày Tết", side: "#2e1c19", page: "#f5eeed", focus: 36, water: 0, night: false, mist: false, dark_text: false },
    Scene { key: "mung_4", place: "Cầu Rồng, Đà Nẵng", side: "#19242e", page: "#edf1f5", focus: 53, water: 0, night: true, mist: false, dark_text: false },
    Scene { key: "mung_5", place: "Ruộng bậc thang", side: "#192e22", page: "#edf5f0", focus: 36, water: 0, night: false, mist: false, dark_text: false },
    Scene { key: "mung_6", place: "Vịnh Hạ Long", side: "#19242e", page: "#edf1f5", focus: 48, water: 50, night: false, mist: false, dark_text: false },
    Scene { key: "mung_7", place: "Tam Cốc, Ninh Bình", side: "#192e24", page: "#edf5f1", focus: 34, water: 76, night: false, mist: false, dark_text: false },
    Scene { key: "nam_moi", place: "Landmark 81, TP.HCM", side: "#19222e", page: "#edf0f5", focus: 28, water: 82, night: true, mist: false, dark_text: false },
    Scene { key: "tinh_nhan", place: "", side: "#2e1919", page: "#f5eded", focus: 31, water: 0, night: false, mist: false, dark_text: false },
    Scene { key: "phu_nu", place: "", side: "#2e191d", page: "#f5edee", focus: 51, water: 0, night: false, mist: false, dark_text: false },
    Scene { key: "gio_to", place: "Ninh Bình", side: "#192e25", page: "#edf5f2", focus: 46, water: 62, night: false, mist: false, dark_text: false },
    Scene { key: "le_lon", place: "", side: "#2e1919", page: "#f5eded", focus: 36, water: 0, night: false, mist: false, dark_text: false },
    Scene { key: "thieu_nhi", place: "", side: "#19252e", page: "#edf2f5", focus: 64, water: 0, night: false, mist: false, dark_text: true },
    Scene { key: "vu_lan", place: "Sen Hội An", side: "#2e1922", page: "#f5edf0", focus: 41, water: 0, night: false, mist: false, dark_text: false },
    Scene { key: "trung_thu", place: "Đèn lồng Hội An", side: "#2e2019", page: "#f5f0ed", focus: 41, water: 0, night: true, mist: false, dark_text: false },
    Scene { key: "halloween", place: "", side: "#2e2119", page: "#f5f0ed", focus: 38, water: 0, night: false, mist: false, dark_text: false },
    Scene { key: "nha_giao", place: "Văn Miếu, Hà Nội", side: "#19272e", page: "#edf2f5", focus: 36, water: 0, night: false, mist: false, dark_text: false },
    Scene { key: "giang_sinh", place: "Nhà thờ Đức Bà, TP.HCM", side: "#19292e", page: "#edf3f5", focus: 30, water: 0, night: false, mist: false, dark_text: false },
    Scene { key: "da_lat", place: "Đà Lạt", side: "#192a2e", page: "#edf4f5", focus: 31, water: 47, night: false, mist: true, dark_text: false },
    Scene { key: "cau_vang", place: "Cầu Vàng, Đà Nẵng", side: "#19292e", page: "#edf3f5", focus: 51, water: 0, night: false, mist: false, dark_text: false },
    Scene { key: "hoi_an_dem", place: "Phố cổ Hội An", side: "#19202e", page: "#edf0f5", focus: 46, water: 68, night: true, mist: false, dark_text: false },
    Scene { key: "dam_sen", place: "Đầm sen Hội An", side: "#192e2b", page: "#edf5f4", focus: 38, water: 0, night: false, mist: false, dark_text: false },
    Scene { key: "mot_cot", place: "Chùa Một Cột, Hà Nội", side: "#192e24", page: "#edf5f1", focus: 38, water: 0, night: false, mist: false, dark_text: false },
    Scene { key: "rung_thong", place: "Rừng thông", side: "#192e25", page: "#edf5f2", focus: 31, water: 0, night: false, mist: true, dark_text: true },
];

/// Ngày thường: mỗi tháng một cảnh Việt Nam.
const MONTHS: [&str; 12] = ["da_lat", "ong_tao", "mung_6", "mot_cot", "rung_thong", "dam_sen", "cau_vang", "mung_7", "chap_25", "chap_24", "mung_4", "hoi_an_dem"];

pub fn find(key: &str) -> Option<&'static Scene> {
    SCENES.iter().find(|s| s.key == key)
}

pub fn of_month(today: &str) -> &'static str {
    let m = today.get(5..7).and_then(|m| m.parse::<usize>().ok()).unwrap_or(1);
    MONTHS[(m.clamp(1, 12)) - 1]
}

/// Tết, mỗi ngày một cảnh: (cảnh, tên ngày, câu chúc, hình rơi). `off` = số ngày tính từ mùng 1; `last` = ngày cuối tháng Chạp (29 hoặc 30).
pub fn of_tet(off: i64, last: i64) -> (&'static str, String, &'static str, &'static str) {
    match off {
        -1 => ("giao_thua", "Đêm giao thừa".into(), "Chào đón năm mới", "phao_hoa"),
        i64::MIN..=-2 => {
            let day = last + 1 + off;
            let label = format!("{day} tháng Chạp");
            match day {
                ..=23 => ("ong_tao", label, "Tiễn Ông Công Ông Táo", "hoa"),
                24 => ("chap_24", label, "Rộn ràng đón Tết", "hoa"),
                25 => ("chap_25", label, "Rộn ràng đón Tết", "hoa"),
                26 => ("chap_26", label, "Chợ Tết đông vui", "li_xi"),
                27 => ("chap_27", label, "Rộn ràng đón Tết", "hoa"),
                28 => ("chap_28", label, "Rộn ràng đón Tết", "li_xi"),
                _ => ("dam_sen", label, "Tất niên sum vầy", "hoa"),
            }
        }
        0 => ("mung_1", "Mùng 1 Tết".into(), "Chúc mừng năm mới", "hoa"),
        1 => ("mung_2", "Mùng 2 Tết".into(), "Xuân về bình an", "li_xi"),
        2 => ("mung_3", "Mùng 3 Tết".into(), "Tết sum vầy", "hoa"),
        3 => ("mung_4", "Mùng 4 Tết".into(), "Tấn tài tấn lộc", "phao_hoa"),
        4 => ("mung_5", "Mùng 5 Tết".into(), "Một năm no đủ", "hoa"),
        5 => ("mung_6", "Mùng 6 Tết".into(), "Khai xuân như ý", "li_xi"),
        _ => ("mung_7", format!("Mùng {} Tết", off + 1), "Cả năm thuận lợi", "hoa"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn canh_nao_cung_co_du_anh() {
        let dir = std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../public/xem/mua/anh"));
        for s in SCENES {
            for tail in ["", "-nho", "-sau"] {
                assert!(dir.join(format!("{}{tail}.webp", s.key)).is_file(), "{}{tail}", s.key);
            }
        }
        let mut names: Vec<_> = SCENES.iter().map(|s| s.name()).collect();
        names.sort_unstable();
        names.dedup();
        assert!(names.len() == SCENES.len() && !names.contains(&""), "tên ảnh phải khác nhau");
        assert!(MONTHS.iter().all(|k| find(k).is_some()));
    }

    #[test]
    fn tet_moi_ngay_mot_canh() {
        let mut keys: Vec<_> = (-7..=6).map(|o| of_tet(o, 29).0).collect();
        assert_eq!((keys[0], keys[6], keys[7]), ("ong_tao", "giao_thua", "mung_1"));
        assert!(keys.iter().all(|k| find(k).is_some()));
        keys.sort_unstable();
        keys.dedup();
        assert_eq!(keys.len(), 14, "không ngày nào trùng cảnh");
        assert_eq!(of_tet(-2, 30).1, "29 tháng Chạp");
    }
}
