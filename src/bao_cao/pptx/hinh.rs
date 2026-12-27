//! Hình, chữ, bảng → XML của PowerPoint.

use std::fmt::Write as _;

use crate::bao_cao::ve::hinh::*;

pub fn emu(v: f64) -> i64 {
    (v * 914400.0).round() as i64
}

pub fn thoat(s: &str) -> String {
    let mut ra = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => ra.push_str("&amp;"),
            '<' => ra.push_str("&lt;"),
            '>' => ra.push_str("&gt;"),
            '"' => ra.push_str("&quot;"),
            // Ký tự điều khiển không được có trong XML
            c if (c as u32) < 0x20 && !matches!(c, '\t' | '\n' | '\r') || matches!(c as u32, 0xFFFE | 0xFFFF) => {}
            c => ra.push(c),
        }
    }
    ra
}

pub fn mau(m: &str) -> String {
    format!(r#"<a:solidFill><a:srgbClr val="{m}"/></a:solidFill>"#)
}

fn net(v: &Option<(String, f64)>, them: &str) -> String {
    match v {
        Some((m, d)) => format!(r#"<a:ln w="{}">{}{them}</a:ln>"#, (d * 12700.0).round() as i64, mau(m)),
        None => "<a:ln><a:noFill/></a:ln>".into(),
    }
}

fn vi_tri(o: &Khung, the: &str) -> String {
    format!(r#"<{the}:xfrm><a:off x="{}" y="{}"/><a:ext cx="{}" cy="{}"/></{the}:xfrm>"#, emu(o.x), emu(o.y), emu(o.w), emu(o.h))
}

fn canh(c: Can) -> &'static str {
    match c {
        Can::Trai => "l",
        Can::Giua => "ctr",
        Can::Phai => "r",
    }
}

fn neo(d: Doc) -> &'static str {
    match d {
        Doc::Tren => "t",
        Doc::Giua => "ctr",
        Doc::Duoi => "b",
    }
}

fn chay(d: &Doan, day_du: bool) -> String {
    let kieu = if day_du { format!(r#"<a:rPr lang="vi-VN" sz="{}" b="{}" dirty="0">{}</a:rPr>"#, (d.co * 100.0).round() as i64, d.dam as u8, mau(&d.mau)) } else { r#"<a:rPr lang="vi-VN" dirty="0"/>"#.into() };
    format!("<a:r>{kieu}<a:t>{}</a:t></a:r>", thoat(&d.chu))
}

#[derive(Default)]
pub struct Ve {
    id: u32,
}

impl Ve {
    fn ma(&mut self) -> u32 {
        self.id = self.id.max(1) + 1;
        self.id
    }

    pub fn cac_hinh(&mut self, h: &[Hinh]) -> String {
        h.iter().map(|x| self.mot_hinh(x)).collect()
    }

    fn khoi(&mut self, ten: &str, o: &Khung, dang: &str, nen: String, vien: &Option<(String, f64)>, them: &str) -> String {
        let id = self.ma();
        format!(
            r#"<p:sp><p:nvSpPr><p:cNvPr id="{id}" name="{ten} {id}"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr><p:spPr>{}{dang}{nen}{}{them}</p:spPr></p:sp>"#,
            vi_tri(o, "a"),
            net(vien, "")
        )
    }

    pub fn mot_hinh(&mut self, h: &Hinh) -> String {
        match h {
            Hinh::O { o, nen, vien, bo, bong } => {
                let dang = if *bo > 0.0 {
                    let a = (bo / o.w.min(o.h).max(0.01) * 100000.0).min(50000.0).round() as i64;
                    format!(r#"<a:prstGeom prst="roundRect"><a:avLst><a:gd name="adj" fmla="val {a}"/></a:avLst></a:prstGeom>"#)
                } else {
                    r#"<a:prstGeom prst="rect"><a:avLst/></a:prstGeom>"#.into()
                };
                let nen = match nen {
                    None => "<a:noFill/>".into(),
                    Some(Nen::Mau(m)) => mau(m),
                    Some(Nen::Chuyen(ds, goc)) => {
                        let n = ds.len().saturating_sub(1).max(1);
                        let moc: String = ds.iter().enumerate().map(|(i, m)| format!(r#"<a:gs pos="{}"><a:srgbClr val="{m}"/></a:gs>"#, i * 100000 / n)).collect();
                        format!(r#"<a:gradFill rotWithShape="1"><a:gsLst>{moc}</a:gsLst><a:lin ang="{}" scaled="0"/></a:gradFill>"#, goc * 60000)
                    }
                };
                let bong = if *bong { r#"<a:effectLst><a:outerShdw blurRad="76200" dist="25400" dir="5400000" algn="t" rotWithShape="0"><a:srgbClr val="000000"><a:alpha val="16000"/></a:srgbClr></a:outerShdw></a:effectLst>"# } else { "" };
                self.khoi("Khối", o, &dang, nen, vien, bong)
            }
            Hinh::Elip { o, nen, vien } => self.khoi("Vòng", o, r#"<a:prstGeom prst="ellipse"><a:avLst/></a:prstGeom>"#, nen.as_ref().map_or("<a:noFill/>".into(), |m| mau(m)), vien, ""),
            Hinh::Net { o, mau: m, day, mui } => {
                let id = self.ma();
                let them = if *mui { r#"<a:tailEnd type="triangle"/>"# } else { "" };
                format!(
                    r#"<p:cxnSp><p:nvCxnSpPr><p:cNvPr id="{id}" name="Nét {id}"/><p:cNvCxnSpPr/><p:nvPr/></p:nvCxnSpPr><p:spPr>{}<a:prstGeom prst="line"><a:avLst/></a:prstGeom>{}</p:spPr></p:cxnSp>"#,
                    vi_tri(o, "a"),
                    net(&Some((m.clone(), *day)), them)
                )
            }
            Hinh::Chu(c) => {
                let id = self.ma();
                format!(
                    r#"<p:sp><p:nvSpPr><p:cNvPr id="{id}" name="Chữ {id}"/><p:cNvSpPr txBox="1"/><p:nvPr/></p:nvSpPr><p:spPr>{}<a:prstGeom prst="rect"><a:avLst/></a:prstGeom><a:noFill/></p:spPr><p:txBody>{}<a:lstStyle/>{}</p:txBody></p:sp>"#,
                    vi_tri(&c.o, "a"),
                    than_chu(c.doc),
                    cac_doan(c, true)
                )
            }
            Hinh::Bang(b) => self.bang(b),
            Hinh::BieuDo(_) | Hinh::Anh(_) => String::new(),
        }
    }

    /// Tiêu đề, dòng phụ, số trang. `mau_san` = ghi vào bố cục (kèm chỗ, cỡ, màu); trên slide chỉ ghi chữ.
    pub fn o_san(&mut self, c: &Chu, mau_san: bool) -> String {
        let id = self.ma();
        let (ph, ten, moi) = match c.vai {
            VaiTro::TieuDe => (r#"type="title""#, "Tiêu đề", "Tiêu đề"),
            VaiTro::Phu => (r#"type="body" idx="1""#, "Dòng phụ", "Dòng phụ"),
            _ => (r#"type="sldNum" sz="quarter" idx="12""#, "Số trang", "‹#›"),
        };
        let d = &c.doan[0];
        let dau = format!(r#"<p:sp><p:nvSpPr><p:cNvPr id="{id}" name="{ten}"/><p:cNvSpPr><a:spLocks noGrp="1"/></p:cNvSpPr><p:nvPr><p:ph {ph}/></p:nvPr></p:nvSpPr>"#);
        let so_trang = |chu: &str| format!(r#"<a:p><a:fld id="{{B6F15528-21DE-4FAA-801E-634DDDAF4B2B}}" type="slidenum"><a:rPr lang="vi-VN"/><a:t>{}</a:t></a:fld></a:p>"#, thoat(chu));
        if mau_san {
            let kieu = format!(r#"<a:lstStyle><a:lvl1pPr marL="0" indent="0" algn="{}"><a:buNone/><a:defRPr sz="{}" b="{}">{}</a:defRPr></a:lvl1pPr></a:lstStyle>"#, canh(c.can), (d.co * 100.0).round() as i64, d.dam as u8, mau(&d.mau));
            let nd = if c.vai == VaiTro::SoTrang { so_trang(moi) } else { format!(r#"<a:p><a:r><a:rPr lang="vi-VN"/><a:t>{moi}</a:t></a:r></a:p>"#) };
            return format!(r#"{dau}<p:spPr>{}<a:prstGeom prst="rect"><a:avLst/></a:prstGeom></p:spPr><p:txBody>{}{kieu}{nd}</p:txBody></p:sp>"#, vi_tri(&c.o, "a"), than_chu(c.doc));
        }
        let nd = match c.vai {
            VaiTro::SoTrang => so_trang(&d.chu),
            _ => format!("<a:p>{}</a:p>", chay(d, false)),
        };
        format!("{dau}<p:spPr/><p:txBody><a:bodyPr/><a:lstStyle/>{nd}</p:txBody></p:sp>")
    }

    pub fn anh(&mut self, a: &AnhVe, rid: &str) -> String {
        let id = self.ma();
        let (x, y) = a.cat();
        let pt = |v: f64| (v * 100000.0).round() as i64;
        format!(
            r#"<p:pic><p:nvPicPr><p:cNvPr id="{id}" name="Ảnh {id}" descr="{}"/><p:cNvPicPr><a:picLocks noChangeAspect="1"/></p:cNvPicPr><p:nvPr/></p:nvPicPr><p:blipFill><a:blip r:embed="{rid}"/><a:srcRect l="{l}" t="{t}" r="{l}" b="{t}"/><a:stretch><a:fillRect/></a:stretch></p:blipFill><p:spPr>{}<a:prstGeom prst="rect"><a:avLst/></a:prstGeom></p:spPr></p:pic>"#,
            thoat(&a.mo_ta),
            vi_tri(&a.o, "a"),
            l = pt(x),
            t = pt(y)
        )
    }

    pub fn khung_bieu_do(&mut self, b: &BieuDo, rid: &str) -> String {
        let id = self.ma();
        format!(
            r#"<p:graphicFrame><p:nvGraphicFramePr><p:cNvPr id="{id}" name="Biểu đồ {id}" descr="{}"/><p:cNvGraphicFramePr/><p:nvPr/></p:nvGraphicFramePr>{}<a:graphic><a:graphicData uri="http://schemas.openxmlformats.org/drawingml/2006/chart"><c:chart xmlns:c="http://schemas.openxmlformats.org/drawingml/2006/chart" r:id="{rid}"/></a:graphicData></a:graphic></p:graphicFrame>"#,
            thoat(&b.mo_ta),
            vi_tri(&b.o, "p")
        )
    }

    fn bang(&mut self, b: &BangVe) -> String {
        let id = self.ma();
        let cot: String = b.cot.iter().map(|w| format!(r#"<a:gridCol w="{}"/>"#, emu(*w))).collect();
        let ke = |t: &str, co: bool| if co { format!(r#"<a:{t} w="9525">{}</a:{t}>"#, mau(&b.mau_vien)) } else { format!(r#"<a:{t} w="0"><a:noFill/></a:{t}>"#) };
        let mut dong = String::new();
        for r in &b.dong {
            let _ = write!(dong, r#"<a:tr h="{}">"#, emu(b.cao));
            for o in r {
                let d = Doan { chu: o.chu.clone(), co: b.co, dam: o.dam, mau: o.mau.clone(), cham: false };
                let nen = o.nen.as_ref().map_or("<a:noFill/>".into(), |m| mau(m));
                let _ = write!(
                    dong,
                    r#"<a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:pPr algn="{}"/>{}</a:p></a:txBody><a:tcPr marL="{m}" marR="{m}" marT="36576" marB="36576" anchor="ctr">{}{}{}{}{nen}</a:tcPr></a:tc>"#,
                    canh(o.can),
                    chay(&d, true),
                    ke("lnL", b.vien_du),
                    ke("lnR", b.vien_du),
                    ke("lnT", b.vien_du),
                    ke("lnB", true),
                    m = emu(0.12)
                );
            }
            dong += "</a:tr>";
        }
        format!(
            r#"<p:graphicFrame><p:nvGraphicFramePr><p:cNvPr id="{id}" name="Bảng {id}"/><p:cNvGraphicFramePr><a:graphicFrameLocks noGrp="1"/></p:cNvGraphicFramePr><p:nvPr/></p:nvGraphicFramePr>{}<a:graphic><a:graphicData uri="http://schemas.openxmlformats.org/drawingml/2006/table"><a:tbl><a:tblPr firstRow="1"/><a:tblGrid>{cot}</a:tblGrid>{dong}</a:tbl></a:graphicData></a:graphic></p:graphicFrame>"#,
            vi_tri(&b.o, "p")
        )
    }
}

fn than_chu(d: Doc) -> String {
    format!(r#"<a:bodyPr wrap="square" lIns="0" tIns="0" rIns="0" bIns="0" anchor="{}"><a:noAutofit/></a:bodyPr>"#, neo(d))
}

fn cac_doan(c: &Chu, day_du: bool) -> String {
    c.doan
        .iter()
        .map(|d| {
            let kieu = if d.cham {
                format!(r#"<a:pPr marL="228600" indent="-228600" algn="{}"><a:spcAft><a:spcPts val="600"/></a:spcAft><a:buFont typeface="Arial"/><a:buChar char="&#8226;"/></a:pPr>"#, canh(c.can))
            } else {
                format!(r#"<a:pPr algn="{}"/>"#, canh(c.can))
            };
            format!("<a:p>{kieu}{}</a:p>", chay(d, day_du))
        })
        .collect()
}
