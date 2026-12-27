mod package;
mod pdf;
use anyhow::{Context, Result, bail, ensure};
use image::{GrayImage, imageops::flip_vertical_in_place};
use std::{
    env,
    ffi::CString,
    fs,
    io::{Read, Write},
    path::Path,
};
const MAX: usize = 351000;
#[derive(Clone, Copy)]
struct Layout {
    pitch: usize,
    nx: usize,
    ny: usize,
}
impl Layout {
    fn new(dpi: &str) -> Result<Self> {
        let (pitch, nx, ny) = match dpi {
            "75" => (8, 15, 20),
            "100" => (6, 20, 27),
            "150" => (4, 31, 42),
            "200" => (3, 42, 56),
            _ => bail!("choose 75, 100, 150 or 200"),
        };
        Ok(Self { pitch, nx, ny })
    }
    fn cap(self) -> usize {
        (self.nx * self.ny - 7) / 6 * 450
    }
    fn pages(self, mut src: Vec<u8>, name: &str) -> Result<Vec<GrayImage>> {
        let len = src.len();
        ensure!(len > 0, "empty input");
        let limit = self.cap() * 2 / 16 * 16;
        ensure!(
            len <= limit,
            "reduce package by {} bytes to fit two pages",
            len - limit
        );
        src.resize(len.next_multiple_of(16), 0);
        let name = CString::new(name)?;
        ensure!(
            name.as_bytes().len() < 64 && name.as_bytes().is_ascii(),
            "use an ASCII basename under 64 bytes"
        );
        let gap = if self.pitch >= 6 { 2 } else { 1 };
        let size = |n| (35 * n + 33) * self.pitch - gap;
        let width = size(self.nx).next_multiple_of(4);
        let mut images = Vec::new();
        for page in 0..src.len().div_ceil(self.cap()) {
            let mut buf = vec![0; width * size(self.ny)];
            // All presets reserve the whole grid, its border and 4-byte DIB row alignment.
            let h = unsafe {
                render(
                    src.as_mut_ptr(),
                    len as i32,
                    name.as_ptr(),
                    page as i32,
                    buf.as_mut_ptr(),
                    self.pitch as i32,
                    self.nx as i32,
                    self.ny as i32,
                    width as i32,
                )
            };
            buf.truncate(width * h as usize);
            let mut img =
                GrayImage::from_raw(width as u32, h as u32, buf).context("invalid grid height")?;
            flip_vertical_in_place(&mut img);
            images.push(img);
        }
        println!(
            "bytes={len} padded={} capacity={} pages={}",
            src.len(),
            self.cap(),
            images.len()
        );
        Ok(images)
    }
}
unsafe extern "C" {
    fn render(
        src: *mut u8,
        len: i32,
        name: *const i8,
        page: i32,
        dst: *mut u8,
        pitch: i32,
        nx: i32,
        ny: i32,
        width: i32,
    ) -> i32;
    fn scan(data: *mut u8, w: i32, h: i32) -> i32;
    fn collect(out: *mut u8, limit: i32) -> i32;
}
fn save(path: impl AsRef<Path>, data: &[u8]) -> Result<()> {
    let mut f = fs::File::create_new(path)?;
    f.write_all(data)?;
    Ok(())
}
fn read(path: &str, limit: usize) -> Result<Vec<u8>> {
    let mut data = Vec::new();
    fs::File::open(path)?
        .take(limit as u64 + 1)
        .read_to_end(&mut data)?;
    ensure!(data.len() <= limit, "input too large");
    Ok(data)
}
fn encode(input: &str, folder: &str, dpi: &str) -> Result<()> {
    let pages = Layout::new(dpi)?.pages(
        read(input, MAX)?,
        Path::new(input)
            .file_name()
            .and_then(|s| s.to_str())
            .context("filename")?,
    )?;
    fs::create_dir(folder)?;
    for (i, img) in pages.iter().enumerate() {
        img.save(Path::new(folder).join(format!("{}.bmp", i + 1)))?;
    }
    Ok(())
}
fn image_file(path: &str) -> Result<GrayImage> {
    let decoder = image::ImageReader::open(path)?
        .with_guessed_format()?
        .into_decoder()?;
    let (w, h) = image::ImageDecoder::dimensions(&decoder);
    ensure!(
        (128..=8000).contains(&w) && (128..=8000).contains(&h),
        "unsupported dimensions"
    );
    Ok(image::DynamicImage::from_decoder(decoder)?.into_luma8())
}
fn decode(inputs: &[String]) -> Result<Vec<u8>> {
    // One native session per process. Do not decode concurrently.
    for path in inputs {
        let mut img = image_file(path)?;
        let (w, h) = img.dimensions();
        ensure!(w >= 512 && h >= 400, "small data image");
        flip_vertical_in_place(&mut img);
        ensure!(
            unsafe { scan(img.as_mut_ptr(), w as i32, h as i32) } == 1,
            "unreadable or mixed pages"
        );
    }
    let mut out = vec![0; MAX];
    let n = unsafe { collect(out.as_mut_ptr(), out.len() as i32) };
    ensure!(n > 0, "incomplete, unsupported or corrupt file");
    out.truncate(n as usize);
    Ok(out)
}
fn main() -> Result<()> {
    let args: Vec<_> = env::args().skip(1).collect();
    match args.as_slice() {
        [cmd, input, folder, key] if cmd == "pack" => package::pack(input, folder, key),
        [cmd, input, key, out] if cmd == "unpack" => package::unpack(input, key, out),
        [cmd, input, folder] if cmd == "encode" => encode(input, folder, "150"),
        [cmd, input, folder, dpi] if cmd == "encode" => encode(input, folder, dpi),
        [cmd, input, folder, dpi] if cmd == "issue" => pdf::issue(input, folder, dpi),
        [cmd, input, card, dpi, out] if cmd == "reprint-card" => {
            pdf::reprint(input, card, dpi, out)
        }
        [cmd, output, card, imgs @ ..] if cmd == "recover" && !imgs.is_empty() => {
            let text = pdf::read_card(card)?;
            let (_, data) = package::open(&decode(imgs)?, &text)?;
            ensure!(
                matches!(
                    Path::new(output).extension().and_then(|s| s.to_str()),
                    Some("htm" | "html")
                ),
                "choose .html or .htm"
            );
            save(output, &data)
        }
        [cmd, out, imgs @ ..] if cmd == "decode" && !imgs.is_empty() => save(out, &decode(imgs)?),
        _ => bail!(
            "pack HTML NEW_DIR CARD | unpack PWR CARD OUTPUT.html | encode INPUT NEW_DIR [75|100|150|200] | decode OUTPUT IMAGE... | issue HTML NEW_DIR 75|100|150|200 | reprint-card PWR CARD_IMAGE DENSITY OUTPUT.pdf | recover OUTPUT.html CARD_IMAGE DATA_IMAGE..."
        ),
    }
}
