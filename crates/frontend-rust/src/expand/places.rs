//! Where expanded syntax comes from: its place in a source file and its hygiene
//! context.

use super::{FileInfo, INHERIT, IncludeRange, OriginRec};
use std::sync::atomic::Ordering::Relaxed;

/// The hygiene context of the syntax at `offset` of unit `file`.
pub fn syntax_context(files: &[FileInfo], file: u32, offset: u32) -> u32 {
    marked_origin(files, file, offset).map_or(0, |origin| origin.context)
}

/// The origin that gives the syntax at `offset` of unit `file` its hygiene
/// context, if any does: source text's is the root.
fn marked_origin(files: &[FileInfo], mut file: u32, mut offset: u32) -> Option<&OriginRec> {
    let mut level = 0;
    loop {
        let info = &files[file as usize];
        if offset < info.src_len {
            return None;
        }
        let origin = find_origin_at(info, offset, level)?;
        if origin.context != INHERIT {
            return (origin.context != 0).then_some(origin);
        }
        file = origin.file;
        offset = origin.src_lo + (offset - origin.lo).min(origin.src_hi - origin.src_lo);
        level += 1;
    }
}

/// The expansion that caused the syntax at `offset` of unit `file`: its
/// hygiene context, except that included syntax, which is unhygienic,
/// keeps its `include!` as the cause of invocations and diagnostics.
pub fn cause_context(files: &[FileInfo], mut file: u32, mut offset: u32) -> u32 {
    loop {
        let info = &files[file as usize];
        if offset < info.src_len {
            return 0;
        }
        if let Some(include) = include_at(info, offset) {
            return include.cause;
        }
        let Some(origin) = find_origin(info, offset) else {
            return 0;
        };
        if origin.context != INHERIT {
            return origin.context;
        }
        file = origin.file;
        offset = origin.src_lo + (offset - origin.lo).min(origin.src_hi - origin.src_lo);
    }
}

/// The number of `origins` that start at `offset` or before it. Questions follow
/// the text, more or less: the search goes out from the last answer `near` in
/// growing steps, and a few of them are enough in a list of thousands.
fn count_up_to(origins: &[OriginRec], near: usize, offset: u32) -> usize {
    let starts = |at: usize| origins[at].lo <= offset;
    let near = near.min(origins.len());
    let (mut low, mut high) = (0, origins.len());
    let mut step = 1;
    if near < high && starts(near) {
        low = near + 1;
        while step < high - near {
            if !starts(near + step) {
                high = near + step;
                break;
            }
            low = near + step + 1;
            step *= 4;
        }
    } else {
        high = near;
        while step <= near {
            if starts(near - step) {
                low = near - step + 1;
                break;
            }
            high = near - step;
            step *= 4;
        }
    }
    low + origins[low..high].partition_point(|origin| origin.lo <= offset)
}

/// The installed include whose copy holds `offset`.
fn include_at(info: &FileInfo, offset: u32) -> Option<&IncludeRange> {
    let at = info.includes.partition_point(|r| r.lo <= offset);
    info.includes[..at]
        .last()
        .filter(|include| offset <= include.hi)
}

/// The requested path of the source that physically holds `offset` of
/// unit `file`: a unit's own path, or the path an included copy was
/// requested by.
pub fn requested_path(files: &[FileInfo], mut file: u32, mut offset: u32) -> &str {
    loop {
        let info = &files[file as usize];
        if offset < info.src_len {
            return &info.path;
        }
        if let Some(include) = include_at(info, offset) {
            return &include.path;
        }
        let Some(origin) = find_origin(info, offset) else {
            return &info.path;
        };
        file = origin.file;
        offset = origin.src_lo + (offset - origin.lo).min(origin.src_hi - origin.src_lo);
    }
}

/// The physical source location of `offset` of unit `file`.
pub fn physical(files: &[FileInfo], mut file: u32, mut offset: u32) -> (u32, u32) {
    loop {
        let info = &files[file as usize];
        if offset < info.src_len {
            return (file, offset);
        }
        let Some(origin) = find_origin(info, offset) else {
            return (file, offset.min(info.src_len));
        };
        file = origin.file;
        let len = origin.src_hi - origin.src_lo;
        offset = origin.src_lo + (offset - origin.lo).min(len.saturating_sub(1));
        if len == 0 {
            offset = origin.src_lo;
        }
    }
}

/// How many levels of expansion have a place of their own where a search starts.
pub(super) const LEVELS: usize = 4;

/// The origin of the syntax at `offset`.
pub(super) fn find_origin(info: &FileInfo, offset: u32) -> Option<&OriginRec> {
    find_origin_at(info, offset, 0)
}

/// The origin of the syntax at `offset`, which `level` expansions led to from
/// the syntax that was asked about.
pub(super) fn find_origin_at(info: &FileInfo, offset: u32, level: usize) -> Option<&OriginRec> {
    let near = &info.near[level % LEVELS];
    let at = count_up_to(&info.origins, near.load(Relaxed) as usize, offset).checked_sub(1)?;
    near.store(at as u32, Relaxed);
    let origin = &info.origins[at];
    // The space after a generated token belongs to it.
    (offset <= origin.hi).then_some(origin)
}

#[cfg(test)]
mod tests {
    use super::{OriginRec, count_up_to};

    #[test]
    fn a_search_finds_the_same_from_every_place() {
        for count in 0..40u32 {
            // Some origins start at the same offset.
            let origins: Vec<OriginRec> = (0..count)
                .map(|k| OriginRec {
                    lo: k / 3 * 5 + 2,
                    hi: 0,
                    file: 0,
                    src_lo: 0,
                    src_hi: 0,
                    context: 0,
                })
                .collect();
            for offset in 0..70 {
                let right = origins.iter().filter(|o| o.lo <= offset).count();
                for near in 0..count as usize + 3 {
                    assert_eq!(count_up_to(&origins, near, offset), right);
                }
            }
        }
    }
}
