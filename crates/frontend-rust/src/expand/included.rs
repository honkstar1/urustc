//! Where the modules that an included source declares have their files:
//! beside that source, not beside the module that includes it.

use super::{Pending, Session};
use crate::names::load::ModDir;

/// The directory of a requested path.
pub(super) fn directory_of(path: &str) -> std::path::PathBuf {
    let parent = std::path::Path::new(path).parent();
    parent.map_or_else(std::path::PathBuf::new, std::path::Path::to_path_buf)
}

impl Session<'_> {
    /// Where the file modules that the output of invocation `p` declares are
    /// found: beside the included file that holds the call, or the call whose
    /// output that is, and so on; otherwise where its module looks for them.
    /// (A module that the included file declares looks there itself.)
    pub(super) fn call_dir(&self, p: &Pending) -> ModDir {
        let state = self.c.pa8.as_ref().expect("expansion state");
        let mut context = p.parent;
        while context != 0 {
            let call = &state.invocations[context as usize - 1];
            if call.module != p.ctx.module {
                break;
            }
            let mut includes = state.files[call.file as usize].includes.iter();
            if let Some(include) = includes.find(|include| include.cause == context) {
                return ModDir {
                    dir: directory_of(&include.path),
                    relative: None,
                };
            }
            context = call.parent;
        }
        self.c.module_dir(p.ctx.module)
    }
}
