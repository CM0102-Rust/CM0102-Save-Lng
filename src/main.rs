//! Embed language files (.lng) back into a CM 01/02 save that lost them.
//! A normal save carries every .lng; without any, the game loads in English and locks the language option.
//! Drag the .sav onto this exe (or: embed_lng.exe SAVE [FILE.lng ...]). With no .lng given, it takes the
//! Data\*.lng next to this exe, else next to the save. The save is never changed: a new "<name>_lng.sav" is written.

use std::fs;
use std::path::{Path, PathBuf};

const SLOTS: usize = 1000;
const SLOT: usize = 0x10c;

fn u32_at(b: &[u8], o: usize) -> u32 {
    u32::from_le_bytes(b[o..o + 4].try_into().unwrap())
}

/// The save's RLE (type 4): a byte <= 0x80 is itself; 0x80 + k means k copies of the next byte.
fn rle(data: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(data.len());
    let mut i = 0;
    while i < data.len() {
        let b = data[i];
        let mut k = 1;
        while i + k < data.len() && data[i + k] == b && k < 0x7f {
            k += 1;
        }
        if k == 1 && b <= 0x80 {
            out.push(b);
        } else {
            out.push(0x80 + k as u8);
            out.push(b);
        }
        i += k;
    }
    out
}

fn unrle(data: &[u8], size: usize) -> Vec<u8> {
    let mut out = Vec::with_capacity(size);
    let mut j = 0;
    while out.len() < size && j < data.len() {
        let b = data[j];
        if b > 0x80 && j + 1 < data.len() {
            out.extend(std::iter::repeat(data[j + 1]).take((b - 0x80) as usize));
            j += 2;
        } else {
            out.push(b);
            j += 1;
        }
    }
    out
}

fn lng_in(dir: &Path) -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = fs::read_dir(dir)
        .map(|r| r.filter_map(|e| e.ok().map(|e| e.path())).collect())
        .unwrap_or_default();
    v.retain(|p| p.extension().map_or(false, |e| e.eq_ignore_ascii_case("lng")));
    v.sort();
    v
}

fn run() -> Result<String, String> {
    let args: Vec<PathBuf> = std::env::args_os().skip(1).map(PathBuf::from).collect();
    let is = |p: &PathBuf, e: &str| p.extension().map_or(false, |x| x.eq_ignore_ascii_case(e));
    let save = args.iter().find(|p| is(p, "sav")).ok_or("Drag your .sav file onto embed_lng.exe.")?.clone();
    let mut lngs: Vec<PathBuf> = args.iter().filter(|p| is(p, "lng")).cloned().collect();
    if lngs.is_empty() {
        let exe_dir = std::env::current_exe().ok().and_then(|p| p.parent().map(Path::to_path_buf)).unwrap_or_default();
        let save_dir = save.parent().map(Path::to_path_buf).unwrap_or_default();
        for d in [exe_dir.join("Data"), save_dir.join("Data"), exe_dir, save_dir] {
            lngs = lng_in(&d);
            if !lngs.is_empty() {
                println!("Language files from {}", d.display());
                break;
            }
        }
    }
    if lngs.is_empty() {
        return Err("No .lng file found. Put embed_lng.exe in your game folder (with the Data folder) or drag the .lng files together with the save.".into());
    }

    let mut buf = fs::read(&save).map_err(|e| format!("Cannot read {}: {e}", save.display()))?;
    if buf.len() < 12 + SLOTS * SLOT {
        return Err("This doesn't look like a CM 01/02 save.".into());
    }
    let kind = u32_at(&buf, 0);
    let mut n = u32_at(&buf, 8) as usize;
    if n >= SLOTS || (kind != 4 && kind != 3) {
        return Err("This doesn't look like a CM 01/02 save.".into());
    }
    let name_of = |b: &[u8], i: usize| -> String {
        let s = &b[12 + i * SLOT + 8..12 + (i + 1) * SLOT];
        String::from_utf8_lossy(&s[..s.iter().position(|&c| c == 0).unwrap_or(s.len())]).to_lowercase()
    };
    let have: Vec<String> = (0..n).map(|i| name_of(&buf, i)).collect();
    let mut added = Vec::new();
    for f in &lngs {
        let name = f.file_name().unwrap().to_string_lossy().to_lowercase();
        if have.contains(&name) {
            println!("{name}: already in the save, kept");
            continue;
        }
        if name.len() >= 0x104 || n >= SLOTS {
            return Err(format!("{name}: no room in the save index"));
        }
        let data = fs::read(f).map_err(|e| format!("Cannot read {}: {e}", f.display()))?;
        let packed = if kind == 4 { rle(&data) } else { data.clone() };
        let e = 12 + n * SLOT;
        let pos = buf.len() as u32;
        buf[e..e + 4].copy_from_slice(&pos.to_le_bytes());
        buf[e + 4..e + 8].copy_from_slice(&(data.len() as u32).to_le_bytes());
        buf[e + 8..e + SLOT].fill(0);
        buf[e + 8..e + 8 + name.len()].copy_from_slice(name.as_bytes());
        n += 1;
        buf[8..12].copy_from_slice(&(n as u32).to_le_bytes());
        buf.extend_from_slice(&packed);
        added.push((name, data, pos as usize, packed.len()));
    }
    if added.is_empty() {
        return Ok("Nothing to do: the save already has these language files.".into());
    }
    // check: every added file reads back exactly
    for (name, data, pos, len) in &added {
        let back = if kind == 4 { unrle(&buf[*pos..*pos + len], data.len()) } else { buf[*pos..*pos + len].to_vec() };
        if &back != data {
            return Err(format!("{name}: check failed, nothing written"));
        }
        println!("{name}: added ({} bytes)", data.len());
    }
    let stem = save.file_stem().unwrap().to_string_lossy().to_string();
    let out = save.with_file_name(format!("{stem}_lng.sav"));
    if out.exists() {
        return Err(format!("{} already exists; move or rename it and try again.", out.display()));
    }
    fs::write(&out, &buf).map_err(|e| format!("Cannot write {}: {e}", out.display()))?;
    Ok(format!("Done: {}\nYour original save was not changed. Load the new one in the game.", out.display()))
}

fn main() {
    println!("embed_lng 1.0 - puts language files back into a CM 01/02 save\n");
    match run() {
        Ok(m) => println!("{m}"),
        Err(m) => println!("Error: {m}"),
    }
    if std::env::args().len() <= 2 {
        println!("\nPress Enter to close.");
        let _ = std::io::stdin().read_line(&mut String::new());
    }
}

#[cfg(test)]
mod t {
    #[test]
    fn rle_round_trip() {
        let mut d: Vec<u8> = (0..=255u8).collect();
        d.extend(std::iter::repeat(0x90).take(300));
        d.extend(std::iter::repeat(7).take(5));
        d.push(0x80);
        assert_eq!(super::unrle(&super::rle(&d), d.len()), d);
    }
}
