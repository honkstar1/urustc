//! The little CodeView that tools need of an object without debug information:
//! its name, how it was compiled and, with `/Z7`, the command that built it.
//! Linkers pad the functions of objects marked hot-patchable, and Live Coding
//! reads the build command of every object.

/// What the records say of one compilation.
#[derive(Default)]
pub struct CodeViewBuild {
    /// The object file's full path.
    pub object: Vec<u8>,
    pub cplusplus: bool,
    pub hotpatch: bool,
    /// The compiler's version, as text.
    pub version: Vec<u8>,
    /// The working folder, the compiler, the source and the command line,
    /// written only on request (`LF_BUILDINFO`).
    pub command: Option<[Vec<u8>; 4]>,
    /// The source and the files it includes, which patching tools watch.
    pub files: Vec<Vec<u8>>,
}

const SIGNATURE: u32 = 4;
const SYMBOLS: u32 = 0xf1;
const STRING_TABLE: u32 = 0xf3;
const FILE_CHECKSUMS: u32 = 0xf4;
const S_OBJNAME: u16 = 0x1101;
const S_COMPILE3: u16 = 0x113c;
const S_BUILDINFO: u16 = 0x114c;
const LF_BUILDINFO: u16 = 0x1603;
const LF_STRING_ID: u16 = 0x1605;
const FIRST_ID: u32 = 0x1000;
const HOT_PATCH: u32 = 0x4000;
const AMD64: u16 = 0xd0;
/// A record's length has two bytes.
const LONGEST: usize = 0xf000;

fn text(out: &mut Vec<u8>, value: &[u8]) {
    out.extend_from_slice(&value[..value.len().min(LONGEST)]);
    out.push(0);
}

/// Appends a record, padded to four bytes as `pad` says.
fn record(out: &mut Vec<u8>, kind: u16, body: &[u8], pad: fn(usize) -> u8) {
    let length = (body.len() + 4).next_multiple_of(4);
    out.extend_from_slice(&((length - 2) as u16).to_le_bytes());
    out.extend_from_slice(&kind.to_le_bytes());
    out.extend_from_slice(body);
    for left in (1..=length - 4 - body.len()).rev() {
        out.push(pad(left));
    }
}

/// Appends a part of `.debug$S`, padded to four bytes.
fn part(out: &mut Vec<u8>, kind: u32, body: &[u8]) {
    out.extend_from_slice(&kind.to_le_bytes());
    out.extend_from_slice(&(body.len() as u32).to_le_bytes());
    out.extend_from_slice(body);
    out.resize(out.len().next_multiple_of(4), 0);
}

impl CodeViewBuild {
    /// The bytes of `.debug$S`, and of `.debug$T` if there are type records.
    pub(super) fn sections(&self) -> (Vec<u8>, Option<Vec<u8>>) {
        let mut symbols = Vec::new();
        let mut body = vec![0; 4];
        text(&mut body, &self.object);
        record(&mut symbols, S_OBJNAME, &body, |_| 0);

        let flags = u32::from(self.cplusplus) | if self.hotpatch { HOT_PATCH } else { 0 };
        let mut body = flags.to_le_bytes().to_vec();
        body.extend_from_slice(&AMD64.to_le_bytes());
        // Neither end's version in numbers.
        body.extend_from_slice(&[0; 16]);
        text(&mut body, &self.version);
        record(&mut symbols, S_COMPILE3, &body, |_| 0);

        let types = self.command.as_ref().map(|[folder, tool, source, line]| {
            let mut types = SIGNATURE.to_le_bytes().to_vec();
            let pad = |left: usize| 0xf0 + left as u8;
            // The order of `LF_BUILDINFO`: the fourth is the type server's
            // PDB, of which there is none.
            let strings: [&[u8]; 5] = [folder, tool, source, b"", line];
            for string in strings {
                let mut body = vec![0; 4];
                text(&mut body, string);
                record(&mut types, LF_STRING_ID, &body, pad);
            }
            let mut body = 5u16.to_le_bytes().to_vec();
            for id in FIRST_ID..FIRST_ID + 5 {
                body.extend_from_slice(&id.to_le_bytes());
            }
            record(&mut types, LF_BUILDINFO, &body, pad);
            let build = (FIRST_ID + 5).to_le_bytes();
            record(&mut symbols, S_BUILDINFO, &build, |_| 0);
            types
        });

        let mut out = SIGNATURE.to_le_bytes().to_vec();
        part(&mut out, SYMBOLS, &symbols);
        if !self.files.is_empty() {
            let (mut names, mut files) = (vec![0], Vec::new());
            for file in &self.files {
                files.extend_from_slice(&(names.len() as u32).to_le_bytes());
                // No checksum.
                files.extend_from_slice(&[0; 4]);
                text(&mut names, file);
            }
            part(&mut out, FILE_CHECKSUMS, &files);
            part(&mut out, STRING_TABLE, &names);
        }
        (out, types)
    }
}
