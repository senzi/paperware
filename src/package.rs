use super::{read, save};
use aes_gcm::{
    Aes128Gcm, KeyInit, Nonce,
    aead::{Aead, OsRng, Payload, rand_core::RngCore},
};
use anyhow::{Context, Result, anyhow, bail, ensure};
use sha2::{Digest, Sha256};
use std::{
    fs,
    io::{Read, Write},
    path::Path,
};
const LIMIT: usize = 64 * 1024 * 1024;
const ABC: &[u8] = b"0123456789ABCDEFGHJKMNPQRSTVWXYZ";
fn digits(n: u128, count: usize) -> String {
    (0..count)
        .rev()
        .map(|i| ABC[((n >> (5 * i)) & 31) as usize] as char)
        .collect()
}
fn code(k: [u8; 16]) -> String {
    let d = Sha256::digest(k);
    let c = u32::from_be_bytes(d[..4].try_into().unwrap()) >> 12;
    digits(u128::from_be_bytes(k), 26) + &digits(c as u128, 4)
}
fn card(id: &[u8], k: [u8; 16]) -> String {
    let groups = code(k)
        .as_bytes()
        .chunks(5)
        .map(|s| std::str::from_utf8(s).unwrap())
        .collect::<Vec<_>>()
        .join("-");
    format!("PWR1/{}/{groups}", hex::encode(id))
}
fn parse(id: &[u8], text: &str) -> Result<[u8; 16]> {
    let raw = text
        .trim_end()
        .strip_prefix(&format!("PWR1/{}/", hex::encode(id)))
        .context("wrong card ID")?
        .replace([' ', '-'], "")
        .to_ascii_uppercase();
    ensure!(raw.len() == 30, "bad key length");
    let mut n = 0u128;
    for b in raw.bytes().take(26) {
        let v = ABC
            .iter()
            .position(|&x| x == b)
            .context("bad key character")?;
        n = n.checked_mul(32).context("non-canonical key")? + v as u128;
    }
    let key = n.to_be_bytes();
    ensure!(code(key) == raw, "key checksum mismatch");
    Ok(key)
}
fn valid(name: &str) -> Result<()> {
    ensure!(
        !name.contains(['/', '\\', ':', '*', '?', '"', '<', '>', '|'])
            && !name.chars().any(char::is_control)
            && name.len() <= 65535,
        "invalid filename"
    );
    let ext = Path::new(name)
        .extension()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    ensure!(matches!(ext.as_str(), "html" | "htm"), "expected HTML");
    Ok(())
}
fn seal(name: &str, input: &[u8], id: [u8; 16], key: [u8; 16], nonce: [u8; 12]) -> Result<Vec<u8>> {
    valid(name)?;
    ensure!(input.len() <= LIMIT, "HTML too large");
    let mut gzip = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::best());
    gzip.write_all(input)?;
    let gz = gzip.finish()?;
    let mut br = Vec::new();
    brotli::BrotliCompress(
        &mut &input[..],
        &mut br,
        &brotli::enc::BrotliEncoderParams {
            quality: 6,
            ..Default::default()
        },
    )?;
    let (alg, data) = [input, &gz, &br]
        .into_iter()
        .enumerate()
        .min_by_key(|(_, b)| b.len())
        .unwrap();
    let mut body = (name.len() as u16).to_le_bytes().to_vec();
    body.extend(name.as_bytes());
    body.extend((input.len() as u64).to_le_bytes());
    body.extend(Sha256::digest(input));
    body.extend(data);
    let mut header = b"PWR1".to_vec();
    header.extend(id);
    header.push(alg as u8);
    header.extend(nonce);
    header.extend((body.len() as u32).to_le_bytes());
    let encrypted = Aes128Gcm::new(&key.into())
        .encrypt(
            Nonce::from_slice(&nonce),
            Payload {
                msg: &body,
                aad: &header,
            },
        )
        .map_err(|_| anyhow!("encryption failed"))?;
    header.extend(encrypted);
    Ok(header)
}
pub fn open(p: &[u8], text: &str) -> Result<(String, Vec<u8>)> {
    ensure!(
        p.len() >= 53
            && p.starts_with(b"PWR1")
            && u32::from_le_bytes(p[33..37].try_into()?) as usize == p.len() - 53,
        "invalid PWR1 length or header"
    );
    let key = parse(&p[4..20], text)?;
    let body = Aes128Gcm::new(&key.into())
        .decrypt(
            Nonce::from_slice(&p[21..33]),
            Payload {
                msg: &p[37..],
                aad: &p[..37],
            },
        )
        .map_err(|_| anyhow!("authentication failed"))?;
    ensure!(body.len() >= 42, "short payload");
    let end = 2 + u16::from_le_bytes(body[..2].try_into()?) as usize;
    ensure!(body.len() >= end + 40, "invalid name length");
    let name = std::str::from_utf8(&body[2..end])?;
    valid(name)?;
    let len = u64::from_le_bytes(body[end..end + 8].try_into()?);
    ensure!(len <= LIMIT as u64, "size limit");
    let data = &body[end + 40..];
    let reader: Box<dyn Read + '_> = match p[20] {
        0 => Box::new(data),
        1 => Box::new(flate2::read::GzDecoder::new(data)),
        2 => Box::new(brotli::Decompressor::new(data, 4096)),
        _ => bail!("unknown codec"),
    };
    let mut output = Vec::new();
    reader.take(len + 1).read_to_end(&mut output)?;
    ensure!(
        output.len() as u64 == len && Sha256::digest(&output)[..] == body[end + 8..end + 40],
        "content mismatch"
    );
    Ok((name.to_owned(), output))
}
pub fn make(input: &str) -> Result<(String, Vec<u8>, String)> {
    let name = Path::new(input)
        .file_name()
        .and_then(|x| x.to_str())
        .context("filename")?;
    let (mut id, mut key, mut nonce) = ([0; 16], [0; 16], [0; 12]);
    for dest in [&mut id[..], &mut key, &mut nonce] {
        OsRng
            .try_fill_bytes(dest)
            .map_err(|_| anyhow!("RNG unavailable"))?;
    }
    let p = seal(name, &read(input, LIMIT)?, id, key, nonce)?;
    Ok((hex::encode(id), p, card(&id, key)))
}
pub fn pack(input: &str, folder: &str, key_path: &str) -> Result<()> {
    let (id, p, text) = make(input)?;
    fs::create_dir(folder)?;
    save(key_path, text.as_bytes())?;
    let file = Path::new(folder).join(format!("{id}.pwr"));
    save(&file, &p)?;
    println!("{} bytes={} codec={}", file.display(), p.len(), p[20]);
    Ok(())
}
pub fn unpack(input: &str, key_path: &str, output: &str) -> Result<()> {
    valid(
        Path::new(output)
            .file_name()
            .and_then(|s| s.to_str())
            .context("output filename")?,
    )?;
    let (_, data) = open(
        &read(input, LIMIT + 66000)?,
        std::str::from_utf8(&read(key_path, 512)?)?,
    )?;
    save(output, &data)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn vector_and_rejections() -> Result<()> {
        let id = [1; 16];
        let key = [2; 16];
        let p = seal("a.html", b"Hi", id, key, [3; 12])?;
        let c = card(&id, key);
        assert_eq!(
            c,
            "PWR1/01010101010101010101010101010101/02081-040G2-08104-0G208-1040G-254NF"
        );
        assert_eq!(
            hex::encode(&p),
            "50575231010101010101010101010101010101010003030303030303030303030332000000b005ae139760196495e2f7f4466439427865c26f1ff33345669e7b55bf7098d654709d88d8c74914af52cf21ab3fc63aef5e453d43cc3361db526f9bb9213faabdff"
        );
        assert_eq!(open(&p, &c)?.1, b"Hi");
        assert_eq!(parse(&id, &c.replace('-', " ").replace("G", "g"))?, key);
        assert!(open(&p, &card(&[0; 16], key)).is_err());
        assert!(open(&p, &card(&id, [0; 16])).is_err());
        assert!(open(&p, &(c + "A")).is_err());
        for i in [0, 4, 20, 21, 33, 37, p.len() - 1] {
            let mut changed = p.clone();
            changed[i] ^= 1;
            assert!(open(&changed, &card(&id, key)).is_err());
        }
        for name in ["../a.html", "a.exe", "C:a.htm"] {
            assert!(valid(name).is_err())
        }
        Ok(())
    }
    #[test]
    fn unicode_and_bom() -> Result<()> {
        let data = "\u{feff}<svg/>\r\n<script>let x=1</script>".repeat(512);
        let p = seal("作品.htm", data.as_bytes(), [0; 16], [255; 16], [0; 12])?;
        assert_ne!(p[20], 0);
        assert_eq!(
            open(&p, &card(&[0; 16], [255; 16]))?,
            ("作品.htm".into(), data.into_bytes())
        );
        Ok(())
    }
}
