//! Bounded ZIP transport for declarative Saksham files (stored or DEFLATE entries).
use std::{collections::BTreeMap, io::{Read, Write}};

pub const MAX_ARCHIVE: usize = 24 * 1024 * 1024;
const MAX_EXPANDED: usize = 96 * 1024 * 1024;
const MAX_ENTRY: usize = 16 * 1024 * 1024;
const MAX_FILES: usize = 2048;
type Result<T> = std::result::Result<T, String>;
fn u16_at(b: &[u8], p: usize) -> Result<u16> {
    Ok(u16::from_le_bytes(b.get(p..p+2).ok_or("Truncated Saksham archive.")?.try_into().unwrap()))
}
fn u32_at(b: &[u8], p: usize) -> Result<u32> {
    Ok(u32::from_le_bytes(b.get(p..p+4).ok_or("Truncated Saksham archive.")?.try_into().unwrap()))
}
pub fn safe_path(name: &str) -> bool {
    !name.is_empty() && name.len() <= 240 && !name.contains(['\\', ':', '\0','<','>','"','|','?','*'])
        && name.split('/').all(|s| !s.is_empty() && s != "." && s != ".."
            && !s.ends_with(['.', ' ']) && !s.chars().any(char::is_control)
            && {let base=s.split('.').next().unwrap().to_ascii_uppercase();!matches!(base.as_str(),"CON"|"PRN"|"AUX"|"NUL")&&!(base.len()==4&&(base.starts_with("COM")||base.starts_with("LPT"))&&matches!(base.as_bytes()[3],b'1'..=b'9'))})
}
pub fn read(bytes: &[u8]) -> Result<BTreeMap<String, Vec<u8>>> {
    if bytes.len() > MAX_ARCHIVE { return Err("Saksham file exceeds the 24 MiB import limit.".into()); }
    let end = bytes.len().checked_sub(22).ok_or("Not a Saksham ZIP file.")?;
    if u32_at(bytes,end)? != 0x06054b50 || u16_at(bytes,end+20)? != 0 {
        return Err("Expected a complete Saksham ZIP without a comment.".into());
    }
    let count = u16_at(bytes,end+10)? as usize;
    if count == 0 || count > MAX_FILES || u16_at(bytes,end+4)? != 0 || u16_at(bytes,end+6)? != 0
        || u16_at(bytes,end+8)? as usize != count { return Err("Unsupported archive layout.".into()); }
    let central = u32_at(bytes,end+16)? as usize;
    if central.checked_add(u32_at(bytes,end+12)? as usize) != Some(end) {
        return Err("Invalid archive directory.".into());
    }
    let mut at = central;
    let mut total = 0usize;
    let mut entries = BTreeMap::new();
    let mut names = std::collections::BTreeSet::new();
    let mut ranges = Vec::new();
    for _ in 0..count {
        if u32_at(bytes,at)? != 0x02014b50 { return Err("Invalid ZIP directory entry.".into()); }
        let flags = u16_at(bytes,at+8)?;
        let method = u16_at(bytes,at+10)?;
        if flags & !0x0800 != 0 || !matches!(method,0|8) { return Err("Unsupported ZIP compression or encryption.".into()); }
        let crc = u32_at(bytes,at+16)?;
        let packed = u32_at(bytes,at+20)? as usize;
        let expanded = u32_at(bytes,at+24)? as usize;
        total = total.checked_add(expanded).ok_or("Archive is too large.")?;
        if expanded > MAX_ENTRY || total > MAX_EXPANDED { return Err("Expanded Saksham content exceeds the import limit.".into()); }
        let n = u16_at(bytes,at+28)? as usize;
        let extra = u16_at(bytes,at+30)? as usize;
        let comment = u16_at(bytes,at+32)? as usize;
        if u16_at(bytes,at+34)? != 0 || (u32_at(bytes,at+38)? >> 16) & 0xf000 == 0xa000 {
            return Err("Links and multi-disk entries are not supported.".into());
        }
        let raw = bytes.get(at+46..at+46+n).ok_or("Truncated file name.")?;
        let name = std::str::from_utf8(raw).map_err(|_|"File names must use UTF-8.")?;
        if !safe_path(name) || !names.insert(name.to_lowercase()) { return Err("Unsafe or duplicate archive path.".into()); }
        let local = u32_at(bytes,at+42)? as usize;
        if u32_at(bytes,local)? != 0x04034b50 || u16_at(bytes,local+6)? != flags
            || u16_at(bytes,local+8)? != method || u32_at(bytes,local+14)? != crc
            || u32_at(bytes,local+18)? as usize != packed || u32_at(bytes,local+22)? as usize != expanded {
            return Err("ZIP headers disagree.".into());
        }
        let ln = u16_at(bytes,local+26)? as usize;
        let le = u16_at(bytes,local+28)? as usize;
        if bytes.get(local+30..local+30+ln) != Some(raw) { return Err("ZIP file names disagree.".into()); }
        let start = local.checked_add(30+ln+le).ok_or("Invalid ZIP offset.")?;
        let stop = start.checked_add(packed).ok_or("Invalid ZIP size.")?;
        if stop > central || ranges.iter().any(|&(a,b)| local < b && stop > a) { return Err("Overlapping archive entries.".into()); }
        ranges.push((local,stop));
        let input = bytes.get(start..stop).ok_or("Truncated asset.")?;
        let data = if method == 0 { input.to_vec() } else {
            let mut output = Vec::with_capacity(expanded.min(1024*1024));
            let mut decoder = flate2::read::DeflateDecoder::new(input);
            decoder.by_ref().take(expanded as u64 + 1).read_to_end(&mut output).map_err(|_|"Invalid compressed content.")?;
            if decoder.total_in() as usize != packed { return Err("Invalid compressed content length.".into()); }
            output
        };
        if data.len() != expanded || crc32fast::hash(&data) != crc { return Err("A Saksham entry is damaged.".into()); }
        entries.insert(name.to_owned(),data);
        at = at.checked_add(46+n+extra+comment).ok_or("Invalid ZIP directory.")?;
        if at > end { return Err("Truncated ZIP directory.".into()); }
    }
    if at != end { return Err("Unexpected archive directory content.".into()); }
    Ok(entries)
}
fn put16(out: &mut Vec<u8>, n: u16) { out.extend(n.to_le_bytes()); }
fn put32(out: &mut Vec<u8>, n: u32) { out.extend(n.to_le_bytes()); }
pub fn write(entries: &BTreeMap<String,Vec<u8>>) -> Result<Vec<u8>> {
    if entries.len() > MAX_FILES { return Err("Too many files.".into()); }
    let mut out = Vec::new(); let mut directory = Vec::new();
    for (name,data) in entries {
        if !safe_path(name) || data.len() > MAX_ENTRY { return Err(format!("Invalid entry: {name}")); }
        let mut encoder = flate2::write::DeflateEncoder::new(Vec::new(),flate2::Compression::default());
        encoder.write_all(data).map_err(|e|e.to_string())?;
        let packed = encoder.finish().map_err(|e|e.to_string())?;
        let offset = out.len() as u32; let crc = crc32fast::hash(data);
        put32(&mut out,0x04034b50); put16(&mut out,20); put16(&mut out,0x800); put16(&mut out,8);
        put16(&mut out,0); put16(&mut out,33); put32(&mut out,crc);
        put32(&mut out,packed.len() as u32); put32(&mut out,data.len() as u32);
        put16(&mut out,name.len() as u16); put16(&mut out,0); out.extend(name.as_bytes()); out.extend(&packed);
        put32(&mut directory,0x02014b50); put16(&mut directory,20); put16(&mut directory,20);
        put16(&mut directory,0x800); put16(&mut directory,8); put16(&mut directory,0); put16(&mut directory,33);
        put32(&mut directory,crc); put32(&mut directory,packed.len() as u32); put32(&mut directory,data.len() as u32);
        put16(&mut directory,name.len() as u16); put16(&mut directory,0); put16(&mut directory,0);
        put16(&mut directory,0); put16(&mut directory,0); put32(&mut directory,0); put32(&mut directory,offset);
        directory.extend(name.as_bytes());
    }
    let offset = out.len() as u32; let size = directory.len() as u32; out.extend(directory);
    put32(&mut out,0x06054b50); put16(&mut out,0); put16(&mut out,0);
    put16(&mut out,entries.len() as u16); put16(&mut out,entries.len() as u16);
    put32(&mut out,size); put32(&mut out,offset); put16(&mut out,0);
    read(&out)?; Ok(out)
}

#[cfg(test)] mod tests {
    use super::*;
    #[test] fn deterministic_round_trip_and_damage_rejection() {
        let source = BTreeMap::from([("manifest.json".into(),br#"{"version":1}"#.to_vec()),("assets/test.txt".into(),vec![42;4096])]);
        let bytes=write(&source).unwrap(); assert_eq!(read(&bytes).unwrap(),source); assert_eq!(write(&source).unwrap(),bytes);
        let mut damaged=bytes.clone(); let central=u32_at(&bytes,bytes.len()-6).unwrap() as usize;
        damaged[14]^=1;damaged[central+16]^=1;assert!(read(&damaged).is_err());
        assert!(read(&bytes[..bytes.len()-1]).is_err());
    }
    #[test] fn traversal_absolute_and_ambiguous_paths_are_rejected() {
        for name in ["../x","/x","a/../b","C:/x","a\\b","a//b","a./b","a /b"] { assert!(!safe_path(name),"{name}"); }
        let entries=BTreeMap::from([("A.json".into(),vec![]),("a.json".into(),vec![])]); assert!(write(&entries).is_err());
    }
}
