//! Viết số kiểu Việt Nam.

/// Số kiểu Việt Nam, tối đa `le` chữ số lẻ: 1.234,5
pub fn viet(v: f64, le: usize) -> String {
    let nhan = 10f64.powi(le as i32);
    let v = (v * nhan).round() / nhan;
    let t = format!("{:.le$}", v.abs());
    let (n, l) = t.split_once('.').unwrap_or((&t, ""));
    let mut ra = crate::components::format::fmt_int(n.parse().unwrap_or(0));
    let l = l.trim_end_matches('0');
    if !l.is_empty() {
        ra = format!("{ra},{l}");
    }
    if v < 0.0 { format!("-{ra}") } else { ra }
}

/// Số lớn thì không cần số lẻ.
pub fn viet_gon(v: f64) -> String {
    viet(v, if v.abs() >= 1000.0 { 0 } else if v.abs() >= 100.0 { 1 } else { 2 })
}
