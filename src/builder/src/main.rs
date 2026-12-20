//! s21build: builds, for s21carloader, the patches that add the enabled cars to the game (in memory only: the game's
//! files are only read).
//!
//! s21build [--force] [--cars a,b,..] [--out <dir>] <mods folder> [<game folder>]
//!
//! A car is a folder `<mods>\<name>\` holding `s21car.json` (its grafts, its register fragment, its own patches);
//! it is enabled while `<mods>\<name>.dll` is there (the launcher renames a switched-off mod to .disabled).
//! `<mods>\s21carloader\shared\shared.json` (optional): grafts given whatever cars are enabled.
//! A car's files carry none of the game's own bytes where they can be rebuilt from it: S21DIFF1 (a game entry with
//! changes), S21PTCH1 (a patch whose original bytes are read from the player's game), list parts.
//! The car list and the merged register are built from the game's own, with the enabled cars added.
//! Output: `<mods>\s21carloader\cache\*.carpatch` and `state.txt`; nothing is done when the cars and their files
//! are as they were at the last build.
use anyhow::{bail, ensure, Context, Result};
use serde_json::Value;
use std::collections::BTreeMap;
use std::io::Write;
use std::path::{Path, PathBuf};
use vicerpf_core::{exe::Exe, rpf::{Archive, Source}, write::{graft, needs, Graft}};

mod reg;
mod vc;

const VERSION: &str = "s21build 6";
const PACKS: &str = "packs.rpf";
const SHEETS: u64 = 0x323d_f7ea_46ec_4c21; // nested archive of the cars' sheets
const MERGED: u64 = 0x6c51_5f36_5f7b_df08; // lights_and_vehicleinfo
const CONTENT: u64 = 0xfbdb_cf41_2c1e_487f; // vehiclecontent

/// the lists built from the cars' parts: kind, file, nested archive (0: none), entry, type, resource
const SHARED: &[(&str, &str, u64, u64, Option<u8>, bool)] = &[
    ("models", "levels.rpf", 0x3a60_648d_1ead_df1e, 0x9276_9c31_50ab_96c9, Some(11), false),
    ("walk", "navmeshes.rpf", 0xf657_f298_53e6_56af, 0x9cb6_b7b0_81fc_d2d2, Some(11), true),
    ("tints", "common.rpf", 0, 0x2479_39e0_c7e0_3c72, None, false),
    ("rig", "anim.rpf", 0, 0x27b4_0c11_f3f0_4259, Some(11), false),
    ("rims", "levels.rpf", 0xa823_0400_7614_c489, 0xa95e_3468_b8ac_9fca, Some(11), false),
    ("handling", "data.rpf", 0, 0xffa8_4d3f_6db6_3be3, Some(11), false),
];

fn fnv(b: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for x in b { h ^= *x as u64; h = h.wrapping_mul(0x100_0000_01b3); }
    h
}
fn r32(d: &[u8], at: usize) -> Result<u32> { Ok(u32::from_le_bytes(d.get(at..at + 4).context("cut short")?.try_into()?)) }
fn r64(d: &[u8], at: usize) -> Result<u64> { Ok(u64::from_le_bytes(d.get(at..at + 8).context("cut short")?.try_into()?)) }

/// S21DIFF1: the game entry `donor` with the file's changes
fn diff_apply(d: &[u8], donor: &[u8]) -> Result<Vec<u8>> {
    ensure!(r64(d, 8)? == donor.len() as u64 && r64(d, 16)? == fnv(donor), "not the expected game entry (other game version?)");
    let mut z = donor.to_vec();
    let mut at = 32;
    for _ in 0..r32(d, 24)? {
        let (o, l) = (r32(d, at)? as usize, r32(d, at + 4)? as usize);
        at += 8;
        ensure!(o + l <= z.len() && at + l <= d.len(), "a change outside");
        z[o..o + l].copy_from_slice(&d[at..at + l]);
        at += l;
    }
    ensure!(at == d.len(), "S21DIFF1 of the wrong length");
    Ok(z)
}

/// S21PTCH1 -> CARPATCH v2, the original bytes read from the player's game (and checked)
fn patch_build(sp: &[u8], game: &Path) -> Result<Vec<u8>> {
    use std::io::{Read, Seek, SeekFrom};
    let (flags, n, size, pl) = (r32(sp, 8)?, r32(sp, 12)?, r64(sp, 16)?, r32(sp, 24)? as usize);
    let rel = std::str::from_utf8(sp.get(28..28 + pl).context("cut short")?)?;
    ensure!(!rel.contains("..") && !rel.contains(':') && !rel.starts_with(['/', '\\']), "{rel}: not a game file");
    let mut f = std::fs::File::open(game.join(rel)).with_context(|| format!("opening the game's {rel}"))?;
    ensure!(f.metadata()?.len() == size, "the game's {rel} is not the expected one (other game version?)");
    let mut out = b"CARPATCH".to_vec();
    for v in [2u32, flags, n, 0] { out.extend(v.to_le_bytes()); }
    out.extend(size.to_le_bytes());
    let mut at = 28 + pl;
    for _ in 0..n {
        let (off, ol, nl, st, z, h) = (r64(sp, at)?, r64(sp, at + 8)? as usize, r64(sp, at + 16)? as usize, r32(sp, at + 24)? as usize, r32(sp, at + 28)?, r64(sp, at + 32)?);
        at += 40;
        let starts = sp.get(at..at + 8 * st).context("cut short")?;
        at += 8 * st;
        let new = sp.get(at..at + nl).context("cut short")?;
        at += nl;
        let mut old = vec![0u8; ol];
        f.seek(SeekFrom::Start(off))?;
        f.read_exact(&mut old)?;
        ensure!(fnv(&old) == h, "the game's {rel} does not hold the expected bytes (other game version?)");
        for v in [off, ol as u64, nl as u64] { out.extend(v.to_le_bytes()); }
        out.extend((st as u32).to_le_bytes());
        out.extend(z.to_le_bytes());
        out.extend(starts);
        out.extend(&old);
        out.extend(new);
    }
    ensure!(at == sp.len(), "S21PTCH1 of the wrong length");
    Ok(out)
}

struct Spec { name: u64, ty: Option<u8>, like: Option<u64>, h32: Option<u32>, virt: u64, bytes: Vec<u8>, needs: Vec<u64> }
struct Car { name: String, dir: PathBuf, json: Value }

fn hex(v: &Value) -> Result<u64> { Ok(u64::from_str_radix(v.as_str().context("a hash")?, 16)?) }

fn log(f: &mut Option<std::fs::File>, s: &str) {
    println!("{s}");
    if let Some(f) = f { let _ = writeln!(f, "{s}"); }
}

/// what the build depends on, as a hash: the cars, their files, the shared files, the game's program
fn signature(cars: &[Car], shared: &Path, game: &Path) -> Result<String> {
    let mut s = format!("{VERSION}\n");
    let mut add = |p: &Path| -> Result<()> {
        let m = std::fs::metadata(p)?;
        let t = m.modified()?.duration_since(std::time::UNIX_EPOCH)?.as_secs();
        s += &format!("{} {} {}\n", p.display(), m.len(), t);
        Ok(())
    };
    add(&game.join("game_scarlett_master.exe"))?;
    add(&game.join(PACKS))?;
    let mut dirs: Vec<PathBuf> = cars.iter().map(|c| c.dir.clone()).collect();
    if !cars.is_empty() && shared.is_dir() { dirs.push(shared.to_path_buf()); }
    for d in dirs {
        let mut f: Vec<PathBuf> = std::fs::read_dir(&d)?.filter_map(|e| e.ok()).map(|e| e.path()).filter(|p| p.is_file()).collect();
        f.sort();
        for p in f { add(&p)?; }
    }
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in s.bytes() { h ^= b as u64; h = h.wrapping_mul(0x100_0000_01b3); }
    Ok(format!("{h:016x}"))
}

fn specs(exe: &Exe, game: &Path, dir: &Path, list: &Value, into: &mut BTreeMap<String, BTreeMap<u64, Vec<Spec>>>) -> Result<()> {
    for g in list.as_array().context("grafts")? {
        let file = g["file"].as_str().context("file")?.to_string();
        let arch = if g["archive"].is_null() { 0 } else { hex(&g["archive"])? };
        let path = g["path"].as_str().context("path")?;
        ensure!(!path.contains("..") && !path.contains(':') && !path.starts_with(['/', '\\']), "{path}: a file of the car's own folder only");
        let mut bytes = std::fs::read(dir.join(path)).with_context(|| format!("reading {}", dir.join(path).display()))?;
        let like = if g["like"].is_null() { None } else { Some(hex(&g["like"])?) };
        if bytes.starts_with(b"S21DIFF1") {
            // the game entry it changes: "from" (and "from_archive") when it is not the one it is made like
            let l = if g["from"].is_null() { like.context("a change file without the entry it changes")? } else { hex(&g["from"])? };
            let a = if g["from_archive"].is_null() { arch } else { hex(&g["from_archive"])? };
            bytes = diff_apply(&bytes, &get(exe, game, &file, a, l)?).with_context(|| format!("{path}"))?;
        }
        let needs = match g["needs"].as_array() { Some(l) => l.iter().map(hex).collect::<Result<_>>()?, None => Vec::new() };
        let s = Spec { name: hex(&g["name"])?, ty: g["ty"].as_u64().map(|v| v as u8), like, h32: g["h32"].as_u64().map(|v| v as u32), virt: g["virt"].as_u64().unwrap_or(0), bytes, needs };
        let list = into.entry(file).or_default().entry(arch).or_default();
        if let Some(o) = list.iter().find(|o| o.name == s.name) {
            // two cars giving the same entry (rims they share): fine when it is the same
            ensure!(o.bytes == s.bytes && o.ty == s.ty && o.like == s.like && o.virt == s.virt, "{path}: an entry another car gives differently");
            continue
        }
        list.push(s);
    }
    Ok(())
}

type Part = (u64, Vec<u64>, Vec<u8>, Vec<u8>); // offset, starts, old bytes, new bytes
struct Seen { src: std::sync::Arc<dyn Source>, parts: Vec<Part> }
impl Source for Seen {
    fn read_at(&self, off: u64, len: usize) -> Result<Vec<u8>> {
        let hit = self.parts.iter().find(|p| p.1.contains(&off) && p.0 <= off);
        let mut b = self.src.read_at(off, len)?;
        if let Some(p) = hit { let k = (off - p.0) as usize; let n = len.min(p.3.len() - k); b[..n].copy_from_slice(&p.3[k..k + n]); }
        Ok(b)
    }
}

/// the .carpatch adding `archives`' grafts to `file` (as addon.exe does, read back the way the game reads)
fn patch(exe: &Exe, game: &Path, file: &str, archives: &BTreeMap<u64, Vec<Spec>>) -> Result<Vec<u8>> {
    let path = game.join(file);
    let outer = Archive::open(exe, &path)?;
    let mut parts: Vec<Part> = Vec::new();
    for (&h, list) in archives {
        let ar = if h == 0 { Archive::open(exe, &path)? } else { outer.nested(exe, outer.entries.iter().find(|e| e.name == h).with_context(|| format!("{file}: no archive {h:016x}"))?, "n")? };
        let mut want = std::collections::HashMap::new();
        let mut asked: std::collections::HashMap<u64, (u64, Vec<u64>)> = Default::default();
        let mut likes: std::collections::HashMap<u64, u64> = Default::default();
        let mut g = Vec::new();
        for x in list {
            ensure!(want.insert((x.name, x.ty), x.bytes.clone()).is_none(), "{file}: {:016x} given twice", x.name);
            if !x.needs.is_empty() { asked.insert(x.name, (x.like.unwrap_or(x.name), x.needs.clone())); }
            if let Some(l) = x.like { likes.insert(x.name, l); }
            g.push(Graft { name: x.name, ty: x.ty, like: x.like, hash32: x.h32, virt: x.virt, bytes: x.bytes.clone(), needs: x.needs.clone() });
        }
        let (table, placed) = graft(exe, &ar, g)?;
        let old = ar.src.read_at(ar.base, ar.header.toc_size() as usize)?;
        let mut mine: Vec<Part> = vec![(ar.base, vec![ar.base, ar.base + 0x40], old, table)];
        for q in placed {
            let o = ar.base + q.offset;
            let old = ar.src.read_at(o, if q.old == 0 { 16 } else { q.old as usize })?;
            mine.push((o, q.starts.iter().map(|s| ar.base + s).collect(), old, q.bytes));
        }
        let seen = Archive::open_source(exe, std::sync::Arc::new(Seen { src: ar.src.clone(), parts: mine.iter().map(|p| (p.0, p.1.clone(), vec![], p.3.clone())).collect() }), &path, ar.base, ar.len, "seen".into())?;
        for e in &seen.entries {
            match want.remove(&(e.name, e.ty)) {
                Some(w) => ensure!(seen.read(exe, e)? == w, "{:016x} comes back different", e.name),
                None => {
                    let r = ar.entries.iter().find(|r| r.name == e.name && r.ty == e.ty).context("an entry that was not there")?;
                    ensure!((r.offset, r.stored, r.size, r.virt, r.hash32) == (e.offset, e.stored, e.size, e.virt, e.hash32), "{:016x} changed", e.name);
                }
            }
        }
        ensure!(want.is_empty() && seen.entries.len() >= ar.entries.len(), "something is missing");
        let (t0, r0) = ar.raw_toc(exe)?;
        let (t1, r1) = seen.raw_toc(exe)?;
        let (n0, n1) = (needs(&t0, &ar.header, &r0)?, needs(&t1, &seen.header, &r1)?);
        let sorted = |v: &Option<Vec<u64>>| v.clone().map(|mut l| { l.sort_unstable(); l });
        let was = |name: u64| ar.entries.iter().position(|r| r.name == name).and_then(|i| sorted(&n0[i]));
        for (e, l) in seen.entries.iter().zip(&n1) {
            let expect = match asked.get(&e.name) {
                Some((like, more)) => { let mut l = was(*like).context("no list to add to")?; l.extend(more); l.sort_unstable(); l.dedup(); Some(l) }
                None => was(if ar.entries.iter().any(|r| r.name == e.name) { e.name } else { likes.get(&e.name).copied().unwrap_or(e.name) }),
            };
            ensure!(sorted(l) == expect, "{:016x}: its list of names changed", e.name);
        }
        parts.extend(mine);
    }
    let size = std::fs::metadata(&path)?.len();
    let mut f: Vec<u8> = b"CARPATCH".to_vec();
    for v in [2u32, 1, parts.len() as u32, 0] { f.extend(v.to_le_bytes()) }
    f.extend(size.to_le_bytes());
    for (o, s, old, new) in &parts {
        for v in [*o, old.len() as u64, new.len() as u64] { f.extend(v.to_le_bytes()) }
        f.extend((s.len() as u32).to_le_bytes());
        f.extend(0u32.to_le_bytes());
        for v in s { f.extend(v.to_le_bytes()) }
        f.extend(old);
        f.extend(new);
    }
    Ok(f)
}

fn stock(exe: &Exe, game: &Path, name: u64) -> Result<Vec<u8>> {
    let outer = Archive::open(exe, &game.join(PACKS))?;
    let ar = outer.nested(exe, outer.entries.iter().find(|e| e.name == SHEETS).context("no sheets archive")?, "n")?;
    let e = ar.entries.iter().find(|e| e.name == name && e.ty == Some(11)).with_context(|| format!("no entry {name:016x}"))?;
    ar.read(exe, e)
}

/// entry `name` (11 = file type first, else any) of `file` (nested archive `arch`, or the file itself when 0)
fn get(exe: &Exe, game: &Path, file: &str, arch: u64, name: u64) -> Result<Vec<u8>> {
    let path = game.join(file);
    let outer = Archive::open(exe, &path)?;
    let ar = if arch == 0 { outer } else { outer.nested(exe, outer.entries.iter().find(|e| e.name == arch).with_context(|| format!("{file}: no archive {arch:016x}"))?, "n")? };
    let mut l: Vec<_> = ar.entries.iter().filter(|e| e.name == name).collect();
    l.sort_by_key(|e| e.ty != Some(11));
    ar.read(exe, l.first().with_context(|| format!("{file}: no entry {name:016x}"))?)
}

/// text of a small settings file: UTF-8 (with or without its mark) or UTF-16 as Notepad may save it
fn read_text(p: &Path) -> Option<String> {
    let b = std::fs::read(p).ok()?;
    let u16s = |be: bool| -> String {
        let w: Vec<u16> = b[2..].chunks_exact(2).map(|c| if be { u16::from_be_bytes([c[0], c[1]]) } else { u16::from_le_bytes([c[0], c[1]]) }).collect();
        String::from_utf16_lossy(&w)
    };
    Some(if b.starts_with(&[0xff, 0xfe]) { u16s(false) }
         else if b.starts_with(&[0xfe, 0xff]) { u16s(true) }
         else if b.starts_with(&[0xef, 0xbb, 0xbf]) { String::from_utf8_lossy(&b[3..]).into_owned() }
         else { String::from_utf8_lossy(&b).into_owned() })
}

/// the folders a `game=` value may mean: the folder itself, the folder of a given .exe, its `game` subfolder
fn game_candidates(v: &str) -> Vec<PathBuf> {
    let v = v.trim().trim_matches(|c: char| c == '"' || c == '\'' || c == '\u{201c}' || c == '\u{201d}' || c.is_whitespace() || c == '\u{feff}');
    let p = PathBuf::from(v);
    let mut out = vec![];
    if p.extension().map_or(false, |e| e.eq_ignore_ascii_case("exe")) || p.is_file() {
        if let Some(d) = p.parent() { out.push(d.to_path_buf()) }
    }
    out.push(p.clone());
    out.push(p.join("game"));
    out
}

fn is_game(p: &Path) -> bool { p.join("game_scarlett_master.exe").is_file() }

/// the game's folder, or an error saying what was read and every folder that was tried
fn find_game(mods: &Path) -> Result<PathBuf> {
    let mut report = vec![];
    let dir = mods.join("s21carloader");
    let mut seen_ini = false;
    for name in ["s21carloader.ini", "s21carloader.ini.txt"] {
        let ini = dir.join(name);
        let Some(t) = read_text(&ini) else { continue };
        seen_ini = true;
        let mut lines = 0;
        for l in t.lines() {
            let l = l.trim().trim_start_matches('\u{feff}');
            let Some((k, v)) = l.split_once('=') else { continue };
            if !k.trim().eq_ignore_ascii_case("game") { continue }
            lines += 1;
            for c in game_candidates(v) {
                if is_game(&c) { return Ok(c) }
                report.push(format!("  {} (from {name}): no game_scarlett_master.exe there", c.display()));
            }
        }
        if lines == 0 { report.push(format!("  {}: no line game=<folder> in it", ini.display())) }
    }
    if !seen_ini { report.push(format!("  {}: no such file", dir.join("s21carloader.ini").display())) }
    // the launcher's folder sits beside the game's folder: <...>\<launcher>\mods and <...>\game
    let mut d = mods.parent();
    while let Some(x) = d {
        let g = x.join("game");
        if is_game(&g) { return Ok(g) }
        report.push(format!("  {}: no game_scarlett_master.exe there", g.display()));
        d = x.parent();
    }
    bail!("the game's folder is not found. Write the folder that holds game_scarlett_master.exe in {} as game=<folder>. Tried:\n{}",
          dir.join("s21carloader.ini").display(), report.join("\n"))
}

fn main() {
    if let Err(e) = run() { eprintln!("s21build: {e:#}"); std::process::exit(1) }
}

fn run() -> Result<()> {
    let mut a: Vec<String> = std::env::args().skip(1).collect();
    // tests: --reg <out> <stock register> <fragment>.. / --vc <out> <stock car list> <name>..
    if a.first().map(|s| s.as_str()) == Some("--reg") {
        let frags = a[3..].iter().map(std::fs::read).collect::<std::io::Result<Vec<_>>>()?;
        std::fs::write(&a[1], reg::merge(&std::fs::read(&a[2])?, &frags)?)?;
        return Ok(())
    }
    // --get <game> <file> <archive|0> <entry> <out>: an entry as the game has it
    if a.first().map(|s| s.as_str()) == Some("--get") {
        let game = PathBuf::from(&a[1]);
        let exe = Exe::load(&game.join("game_scarlett_master.exe"))?;
        let e = get(&exe, &game, &a[2], u64::from_str_radix(&a[3], 16)?, u64::from_str_radix(&a[4], 16)?)?;
        std::fs::write(&a[5], e)?;
        return Ok(())
    }
    if a.first().map(|s| s.as_str()) == Some("--vc") {
        std::fs::write(&a[1], vc::merge(&std::fs::read(&a[2])?, &a[3..])?)?;
        return Ok(())
    }
    let (mut force, mut only, mut out_dir) = (false, None::<Vec<String>>, None::<PathBuf>);
    while let Some(x) = a.first().cloned() {
        match x.as_str() {
            "--force" => { force = true; a.remove(0); }
            "--cars" => { a.remove(0); only = Some(a.remove(0).split(',').filter(|s| !s.is_empty()).map(String::from).collect()); }
            "--out" => { a.remove(0); out_dir = Some(PathBuf::from(a.remove(0))); }
            _ => break,
        }
    }
    let mods = PathBuf::from(a.first().context("usage: s21build [--force] [--cars a,b] [--out dir] <mods folder> [<game folder>]")?);
    let game = match a.get(1) { Some(g) => PathBuf::from(g), None => find_game(&mods)? };
    let home = mods.join("s21carloader");
    let cache = out_dir.unwrap_or_else(|| home.join("cache"));
    let shared_dir = home.join("shared");
    // the cars
    let mut cars = Vec::new();
    for e in std::fs::read_dir(&mods)?.filter_map(|e| e.ok()) {
        let dir = e.path();
        let j = dir.join("s21car.json");
        if !j.is_file() { continue }
        let json: Value = serde_json::from_slice(&std::fs::read(&j)?).with_context(|| format!("reading {}", j.display()))?;
        let name = json["name"].as_str().context("a car without a name")?.to_string();
        let on = match &only { Some(l) => l.contains(&name), None => mods.join(format!("{name}.dll")).is_file() };
        if on { cars.push(Car { name, dir, json }); }
    }
    cars.sort_by(|x, y| x.name.cmp(&y.name));
    let sig = signature(&cars, &shared_dir, &game)?;
    let state = cache.join("state.txt");
    if !force && std::fs::read_to_string(&state).ok().as_deref().and_then(|s| s.lines().next()) == Some(sig.as_str()) {
        println!("up to date ({} cars)", cars.len());
        return Ok(())
    }
    let tmp = cache.with_extension("new");
    if tmp.exists() { std::fs::remove_dir_all(&tmp)?; }
    std::fs::create_dir_all(&tmp)?;
    let mut lf = std::fs::File::create(tmp.join("s21build.log")).ok();
    let t0 = std::time::Instant::now();
    log(&mut lf, &format!("{VERSION}: game {}, cars: {}", game.display(), cars.iter().map(|c| c.name.as_str()).collect::<Vec<_>>().join(", ")));
    if !cars.is_empty() {
        let exe = Exe::load(&game.join("game_scarlett_master.exe"))?;
        let mut files: BTreeMap<String, BTreeMap<u64, Vec<Spec>>> = BTreeMap::new();
        if shared_dir.join("shared.json").is_file() {
            specs(&exe, &game, &shared_dir, &serde_json::from_slice::<Value>(&std::fs::read(shared_dir.join("shared.json"))?)?["grafts"], &mut files)?;
        }
        let mut frags = Vec::new();
        let mut names = Vec::new();
        let mut parts: BTreeMap<String, Vec<Vec<u8>>> = BTreeMap::new();
        for c in &cars {
            specs(&exe, &game, &c.dir, &c.json["grafts"], &mut files).with_context(|| format!("car {}", c.name))?;
            let r = c.json["register"].as_str().context("register")?;
            frags.push(std::fs::read(c.dir.join(r)).with_context(|| format!("car {}: {r}", c.name))?);
            for x in c.json["parts"].as_array().map(|v| v.as_slice()).unwrap_or(&[]) {
                let (k, p) = (x["kind"].as_str().context("part kind")?, x["path"].as_str().context("part path")?);
                ensure!(!p.contains("..") && !p.contains(['/', '\\', ':']), "{p}: a file of the car's folder only");
                ensure!(SHARED.iter().any(|s| s.0 == k), "car {}: unknown part kind {k}", c.name);
                let b = std::fs::read(c.dir.join(p)).with_context(|| format!("car {}: {p}", c.name))?;
                let l = parts.entry(k.to_string()).or_default();
                if !l.contains(&b) { l.push(b); } // the same part from two cars (shared rims) goes in once
            }
            names.push(c.name.clone());
            for p in c.json["patches"].as_array().map(|v| v.as_slice()).unwrap_or(&[]) {
                let p = p.as_str().context("patch")?;
                ensure!(!p.contains("..") && !p.contains(['/', '\\', ':']), "{p}: a file of the car's folder only");
                let b = std::fs::read(c.dir.join(p)).with_context(|| format!("car {}: {p}", c.name))?;
                let b = if b.starts_with(b"S21PTCH1") { patch_build(&b, &game).with_context(|| format!("car {}: {p}", c.name))? } else { b };
                let p = p.strip_suffix(".s21patch").map(|x| format!("{x}.carpatch")).unwrap_or(p.to_string());
                std::fs::write(tmp.join(format!("{}__{p}", c.name)), b)?;
            }
        }
        let m0 = stock(&exe, &game, MERGED)?;
        let merged = reg::merge(&m0, &frags)?;
        log(&mut lf, &format!("register: {} records -> {}, {} bytes", reg::count(&m0)?, reg::count(&merged)?, merged.len()));
        let v0 = stock(&exe, &game, CONTENT)?;
        let content = vc::merge(&v0, &names)?;
        let listed = vc::names(&content)?;
        ensure!(names.iter().all(|n| listed.contains(n)), "the car list does not name every car");
        log(&mut lf, &format!("car list: {} cars -> {}", vc::names(&v0)?.len(), listed.len()));
        let sheets = files.entry(PACKS.into()).or_default().entry(SHEETS).or_default();
        if sheets.iter().any(|s| s.name == MERGED || s.name == CONTENT) { bail!("a car gives the register or the car list itself") }
        let virt = merged.len() as u64;
        sheets.push(Spec { name: MERGED, ty: Some(11), like: None, h32: None, virt, bytes: merged, needs: vec![] });
        sheets.push(Spec { name: CONTENT, ty: Some(11), like: None, h32: None, virt: 0, bytes: content, needs: vec![] });
        // the other lists every car is in: the game's own (or the shared base) with the enabled cars' parts
        for (kind, file, arch, name, ty, resource) in SHARED {
            let Some(l) = parts.get(*kind) else { continue };
            let game_own = get(&exe, &game, file, *arch, *name)?;
            // the tints: the game's own without the lines' indentation (room for the cars in the same size)
            let base = if *kind == "tints" { game_own.split(|b| *b == b'\n').map(|l| { let k = l.iter().position(|c| *c != b' ' && *c != b'\t').unwrap_or(l.len()); &l[k..] }).collect::<Vec<_>>().join(&b'\n') } else { game_own.clone() };
            let out = match *kind {
                "models" => vc::psin_append(&base, l)?,
                "walk" => reg::walk_merge(&base, l)?,
                "tints" => vc::tints_merge(&base, l)?,
                "rig" => vc::rig_merge(&base, l)?,
                "rims" | "handling" => vc::psin_append(&base, l)?,
                _ => unreachable!(),
            };
            log(&mut lf, &format!("{kind}: {} parts, {} -> {} bytes", l.len(), base.len(), out.len()));
            ensure!(*kind != "tints" || out.len() <= game_own.len(), "tints: the cars do not fit in the game's size");
            let list = files.entry(file.to_string()).or_default().entry(*arch).or_default();
            ensure!(!list.iter().any(|s| s.name == *name), "{kind}: given as a graft too");
            let virt = if *resource { out.len() as u64 } else { 0 };
            list.push(Spec { name: *name, ty: *ty, like: None, h32: None, virt, bytes: out, needs: vec![] });
        }
        for (file, archives) in &files {
            let t = std::time::Instant::now();
            let p = patch(&exe, &game, file, archives).with_context(|| format!("building the patch of {file}"))?;
            let out = tmp.join(format!("s21_{}.carpatch", file.replace(['/', '\\'], "_").trim_end_matches(".rpf")));
            std::fs::write(&out, &p)?;
            log(&mut lf, &format!("{file}: {} entries, {} bytes, {:.1} s", archives.values().map(|v| v.len()).sum::<usize>(), p.len(), t.elapsed().as_secs_f32()));
        }
    }
    std::fs::write(tmp.join("state.txt"), format!("{sig}\n{}\n", cars.iter().map(|c| c.name.as_str()).collect::<Vec<_>>().join(",")))?;
    log(&mut lf, &format!("done in {:.1} s", t0.elapsed().as_secs_f32()));
    drop(lf);
    if cache.exists() { std::fs::remove_dir_all(&cache)?; }
    std::fs::rename(&tmp, &cache)?;
    Ok(())
}
