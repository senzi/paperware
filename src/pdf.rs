use super::*;
use lopdf::{Document, Object, Stream, dictionary};
use qrcode::{Color, EcLevel, QrCode};
use std::fmt::Write as _;
use ttf_parser::{Face, OutlineBuilder};
const MM: f32 = 72. / 25.4;
const BLUE: &str = "0.055 0.19 0.65";
const INK: &str = "0.045 0.055 0.085";
const WHITE: &str = "1 1 1";

// Coordinates in mm from top left. Convert font outlines to vector paths so a
// printed card does not depend on the recipient having Chinese fonts.
struct Pen {
    ops: String,
    x: f32,
    y: f32,
}
impl OutlineBuilder for Pen {
    fn move_to(&mut self, x: f32, y: f32) {
        self.x = x;
        self.y = y;
        writeln!(self.ops, "{x} {y} m").unwrap();
    }
    fn line_to(&mut self, x: f32, y: f32) {
        self.x = x;
        self.y = y;
        writeln!(self.ops, "{x} {y} l").unwrap();
    }
    fn quad_to(&mut self, a: f32, b: f32, x: f32, y: f32) {
        self.curve_to(
            (self.x + 2. * a) / 3.,
            (self.y + 2. * b) / 3.,
            (x + 2. * a) / 3.,
            (y + 2. * b) / 3.,
            x,
            y,
        )
    }
    fn curve_to(&mut self, a: f32, b: f32, c: f32, d: f32, x: f32, y: f32) {
        self.x = x;
        self.y = y;
        writeln!(self.ops, "{a} {b} {c} {d} {x} {y} c").unwrap();
    }
    fn close(&mut self) {
        self.ops.push_str("h\n");
    }
}
struct Sheet<'a> {
    s: String,
    font: &'a Face<'a>,
}
impl<'a> Sheet<'a> {
    fn new(font: &'a Face) -> Self {
        Self {
            s: format!("{MM} 0 0 -{MM} 0 {} cm\n", 297. * MM),
            font,
        }
    }
    fn rect(&mut self, x: f32, y: f32, w: f32, h: f32, color: &str) {
        writeln!(self.s, "{color} rg {x} {y} {w} {h} re f").unwrap()
    }
    fn text(&mut self, x: f32, y: f32, size: f32, font: &str, t: &str, c: &str) {
        writeln!(
            self.s,
            "{c} rg BT /{font} {size} Tf 1 0 0 -1 {x} {y} Tm <{}> Tj ET",
            hex::encode(t)
        )
        .unwrap()
    }
    fn label(&mut self, x: f32, y: f32, size: f32, t: &str, c: &str) {
        self.text(x, y, size, "M", t, c)
    }
    fn title(&mut self, mut x: f32, y: f32, size: f32, max: f32, t: &str, c: &str) {
        let f = self.font;
        let glyphs: Vec<_> = t
            .chars()
            .map(|ch| f.glyph_index(ch).unwrap_or_default())
            .collect();
        let advance = |id| f.glyph_hor_advance(id).unwrap_or_default() as f32;
        let width: f32 = glyphs.iter().copied().map(advance).sum();
        let k = (size / f.units_per_em() as f32).min(max / width.max(1.));
        for id in glyphs {
            let mut pen = Pen {
                ops: String::new(),
                x: 0.,
                y: 0.,
            };
            f.outline_glyph(id, &mut pen);
            writeln!(self.s, "q {c} rg {k} 0 0 -{k} {x} {y} cm {} f Q", pen.ops).unwrap();
            x += advance(id) * k;
        }
    }
    fn logo(&mut self, x: f32, y: f32, c: &str) {
        for (i, b) in [1, 1, 1, 1, 0, 1, 1, 1, 1, 1, 0, 0].iter().enumerate() {
            if *b == 1 {
                self.rect(
                    x + (i % 3) as f32 * 1.65,
                    y + (i / 3) as f32 * 1.65,
                    1.35,
                    1.35,
                    c,
                )
            }
        }
        self.text(x + 6.5, y + 5.7, 6.4, "B", "Paperware", c);
    }
    fn grid(&mut self, img: &GrayImage) {
        let w = img.width() as f32 * 25.4 / 600.;
        let h = img.height() as f32 * 25.4 / 600.;
        let x = (210. - w) / 2.;
        writeln!(self.s, "q {w} 0 0 -{h} {x} {} cm /Grid Do Q", 21. + h).unwrap();
    }
}
fn pdf(pages: Vec<(String, Option<GrayImage>)>) -> Result<Vec<u8>> {
    let mut doc = Document::with_version("1.5");
    let root = doc.new_object_id();
    let font = |name: &str| dictionary! {"Type"=>"Font","Subtype"=>"Type1","BaseFont"=>name};
    let b = doc.add_object(font("Helvetica-Bold"));
    let m = doc.add_object(font("Courier-Bold"));
    let mut kids: Vec<Object> = vec![];
    for (ops, img) in pages {
        let mut resources = dictionary! {"Font"=>dictionary!{"B"=>b,"M"=>m}};
        if let Some(img) = img {
            let mut pixels = Vec::new();
            for row in img.rows() {
                let mut val = 0;
                for (i, p) in row.enumerate() {
                    val = (val << 1) | u8::from(p[0] > 127);
                    if i % 8 == 7 {
                        pixels.push(val);
                        val = 0;
                    }
                }
                if img.width() % 8 != 0 {
                    pixels.push(val << (8 - img.width() % 8));
                }
            }
            let mut stream = Stream::new(
                dictionary! {"Type"=>"XObject","Subtype"=>"Image","Width"=>img.width() as i64,"Height"=>img.height() as i64,"ColorSpace"=>"DeviceGray","BitsPerComponent"=>1,"Interpolate"=>false},
                pixels,
            );
            stream.compress()?;
            resources.set("XObject", dictionary! {"Grid"=>doc.add_object(stream)});
        }
        // Keep our top-left millimetre transform local to the page drawing.
        let mut content = Stream::new(dictionary! {}, format!("q\n{ops}\nQ\n").into_bytes());
        content.compress()?;
        let id = doc.add_object(content);
        kids.push(doc.add_object(dictionary!{"Type"=>"Page","Parent"=>root,"Resources"=>resources,"MediaBox"=>vec![0.into(),0.into(),(210.*MM).into(),(297.*MM).into()],"Contents"=>id}).into());
    }
    doc.objects.insert(
        root,
        dictionary! {"Type"=>"Pages","Count"=>kids.len() as i64,"Kids"=>kids}.into(),
    );
    let catalog=doc.add_object(dictionary!{"Type"=>"Catalog","Pages"=>root,"ViewerPreferences"=>dictionary!{"PrintScaling"=>"None"}});
    doc.trailer.set("Root", catalog);
    let mut bytes = Vec::new();
    doc.save_to(&mut bytes)?;
    Ok(bytes)
}
const SPEC: &str = include_str!("../assets/recovery-qr.txt");
fn qr_square(a: &mut Sheet, x: f32, y: f32, side: f32, text: &str) -> Result<()> {
    let qr = QrCode::with_error_correction_level(text, EcLevel::Q)?;
    let n = qr.width();
    let step = side / (n + 8) as f32;
    a.rect(x, y, side, side, WHITE);
    // One filled path for all dark runs, avoiding hairlines between adjacent modules.
    a.s.push_str("0 g\n");
    for j in 0..n {
        let mut i = 0;
        while i < n {
            if qr[(i, j)] == Color::Light {
                i += 1;
                continue;
            }
            let first = i;
            while i < n && qr[(i, j)] == Color::Dark {
                i += 1;
            }
            writeln!(
                a.s,
                "{:.4} {:.4} {:.4} {:.4} re",
                x + (first + 4) as f32 * step,
                y + (j + 4) as f32 * step,
                (i - first) as f32 * step,
                step
            )
            .unwrap();
        }
    }
    a.s.push_str("f\n");
    Ok(())
}

fn card_page(
    font: &Face,
    title: &str,
    id: &str,
    text: &str,
    count: usize,
    scan_dpi: u32,
) -> Result<String> {
    let mut a = Sheet::new(font);
    const SKY: &str = "0.70 0.88 1";
    const PALE: &str = "0.938 0.957 1";
    const NAVY: &str = "0.045 0.095 0.245";
    a.rect(9., 8., 192., 132., NAVY);
    a.rect(9., 8., 192., 27., BLUE);
    // Orbital engraving clipped to the masthead.
    a.s.push_str("q 80 8 121 27 re W n 0.48 0.74 1 RG 0.17 w\n");
    for i in 0..9 {
        let y = 7. + i as f32 * 1.55;
        writeln!(
            a.s,
            "94 {} m 119 {} 151 {} 177 {} c 202 {} 171 {} 131 {} c S",
            y + 34.,
            y + 19.,
            y - 3.,
            y - 3.,
            y - 3.,
            y + 16.,
            y + 22.
        )
        .unwrap();
    }
    a.s.push_str("Q\n");
    for (x, y, r) in [
        (125., 16., 1.3),
        (136., 27., 0.8),
        (162., 14., 1.8),
        (172., 29., 1.),
        (115., 27., 0.6),
        (188., 15., 0.7),
    ] {
        writeln!(a.s,"q 1 g 1 0 0 1 {x} {y} cm {r} 0 0 {r} 0 0 cm 0 -1 m .18 -.18 l 1 0 l .18 .18 l 0 1 l -.18 .18 l -1 0 l -.18 -.18 l f Q").unwrap();
    }
    a.logo(15., 12., WHITE);
    a.label(60., 17., 3., "/  RECOVERY CARD", SKY);
    a.title(15., 30., 8.2, 88., title, WHITE);
    a.label(181., 30., 3.5, "PWR1", WHITE);
    a.rect(9.35, 35., 191.3, 94., WHITE);
    a.rect(9.35, 35., 105.65, 94., PALE);
    a.rect(15., 41., 10., 6., BLUE);
    a.label(17.8, 45.4, 3.6, "01", WHITE);
    a.title(28., 46., 4.6, 39., "恢复密钥", NAVY);
    a.label(81., 45.5, 3., "PRIVATE KEY", BLUE);
    a.rect(121., 41., 10., 6., NAVY);
    a.label(123.8, 45.4, 3.6, "02", WHITE);
    a.title(134., 46., 4.6, 30., "恢复算法", NAVY);
    a.label(173., 45.5, 3., "PUBLIC SPEC", NAVY);
    qr_square(&mut a, 15., 51., 46., text)?;
    qr_square(&mut a, 124., 49., 68., SPEC)?;
    a.title(65., 58., 3.7, 46., "用 Paperware 恢复", BLUE);
    for (j, line) in [
        format!("以 {scan_dpi} dpi 扫描本卡"),
        format!("和全部 {count} 张数据页。"),
        "导入扫描图，核对编号，".into(),
        "保存 HTML 文件。".into(),
    ]
    .iter()
    .enumerate()
    {
        a.title(65., 67. + j as f32 * 6., 3.35, 46., line, NAVY);
    }
    a.rect(65., 89., 43., 0.22, BLUE);
    a.title(65., 95., 3.05, 44., "请与数据页分开保管", BLUE);
    a.title(15., 104., 3.2, 94., "手动录入  /  含末尾四位校验码", BLUE);
    a.rect(15., 107., 94., 11., WHITE);
    a.label(17., 114., 4.25, text.rsplit('/').next().unwrap(), NAVY);
    a.title(
        15.,
        124.,
        3.1,
        94.,
        "左码和文字均含密钥，请勿拍照分享。",
        NAVY,
    );
    a.title(
        123.,
        124.,
        3.12,
        72.,
        "扫码读取英文伪代码，可单独分享。",
        NAVY,
    );
    a.label(15., 136., 3.35, &format!("ID  {id}"), WHITE);
    a.label(
        124.,
        136.,
        3.15,
        &format!("{count:02} DISC   /   {scan_dpi} DPI   /   V0.1"),
        SKY,
    );
    for x in (9..201).step_by(3) {
        a.rect(x as f32, 148., 1.5, 0.2, INK);
    }
    a.label(9., 153., 2.6, "CUT HERE   /   210 x 148 mm", INK);
    a.title(126., 154., 3., 75., "按实际尺寸打印，沿虚线裁切。", INK);
    Ok(a.s)
}

// Reprint against an authenticated package without creating a new key or ID.
pub fn reprint(input: &str, old_card: &str, dpi: &str, out: &str) -> Result<()> {
    let layout = Layout::new(dpi)?;
    let p = read(input, MAX)?;
    let text = read_card(old_card)?;
    let (name, _) = package::open(&p, &text)?;
    let title = Path::new(&name)
        .file_stem()
        .and_then(|s| s.to_str())
        .context("title")?;
    let count = p.len().next_multiple_of(16).div_ceil(layout.cap());
    ensure!(count <= 2, "wrong density for package");
    let data = fs::read(Path::new(&env::var("WINDIR")?).join("Fonts/msyh.ttc"))?;
    let font = Face::parse(&data, 0).map_err(|_| anyhow::anyhow!("Microsoft YaHei unavailable"))?;
    let sheet = card_page(
        &font,
        title,
        &hex::encode(&p[4..20]),
        text.trim_end(),
        count,
        if layout.pitch >= 6 { 300 } else { 600 },
    )?;
    save(out, &pdf(vec![(sheet, None)])?)
}
pub fn issue(input: &str, folder: &str, dpi: &str) -> Result<()> {
    let layout = Layout::new(dpi)?;
    let scan_dpi = if layout.pitch >= 6 { 300 } else { 600 };
    let (id, p, text) = package::make(input)?;
    let title = Path::new(input)
        .file_stem()
        .and_then(|s| s.to_str())
        .context("title")?;
    let images = layout.pages(p, &format!("{id}.pwr"))?;
    let count = images.len();
    let data = fs::read(Path::new(&env::var("WINDIR")?).join("Fonts/msyh.ttc"))?;
    let font = Face::parse(&data, 0).map_err(|_| anyhow::anyhow!("Microsoft YaHei unavailable"))?;
    let mut sheets = vec![];
    for (i, img) in images.into_iter().enumerate() {
        let mut a = Sheet::new(&font);
        a.logo(10., 7., INK);
        a.title(54., 12.6, 5., 103., title, INK);
        a.label(
            10.,
            18.,
            2.9,
            &format!("PWR1   /   ID {id}    /    {dpi} DOTS/IN    /    1:5"),
            INK,
        );
        a.rect(160., 6., 40., 12., INK);
        a.text(
            164.,
            14.,
            4.7,
            "B",
            &format!("DISC {:02}/{count:02}", i + 1),
            WHITE,
        );
        a.grid(&img);
        a.rect(10., 279., 190., 0.35, INK);
        a.label(
            10.,
            285.,
            3.2,
            &format!("PAPERWARE 0.1   /   {scan_dpi} DPI   /   100%"),
            INK,
        );
        a.title(
            10.,
            290.,
            3.,
            125.,
            &format!("按实际尺寸单面打印，关闭缩放。以 {scan_dpi} dpi 灰度扫描，保存 PNG。"),
            INK,
        );
        a.rect(150., 288., 50., 0.3, INK);
        for i in 0..=10 {
            a.rect(
                150. + 5. * i as f32 - 0.12,
                288.,
                0.24,
                if i % 5 == 0 { 2.5 } else { 1.3 },
                INK,
            )
        }
        a.label(170., 286., 2.8, "50 mm", INK);
        sheets.push((a.s, Some(img)));
    }
    let card = pdf(vec![(
        card_page(&font, title, &id, &text, count, scan_dpi)?,
        None,
    )])?;
    let data = pdf(sheets)?;
    let dir = Path::new(folder);
    fs::create_dir(dir)?;
    save(dir.join("key-card.pdf"), &card)?;
    save(dir.join("data.pdf"), &data)
}
pub fn read_card(path: &str) -> Result<String> {
    if path.ends_with(".card") {
        return Ok(String::from_utf8(read(path, 512)?)?);
    }
    let img = image::DynamicImage::ImageLuma8(image_file(path)?);
    // Resampling can merge the finder pattern on a printed card. Retry on
    // other pixel grids before rejecting it. Ignore the public spec QR.
    let longest = img.width().max(img.height());
    for edge in [1900, 1280, 2400, 3200] {
        let gray = if longest <= edge {
            img.to_luma8()
        } else {
            img.thumbnail(edge, edge).into_luma8()
        };
        let mut prepared = rqrr::PreparedImage::prepare(gray);
        for grid in prepared.detect_grids() {
            if let Ok((_, s)) = grid.decode() {
                if s.starts_with("PWR1/") {
                    return Ok(s);
                }
            }
        }
        if longest <= edge {
            break;
        }
    }
    bail!("no PWR1 QR found")
}
