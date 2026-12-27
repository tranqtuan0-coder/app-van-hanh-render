//! Biểu đồ thật của PowerPoint và sổ Excel nhỏ đi kèm (bấm "Edit Data" trong PowerPoint là sửa được số).
//! Trục số luôn bắt đầu từ 0 để cột không bị phóng đại.

use std::fmt::Write as _;

use super::hinh::{mau, thoat};
use super::DAU;
use crate::bao_cao::ve::hinh::{BieuDo, KieuBieuDo};

fn cot_chu(i: usize) -> char {
    (b'A' + i as u8) as char
}

/// Mọi chuỗi có trong sổ, theo thứ tự cột: các chuỗi rồi đường trung bình.
fn chuoi_so(b: &BieuDo) -> Vec<(&str, Vec<Option<f64>>)> {
    let mut v: Vec<(&str, Vec<Option<f64>>)> = b.chuoi.iter().map(|c| (c.0.as_str(), c.2.clone())).collect();
    if let Some((ten, _, gt)) = &b.duong {
        v.push((ten, vec![Some(*gt); b.nhan.len()]));
    }
    v
}

pub fn so_tinh(b: &BieuDo) -> Result<Vec<u8>, rust_xlsxwriter::XlsxError> {
    let mut wb = rust_xlsxwriter::Workbook::new();
    let ws = wb.add_worksheet().set_name("Sheet1")?;
    for (i, n) in b.nhan.iter().enumerate() {
        ws.write_string(i as u32 + 1, 0, n)?;
    }
    for (j, (ten, so)) in chuoi_so(b).into_iter().enumerate() {
        ws.write_string(0, j as u16 + 1, ten)?;
        for (i, v) in so.into_iter().enumerate() {
            if let Some(v) = v {
                ws.write_number(i as u32 + 1, j as u16 + 1, v)?;
            }
        }
    }
    wb.save_to_buffer()
}

/// Dấu chấm hàng nghìn ghi thẳng trong định dạng: Office tiếng Anh cũng hiện 64.120, không thành 64,120.
fn dinh_dang(b: &BieuDo) -> &'static str {
    let v: Vec<f64> = b.chuoi.iter().flat_map(|c| &c.2).flatten().copied().collect();
    let max = v.iter().copied().fold(0.0, f64::max);
    if v.iter().any(|v| *v < 0.0) {
        "#,##0"
    } else if max < 100.0 && v.iter().any(|v| v.fract().abs() > 1e-9) {
        "0.0"
    } else if max >= 1e9 {
        r"[>=1000000000]#\.###\.###\.##0;[>=1000000]#\.###\.##0;0"
    } else {
        r"[>=1000000]#\.###\.##0;[>=1000]#\.##0;0"
    }
}

fn chu(co: u32, m: &str, dam: bool) -> String {
    format!(r#"<c:txPr><a:bodyPr/><a:lstStyle/><a:p><a:pPr><a:defRPr sz="{co}" b="{}">{}<a:latin typeface="+mn-lt"/></a:defRPr></a:pPr><a:endParaRPr lang="vi-VN"/></a:p></c:txPr>"#, dam as u8, mau(m))
}

fn mot_chuoi(b: &BieuDo, i: usize, ten: &str, so: &[Option<f64>], kieu: &str, giua: &str, cuoi: &str) -> String {
    let (n, c, dd) = (b.nhan.len(), cot_chu(i + 1), thoat(dinh_dang(b)));
    let nhan: String = b.nhan.iter().enumerate().map(|(k, t)| format!(r#"<c:pt idx="{k}"><c:v>{}</c:v></c:pt>"#, thoat(t))).collect();
    let gt: String = so.iter().enumerate().filter_map(|(k, v)| v.filter(|v| v.is_finite()).map(|v| format!(r#"<c:pt idx="{k}"><c:v>{v}</c:v></c:pt>"#))).collect();
    format!(
        r#"<c:ser><c:idx val="{i}"/><c:order val="{i}"/><c:tx><c:strRef><c:f>Sheet1!${c}$1</c:f><c:strCache><c:ptCount val="1"/><c:pt idx="0"><c:v>{}</c:v></c:pt></c:strCache></c:strRef></c:tx>{kieu}{giua}<c:cat><c:strRef><c:f>Sheet1!$A$2:$A${e}</c:f><c:strCache><c:ptCount val="{n}"/>{nhan}</c:strCache></c:strRef></c:cat><c:val><c:numRef><c:f>Sheet1!${c}$2:${c}${e}</c:f><c:numCache><c:formatCode>{dd}</c:formatCode><c:ptCount val="{n}"/>{gt}</c:numCache></c:numRef></c:val>{cuoi}</c:ser>"#,
        thoat(ten),
        e = n + 1
    )
}

fn nhan_so(hien: bool) -> String {
    format!(r#"<c:showLegendKey val="0"/><c:showVal val="{}"/><c:showCatName val="0"/><c:showSerName val="0"/><c:showPercent val="0"/><c:showBubbleSize val="0"/>"#, hien as u8)
}

pub fn xml(b: &BieuDo) -> String {
    let vien = b.vien.as_ref().map_or("<a:ln><a:noFill/></a:ln>".to_string(), |v| format!(r#"<a:ln w="12700">{}</a:ln>"#, mau(v)));
    let co = (b.co * 100.0) as u32;
    let mut ve = String::new();
    let tron = b.kieu == KieuBieuDo::Tron;
    if tron {
        let Some((ten, _, so)) = b.chuoi.last() else { return String::new() };
        let mut phan = String::new();
        for i in 0..so.len() {
            let m = &b.mau_phan[i % b.mau_phan.len().max(1)];
            let (m, ke) = if m.is_empty() { ("<a:noFill/>".to_string(), "<a:ln><a:noFill/></a:ln>".to_string()) } else { (mau(m), format!(r#"<a:ln w="19050">{}</a:ln>"#, mau(b.vien.as_deref().unwrap_or(&b.mau_nen)))) };
            let _ = write!(phan, r#"<c:dPt><c:idx val="{i}"/><c:bubble3D val="0"/><c:spPr>{}{ke}</c:spPr></c:dPt>"#, m);
        }
        let ser = mot_chuoi(b, 0, ten, so, "", &phan, "");
        let _ = write!(ve, r#"<c:doughnutChart><c:varyColors val="1"/>{ser}<c:dLbls>{}</c:dLbls><c:firstSliceAng val="{}"/><c:holeSize val="60"/></c:doughnutChart>"#, nhan_so(false), if b.nua { 270 } else { 0 });
    } else {
        let duong_net = |m: &str, w: u32| format!(r#"<c:spPr><a:ln w="{w}" cap="rnd">{}<a:round/></a:ln></c:spPr>"#, mau(m));
        let chuoi: String = b
            .chuoi
            .iter()
            .enumerate()
            .map(|(i, (ten, m, so))| match b.kieu {
                KieuBieuDo::Duong => mot_chuoi(b, i, ten, so, &duong_net(m, 31750), r#"<c:marker><c:symbol val="none"/></c:marker>"#, r#"<c:smooth val="0"/>"#),
                KieuBieuDo::Vung => mot_chuoi(b, i, ten, so, &format!("<c:spPr>{}<a:ln><a:noFill/></a:ln></c:spPr>", mau(m)), "", ""),
                _ => {
                    let nhan = if b.so {
                        format!(r#"<c:dLbls><c:numFmt formatCode="{}" sourceLinked="0"/><c:spPr><a:noFill/><a:ln><a:noFill/></a:ln></c:spPr>{}<c:dLblPos val="outEnd"/>{}</c:dLbls>"#, thoat(dinh_dang(b)), chu(co, &b.mau_chu, false), nhan_so(true))
                    } else {
                        String::new()
                    };
                    mot_chuoi(b, i, ten, so, &format!("<c:spPr>{}{vien}</c:spPr>", mau(m)), &format!(r#"<c:invertIfNegative val="0"/>{nhan}"#), "")
                }
            })
            .collect();
        let truc = r#"<c:axId val="111111111"/><c:axId val="222222222"/>"#;
        let _ = match b.kieu {
            KieuBieuDo::Duong => write!(ve, r#"<c:lineChart><c:grouping val="standard"/><c:varyColors val="0"/>{chuoi}<c:marker val="1"/>{truc}</c:lineChart>"#),
            KieuBieuDo::Vung => write!(ve, r#"<c:areaChart><c:grouping val="standard"/><c:varyColors val="0"/>{chuoi}{truc}</c:areaChart>"#),
            k => {
                let (huong, nhom) = (if k == KieuBieuDo::Ngang { "bar" } else { "col" }, if k == KieuBieuDo::CotChong { "stacked" } else { "clustered" });
                let chong = if k == KieuBieuDo::CotChong { r#"<c:overlap val="100"/>"# } else { "" };
                let ho = if b.nhan.len() > 15 { 25 } else { 55 };
                write!(ve, r#"<c:barChart><c:barDir val="{huong}"/><c:grouping val="{nhom}"/><c:varyColors val="0"/>{chuoi}<c:gapWidth val="{ho}"/>{chong}{truc}</c:barChart>"#)
            }
        };
        if let Some((ten, m, gt)) = &b.duong {
            let ser = mot_chuoi(b, b.chuoi.len(), ten, &vec![Some(*gt); b.nhan.len()], &duong_net(m, 19050), r#"<c:marker><c:symbol val="none"/></c:marker>"#, r#"<c:smooth val="0"/>"#);
            let _ = write!(ve, r#"<c:lineChart><c:grouping val="standard"/><c:varyColors val="0"/>{ser}<c:marker val="1"/>{truc}</c:lineChart>"#);
        }
        let ngang = b.kieu == KieuBieuDo::Ngang;
        let am = b.chuoi.iter().flat_map(|c| &c.2).flatten().any(|v| *v < 0.0);
        let buoc = (b.nhan.len() as f64 / 12.0).ceil().max(1.0) as usize;
        let buoc = if ngang || buoc == 1 { String::new() } else { format!(r#"<c:tickLblSkip val="{0}"/><c:tickMarkSkip val="{0}"/>"#, buoc.max(2)) };
        let _ = write!(
            ve,
            r#"<c:catAx><c:axId val="111111111"/><c:scaling><c:orientation val="{}"/></c:scaling><c:delete val="0"/><c:axPos val="{}"/><c:numFmt formatCode="General" sourceLinked="0"/><c:majorTickMark val="none"/><c:minorTickMark val="none"/><c:tickLblPos val="low"/><c:spPr><a:ln w="9525">{}</a:ln></c:spPr>{}<c:crossAx val="222222222"/><c:crosses val="autoZero"/><c:auto val="0"/><c:lblAlgn val="ctr"/><c:lblOffset val="100"/>{buoc}<c:noMultiLvlLbl val="1"/></c:catAx>"#,
            if ngang { "maxMin" } else { "minMax" },
            if ngang { "l" } else { "b" },
            mau(&b.mau_luoi),
            chu(co, &b.mau_mo, false)
        );
        // Đã ghi số trên cột thì ẩn trục số
        let luoi = if b.so { String::new() } else { format!(r#"<c:majorGridlines><c:spPr><a:ln w="9525">{}</a:ln></c:spPr></c:majorGridlines>"#, mau(&b.mau_luoi)) };
        let _ = write!(
            ve,
            r#"<c:valAx><c:axId val="222222222"/><c:scaling><c:orientation val="minMax"/>{}</c:scaling><c:delete val="{}"/><c:axPos val="{}"/>{luoi}<c:numFmt formatCode="{}" sourceLinked="0"/><c:majorTickMark val="none"/><c:minorTickMark val="none"/><c:tickLblPos val="nextTo"/><c:spPr><a:ln><a:noFill/></a:ln></c:spPr>{}<c:crossAx val="111111111"/><c:crosses val="autoZero"/><c:crossBetween val="{}"/>{}</c:valAx>"#,
            if am { "" } else { r#"<c:min val="0"/>"# },
            b.so as u8,
            if ngang { "t" } else { "l" },
            thoat(dinh_dang(b)),
            chu(co, &b.mau_mo, false),
            if b.kieu == KieuBieuDo::Vung { "midCat" } else { "between" },
            if b.nguyen_nho() { r#"<c:majorUnit val="1"/>"# } else { "" }
        );
    }
    let giai = if b.chu_giai { format!(r#"<c:legend><c:legendPos val="t"/><c:overlay val="0"/>{}</c:legend>"#, chu(co + 100, &b.mau_chu, false)) } else { String::new() };
    format!(
        r#"{DAU}<c:chartSpace xmlns:c="http://schemas.openxmlformats.org/drawingml/2006/chart" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships"><c:date1904 val="0"/><c:roundedCorners val="0"/><c:chart><c:autoTitleDeleted val="1"/><c:plotArea><c:layout/>{ve}<c:spPr><a:noFill/></c:spPr></c:plotArea>{giai}<c:plotVisOnly val="1"/><c:dispBlanksAs val="gap"/></c:chart><c:spPr><a:noFill/><a:ln><a:noFill/></a:ln></c:spPr>{}<c:externalData r:id="rId1"><c:autoUpdate val="0"/></c:externalData></c:chartSpace>"#,
        chu(co, &b.mau_chu, false)
    )
}
