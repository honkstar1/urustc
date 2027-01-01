//! Where expanded syntax comes from: its place in a source file and its hygiene
//! context.

use super::{FileInfo, INHERIT, IncludeRange, OriginRec};

/// The hygiene context of the syntax at `offset` of unit `file`.
pub fn syntax_context(files: &[FileInfo], file: u32, offset: u32) -> u32 {
    marked_origin(files, file, offset).map_or(0, |origin| origin.context)
}

/// The origin that gives the syntax at `offset` of unit `file` its hygiene
/// context, if any does: source text's is the root.
fn marked_origin(files: &[FileInfo], mut file: u32, mut offset: u32) -> Option<&OriginRec> {
    loop {
        let info = &files[file as usize];
        if offset < info.src_len {
            return None;
        }
        let origin = find_origin(info, offset)?;
        if origin.context != INHERIT {
            return (origin.context != 0).then_some(origin);
        }
        file = origin.file;
        offset = origin.src_lo + (offset - origin.lo).min(origin.src_hi - origin.src_lo);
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

pub(super) fn find_origin(info: &FileInfo, offset: u32) -> Option<&OriginRec> {
    let at = info.origins.partition_point(|origin| origin.lo <= offset);
    if at == 0 {
        return None;
    }
    let origin = &info.origins[at - 1];
    // The space after a generated token belongs to it.
    (offset <= origin.hi).then_some(origin)
}
