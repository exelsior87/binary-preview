use std::fmt::Write as _;
use std::fs::File;
use std::io::{self, BufRead, BufReader, Read, Seek, SeekFrom};
use std::ops::Range;
use std::path::Path;

use super::{read_header, ElfInfo};
use crate::binary::invalid_data;

const PT_LOAD: u32 = 1;
const ELF32_PROGRAM_HEADER_SIZE: u64 = 32;

struct MemoryRegion {
    name: String,
    addresses: Range<u64>,
    attributes: String,
}

pub(super) fn inspect(
    elf: &mut File,
    path: &Path,
    file_len: u64,
    header: &[u8],
    info: &ElfInfo,
) -> Option<String> {
    let map = match File::open(path.with_extension("map")) {
        Err(error) if error.kind() == io::ErrorKind::NotFound && path.file_stem()? == "zephyr" => {
            File::open(path.with_file_name("zephyr_final.map"))
        }
        result => result,
    }
    .ok()?;
    let regions = read_regions(BufReader::new(map)).ok()?;
    let ranges = read_load_ranges(elf, file_len, header, info).ok()?;
    if regions.is_empty() || ranges.is_empty() {
        return None;
    }

    Some(format_usage(&regions, &ranges))
}

pub(in crate::binary) fn inspect_map(path: &Path) -> Option<String> {
    let map = File::open(path).ok()?;
    let regions = read_regions(BufReader::new(map)).ok()?;
    if regions.is_empty() {
        return None;
    }

    if let Some(usage) = companion_usage(path, &regions) {
        return Some(usage);
    }
    Some(format_regions(&regions))
}

fn companion_usage(map_path: &Path, regions: &[MemoryRegion]) -> Option<String> {
    let mut elf_path = map_path.with_extension("elf");
    let mut elf = match File::open(&elf_path) {
        Err(error)
            if error.kind() == io::ErrorKind::NotFound
                && map_path.file_stem()? == "zephyr_final" =>
        {
            elf_path.set_file_name("zephyr.elf");
            File::open(&elf_path)
        }
        result => result,
    }
    .ok()?;

    let file_len = elf.metadata().ok()?.len();
    let (header, info) = read_header(&mut elf).ok()?;
    if !info.supports_memory_usage() {
        return None;
    }
    let ranges = read_load_ranges(&mut elf, file_len, &header, &info).ok()?;
    if ranges.is_empty() {
        return None;
    }

    Some(format!(
        "ELF: {}\n\n{}",
        elf_path.file_name()?.to_string_lossy(),
        format_usage(regions, &ranges)
    ))
}

fn format_usage(regions: &[MemoryRegion], ranges: &[Range<u64>]) -> String {
    let mut summary = String::from("Firmware memory usage\n");
    write!(
        summary,
        "{:<18} {:>10} {:>12} {:>12} {:>12} {:>8}",
        "Region", "Origin", "Used (B)", "Size (B)", "Free (B)", "Usage"
    )
    .expect("writing to a String cannot fail");
    for region in regions {
        let size = region.addresses.end - region.addresses.start;
        let used = used_bytes(&region.addresses, ranges);
        let free = size - used;
        let percent = if size == 0 {
            0.0
        } else {
            used as f64 * 100.0 / size as f64
        };
        write!(
            summary,
            "\n{:<18} 0x{:08X} {:>12} {:>12} {:>12} {:>7.2}%",
            region.name, region.addresses.start, used, size, free, percent
        )
        .expect("writing to a String cannot fail");
    }
    summary
}

fn format_regions(regions: &[MemoryRegion]) -> String {
    let mut summary = String::from("Memory regions\n");
    write!(
        summary,
        "{:<18} {:>10} {:>12}  {}",
        "Region", "Origin", "Size (B)", "Attributes"
    )
    .expect("writing to a String cannot fail");
    for region in regions {
        let size = region.addresses.end - region.addresses.start;
        write!(
            summary,
            "\n{:<18} 0x{:08X} {:>12}  {}",
            region.name, region.addresses.start, size, region.attributes
        )
        .expect("writing to a String cannot fail");
    }
    summary
}

fn read_regions(mut map: impl BufRead) -> io::Result<Vec<MemoryRegion>> {
    let mut line = Vec::new();
    while map.read_until(b'\n', &mut line)? != 0 {
        if String::from_utf8_lossy(&line).trim() == "Memory Configuration" {
            break;
        }
        line.clear();
    }

    let mut saw_columns = false;
    let mut regions = Vec::new();
    loop {
        line.clear();
        if map.read_until(b'\n', &mut line)? == 0 {
            break;
        }
        let line = String::from_utf8_lossy(&line);
        let mut fields = line.split_whitespace();
        let Some(name) = fields.next() else {
            if saw_columns {
                break;
            }
            continue;
        };
        if !saw_columns {
            if name != "Name" || fields.next() != Some("Origin") || fields.next() != Some("Length")
            {
                return Err(invalid_data("invalid memory configuration columns"));
            }
            saw_columns = true;
            continue;
        }
        if name == "*default*" {
            continue;
        }
        let start = parse_hex(fields.next())?;
        let length = parse_hex(fields.next())?;
        let end = start
            .checked_add(length)
            .ok_or_else(|| invalid_data("memory region address overflow"))?;
        regions.push(MemoryRegion {
            name: name.into(),
            addresses: start..end,
            attributes: fields.next().unwrap_or_default().into(),
        });
    }
    Ok(regions)
}

fn parse_hex(field: Option<&str>) -> io::Result<u64> {
    let field = field.ok_or_else(|| invalid_data("missing memory region value"))?;
    let digits = field
        .strip_prefix("0x")
        .or_else(|| field.strip_prefix("0X"))
        .unwrap_or(field);
    u64::from_str_radix(digits, 16).map_err(|_| invalid_data("invalid memory region value"))
}

fn read_load_ranges(
    mut elf: impl Read + Seek,
    file_len: u64,
    header: &[u8],
    info: &ElfInfo,
) -> io::Result<Vec<Range<u64>>> {
    let endian = info.endian;
    let offset = u64::from(endian.u32(&header[28..32]));
    let entry_size = u64::from(endian.u16(&header[42..44]));
    let count = u64::from(info.program_headers);
    if offset < 52
        || entry_size < ELF32_PROGRAM_HEADER_SIZE
        || count == u64::from(u16::MAX)
        || offset + count * entry_size > file_len
    {
        return Err(invalid_data("invalid ELF32 program header table"));
    }

    let mut ranges = Vec::new();
    let mut entry = [0; ELF32_PROGRAM_HEADER_SIZE as usize];
    for index in 0..count {
        elf.seek(SeekFrom::Start(offset + index * entry_size))?;
        elf.read_exact(&mut entry)?;
        if endian.u32(&entry[..4]) != PT_LOAD {
            continue;
        }
        let vma = u64::from(endian.u32(&entry[8..12]));
        let lma = u64::from(endian.u32(&entry[12..16]));
        let file_size = u64::from(endian.u32(&entry[16..20]));
        let mem_size = u64::from(endian.u32(&entry[20..24]));
        let file_offset = u64::from(endian.u32(&entry[4..8]));
        if file_size > mem_size || (file_size != 0 && file_offset + file_size > file_len) {
            return Err(invalid_data("invalid ELF32 load segment"));
        }
        if mem_size != 0 {
            ranges.push(vma..vma + mem_size);
        }
        if file_size != 0 {
            ranges.push(lma..lma + file_size);
        }
    }
    ranges.sort_unstable_by_key(|range| range.start);
    Ok(ranges)
}

fn used_bytes(region: &Range<u64>, ranges: &[Range<u64>]) -> u64 {
    let mut covered_end = region.start;
    let mut used = 0;
    for range in ranges {
        let start = range.start.max(covered_end);
        let end = range.end.min(region.end);
        if start < end {
            used += end - start;
            covered_end = end;
        }
    }
    used
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_gnu_ld_regions_and_skips_the_default_region() {
        let map = b"Other map data\r\nMemory Configuration\r\n\r\n\
            Name Origin Length Attributes\r\nFLASH 0x08000000 0x200000 xr\r\n\
            *default* 0x00000000 0xffffffff\r\n\r\nLinker script and memory map\r\n";
        let regions = read_regions(&map[..]).unwrap();
        assert_eq!(regions.len(), 1);
        assert_eq!(regions[0].name, "FLASH");
        assert_eq!(regions[0].addresses, 0x08000000..0x08200000);
        assert_eq!(regions[0].attributes, "xr");
    }

    #[test]
    fn clips_load_ranges_and_counts_overlapping_bytes_once() {
        let ranges = [0..12, 10..15, 12..14, 17..25];
        assert_eq!(used_bytes(&(10..20), &ranges), 8);
    }
}
