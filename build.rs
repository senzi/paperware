use std::{env, fs, path::PathBuf};
fn part(name: &str, start: usize, end: usize) -> String {
    let path = format!("upstream/{name}");
    println!("cargo:rerun-if-changed={path}");
    let data = fs::read(path).expect("git submodule update --init");
    String::from_utf8_lossy(&data)
        .lines()
        .skip(start - 1)
        .take(end - start + 1)
        .collect::<Vec<_>>()
        .join("\n")
        + "\n"
}
fn main() {
    println!("cargo:rustc-link-lib=user32");
    println!("cargo:rustc-link-lib=gdi32");
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let mut core = String::new();
    for (name, a, b) in [
        ("paperbak.h", 1, 62),
        ("paperbak.h", 66, 84),
        ("paperbak.h", 88, 999),
        ("Crc16.cpp", 44, 999),
        ("Printer.cpp", 165, 237),
        ("Printer.cpp", 743, 746),
        ("Printer.cpp", 748, 898),
        ("Fileproc.cpp", 44, 270),
        ("Decoder.cpp", 44, 9999),
    ] {
        if name == "Decoder.cpp" {
            // Validate the page descriptor before the upstream assembler allocates memory.
            core += "#include \"page_guard.h\"\n";
        }
        core += &part(name, a, b);
        if b == 898 {
            core += "}\n";
        }
    }
    fs::write(out.join("core.inc"), core).unwrap();
    println!("cargo:rerun-if-changed=bridge.cpp");
    println!("cargo:rerun-if-changed=upstream/Ecc.cpp");
    println!("cargo:rerun-if-changed=page_guard.h");
    println!("cargo:rerun-if-changed=upstream/BZLIB/bzlib.h");
    cc::Build::new()
        .cpp(true)
        .include(out)
        .include(".")
        .include("upstream")
        .warnings(false)
        .flag("/utf-8")
        .files(["bridge.cpp", "upstream/Ecc.cpp"])
        .compile("paperback");
}
