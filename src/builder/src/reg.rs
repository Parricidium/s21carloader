//! The merged vehicle register (lights_and_vehicleinfo): records of cars' fragments added to the game's own, then laid
//! out the way the game's files are (port of unify.py: one block per type, the block table in its place, the closing
//! tables last on a page of their own).
use anyhow::{bail, ensure, Context, Result};
use std::collections::{BTreeSet, HashMap};

pub const B: u64 = 0x5000_0000;
const MOST: usize = 0x10_0000;
const ROOT: u32 = 0xd25f_fb01;

fn u16_(d: &[u8], o: usize) -> u16 { u16::from_le_bytes(d[o..o + 2].try_into().unwrap()) }
fn u32_(d: &[u8], o: usize) -> u32 { u32::from_le_bytes(d[o..o + 4].try_into().unwrap()) }
fn u64_(d: &[u8], o: usize) -> u64 { u64::from_le_bytes(d[o..o + 8].try_into().unwrap()) }
fn put16(d: &mut [u8], o: usize, v: u16) { d[o..o + 2].copy_from_slice(&v.to_le_bytes()) }
fn put32(d: &mut [u8], o: usize, v: u32) { d[o..o + 4].copy_from_slice(&v.to_le_bytes()) }
fn put64(d: &mut [u8], o: usize, v: u64) { d[o..o + 8].copy_from_slice(&v.to_le_bytes()) }
fn pad(v: &mut Vec<u8>, al: usize) { let n = (al - v.len() % al) % al; v.resize(v.len() + n, 0) }

/// (type, size, address) of every block, in the table's order
pub fn rows(d: &[u8]) -> Vec<(u32, usize, u64)> {
    let t = (u64_(d, 0x38) - B) as usize;
    (0..u16_(d, 0x4c) as usize).map(|k| (u32_(d, t + 16 * k), u32_(d, t + 16 * k + 4) as usize, u64_(d, t + 16 * k + 8))).collect()
}

/// struct size and fields (hash, offset, kind word, extra) of every schema
pub type Schemas = HashMap<u32, (usize, Vec<[u32; 4]>)>;
pub fn schemas(d: &[u8]) -> Schemas {
    let t = (u64_(d, 0x28) - B) as usize;
    let mut o = HashMap::new();
    for k in 0..u16_(d, 0x48) as usize {
        let a = t + 32 * k;
        let (h, p, sz, fl) = (u32_(d, a), (u64_(d, a + 16) - B) as usize, u32_(d, a + 24) as usize, u32_(d, a + 28));
        let f = (0..(fl >> 16) as usize).map(|i| [u32_(d, p + 16 * i), u32_(d, p + 16 * i + 4), u32_(d, p + 16 * i + 8), u32_(d, p + 16 * i + 12)]).collect();
        o.insert(h, (sz, f));
    }
    o
}

struct Rdp { rows: Vec<(u32, usize, u64)>, root: usize, list: Vec<u64> }
fn rdp(d: &[u8]) -> Result<Rdp> {
    let rows = rows(d);
    let root = (rows.iter().find(|r| r.0 == ROOT).context("no root block")?.2 - B) as usize;
    let (n, q) = (u32_(d, root + 0x28) as usize, u64_(d, root + 0x30));
    let loc = |q: u64| (rows[(q & 0xfffff) as usize - 1].2 - B + (q >> 20)) as usize;
    let at = loc(q);
    let list = (0..n).map(|i| u64_(d, at + 8 * i)).collect();
    Ok(Rdp { rows, root, list })
}

/// The records of a register: how many
pub fn count(d: &[u8]) -> Result<usize> { Ok(rdp(d)?.list.len()) }

struct Fragment { types: Vec<(u32, Vec<u8>)>, recs: Vec<(u32, u32)>, fix: Vec<(u32, u32)> }
fn fragment(f: &[u8]) -> Result<Fragment> {
    ensure!(f.len() >= 24 && &f[..8] == b"S21REG01", "not a register fragment");
    let (nt, nr, nf) = (u32_(f, 8) as usize, u32_(f, 12) as usize, u32_(f, 16) as usize);
    let mut at = 24;
    let mut types = Vec::new();
    for _ in 0..nt {
        ensure!(at + 8 <= f.len(), "fragment cut short");
        let (t, n) = (u32_(f, at), u32_(f, at + 4) as usize);
        at += 8;
        ensure!(at + n <= f.len(), "fragment cut short");
        types.push((t, f[at..at + n].to_vec()));
        at += n + (16 - n % 16) % 16;
    }
    ensure!(at + 8 * (nr + nf) == f.len(), "fragment of the wrong length");
    let recs = (0..nr).map(|i| (u32_(f, at + 8 * i), u32_(f, at + 8 * i + 4))).collect();
    at += 8 * nr;
    let fix = (0..nf).map(|i| (u32_(f, at + 8 * i), u32_(f, at + 8 * i + 4))).collect();
    Ok(Fragment { types, recs, fix })
}

/// `reg` with every fragment's records added after its own
pub fn merge(reg: &[u8], fragments: &[Vec<u8>]) -> Result<Vec<u8>> {
    let b = rdp(reg)?;
    let s = schemas(reg);
    let nb = b.rows.len();
    let mut rows = b.rows.clone();
    let mut out = reg.to_vec();
    ensure!(out.len() % 65536 == 0, "a register whose size is not a multiple of 64 KB");
    let mut list = b.list.clone();
    let mut added: Vec<(u32, Vec<u8>)> = Vec::new();
    for f in fragments {
        let fr = fragment(f)?;
        let base = (nb + added.len()) as u64;
        for (t, _) in &fr.types { ensure!(s.contains_key(t) || *t < 0x100, "type {t:08x} unknown to this register"); }
        let mut data: Vec<Vec<u8>> = fr.types.iter().map(|x| x.1.clone()).collect();
        for &(bt, bo) in &fr.fix {
            let (bt, bo) = (bt as usize, bo as usize);
            ensure!(bt < data.len() && bo + 8 <= data[bt].len(), "a fixup outside the fragment");
            let v = u64_(&data[bt], bo);
            ensure!(((v & 0xfffff) as usize) >= 1 && ((v & 0xfffff) as usize) <= data.len(), "a reference outside the fragment");
            put64(&mut data[bt], bo, ((v & 0xfffff) + base) | (v >> 20) << 20);
        }
        for &(ti, at) in &fr.recs { list.push((ti as u64 + base + 1) | (at as u64) << 20); }
        for ((t, _), d) in fr.types.iter().zip(data) { added.push((*t, d)); }
    }
    let mut l = Vec::with_capacity(8 * list.len());
    for v in &list { l.extend(v.to_le_bytes()); }
    ensure!(l.len() < MOST, "too many records");
    added.push((7, l));
    for (t, d) in &added {
        pad(&mut out, 16);
        rows.push((*t, d.len(), B + out.len() as u64));
        out.extend(d);
    }
    pad(&mut out, 16);
    let tab = out.len();
    for (t, n, q) in &rows { out.extend(t.to_le_bytes()); out.extend((*n as u32).to_le_bytes()); out.extend(q.to_le_bytes()); }
    pad(&mut out, 65536);
    put64(&mut out, 0x38, B + tab as u64);
    put16(&mut out, 0x4c, rows.len() as u16);
    let n = list.len() as u32;
    put32(&mut out, b.root + 0x28, n);
    put32(&mut out, b.root + 0x2c, n);
    put64(&mut out, b.root + 0x30, (nb + added.len()) as u64);
    unify(&out, reg.len(), &[], &[7])
}

/// where the references to blocks added after the first `nb` lie (offsets in the file)
fn refs(z: &[u8], r: &[(u32, usize, u64)], s: &Schemas, nb: usize) -> BTreeSet<usize> {
    let n = r.len();
    let ok = |o: usize| { let v = u64_(z, o); let i = (v & 0xfffff) as usize; nb < i && i <= n && (v >> 20) < r[i - 1].1.max(1) as u64 };
    let mut l = BTreeSet::new();
    fn walk(h: u32, o: usize, s: &Schemas, ok: &dyn Fn(usize) -> bool, l: &mut BTreeSet<usize>) {
        for f in &s[&h].1 {
            if f[0] == 0x100 { continue }
            let at = o + f[1] as usize;
            match f[2] & 0xff {
                5 => walk(f[3], at, s, ok, l),
                0x5c => { if ok(at + 8) { l.insert(at + 8); } }
                7 | 0x42 | 0x52 | 0x50 => { if ok(at) { l.insert(at); } }
                _ => {}
            }
        }
    }
    for &(t, k, q) in r {
        let a = (q - B) as usize;
        if let Some((size, _)) = s.get(&t) {
            for i in 0..k / size { walk(t, a + i * size, s, &ok, &mut l); }
        } else if t == 7 {
            let mut i = 0;
            while i + 7 < k { if ok(a + i) { l.insert(a + i); } i += 8; }
        } else if t == 0x5c {
            let mut i = 0;
            while i + 15 < k { if ok(a + i + 8) { l.insert(a + i + 8); } i += 16; }
        }
    }
    l
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Item { Block(usize), Table, Meta }

/// `out`: a stock file of `size` bytes, blocks added behind it and the whole block table last. `whole`: types whose
/// added block replaces the stock one
pub fn unify(out: &[u8], size: usize, extra: &[usize], whole: &[u32]) -> Result<Vec<u8>> {
    let r = rows(out);
    let s = schemas(out);
    ensure!((u64_(out, 0x38) - B) as usize >= size && size % 16 == 0, "not a register with blocks added");
    let nb = r.iter().position(|x| (x.2 - B) as usize >= size).unwrap_or(r.len());
    ensure!(r[nb..].iter().all(|x| (x.2 - B) as usize >= size) && r[..nb].iter().all(|x| (x.2 - B) as usize + x.1 <= size), "blocks out of order");
    let mut l = refs(out, &r, &s, nb);
    l.extend(extra.iter().copied());
    let mut content: Vec<Vec<u8>> = r[..nb].iter().map(|&(_, k, q)| out[(q - B) as usize..(q - B) as usize + k].to_vec()).collect();
    let mut types: Vec<u32> = r[..nb].iter().map(|x| x.0).collect();
    for t in whole {
        ensure!(types.iter().filter(|x| *x == t).count() == 1, "type {t:x}: not one block");
        let j = types.iter().position(|x| x == t).unwrap();
        content[j].clear();
    }
    let mut place: HashMap<usize, (usize, usize)> = HashMap::new();
    for i in nb..r.len() {
        let (t, k, q) = r[i];
        let data = &out[(q - B) as usize..(q - B) as usize + k];
        let home: Vec<usize> = (0..nb).filter(|&j| types[j] == t && content[j].len() + 16 + k <= MOST).collect();
        if let Some(&j) = home.last() {
            let c = &mut content[j];
            if let Some((sz, _)) = s.get(&t) { ensure!(c.len() % sz == 0, "block {t:x} not whole structs"); } else { pad(c, 16); }
            place.insert(i, (j, c.len()));
            c.extend(data);
        } else {
            types.push(t);
            content.push(data.to_vec());
            place.insert(i, (content.len() - 1, 0));
        }
    }
    let heads: Vec<usize> = [0x28, 0x30, 0x40].into_iter().filter(|&o| { let v = u64_(out, o); B <= v && v < B + size as u64 }).collect();
    let cut = heads.iter().map(|&o| (u64_(out, o) - B) as usize).min().context("no closing tables")?;
    let mut covered: Vec<(usize, usize, Item)> = r[..nb].iter().enumerate().filter(|(_, x)| x.1 > 0).map(|(j, &(_, k, q))| ((q - B) as usize, (q - B) as usize + k, Item::Block(j))).collect();
    covered.sort();
    let m = (u64_(out, 8) - B) as usize;
    let mut holes = Vec::new();
    let mut at = 0x60;
    for &(a, b, _) in &covered { if a > at { holes.push((at, a)); } at = at.max(b); }
    if cut > at { holes.push((at, cut)); }
    let mut items = covered.clone();
    let mut old_table: Option<usize> = None;
    for &(a, b) in &holes {
        if out[a..b].iter().all(|&c| c == 0) { continue }
        let mut x: Vec<u8> = out[a..b].to_vec();
        let lim = 16.min((b - a).saturating_sub(15));
        let mut g = 0;
        let mut hit = false;
        while g < lim { if u32_(out, a + g) == r[0].0 && u32_(out, a + g + 4) as usize == r[0].1 { hit = true; break } g += 8; }
        if hit {
            let g = (0..16).step_by(8).find(|&g| u32_(out, a + g) == r[0].0).unwrap();
            old_table = Some(a + g);
            items.push((a + g, a + g + 16 * nb, Item::Table));
            x = out[a + g + 16 * nb..b].to_vec();
            x.extend(&out[a..a + g]);
        }
        if x.iter().any(|&c| c != 0) {
            if m < a || m >= b { bail!("unknown data in a hole at {a:#x}") }
            items.push((m, b.min(m + 0x30), Item::Meta));
            ensure!(out[a..m].iter().all(|&c| c == 0) || old_table.is_some_and(|t| a <= t && t < m), "data before the root's head");
        }
    }
    ensure!(old_table.is_some(), "no block table found");
    items.sort();
    if !items.iter().any(|i| i.2 == Item::Meta) { ensure!(m == 0 || covered.iter().any(|&(a, b, _)| a <= m && m < b), "root head outside the blocks"); }
    let mut z: Vec<u8> = out[..0x60].to_vec();
    let mut pos: HashMap<usize, usize> = HashMap::new();
    let (mut tab, mut root) = (None, None);
    let big = size % 65536 != 0;
    let put = |z: &mut Vec<u8>, data: &[u8], al: usize| -> usize {
        pad(z, al);
        if big && !data.is_empty() && z.len() / 65536 != (z.len() + data.len() - 1) / 65536 { pad(z, 65536); }
        let a = z.len();
        z.extend(data);
        a
    };
    for &(a, b, w) in &items {
        match w {
            Item::Block(j) => { let p = put(&mut z, &content[j], if a % 16 == 0 { 16 } else { 8 }); pos.insert(j, p); }
            Item::Table => tab = Some(put(&mut z, &vec![0u8; 16 * types.len()], 16)),
            Item::Meta => root = Some(put(&mut z, &out[a..b], 16)),
        }
    }
    for j in 0..types.len() { if !pos.contains_key(&j) { let p = put(&mut z, &content[j], 16); pos.insert(j, p); } }
    let tab = tab.unwrap();
    let root = match root {
        Some(r_) => r_,
        None => {
            let &(_, _, w) = covered.iter().find(|&&(a, b, _)| a <= m && m < b).context("root head")?;
            let Item::Block(j) = w else { bail!("root head") };
            pos[&j] + m - (r[j].2 - B) as usize
        }
    };
    for (j, t) in types.iter().enumerate() {
        put32(&mut z, tab + 16 * j, *t);
        put32(&mut z, tab + 16 * j + 4, content[j].len() as u32);
        put64(&mut z, tab + 16 * j + 8, B + pos[&j] as u64);
    }
    for &o in &l {
        let i = r.iter().position(|&(_, k, q)| (q - B) as usize <= o && o < (q - B) as usize + k).context("a reference outside the blocks")?;
        let (j, base) = place.get(&i).copied().unwrap_or((i, 0));
        let v = u64_(out, o);
        let &(jj, off) = place.get(&((v & 0xfffff) as usize - 1)).context("a reference to a block not added")?;
        let at = pos[&j] + base + o - (r[i].2 - B) as usize;
        put64(&mut z, at, (jj as u64 + 1) | ((v >> 20) + off as u64) << 20);
    }
    // the closing tables, from the next page but one at the earliest
    let last = z.len();
    let mut b = last.div_ceil(4096) * 4096;
    let room = if size % 65536 == 0 { 4096 } else { 0 };
    b += room;
    b += ((cut as i64 - b as i64).rem_euclid(16)) as usize;
    let mut end = out[..size].iter().rposition(|&c| c != 0).map(|p| p + 1).unwrap_or(0);
    end = size.min(end.div_ceil(16) * 16 + 16);
    z.resize(b, 0);
    z.extend(&out[cut..end]);
    let mv = b as i64 - cut as i64;
    for &o in &heads { let v = u64_(out, o); put64(&mut z, o, (v as i64 + mv) as u64); }
    put64(&mut z, 0x38, B + tab as u64);
    put16(&mut z, 0x4c, types.len() as u16);
    put64(&mut z, 8, B + root as u64);
    for (head, cnt, step, at_) in [(0x28usize, 0x48usize, 0x20usize, 0x10usize), (0x30, 0x4a, 0x18, 8)] {
        let q = u64_(&z, head);
        if B <= q && q < B + z.len() as u64 {
            for k in 0..u16_(&z, cnt) as usize {
                let o = (q - B) as usize + step * k + at_;
                let v = u64_(&z, o);
                if B <= v && v < B + size as u64 {
                    ensure!((v - B) as usize >= cut, "a table pointing before the tables");
                    put64(&mut z, o, (v as i64 + mv) as u64);
                }
            }
        }
    }
    pad(&mut z, if size % 65536 == 0 { 65536 } else { 16 });
    let rr = rows(&z);
    ensure!(rr.iter().all(|&(_, k, q)| (q - B) as usize + k <= b) && rr.len() == types.len(), "layout check failed");
    Ok(z)
}

/// the walk list (a sorted map of 16-byte entries, name64 first) with `entries` added
pub fn walk_merge(d: &[u8], entries: &[Vec<u8>]) -> Result<Vec<u8>> {
    let b = rows(d);
    ensure!(b.iter().map(|x| x.0).collect::<Vec<_>>() == [0x100, 0x2bf7_6252], "not the walk list");
    let root = (b[1].2 - B) as usize;
    let (one, n, c) = (u64_(d, root), u16_(d, root + 16) as usize, u16_(d, root + 18) as usize);
    ensure!(one == 1 && n == c && n * 16 == b[0].1, "walk list root");
    let at0 = (b[0].2 - B) as usize;
    let mut e: Vec<Vec<u8>> = (0..n).map(|i| d[at0 + 16 * i..at0 + 16 * i + 16].to_vec()).collect();
    for x in entries {
        ensure!(x.len() == 16, "a walk entry is 16 bytes");
        if !e.iter().any(|y| y[..8] == x[..8]) { e.push(x.clone()); }
    }
    e.sort_by_key(|x| u64_(x, 0));
    let m = e.len();
    if m == n { return Ok(d.to_vec()) }
    let mut out = d.to_vec();
    pad(&mut out, 16);
    let at = out.len();
    for x in &e { out.extend(x); }
    let tab = out.len();
    for (t, s, o) in b.iter().copied().chain([(0x100u32, 16 * m, B + at as u64)]) { out.extend(t.to_le_bytes()); out.extend((s as u32).to_le_bytes()); out.extend(o.to_le_bytes()); }
    put64(&mut out, 0x38, B + tab as u64);
    put16(&mut out, 0x4c, 3);
    put64(&mut out, root, 1);
    put64(&mut out, root + 8, 3);
    put16(&mut out, root + 16, m as u16);
    put16(&mut out, root + 18, m as u16);
    unify(&out, d.len(), &[root + 8], &[0x100])
}
