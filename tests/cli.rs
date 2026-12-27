use sha2::{Digest, Sha256};
use std::{
    fs,
    io::Read,
    path::{Path, PathBuf},
    process::Command,
};
struct Run(PathBuf);
impl Run {
    fn new(name: &str) -> Self {
        let dir = Path::new("target").join(format!(
            "{name}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir_all(&dir).unwrap();
        Self(dir)
    }
    fn call(&self, args: &[&str], ok: bool) {
        let r = Command::new(env!("CARGO_BIN_EXE_paperware"))
            .current_dir(&self.0)
            .args(args)
            .output()
            .unwrap();
        assert_eq!(
            r.status.code(),
            Some(if ok { 0 } else { 1 }),
            "{args:?} {}",
            String::from_utf8_lossy(&r.stderr)
        );
    }
    fn read(&self, name: &str) -> Vec<u8> {
        fs::read(self.0.join(name)).unwrap()
    }
}
impl Drop for Run {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
#[test]
fn baseline() {
    let r = Run::new("baseline");
    let mut bmp = vec![];
    flate2::read::GzDecoder::new(&include_bytes!("fixtures/1.bmp.gz")[..])
        .read_to_end(&mut bmp)
        .unwrap();
    fs::write(
        r.0.join("sample.bin"),
        include_bytes!("fixtures/sample.bin"),
    )
    .unwrap();
    fs::write(r.0.join("old.bmp"), &bmp).unwrap();
    r.call(&["encode", "sample.bin", "pages"], true);
    assert_eq!(Sha256::digest(&bmp), Sha256::digest(r.read("pages/1.bmp")));
    r.call(&["decode", "out.bin", "old.bmp"], true);
    assert_eq!(r.read("out.bin"), include_bytes!("fixtures/sample.bin"));
}
#[test]
fn page_limits() {
    for (size, pages) in [(96736, 1), (96737, 2), (193488, 2), (193489, 0)] {
        let r = Run::new("boundary");
        let bytes: Vec<_> = (0..size).map(|i| i as u8).collect();
        fs::write(r.0.join("in.bin"), &bytes).unwrap();
        r.call(&["encode", "in.bin", "pages"], pages > 0);
        assert_eq!(r.0.join("pages/2.bmp").exists(), pages == 2);
        if pages == 0 {
            assert!(!r.0.join("pages").exists());
            continue;
        }
        if pages == 2 {
            r.call(&["decode", "out.bin", "pages/2.bmp", "pages/1.bmp"], true);
        } else {
            r.call(&["decode", "out.bin", "pages/1.bmp"], true);
        }
        assert_eq!(Sha256::digest(r.read("out.bin")), Sha256::digest(bytes));
    }
}
#[test]
fn two_pages() {
    let r = Run::new("html");
    let mut data = String::from("\u{feff}<html>\r\n<svg/><script>let x=1</script><!--");
    let mut x = 1u32;
    for _ in 0..30000 {
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        data.push_str(&format!("{x:08x}"));
    }
    data.push_str("--></html>");
    fs::write(r.0.join("作品.html"), &data).unwrap();
    r.call(&["pack", "作品.html", "pkg", "card"], true);
    let p = fs::read_dir(r.0.join("pkg"))
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .path();
    let file = format!("pkg/{}", p.file_name().unwrap().to_str().unwrap());
    r.call(&["encode", &file, "pages"], true);
    r.call(&["decode", "missing.pwr", "pages/1.bmp"], false);
    assert!(!r.0.join("missing.pwr").exists());
    r.call(
        &[
            "decode",
            "out.pwr",
            "pages/2.bmp",
            "pages/2.bmp",
            "pages/1.bmp",
        ],
        true,
    );
    assert_eq!(
        Sha256::digest(r.read(&file)),
        Sha256::digest(r.read("out.pwr"))
    );
    r.call(&["unpack", "out.pwr", "card", "out.html"], true);
    assert_eq!(Sha256::digest(r.read("out.html")), Sha256::digest(data));
    r.call(&["unpack", "out.pwr", "card", "out.html"], false);
    let mut corrupt = r.read("out.pwr");
    corrupt[40] ^= 1;
    fs::write(r.0.join("bad.pwr"), corrupt).unwrap();
    r.call(&["unpack", "bad.pwr", "card", "bad.html"], false);
    assert!(!r.0.join("bad.html").exists());
}

#[test]
fn dense_limits() {
    for (size, pages) in [(175488, 1), (175489, 2), (350992, 2), (350993, 0)] {
        let r = Run::new("dense");
        let bytes: Vec<_> = (0..size).map(|i| (i ^ (i >> 8)) as u8).collect();
        fs::write(r.0.join("in.bin"), &bytes).unwrap();
        r.call(&["encode", "in.bin", "pages", "200"], pages > 0);
        assert_eq!(r.0.join("pages/2.bmp").exists(), pages == 2);
        if pages == 0 {
            assert!(!r.0.join("pages").exists());
            continue;
        }
        if pages == 2 {
            r.call(&["decode", "out.bin", "pages/2.bmp", "pages/1.bmp"], true);
        } else {
            r.call(&["decode", "out.bin", "pages/1.bmp"], true);
        }
        assert_eq!(Sha256::digest(r.read("out.bin")), Sha256::digest(bytes));
    }
}

#[test]
fn issue_pair() {
    let r = Run::new("pdf");
    fs::write(r.0.join("tiny.html"), "<p>Hi</p>").unwrap();
    r.call(&["issue", "tiny.html", "print", "200"], true);
    assert_eq!(fs::read_dir(r.0.join("print")).unwrap().count(), 2);
    for name in ["print/data.pdf", "print/key-card.pdf"] {
        let doc = lopdf::Document::load(r.0.join(name)).unwrap();
        assert_eq!(doc.get_pages().len(), 1);
    }
}

#[test]
fn low_density_limits() {
    for (dpi, cap) in [("75", 21600), ("100", 39600)] {
        for size in [cap, cap + 1, 2 * cap, 2 * cap + 1] {
            let r = Run::new("low");
            let bytes: Vec<_> = (0..size).map(|i| (i ^ (i >> 8)) as u8).collect();
            fs::write(r.0.join("in.bin"), &bytes).unwrap();
            r.call(&["encode", "in.bin", "pages", dpi], size <= 2 * cap);
            if size > 2 * cap {
                assert!(!r.0.join("pages").exists());
                continue;
            }
            assert_eq!(r.0.join("pages/2.bmp").exists(), size > cap);
            if size > cap {
                r.call(&["decode", "out.bin", "pages/2.bmp", "pages/1.bmp"], true);
            } else {
                r.call(&["decode", "out.bin", "pages/1.bmp"], true);
            }
            assert_eq!(Sha256::digest(r.read("out.bin")), Sha256::digest(bytes));
        }
    }
}
