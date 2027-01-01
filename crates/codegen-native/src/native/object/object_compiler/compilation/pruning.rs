//! Which functions and data an object leaves out, since nothing kept refers
//! to them.
use super::*;

/// The walk over what the roots refer to, last found first.
struct Reached {
    ranges: Vec<CodeRange>,
    /// The code range of each slot, or `kNoId`.
    range_of: Vec<u32>,
    program_symbols: u32,
    /// 1 for each program symbol that is data to leave out, so far.
    unused: Vec<u8>,
    /// What another definition's name stands for by default, by symbol, or
    /// `kNoId`. Empty if there is no such name.
    defaults: Vec<u32>,
    functions: Vec<u32>,
    globals: Vec<u32>,
}

impl Reached {
    fn slot(&self, image_symbol: u32) -> usize {
        if image_symbol < Image::kLocalSymbols {
            image_symbol as usize
        } else {
            let local = image_symbol.wrapping_sub(Image::kLocalSymbols);
            self.program_symbols.wrapping_add(local) as usize
        }
    }

    fn reach(&mut self, image_symbol: u32) -> Result<(), BadAlloc> {
        if let Some(unused) = self.unused.get_mut(image_symbol as usize)
            && *unused != 0
        {
            *unused = 0;
            return vector::push(&mut self.globals, image_symbol);
        }
        if let Some(&target) = self.defaults.get(image_symbol as usize)
            && target != kNoId
        {
            self.defaults[image_symbol as usize] = kNoId;
            return self.reach(target);
        }
        let slot = self.slot(image_symbol);
        let Some(&range) = self.range_of.get(slot) else {
            return Ok(());
        };
        if range == kNoId || !self.ranges[range as usize].dropped {
            return Ok(());
        }
        self.ranges[range as usize].dropped = false;
        vector::push(&mut self.functions, range)?;
        let partner = self.ranges[range as usize].cold_partner;
        if partner != kNoId && self.ranges[partner as usize].dropped {
            self.ranges[partner as usize].dropped = false;
            vector::push(&mut self.functions, partner)?;
        }
        Ok(())
    }

    fn reach_initializer(&mut self, p: &Program, symbol: u32) -> Result<(), BadAlloc> {
        // The entry that initializes a variable shares the variable's group.
        let owner = p.symbols[symbol as usize].metadata.tls_for;
        if owner != kNoId {
            self.reach(owner)?;
        }
        let global = &p.globals[p.symbols[symbol as usize].detail as usize];
        match global.init {
            GlobalInit::Address => self.reach(global.address),
            GlobalInit::Data => {
                for k in 0..global.item_count {
                    let item = &p.data_items[global.first_item.wrapping_add(k) as usize];
                    if item.has_address() {
                        self.reach(item.address)?;
                    }
                }
                Ok(())
            }
            _ => Ok(()),
        }
    }
}

/// Whether the definition is one that each object with a use of it has.
/// Microsoft's linkers want a definition for every name in such a one even if
/// nothing uses it, so an unused one must go, as with clang.
fn inline_definition(p: &Program, symbol: u32) -> bool {
    let metadata = &p.symbols[symbol as usize].metadata;
    is_msvc(p.target)
        && metadata.facts.binding == SBM_WEAK
        && metadata.facts.role == SR_NONE
        && metadata.facts.flags & (SF_OBJECT_ROOT.0 | SF_REPLACEABLE.0 | SF_KEEP_ALIAS.0) == 0
        && metadata.tls_for == kNoId
}

impl ObjectCompiler<'_> {
    pub(super) fn local_function(&self, p: &Program, image_symbol: u32) -> bool {
        let s = &p.symbols[image_symbol as usize];
        if (s.metadata.facts.role != SR_NONE
            && s.metadata.facts.role != SR_CPU_QUERY
            && s.metadata.facts.role != SR_XSTATE_QUERY)
            || (s.metadata.facts.flags & SF_OBJECT_ROOT.0) != 0
        {
            return false;
        }
        s.metadata.facts.binding == SBM_INTERNAL
            || (s.kind == SymbolKind::FunctionDeclaration
                && find_assembly_function(p, image_symbol).is_null())
    }

    /// Marks the data that goes unless something refers to it: inline data,
    /// and constants, most of which are literals of checks that the optimizer
    /// removed.
    fn optional_data(p: &Program) -> Result<Vec<u8>, BadAlloc> {
        let mut optional = Vec::new();
        // What only the text of an assembly names has to be a root, as with
        // functions.
        if !is_msvc(p.target) {
            return Ok(optional);
        }
        vector::resize(&mut optional, p.symbols.len(), 0u8)?;
        for &s in &p.order {
            let symbol = &p.symbols[s as usize];
            let facts = &symbol.metadata.facts;
            let constant = facts.binding == SBM_INTERNAL
                && facts.storage == GSM_READONLY
                && facts.flags & (SF_OBJECT_ROOT.0 | SF_KEEP_ALIAS.0) == 0
                && symbol.metadata.tls_for == kNoId;
            if symbol.kind == SymbolKind::GlobalDefinition
                && symbol.metadata.section == 0
                && (constant || inline_definition(p, s))
            {
                optional[s as usize] = 1;
            }
        }
        Ok(optional)
    }

    pub(super) fn prune(&mut self, p: &Program) -> Result<(), Error> {
        self.program_symbols_ = p.symbols.len() as u32;
        let ranges = std::mem::take(&mut self.ranges_);
        let mut reached = Reached {
            ranges,
            range_of: Vec::new(),
            program_symbols: self.program_symbols_,
            unused: crate::compat::cpp_try!(Self::optional_data(p)),
            defaults: Vec::new(),
            functions: Vec::new(),
            globals: Vec::new(),
        };
        let fixups = self.image_.code_fixups();
        crate::compat::cpp_try!(vector::resize(
            &mut reached.range_of,
            self.program_symbols_
                .wrapping_add(self.image_.local_count()) as usize,
            kNoId,
        ));
        let mut first_fixup = Vec::new();
        crate::compat::cpp_try!(vector::resize(
            &mut first_fixup,
            reached.ranges.len() + 1,
            0u32
        ));
        let mut f = 0;
        for r in 0..reached.ranges.len() {
            let slot = reached.slot(reached.ranges[r].symbol);
            reached.range_of[slot] = r as u32;
            while f < fixups.len() && (fixups[f].offset as u64) < reached.ranges[r].start {
                f += 1;
            }
            first_fixup[r] = f as u32;
            reached.ranges[r].dropped = true;
        }
        first_fixup[reached.ranges.len()] = fixups.len() as u32;
        for &(label, owner) in &self.code_labels_ {
            let slot = reached.slot(label);
            reached.range_of[slot] = reached.range_of[reached.slot(owner)];
        }
        let declared = crate::compat::cpp_try!(self.alias_declarations(p, &mut reached));
        self.reach_roots(p, &mut reached)?;
        crate::compat::cpp_try!(Self::reach_aliases(p, &declared, &mut reached));
        let mut frame_of = Vec::new();
        crate::compat::cpp_try!(vector::resize(&mut frame_of, reached.ranges.len(), 0u32));
        for entry in &self.unwind_ {
            frame_of[entry.range as usize] = entry.cxx;
        }
        loop {
            if let Some(symbol) = reached.globals.pop() {
                crate::compat::cpp_try!(reached.reach_initializer(p, symbol));
                continue;
            }
            let Some(r) = reached.functions.pop() else {
                break;
            };
            if frame_of[r as usize] != 0 {
                for routine in self.cxx_.routines(frame_of[r as usize] - 1) {
                    crate::compat::cpp_try!(reached.reach(routine));
                }
            }
            let end = reached.ranges[r as usize].end;
            for fixup in &self.image_.code_fixups()
                [first_fixup[r as usize] as usize..first_fixup[r as usize + 1] as usize]
            {
                if fixup.offset as u64 >= end {
                    break;
                }
                crate::compat::cpp_try!(reached.reach(fixup.target));
            }
        }
        for range in &reached.ranges {
            if !range.dropped {
                continue;
            }
            #[cfg(not(feature = "telemetry-off"))]
            {
                self.stats_.pruned_functions = self.stats_.pruned_functions.wrapping_add(1);
            }
            #[cfg(feature = "telemetry-off")]
            {
                self.stats_.pruned_functions.add_value(1);
            }
            if (range.symbol as usize) < p.symbols.len() {
                crate::compat::cpp_try!(vector::resize(&mut self.pruned_, p.symbols.len(), 0));
                self.pruned_[range.symbol as usize] = 1;
            }
        }
        self.ranges_ = reached.ranges;
        self.unused_data_ = reached.unused;
        Ok(())
    }

    fn reach_roots(&self, p: &Program, reached: &mut Reached) -> Result<(), Error> {
        let assembly = p.assembly.get();
        let opaque_assembly = assembly
            .is_some_and(|module| !module.globals.is_empty() || !module.functions.is_empty());
        for r in 0..reached.ranges.len() {
            let symbol = reached.ranges[r].symbol;
            if symbol >= Image::kLocalSymbols {
                continue;
            }
            let inline = p.symbols[symbol as usize].kind == SymbolKind::FunctionDefinition
                && inline_definition(p, symbol);
            if !(inline || self.local_function(p, symbol))
                || (opaque_assembly && p.literal_assembly_root(symbol))
            {
                crate::compat::cpp_try!(reached.reach(symbol));
            }
        }
        let mut reach_operands = |operands: &[Value]| -> Result<(), BadAlloc> {
            for operand in operands {
                if operand.kind == ValueKind::Symbol {
                    reached.reach(operand.index)?;
                }
            }
            Ok(())
        };
        if let Some(assembly) = assembly {
            for global in &assembly.globals {
                crate::compat::cpp_try!(reach_operands(&global.arguments));
            }
            for function in &assembly.functions {
                let body = function.body.get().expect("live assembly function body");
                crate::compat::cpp_try!(reach_operands(&body.operands));
            }
        }
        for module in &self.inline_modules_ {
            for &input in &module.site.module.as_deref().unwrap().inputs[1..] {
                crate::compat::cpp_try!(reached.reach(input));
            }
        }
        if !reached.unused.is_empty() {
            for fixup in self.image_.rodata_pc32_fixups() {
                crate::compat::cpp_try!(reached.reach(fixup.target));
            }
            for descriptor in self.cxx_.descriptors() {
                crate::compat::cpp_try!(reached.reach(descriptor));
            }
        }
        for &s in &p.order {
            if p.symbols[s as usize].kind == SymbolKind::GlobalDefinition
                && reached.unused.get(s as usize) != Some(&1)
            {
                crate::compat::cpp_try!(reached.reach_initializer(p, s));
            }
        }
        Ok(())
    }

    /// The declaration of each name that an alias defines, by name. An alias
    /// that is only the default for an inline function's name goes to
    /// `reached.defaults`: it keeps its target only if the name is used.
    fn alias_declarations(&self, p: &Program, reached: &mut Reached) -> Result<Vec<u32>, BadAlloc> {
        let mut declared = Vec::new();
        if p.aliases.is_empty() {
            return Ok(declared);
        }
        vector::resize(&mut declared, p.names().size() as usize, kNoId)?;
        for (s, symbol) in p.symbols.iter().enumerate() {
            if symbol.kind == SymbolKind::FunctionDeclaration {
                declared[self.object_name(p, s as u32) as usize] = s as u32;
            }
        }
        for alias in &p.aliases {
            let name = declared[alias.object as usize];
            if name != kNoId && inline_definition(p, name) {
                vector::resize(&mut reached.defaults, p.symbols.len(), kNoId)?;
                reached.defaults[name as usize] = alias.target;
            }
        }
        Ok(declared)
    }

    /// The other aliases keep what they stand for.
    fn reach_aliases(p: &Program, declared: &[u32], reached: &mut Reached) -> Result<(), BadAlloc> {
        for alias in &p.aliases {
            let name = declared[alias.object as usize];
            let used = name != kNoId || !reached.unused.is_empty();
            if used && !(name != kNoId && inline_definition(p, name)) {
                reached.reach(alias.target)?;
            }
        }
        Ok(())
    }
}
