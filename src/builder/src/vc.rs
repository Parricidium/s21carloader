//! The game's car list (vehiclecontent, a PSIN file) with cars added: each is named in the cars list (block 5 +64),
//! the lights/sheets list (block 2 +32) and the hash list (block 1 +8). Grown lists go to the end of their block.
use anyhow::{ensure, Context, Result};

pub fn joaat(s: &str) -> u32 {
    let mut h: u32 = 0;
    for c in s.to_lowercase().bytes() { h = h.wrapping_add(c as u32); h = h.wrapping_add(h << 10); h ^= h >> 6; }
    h = h.wrapping_add(h << 3); h ^= h >> 11; h.wrapping_add(h << 15)
}

fn checksum(d: &[u8]) -> u32 {
    let mut h: u32 = 0x3FAC_7125;
    for &c in d { h = h.wrapping_add(c as i8 as i32 as u32); h = h.wrapping_add(h << 10); h ^= h >> 6; }
    h = h.wrapping_add(h << 3); h ^= h >> 11; h.wrapping_add(h << 15)
}

struct Psin { head: Vec<u8>, blocks: Vec<Vec<u8>>, rest: Vec<u8> }

fn parse(d: &[u8]) -> Result<Psin> {
    ensure!(d.len() > 16 && &d[..4] == b"PSIN", "not a PSIN file");
    let size = u32::from_be_bytes(d[4..8].try_into()?) as usize;
    ensure!(size <= d.len(), "PSIN size");
    let mut at = 8;
    let mut sizes = Vec::new();
    loop {
        ensure!(at + 24 <= d.len(), "PSIN head");
        let s = u32::from_le_bytes(d[at + 4..at + 8].try_into()?) as usize;
        let pad = u64::from_le_bytes(d[at + 8..at + 16].try_into()?);
        sizes.push(s);
        at += 16;
        if d[at..at + 8] == [0x70; 8] || pad != 0xAAAA_AAAA_AAAA_AAAA { break }
    }
    let head = d[..at].to_vec();
    let mut blocks = Vec::new();
    for s in sizes {
        let start = at.div_ceil(16) * 16;
        ensure!(start + s <= size, "PSIN block");
        blocks.push(d[start..start + s].to_vec());
        at = start + s;
    }
    Ok(Psin { head, blocks, rest: d[size..].to_vec() })
}

fn build(p: &Psin) -> Result<Vec<u8>> {
    let mut out = p.head.clone();
    for (k, b) in p.blocks.iter().enumerate() { out[8 + 16 * k + 4..8 + 16 * k + 8].copy_from_slice(&(b.len() as u32).to_le_bytes()); }
    for (k, b) in p.blocks.iter().enumerate() {
        let n = (16 - out.len() % 16) % 16;
        out.extend(std::iter::repeat_n(if k == 0 { 0x70 } else { 0 }, n));
        out.extend(b);
    }
    out.resize(out.len().div_ceil(16) * 16, 0);
    let n = out.len() as u32;
    out[4..8].copy_from_slice(&n.to_be_bytes());
    out.extend(&p.rest);
    let c = out.windows(4).rposition(|w| w == b"CHKS").ok_or_else(|| anyhow::anyhow!("no CHKS"))?;
    ensure!(u32::from_be_bytes(out[c + 4..c + 8].try_into()?) == 20, "CHKS size");
    out[c + 8..c + 16].fill(0);
    let total = checksum(&out);
    let len = out.len() as u32;
    out[c + 8..c + 12].copy_from_slice(&len.to_be_bytes());
    out[c + 12..c + 16].copy_from_slice(&total.to_be_bytes());
    Ok(out)
}

fn arr(p: &Psin, bi: usize, o: usize) -> (usize, usize, usize) {
    let b = &p.blocks[bi - 1];
    let n = u32::from_le_bytes(b[o..o + 4].try_into().unwrap()) as usize;
    let q = u64::from_le_bytes(b[o + 8..o + 16].try_into().unwrap());
    (n, (q & 0xfffff) as usize - 1, (q >> 20) as usize)
}

fn items(p: &Psin, bi: usize, o: usize, size: usize) -> Vec<Vec<u8>> {
    let (n, tb, to) = arr(p, bi, o);
    (0..n).map(|i| p.blocks[tb][to + size * i..to + size * (i + 1)].to_vec()).collect()
}

fn text(p: &Psin, raw: &[u8]) -> String {
    if raw[15] >= 0x80 { return String::from_utf8_lossy(&raw[..(raw[15] & 0x7f) as usize]).into_owned() }
    let v = u64::from_le_bytes(raw[..8].try_into().unwrap());
    let l = u16::from_le_bytes(raw[8..10].try_into().unwrap()) as usize;
    let (b, o) = ((v & 0xfffff) as usize - 1, (v >> 20) as usize);
    String::from_utf8_lossy(&p.blocks[b][o..o + l]).into_owned()
}

fn grow(p: &mut Psin, bi: usize, o: usize, size: usize, new: &[Vec<u8>]) {
    if new.is_empty() { return }
    let (n, tb, _) = arr(p, bi, o);
    let old = items(p, bi, o, size);
    let z = &mut p.blocks[tb];
    z.resize(z.len().div_ceil(16) * 16, 0);
    let at = z.len();
    for x in old.iter().chain(new) { z.extend(x); }
    let m = (n + new.len()) as u32;
    let b = &mut p.blocks[bi - 1];
    b[o..o + 4].copy_from_slice(&m.to_le_bytes());
    b[o + 4..o + 8].copy_from_slice(&m.to_le_bytes());
    b[o + 8..o + 16].copy_from_slice(&((tb as u64 + 1) | (at as u64) << 20).to_le_bytes());
}

fn inline(s: &str) -> Result<Vec<u8>> {
    let e = s.as_bytes();
    ensure!(!e.is_empty() && e.len() <= 15, "car name {s:?}: 1 to 15 characters");
    let mut v = e.to_vec();
    v.resize(15, 0);
    v.push(0x80 | e.len() as u8);
    Ok(v)
}

/// the car list `data` with `cars` added (those it names already are left alone)
pub fn merge(data: &[u8], cars: &[String]) -> Result<Vec<u8>> {
    let mut p = parse(data)?;
    let have: Vec<String> = items(&p, 5, 64, 16).iter().map(|r| text(&p, r)).collect();
    let cars: Vec<&String> = cars.iter().filter(|c| !have.contains(c)).collect();
    if cars.is_empty() { return Ok(data.to_vec()) }
    let lights: Vec<String> = items(&p, 2, 32, 16).iter().map(|r| text(&p, r)).collect();
    let hashes: Vec<u32> = items(&p, 1, 8, 4).iter().map(|r| u32::from_le_bytes(r[..4].try_into().unwrap())).collect();
    let a = cars.iter().map(|c| inline(c)).collect::<Result<Vec<_>>>()?;
    let b = cars.iter().filter(|c| !lights.contains(c)).map(|c| inline(c)).collect::<Result<Vec<_>>>()?;
    let h: Vec<Vec<u8>> = cars.iter().map(|c| joaat(c)).filter(|h| !hashes.contains(h)).map(|h| h.to_le_bytes().to_vec()).collect();
    grow(&mut p, 5, 64, 16, &a);
    grow(&mut p, 2, 32, 16, &b);
    grow(&mut p, 1, 8, 4, &h);
    build(&p)
}

/// the cars a list names
pub fn names(data: &[u8]) -> Result<Vec<String>> {
    let p = parse(data)?;
    Ok(items(&p, 5, 64, 16).iter().map(|r| text(&p, r)).collect())
}

fn rd(f: &[u8], at: &mut usize) -> Result<u32> {
    ensure!(*at + 4 <= f.len(), "fragment cut short");
    let v = u32::from_le_bytes(f[*at..*at + 4].try_into()?);
    *at += 4;
    Ok(v)
}

/// a PSIN file with append fragments ("S21PSIN1", see s21models.py) added
pub fn psin_append(data: &[u8], frags: &[Vec<u8>]) -> Result<Vec<u8>> {
    let mut p = parse(data)?;
    for f in frags {
        ensure!(f.len() >= 24 && &f[..8] == b"S21PSIN1", "not a PSIN fragment");
        let mut at = 8;
        let (nb, nf, na, nm) = (rd(f, &mut at)?, rd(f, &mut at)?, rd(f, &mut at)?, rd(f, &mut at)?);
        let mut parts: Vec<(usize, Vec<u8>)> = Vec::new();
        for _ in 0..nb {
            let (blk, n) = (rd(f, &mut at)? as usize, rd(f, &mut at)? as usize);
            ensure!(blk < p.blocks.len() && at + n <= f.len(), "fragment block");
            parts.push((blk, f[at..at + n].to_vec()));
            at += n;
        }
        let base: std::collections::HashMap<usize, usize> = parts.iter().map(|(b, _)| (*b, p.blocks[*b].len())).collect();
        let r = |tb: usize, to: usize| -> Result<u64> { Ok((tb as u64 + 1) | ((*base.get(&tb).ok_or_else(|| anyhow::anyhow!("fixup to a block not given"))? + to) as u64) << 20) };
        for _ in 0..nf {
            let (blk, o, tb, to) = (rd(f, &mut at)? as usize, rd(f, &mut at)? as usize, rd(f, &mut at)? as usize, rd(f, &mut at)? as usize);
            let v = r(tb, to)?;
            let z = &mut parts.iter_mut().find(|x| x.0 == blk).ok_or_else(|| anyhow::anyhow!("fixup in a block not given"))?.1;
            ensure!(o + 8 <= z.len(), "fixup outside");
            z[o..o + 8].copy_from_slice(&v.to_le_bytes());
        }
        for (blk, z) in &parts { p.blocks[*blk].extend(z); }
        for _ in 0..na {
            let (ab, ao, size, n) = (rd(f, &mut at)? as usize, rd(f, &mut at)? as usize, rd(f, &mut at)? as usize, rd(f, &mut at)? as usize);
            ensure!(at + size * n <= f.len(), "fragment array");
            let mut it = f[at..at + size * n].to_vec();
            at += size * n;
            for i in 0..n {
                for _ in 0..rd(f, &mut at)? {
                    let (o, tb, to) = (rd(f, &mut at)? as usize, rd(f, &mut at)? as usize, rd(f, &mut at)? as usize);
                    let v = r(tb, to)?;
                    it[i * size + o..i * size + o + 8].copy_from_slice(&v.to_le_bytes());
                }
            }
            let (c, tb, to) = arr(&p, ab + 1, ao);
            ensure!(to + c * size == p.blocks[tb].len(), "the array is not at its block's end");
            p.blocks[tb].extend(&it);
            let m = (c + n) as u32;
            let b = &mut p.blocks[ab];
            b[ao..ao + 4].copy_from_slice(&m.to_le_bytes());
            b[ao + 4..ao + 8].copy_from_slice(&m.to_le_bytes());
        }
        // arrays (u64 pointer, u16 count, u16 capacity) moved to their block's end with the car's items
        for _ in 0..nm {
            let (rb, ro, size, n, align) = (rd(f, &mut at)? as usize, rd(f, &mut at)? as usize, rd(f, &mut at)? as usize, rd(f, &mut at)? as usize, rd(f, &mut at)? as usize);
            ensure!(rb < p.blocks.len() && ro + 12 <= p.blocks[rb].len() && at + size * n <= f.len() && align > 0, "fragment moving array");
            let mut it = f[at..at + size * n].to_vec();
            at += size * n;
            for i in 0..n {
                for _ in 0..rd(f, &mut at)? {
                    let (o, tb, to) = (rd(f, &mut at)? as usize, rd(f, &mut at)? as usize, rd(f, &mut at)? as usize);
                    let v = r(tb, to)?;
                    it[i * size + o..i * size + o + 8].copy_from_slice(&v.to_le_bytes());
                }
            }
            let q = u64::from_le_bytes(p.blocks[rb][ro..ro + 8].try_into()?);
            let c = u16::from_le_bytes(p.blocks[rb][ro + 8..ro + 10].try_into()?) as usize;
            let tb = ((q & 0xfffff) as usize).checked_sub(1).context("a null array")?;
            let mut to = (q >> 20) as usize;
            ensure!(tb < p.blocks.len() && to + c * size <= p.blocks[tb].len(), "moving array outside its block");
            if to + c * size == p.blocks[tb].len() {
                p.blocks[tb].extend(&it); // already moved by another car
            } else {
                let old = p.blocks[tb][to..to + c * size].to_vec();
                let pad = (align - p.blocks[tb].len() % align) % align;
                p.blocks[tb].extend(std::iter::repeat(0u8).take(pad));
                to = p.blocks[tb].len();
                p.blocks[tb].extend(&old);
                p.blocks[tb].extend(&it);
            }
            let m = (c + n) as u16;
            let b = &mut p.blocks[rb];
            b[ro..ro + 8].copy_from_slice(&((tb as u64 + 1) | (to as u64) << 20).to_le_bytes());
            b[ro + 8..ro + 10].copy_from_slice(&m.to_le_bytes());
            b[ro + 10..ro + 12].copy_from_slice(&m.to_le_bytes());
        }
        ensure!(at == f.len(), "fragment of the wrong length");
    }
    build(&p)
}

/// end of the last top-level <Item> of the XML list after <data> (and its line end)
fn last_item_end(d: &[u8]) -> Result<usize> {
    let s0 = d.windows(6).position(|w| w == b"<data>").ok_or_else(|| anyhow::anyhow!("no <data>"))? + 6;
    let (mut depth, mut end, mut i) = (0i32, None, s0);
    while i < d.len() {
        if d[i..].starts_with(b"<Item />") { i += 8; continue }
        if d[i..].starts_with(b"<Item>") { depth += 1; i += 6; continue }
        if d[i..].starts_with(b"</Item>") {
            depth -= 1;
            i += 7;
            if depth == 0 { let mut e = i; if d[e..].starts_with(b"\r\n") { e += 2; } end = Some(e); }
            if depth < 0 { break }
            continue
        }
        if depth == 0 && d[i..].starts_with(b"</") { break }
        i += 1;
    }
    end.ok_or_else(|| anyhow::anyhow!("no item in the list"))
}

/// the tints (XML) with the cars' items after the last one
pub fn tints_merge(base: &[u8], parts: &[Vec<u8>]) -> Result<Vec<u8>> {
    let z = last_item_end(base)?;
    let mut out = base[..z].to_vec();
    for p in parts { out.extend(p); }
    out.extend(&base[z..]);
    Ok(out)
}

/// the rig set manager (RBF0) with the cars' items before its last 4 bytes
pub fn rig_merge(base: &[u8], parts: &[Vec<u8>]) -> Result<Vec<u8>> {
    ensure!(base.len() > 8 && &base[..4] == b"RBF0" && base[base.len() - 4..] == [0xff; 4], "not the rig set manager");
    let n = base.len() - 4;
    let mut out = base[..n].to_vec();
    for p in parts { out.extend(p); }
    out.extend(&base[n..]);
    Ok(out)
}
