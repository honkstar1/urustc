use super::{
    aarch64_assembler_h::{
        AssemblyFeatures, append_code_padding, assemble_word, finish_assembly_branches,
    },
    allocation_cpp::Error,
    asm_model_h::{Dialect, Register, SymbolReference, kNoId},
    assembler_h::{Assembler, FixupKind, RM},
    assembly_module_expand_h::{
        ExpansionLayout, ModuleExpander, UnknownNames, module_condition, module_text_condition,
    },
    assembly_module_expression_h::{ExpressionSymbols, ModuleValue, module_expression_cursor},
    assembly_module_text_h::{
        ModuleCursor, ModuleError, ModuleErrorKind, ModuleLine, module_assignment,
    },
    assembly_parser_h::{
        Instruction, Operand, OperandKind, Relocation as OperandRelocation, SymbolLookup,
        SymbolUse, Syntax, parse,
    },
    backend_error_h::BackendError,
    ir_symbol_model_h::{LLM_C, SBM_INTERNAL},
    lowir_program_h::{Program, is_function_kind},
    native_asm_encoding_h::encode_assembly,
    native_asm_environment_h::{AssemblyEnvironment, EnvironmentError},
    native_asm_functions_h::emit_assembly_function,
    native_asm_inline_module_h::{
        Exit, InlineAssemblyModule, InlineModulePlacement, Key, ModuleSubsection,
    },
    native_asm_module_h::{DataRelocation, ModuleAssembler, SectionTraits},
    native_asm_module_layout_h::{Fragment, ModuleLayout},
    native_asm_module_symbols_cpp::object_string,
    native_asm_module_symbols_h::{
        Alias, ModuleSymbolLookup, ModuleSymbols, remap_assembly_symbols,
    },
    native_asm_module_unwind_h::ModuleUnwind,
    object_file_h::{self as object, ObjectFile, Relocation, SectionKind},
    target_h::Target,
    target_model_h::{Architecture, describe, is_aarch64, is_darwin, is_i386, is_windows},
};
use crate::compat::{
    algorithm, byte_string::ByteString, decimal, ordered_map::OrderedMap, shared::InplaceShared,
    vector,
};

struct InlineInputs {
    inputs_: OrderedMap<u32, u32>,
}

impl InlineInputs {
    fn new(module: &mut InlineAssemblyModule) -> Result<Self, EnvironmentError> {
        module.object.assembly_text = true;
        vector::push(&mut module.inputs, kNoId)?;
        Ok(Self {
            inputs_: OrderedMap::new(),
        })
    }

    fn remap(
        &mut self,
        module: &mut InlineAssemblyModule,
        use_: &mut SymbolReference,
    ) -> Result<(), EnvironmentError> {
        if use_.symbol == kNoId {
            return Ok(());
        }
        let input = use_.symbol;
        let (id, inserted) = self
            .inputs_
            .emplace_owned_entry(input, module.object.symbols.len() as u32)?;
        use_.symbol = *id;
        if inserted {
            module.object.add_symbol(&object::Symbol {
                binding: object::Binding::Global,
                ..object::Symbol::default()
            })?;
            vector::push(&mut module.inputs, input)?;
        }
        Ok(())
    }
}

struct InlineExits {
    indices_: OrderedMap<u32, u32>,
}

impl InlineExits {
    fn new() -> Self {
        Self {
            indices_: OrderedMap::new(),
        }
    }

    fn symbol(
        &mut self,
        module: &mut InlineAssemblyModule,
        operand: u32,
    ) -> Result<u32, EnvironmentError> {
        let (&symbol, inserted) = self
            .indices_
            .emplace_owned_entry(operand, module.object.symbols.len() as u32)?;
        if inserted {
            module.object.add_symbol(&object::Symbol::default())?;
            vector::push(&mut module.exits, Exit { symbol, operand })?;
        }
        Ok(symbol)
    }

    fn remap(
        &mut self,
        module: &mut InlineAssemblyModule,
        line: &mut ModuleLine,
    ) -> Result<(), EnvironmentError> {
        if line.labels.is_empty() {
            return Ok(());
        }
        let mut exits = Vec::new();
        for label in &line.labels {
            let reference = SymbolReference {
                symbol: self.symbol(module, label.operand)?,
                ..SymbolReference::default()
            };
            vector::push(
                &mut exits,
                SymbolUse {
                    first: label.first,
                    count: label.count,
                    reference,
                },
            )?;
        }
        let first = line.symbols.len();
        vector::insert_copy(&mut line.symbols, &exits)?;
        algorithm::inplace_merge(&mut line.symbols, first, |a, b| a.first < b.first);
        line.labels.clear();
        Ok(())
    }
}

fn has_symbol_name(operand: &Operand) -> bool {
    operand.address.label == kNoId && !operand.address.local.is_empty()
}

fn absolute_local_label(operand: &Operand) -> bool {
    operand.kind == OperandKind::Symbol && operand.address.label != kNoId
}

/// Whether a template holds a directive that concerns more than the bytes at
/// its own place: sections, symbols, and data that names an address. Those are
/// assembled like a file, into an object of their own.
pub fn inline_needs_module(lines: &[ModuleLine]) -> Result<bool, ModuleError> {
    for line in lines {
        let mut cursor = ModuleCursor::new(line);
        cursor.space();
        if cursor.current(0).is_ascii_digit() {
            continue;
        }
        let name = cursor.statement()?;
        if cursor.take(b':') {
            continue;
        }
        let found = match name.as_bytes() {
            b".ascii" | b".asciz" | b".string" | b".intel_syntax" | b".att_syntax" => false,
            b".byte" | b".short" | b".word" | b".value" | b".2byte" | b".long" | b".int"
            | b".4byte" | b".quad" | b".8byte" | b".zero" | b".space" | b".skip" | b".balign"
            | b".p2align" | b".align" => !cursor.numbers_only(),
            name => name.starts_with(b".") || cursor.take(b'='),
        };
        if found {
            return Ok(true);
        }
    }
    Ok(false)
}

pub fn build_inline_module(
    lines: &mut [ModuleLine],
    dialect: Dialect,
    target: Target,
    code16gcc: bool,
    expander: Option<(&mut ModuleExpander, &mut UnknownNames)>,
    stack_changes: Option<&mut Vec<i32>>,
) -> Result<InlineAssemblyModule, EnvironmentError> {
    let mut result = InlineAssemblyModule::new()?;
    result.object.architecture = describe(target).architecture;
    let mut inputs = InlineInputs::new(&mut result)?;
    for line in &mut *lines {
        for use_ in &mut line.symbols {
            inputs.remap(&mut result, &mut use_.reference)?;
        }
    }
    let mut exits = InlineExits::new();
    for line in &mut *lines {
        exits.remap(&mut result, line)?;
    }
    let mut assembler = ModuleAssembler::new(&mut result.object, target, code16gcc)?;
    assembler.begin(dialect)?;
    assembler.inline_ = true;
    assembler.stack_changes_ = stack_changes;
    if let Some((expander, unknown)) = expander {
        assembler.expand(expander, lines, Some(unknown))?;
    } else {
        for line in &*lines {
            assembler.declare(line)?;
        }
        for line in &*lines {
            assembler.append(line)?;
        }
    }
    assembler.finish(Some(&mut result.subsections))?;
    drop(assembler);
    Ok(result)
}

/// Completes a template whose conditions asked for names that it does not
/// define. `build` assembles it for other answers.
pub fn build_inline_variants(
    mut module: InlineAssemblyModule,
    names: Vec<(ByteString, bool)>,
    mut build: impl FnMut(&mut UnknownNames) -> Result<InlineAssemblyModule, EnvironmentError>,
) -> Result<InplaceShared<InlineAssemblyModule>, EnvironmentError> {
    const LIMIT: usize = 32;
    module.unknown = names;
    let mut pending = Vec::new();
    push_answers(&mut pending, &module.unknown, 0)?;
    let mut count = 0;
    while let Some(names) = pending.pop() {
        count += 1;
        if count == LIMIT {
            return Err(Error::from(BackendError::from_cstr(
                c"the conditions of a template depend on too many names",
            )?)
            .into());
        }
        let given = names.len();
        let mut unknown = UnknownNames { names };
        // An error is one only where the names are as assumed.
        let built = build(&mut unknown);
        push_answers(&mut pending, &unknown.names, given)?;
        if let Ok(mut variant) = built
            && variant.main().bytes == module.main().bytes
            && variant.main().align == module.main().align
            && variant.exits.len() == module.exits.len()
            && (variant.exits.iter().zip(&module.exits)).all(|(a, b)| a.operand == b.operand)
            && variant
                .inputs
                .iter()
                .all(|input| module.inputs.contains(input))
        {
            variant.unknown = unknown.names;
            vector::push(&mut module.variants, variant)?;
        }
    }
    InplaceShared::try_new_with(|| Ok(module))
}

/// Adds the answers in which one name from `first` on, unlike in `names`, is
/// defined, and those after it are still to be asked for.
fn push_answers(
    pending: &mut Vec<Vec<(ByteString, bool)>>,
    names: &[(ByteString, bool)],
    first: usize,
) -> Result<(), Error> {
    for last in first..names.len() {
        let mut answers = Vec::new();
        for (i, (name, defined)) in names[..=last].iter().enumerate() {
            let name = ByteString::from_bytes(name.as_bytes())?;
            vector::push(&mut answers, (name, *defined || i == last))?;
        }
        vector::push(pending, answers)?;
    }
    Ok(())
}

pub fn inline_has_symbol_names(instructions: &[Instruction]) -> bool {
    for instruction in instructions {
        for operand in &instruction.operands {
            if has_symbol_name(operand) || absolute_local_label(operand) {
                return true;
            }
        }
    }
    false
}

pub fn build_inline_module_instructions(
    instructions: &mut Vec<Instruction>,
    target: Target,
    positions: Option<&mut Vec<u32>>,
) -> Result<InplaceShared<InlineAssemblyModule>, EnvironmentError> {
    InplaceShared::try_new_with(|| {
        let mut result = InlineAssemblyModule::new()?;
        let mut inputs = InlineInputs::new(&mut result)?;
        for instruction in &mut *instructions {
            for operand in &mut instruction.operands {
                inputs.remap(&mut result, &mut operand.address.symbol)?;
            }
        }
        let mut exits = InlineExits::new();
        for instruction in &mut *instructions {
            for operand in &mut instruction.operands {
                if operand.external_label {
                    operand.kind = OperandKind::Symbol;
                    operand.address.symbol.symbol = exits.symbol(&mut result, operand.label)?;
                    operand.external_label = false;
                }
            }
        }
        let mut assembler = ModuleAssembler::new(&mut result.object, target, false)?;
        assembler.append_instructions(instructions, positions)?;
        assembler.finish(None)?;
        instructions.clear();
        drop(assembler);
        Ok(result)
    })
}

impl<'a> InlineModulePlacement<'a> {
    pub fn new(out: &'a mut ObjectFile, target: Target) -> Result<Self, EnvironmentError> {
        // The templates have the names of an object by now.
        let symbols = ModuleSymbols::new(out, Target::Linux)?;
        let mut placement = Self {
            out_: out,
            target_: target,
            symbols_: symbols,
            sections_: OrderedMap::new(),
            grouped_: false,
        };
        placement.index_sections()?;
        Ok(placement)
    }

    /// Finds the sections outside of groups, or those within.
    fn index_sections(&mut self) -> Result<(), Error> {
        for (id, section) in self.out_.sections.iter().enumerate().skip(1) {
            if (section.group != object::kNoGroup) == self.grouped_ {
                let key = section_key(self.out_, section)?;
                self.sections_.emplace_owned(key, id as u32)?;
            }
        }
        Ok(())
    }

    /// Chooses the variant of a template by the names defined before it.
    fn variant<'m>(
        &self,
        module: &'m InlineAssemblyModule,
    ) -> Result<&'m InlineAssemblyModule, Error> {
        let agrees = |(name, defined): &(ByteString, bool)| {
            let name = name.as_bytes();
            self.symbols_.defined(self.out_, self.target_, name) == *defined
        };
        let Some((name, _)) = module.unknown.iter().find(|name| !agrees(name)) else {
            return Ok(module);
        };
        let mut variants = module.variants.iter();
        if let Some(variant) = variants.find(|variant| variant.unknown.iter().all(agrees)) {
            return Ok(variant);
        }
        let message = ByteString::concat(
            b"the code of a template cannot depend on whether another one defines ",
            name.as_bytes(),
        )?;
        Err(BackendError::from_string(message.as_bytes())?.into())
    }

    fn place_section(
        &mut self,
        source: &ObjectFile,
        section: u32,
        offset: &mut u64,
    ) -> Result<u32, EnvironmentError> {
        let contents = &source.sections[section as usize];
        if contents.group != object::kNoGroup && !self.grouped_ {
            self.grouped_ = true;
            self.index_sections()?;
        }
        let (&id, inserted) = self.sections_.emplace_owned_entry(
            section_key(source, contents)?,
            self.out_.sections.len() as u32,
        )?;
        if inserted {
            let name = self.out_.add_string(object_string(source, contents.name))?;
            self.out_.add_section(name, contents.kind, contents.align)?;
            self.out_.sections[id as usize].merge_size = contents.merge_size;
            self.out_.sections[id as usize].merge_strings = contents.merge_strings;
            self.out_.sections[id as usize].elf_note = contents.elf_note;
            self.out_.sections[id as usize].retain = contents.retain;
        }
        *offset = append_section_contents(
            &mut self.out_.sections[id as usize],
            contents,
            self.out_.architecture,
        )?;
        Ok(id)
    }

    /// Adds a symbol that only this object sees. Other templates refer to it
    /// by its name, but each may define the name again for itself.
    fn place_local(&mut self, mut symbol: object::Symbol, name: &[u8]) -> Result<u32, Error> {
        if name.is_empty() {
            symbol.name = 0;
            return Ok(self.out_.add_symbol(&symbol)?);
        }
        let known = self.symbols_.find(name);
        if let Some(id) = known {
            let record = &mut self.out_.symbols[id as usize];
            if record.section == object::kUndefinedSection {
                symbol.name = record.name;
                *record = symbol;
                return Ok(id);
            }
        }
        symbol.name = self.out_.add_string(name)?;
        let id = self.out_.add_symbol(&symbol)?;
        if known.is_none() {
            self.symbols_.add_name(name, id)?;
        }
        Ok(id)
    }

    pub fn append(
        &mut self,
        module: &InlineAssemblyModule,
        code_section: u32,
        code_offset: u64,
        symbols: &[u32],
        exit_offsets: &[u32],
    ) -> Result<(), EnvironmentError> {
        let module = self.variant(module)?;
        let source = &module.object;
        let mut section_map = Vec::new();
        vector::resize(&mut section_map, source.sections.len(), 0)?;
        let mut offsets = Vec::new();
        vector::resize(&mut offsets, source.sections.len(), 0)?;
        section_map[module.text as usize] = code_section;
        offsets[module.text as usize] = code_offset;
        for piece in &module.subsections {
            section_map[piece.section as usize] = object::kAbsoluteSection;
        }
        for id in 1..source.sections.len() {
            if id != module.text as usize && section_map[id] == 0 {
                section_map[id] = self.place_section(source, id as u32, &mut offsets[id])?;
            }
        }
        for piece in &module.subsections {
            let section = section_map[piece.parent as usize];
            section_map[piece.section as usize] = section;
            offsets[piece.section as usize] = append_section_contents(
                &mut self.out_.sections[section as usize],
                &source.sections[piece.section as usize],
                self.out_.architecture,
            )?;
        }
        let mut moved = Vec::new();
        vector::resize(&mut moved, source.symbols.len(), 0)?;
        for (i, exit) in module.exits.iter().enumerate() {
            moved[exit.symbol as usize] = self.out_.add_symbol(&object::Symbol {
                section: code_section,
                value: code_offset.wrapping_add(u64::from(exit_offsets[i])),
                alternate_entry: true,
                ..object::Symbol::default()
            })?;
        }
        for (id, moved) in moved.iter_mut().enumerate().skip(1) {
            if *moved != 0 {
                continue;
            }
            let mut symbol = source.symbols[id];
            if id < module.inputs.len() {
                let input = module.inputs[id] as usize;
                if symbol.section != object::kUndefinedSection
                    || input >= symbols.len()
                    || symbols[input] == 0
                {
                    return Err(Error::from(BackendError::from_cstr(
                        c"invalid definition or import of a typed inline assembly symbol",
                    )?)
                    .into());
                }
                *moved = symbols[input];
                continue;
            }
            let name = object_string(source, symbol.name);
            if symbol.section != 0 && symbol.section < object::kAbsoluteSection {
                symbol.value = symbol.value.wrapping_add(offsets[symbol.section as usize]);
                symbol.section = section_map[symbol.section as usize];
            }
            if symbol.binding == object::Binding::Local {
                *moved = self.place_local(symbol, name)?;
            } else {
                let name = ByteString::from_bytes(name).map_err(Error::from)?;
                let global = self.symbols_.named(self.out_, &name)?;
                *moved = global;
                if symbol.section != object::kUndefinedSection {
                    let record = &mut self.out_.symbols[global as usize];
                    if record.section != object::kUndefinedSection {
                        let message = ByteString::concat(
                            b"duplicate inline assembly definition: ",
                            name.as_bytes(),
                        )
                        .map_err(Error::from)?;
                        return Err(
                            Error::from(BackendError::from_string(message.as_bytes())?).into()
                        );
                    }
                    symbol.name = record.name;
                    *record = symbol;
                }
            }
        }
        for group in &source.groups {
            let signature = object_string(source, source.symbols[group.signature as usize].name);
            let id = match find_group(self.out_, signature) {
                Some(id) => id,
                None => {
                    let group = object::Group {
                        signature: moved[group.signature as usize],
                        plain: group.plain,
                        sections: Vec::new(),
                    };
                    vector::push(&mut self.out_.groups, group)?;
                    self.out_.groups.len() - 1
                }
            };
            for &member in &group.sections {
                let member = section_map[member as usize];
                let section = &mut self.out_.sections[member as usize];
                if section.group == object::kNoGroup {
                    section.group = id as u32;
                    vector::push(&mut self.out_.groups[id].sections, member)?;
                }
            }
        }
        for &id in &source.assembly_symbols {
            vector::push(&mut self.out_.assembly_symbols, moved[id as usize])?;
        }
        for id in 1..source.sections.len() {
            let relocations = &mut self.out_.sections[section_map[id] as usize].relocations;
            for mut relocation in source.sections[id].relocations.iter().copied() {
                relocation.offset = relocation.offset.wrapping_add(offsets[id]);
                relocation.symbol = moved[relocation.symbol as usize];
                vector::push(relocations, relocation)?;
            }
        }
        if self.out_.assembly_text {
            for span in &source.assembly_strings {
                vector::push(
                    &mut self.out_.assembly_strings,
                    object::AssemblyString {
                        section: section_map[span.section as usize],
                        offset: offsets[span.section as usize].wrapping_add(span.offset),
                        size: span.size,
                    },
                )?;
            }
        }
        Ok(())
    }
}

/// What the sections that templates share have in common.
fn section_key(out: &ObjectFile, section: &object::Section) -> Result<Key, Error> {
    let traits = SectionTraits::of(out, section);
    Ok((
        ByteString::from_bytes(object_string(out, section.name))?,
        section.kind as u8,
        traits.merge_size,
        [traits.merge_strings, traits.note, traits.retain],
        ByteString::from_bytes(traits.group)?,
    ))
}

fn find_group(out: &ObjectFile, signature: &[u8]) -> Option<usize> {
    (out.groups.iter()).position(|group| {
        object_string(out, out.symbols[group.signature as usize].name) == signature
    })
}

fn append_section_contents(
    destination: &mut object::Section,
    contents: &object::Section,
    architecture: Architecture,
) -> Result<u64, EnvironmentError> {
    let mask = contents.align - 1;
    let offset = destination.size.wrapping_add(mask) & !mask;
    destination.align = destination.align.max(contents.align);
    if !destination.kind.zeroed() {
        if destination.kind == SectionKind::Text && architecture == Architecture::AArch64 {
            let padding = offset.wrapping_sub(destination.bytes.len() as u64);
            append_code_padding(&mut destination.bytes, padding)?;
        } else {
            let fill = if destination.kind == SectionKind::Text {
                0x90
            } else {
                0
            };
            vector::resize(&mut destination.bytes, offset as usize, fill)?;
        }
        vector::insert_copy(&mut destination.bytes, &contents.bytes)?;
    }
    destination.size = offset.wrapping_add(contents.size);
    Ok(offset)
}

pub(super) fn assembly_diagnostic(prefix: &[u8], line: u32, message: &[u8]) -> Error {
    fn build(prefix: &[u8], line: u32, message: &[u8]) -> Result<BackendError, Error> {
        let mut text = decimal::unsigned(line.into())?;
        text.insert_prefix(prefix)?;
        text.append(b": ")?;
        text.append(message)?;
        Ok(BackendError::from_string(text.as_bytes())?)
    }
    match build(prefix, line, message) {
        Ok(error) => error.into(),
        Err(error) => error,
    }
}

impl<'a> ModuleAssembler<'a> {
    pub fn new(
        out: &'a mut ObjectFile,
        target: Target,
        code16gcc: bool,
    ) -> Result<Self, EnvironmentError> {
        let symbols = ModuleSymbols::new(out, target)?;
        let mut assembler = Self {
            out_: out,
            target_: target,
            symbols_: symbols,
            unwind_: ModuleUnwind::new(target),
            layout_: ModuleLayout::new(),
            syntax_: Syntax {
                power_alignment: target == Target::MacOS,
                code_bits: if is_i386(target) {
                    if code16gcc { 16 } else { 32 }
                } else {
                    64
                },
                code16gcc,
                ..Syntax::default()
            },
            aarch64_features_: AssemblyFeatures {
                mach_o: is_darwin(target),
                ..AssemblyFeatures::default()
            },
            literal_pools_: OrderedMap::new(),
            section_: 0,
            previous_: 0,
            described_: 0,
            section_stack_: Vec::new(),
            subsections_: OrderedMap::new(),
            subsection_parents_: OrderedMap::new(),
            data_relocations_: Vec::new(),
            data_expressions_: Vec::new(),
            sizes_: Vec::new(),
            absolute_definitions_: Vec::new(),
            raw_sizes_: Vec::new(),
            code_: ByteString::new(),
            uses_: Vec::new(),
            code_lines_: Vec::new(),
            raw_symbol_: 0,
            raw_section_: 0,
            raw_first_: 0,
            raw_initial_: false,
            relax_local_jumps_: false,
            inline_: false,
            stack_changes_: None,
        };
        assembler.section(b".text", SectionKind::Text, SectionTraits::default(), false)?;
        Ok(assembler)
    }

    pub(super) fn offset(&self) -> u64 {
        self.out_.sections[self.section_ as usize].size
    }

    pub(super) fn section(
        &mut self,
        name: &[u8],
        kind: SectionKind,
        traits: SectionTraits<'_>,
        inherit: bool,
    ) -> Result<(), EnvironmentError> {
        self.flush()?;
        self.previous_ = self.section_;
        for (i, section) in self.out_.sections.iter().enumerate().skip(1) {
            if name == object_string(self.out_, section.name)
                && self.subsection_parents_.find_ref(&(i as u32)).is_none()
                && if inherit {
                    section.group == object::kNoGroup
                } else {
                    section.kind == kind && SectionTraits::of(self.out_, section) == traits
                }
            {
                self.section_ = i as u32;
                return Ok(());
            }
        }
        let count = name.iter().position(|c| *c == 0).unwrap_or(name.len());
        let spelling = self.out_.add_string(&name[..count])?;
        self.section_ = self.out_.add_section(spelling, kind, 1)?;
        let section = &mut self.out_.sections[self.section_ as usize];
        section.merge_size = traits.merge_size;
        section.merge_strings = traits.merge_strings;
        section.elf_note = traits.note;
        section.retain = traits.retain;
        Ok(())
    }

    /// Puts the current section into the group with the signature `name`,
    /// unless it is there already.
    pub(super) fn group(&mut self, name: &[u8], plain: bool) -> Result<(), EnvironmentError> {
        let member = self.section_;
        if self.out_.sections[member as usize].group != object::kNoGroup {
            return Ok(());
        }
        let found = find_group(self.out_, name);
        let id = match found {
            Some(id) => id,
            None => {
                let name = ByteString::from_bytes(name).map_err(Error::from)?;
                let signature = self.symbols_.named(self.out_, &name)?;
                let group = object::Group {
                    signature,
                    plain,
                    sections: Vec::new(),
                };
                vector::push(&mut self.out_.groups, group)?;
                self.out_.groups.len() - 1
            }
        };
        self.out_.sections[member as usize].group = id as u32;
        Ok(vector::push(&mut self.out_.groups[id].sections, member)?)
    }

    /// A signature that is no other symbol only lends its name to the group.
    fn finish_groups(&mut self) {
        for i in 0..self.out_.groups.len() {
            let group = &self.out_.groups[i];
            let (id, first) = (group.signature, group.sections[0]);
            let defined = self.out_.symbols[id as usize].section != object::kUndefinedSection;
            let used =
                |section: &object::Section| section.relocations.iter().any(|r| r.symbol == id);
            if !defined && !self.out_.sections.iter().any(used) {
                let symbol = &mut self.out_.symbols[id as usize];
                symbol.section = first;
                symbol.binding = object::Binding::Local;
            }
        }
    }

    pub(super) fn subsection(&mut self, number: u32) -> Result<(), EnvironmentError> {
        let parent = self
            .subsection_parents_
            .find_ref(&self.section_)
            .copied()
            .unwrap_or(self.section_);
        self.previous_ = self.section_;
        self.section_ = parent;
        if number == 0 {
            return Ok(());
        }
        let key = (parent, number);
        let (entry, inserted) = self
            .subsections_
            .emplace_copy_entry(&key, || Ok::<_, crate::compat::BadAlloc>((key, 0)))?;
        if inserted {
            let source = &self.out_.sections[parent as usize];
            let mut piece = object::Section::default();
            piece.name = source.name;
            piece.kind = source.kind;
            *entry = self.out_.sections.len() as u32;
            vector::push(&mut self.out_.sections, piece)?;
            self.subsection_parents_.emplace_owned(*entry, parent)?;
        }
        self.section_ = *entry;
        Ok(())
    }

    fn finish_subsections(
        &mut self,
        retained: Option<&mut Vec<ModuleSubsection>>,
    ) -> Result<(), EnvironmentError> {
        if self.subsections_.is_empty() {
            return Ok(());
        }
        if let Some(retained) = retained {
            return self
                .subsections_
                .try_for_each_entry(|&(parent, number), &section| {
                    if number != 1 {
                        return Err(Error::from(BackendError::from_cstr(
                            c"AArch64 inline assembly supports subsections zero and one",
                        )?)
                        .into());
                    }
                    vector::push(retained, ModuleSubsection { parent, section })?;
                    Ok(())
                });
        }

        let out = &mut *self.out_;
        let mut section_map = Vec::new();
        vector::resize(&mut section_map, out.sections.len(), 0)?;
        let mut offsets = Vec::new();
        vector::resize(&mut offsets, out.sections.len(), 0)?;
        self.subsections_
            .try_for_each_entry(|&(parent, _), &child| {
                // A parent was created before any of its staging sections.
                let (before, after) = out.sections.split_at_mut(child as usize);
                let destination = &mut before[parent as usize];
                let contents = &after[0];
                let offset = append_section_contents(destination, contents, out.architecture)?;
                for mut relocation in contents.relocations.iter().copied() {
                    relocation.offset = relocation.offset.wrapping_add(offset);
                    vector::push(&mut destination.relocations, relocation)?;
                }
                offsets[child as usize] = offset;
                Ok::<_, EnvironmentError>(())
            })?;
        let mut written = 1;
        for (id, entry) in section_map.iter_mut().enumerate().skip(1) {
            if self.subsection_parents_.find_ref(&(id as u32)).is_none() {
                *entry = written as u32;
                if id != written {
                    let (before, after) = out.sections.split_at_mut(id);
                    let destination = &mut before[written];
                    let source = &mut after[0];
                    destination.name = source.name;
                    destination.kind = source.kind;
                    destination.align = source.align;
                    destination.size = source.size;
                    destination.bytes = std::mem::take(&mut source.bytes);
                    destination.relocations = std::mem::take(&mut source.relocations);
                    destination.group = source.group;
                    destination.merge_size = source.merge_size;
                    destination.merge_strings = source.merge_strings;
                    destination.elf_note = source.elf_note;
                }
                written += 1;
            }
        }
        out.sections.truncate(written);
        self.subsection_parents_
            .try_for_each_entry(|&child, &parent| {
                section_map[child as usize] = section_map[parent as usize];
                Ok::<_, EnvironmentError>(())
            })?;
        for symbol in &mut out.symbols {
            if (symbol.section as usize) < section_map.len() {
                symbol.value = symbol.value.wrapping_add(offsets[symbol.section as usize]);
                symbol.section = section_map[symbol.section as usize];
            }
        }
        for span in &mut out.assembly_strings {
            span.offset = span.offset.wrapping_add(offsets[span.section as usize]);
            span.section = section_map[span.section as usize];
        }
        for group in &mut out.groups {
            for section in &mut group.sections {
                *section = section_map[*section as usize];
            }
        }
        Ok(())
    }

    pub(super) fn flush(&mut self) -> Result<(), EnvironmentError> {
        let section = self.section_;
        if self.code_.is_empty() {
            if self.unwind_.pending() {
                let end = self.offset() as u32;
                self.unwind_.flush(section, &[], &[], end)?;
            }
            return Ok(());
        }
        let offset = self.offset();
        let expressions = (!is_darwin(self.target_)).then_some((&self.layout_, section, offset));
        let mut instructions = match parse(
            &self.code_,
            self.syntax_.dialect,
            &self.uses_,
            &[],
            Some(&mut ModuleSymbolLookup(
                &mut self.symbols_,
                self.out_,
                expressions,
            )),
            Some(&mut self.syntax_),
        )
        .map_err(ModuleError::into_kind)
        {
            Err(ModuleErrorKind::Assembly(error)) => {
                let line = if error.line != 0 && error.line as usize <= self.code_lines_.len() {
                    self.code_lines_[error.line as usize - 1]
                } else {
                    error.line
                };
                return Err(assembly_diagnostic(
                    b"module assembly line ",
                    line,
                    error.message.as_bytes(),
                )
                .into());
            }
            Err(other) => return Err(ModuleError::throw(other).into()),
            Ok(value) => value,
        };
        self.emit_instructions(&mut instructions, None)?;
        self.code_.erase_suffix(0);
        self.uses_.clear();
        self.code_lines_.clear();
        Ok(())
    }

    fn append_instructions(
        &mut self,
        instructions: &mut [Instruction],
        positions: Option<&mut Vec<u32>>,
    ) -> Result<(), EnvironmentError> {
        self.flush()?;
        for i in 0..instructions.len() {
            for j in 0..instructions[i].operands.len() {
                let operand = &instructions[i].operands[j];
                let symbol = if has_symbol_name(operand) {
                    self.symbols_.named(self.out_, &operand.address.local)?
                } else if absolute_local_label(operand) {
                    let symbol =
                        &mut instructions[operand.address.label as usize].symbol_definition;
                    if *symbol == kNoId {
                        *symbol = self.out_.add_symbol(&object::Symbol::default())?;
                        self.symbols_
                            .r#type(self.out_, *symbol, object::SymbolType::None)?;
                    }
                    *symbol
                } else {
                    continue;
                };
                instructions[i].operands[j].address.symbol.symbol = symbol;
            }
        }
        self.emit_instructions(instructions, positions)
    }

    fn emit_instructions(
        &mut self,
        instructions: &mut [Instruction],
        output: Option<&mut Vec<u32>>,
    ) -> Result<(), EnvironmentError> {
        let section = self.section_;
        let entry = &mut self.out_.sections[section as usize];
        if entry.kind.zeroed() {
            return Err(Error::from(BackendError::from_cstr(
                c"module instructions require a file-backed section",
            )?)
            .into());
        }
        let mut buffer_lines = Vec::new();
        for instruction in &*instructions {
            vector::push(&mut buffer_lines, instruction.line)?;
            entry.align = entry.align.max(instruction.alignment.into());
        }
        for instruction in &mut *instructions {
            if instruction.line != 0 && instruction.line as usize <= self.code_lines_.len() {
                instruction.line = self.code_lines_[instruction.line as usize - 1];
            }
        }
        if self.relax_local_jumps_ {
            for i in 0..instructions.len() {
                let instruction = &instructions[i];
                if instruction.mnemonic.as_bytes() != b"jmp"
                    || instruction.operands.len() != 1
                    || instruction.segment != 0
                {
                    continue;
                }
                let target = &instruction.operands[0];
                if target.kind != OperandKind::Label {
                    continue;
                }
                let label = &mut instructions[target.label as usize];
                if label.symbol_definition == kNoId {
                    label.symbol_definition = self.symbols_.named(self.out_, &label.mnemonic)?;
                }
                let symbol = label.symbol_definition;
                let target = &mut instructions[i].operands[0];
                target.kind = OperandKind::Symbol;
                target.address.symbol.symbol = symbol;
            }
        }
        let record_strings = self.out_.assembly_text;
        let entry = &mut self.out_.sections[section as usize];
        // The detached metadata drops at the assembler's original scope
        // boundary, after positions and before buffer_lines.

        let mut assembler = Assembler::over(&mut entry.bytes);
        assembler.record_strings(record_strings);
        let mut positions = Vec::new();
        encode_assembly(
            &mut assembler,
            instructions,
            &RM::default(),
            Some(&mut positions),
        )
        .map_err(Error::from)?;
        if !(if self.relax_local_jumps_ {
            self.layout_.record_labels(section, &assembler)?
        } else {
            assembler.resolve_labels()
        }) {
            return Err(Error::from(BackendError::from_cstr(
                c"unresolved module assembly label",
            )?)
            .into());
        }
        entry.size = assembler.code().len() as u64;
        for span in assembler.strings() {
            vector::push(
                &mut self.out_.assembly_strings,
                object::AssemblyString {
                    section,
                    offset: span.offset.into(),
                    size: span.size,
                },
            )?;
        }
        let encoded = assembler.into_encoded_fixups();
        for (i, instruction) in instructions.iter().enumerate() {
            if instruction.label
                && (instruction.symbol_definition != kNoId
                    || instruction
                        .mnemonic
                        .as_bytes()
                        .iter()
                        .any(|c| !c.is_ascii_digit()))
            {
                let symbol = if instruction.symbol_definition != kNoId {
                    instruction.symbol_definition
                } else {
                    self.symbols_.named(self.out_, &instruction.mnemonic)?
                };
                self.symbols_
                    .define(self.out_, symbol, section, positions[i].into())?;
            }
        }
        let mut instruction = 0;
        for fixup in encoded.fixups() {
            let difference = fixup.subtrahend != kNoId || fixup.target == 0;
            if difference || (self.relax_local_jumps_ && fixup.branch) {
                while instruction + 1 < positions.len()
                    && positions[instruction + 1] <= fixup.offset
                {
                    instruction += 1;
                }
            }
            if difference {
                if !fixup.absolute {
                    return Err(Error::from(BackendError::from_cstr(c"a place-relative instruction cannot also encode an unresolved symbol difference")?).into());
                }
                vector::push(
                    &mut self.data_relocations_,
                    DataRelocation {
                        offset: u64::from(fixup.offset),
                        anchor: u64::from(positions[instruction]),
                        addend: fixup.addend as u64,
                        section,
                        positive: fixup.target,
                        negative: fixup.subtrahend,
                        bytes: u32::from(fixup.end),
                        absolute_type: object::x86_absolute_relocation(
                            u32::from(fixup.end),
                            fixup.kind == FixupKind::SignedAddress,
                        ),
                        expression: kNoId,
                    },
                )?;
                continue;
            }
            let named = fixup.named_relocation();
            if named.is_some_and(object::x86_thread_relocation) {
                let symbol = &mut self.out_.symbols[fixup.target as usize];
                if symbol.r#type == object::SymbolType::None {
                    symbol.r#type = object::SymbolType::Tls;
                }
            }
            let relocation = Relocation {
                offset: fixup.offset.into(),
                symbol: fixup.target,
                addend: fixup.addend.wrapping_sub(if fixup.absolute {
                    0
                } else {
                    i64::from(fixup.end)
                }),
                r#type: if let Some(named) = named {
                    named
                } else if fixup.absolute {
                    object::x86_absolute_relocation(
                        u32::from(fixup.end),
                        fixup.kind == FixupKind::SignedAddress,
                    )
                } else if fixup.kind == FixupKind::Got {
                    object::R_X86_64_GOTPCREL
                } else if fixup.kind == FixupKind::Tlv {
                    object::R_MACHO_TLV
                } else if fixup.branch && fixup.end == 1 {
                    object::R_X86_64_PC8
                } else if fixup.branch && fixup.end == 2 {
                    object::R_X86_64_PC16
                } else if fixup.branch {
                    object::R_X86_64_PLT32
                } else {
                    object::R_X86_64_PC32
                },
            };
            if self.relax_local_jumps_
                && fixup.branch
                && fixup.end == 4
                && instructions[instruction].mnemonic.as_bytes() == b"jmp"
                && fixup.offset == positions[instruction] + 1
                && instructions[instruction].operands[0].address.relocation
                    == OperandRelocation::Address
            {
                self.layout_.append(
                    section,
                    Fragment::jump(
                        u64::from(positions[instruction]),
                        self.out_.sections[section as usize].relocations.len() as u32,
                    ),
                )?;
            }
            vector::push(
                &mut self.out_.sections[section as usize].relocations,
                relocation,
            )?;
        }
        let end = self.out_.sections[section as usize].size as u32;
        self.unwind_
            .flush(section, &buffer_lines, &positions, end)?;
        if let Some(output) = output {
            *output = positions;
            vector::push(output, end)?;
        }
        Ok(())
    }

    pub fn declare(&mut self, line: &ModuleLine) -> Result<(), EnvironmentError> {
        let mut cursor = ModuleCursor::new(line);
        let name = cursor.statement()?;
        if !self.relax_local_jumps_ && !is_darwin(self.target_) && !is_aarch64(self.target_) {
            if name.as_bytes() == b"." {
                self.relax_local_jumps_ = cursor.take(b'=');
            } else if module_assignment(name.as_bytes()) {
                self.relax_local_jumps_ = cursor.word()?.as_bytes() == b"." && cursor.take(b',');
            }
        }
        if matches!(
            name.as_bytes(),
            b".globl"
                | b".global"
                | b".weak"
                | b".weak_definition"
                | b".local"
                | b".hidden"
                | b".private_extern"
                | b".type"
        ) || is_windows(self.target_) && matches!(name.as_bytes(), b".def" | b".scl" | b".endef")
        {
            self.directive(name.as_bytes(), &mut cursor)?;
            cursor.finish()?;
        }
        Ok(())
    }

    fn append_aarch64(
        &mut self,
        name: &[u8],
        cursor: &mut ModuleCursor<'_>,
    ) -> Result<(), EnvironmentError> {
        let section = &mut self.out_.sections[self.section_ as usize];
        if section.kind.zeroed() {
            return Err(cursor
                .fail_literal(b"AArch64 instructions require a file-backed section")
                .into());
        }
        section.align = section.align.max(4);
        loop {
            let site = self.offset();
            if self.layout_.pending(self.section_) {
                self.layout_.record_word_instruction(self.section_, site)?;
            } else if site & 3 != 0 {
                return Err(cursor
                    .fail_literal(b"AArch64 instruction is not word aligned")
                    .into());
            }
            let live = self.layout_.live_expressions();
            let mut symbols = InstructionSymbols {
                symbols: ModuleSymbolLookup(&mut self.symbols_, self.out_, None),
                layout: &mut self.layout_,
                section: self.section_,
                site,
                live,
            };
            let instruction = assemble_word(name, cursor, &mut symbols, &self.aarch64_features_)?;
            if let Some(changes) = &mut self.stack_changes_ {
                if self.section_ != 1
                    || site != 4 * changes.len() as u64
                    || name == b".inst"
                    || instruction.literal_width != 0
                {
                    return Err(cursor.fail_literal(b"unwinding assembly requires contiguous instructions in its code section").into());
                }
                vector::push(changes, instruction.stack_change)?;
            }
            let section = &mut self.out_.sections[self.section_ as usize];
            Self::reserve(section, 4, 0)?;
            for i in 0..4 {
                section.bytes[site as usize + i] = (instruction.bits >> (8 * i)) as u8;
            }
            if instruction.literal_width != 0 {
                let literal = self.queue_literal(&instruction, site)?;
                vector::push(
                    &mut self.out_.sections[self.section_ as usize].relocations,
                    Relocation {
                        offset: site,
                        r#type: instruction.relocation,
                        symbol: literal,
                        addend: 0,
                    },
                )?;
            } else if instruction.relocation != 0 {
                vector::push(
                    &mut section.relocations,
                    Relocation {
                        offset: site,
                        r#type: instruction.relocation,
                        symbol: instruction.symbol,
                        addend: instruction.addend,
                    },
                )?;
            }
            if name != b".inst" || !cursor.take(b',') {
                return Ok(cursor.finish()?);
            }
        }
    }

    pub fn append(&mut self, line: &ModuleLine) -> Result<(), EnvironmentError> {
        let numeric = self.symbols_.numeric_uses(self.out_, line)?;
        let uses = if numeric.is_empty() {
            &line.symbols
        } else {
            &numeric
        };
        let mut cursor = ModuleCursor::with_symbols(line, uses);
        let name = cursor.statement()?;
        let label = cursor.take(b':');
        if line.register_assignment.bits != 0 {
            self.flush()?;
            let alias = if module_assignment(name.as_bytes()) {
                cursor.word()?
            } else {
                name
            };
            self.symbols_
                .define_register_alias(&alias, line.register_assignment)?;
            self.syntax_.register_aliases = true;
            return Ok(());
        }
        if !label && cursor.take(b'=') {
            self.flush()?;
            if name.as_bytes() == b"." {
                self.origin(&mut cursor, false)?;
                cursor.finish()?;
                return Ok(());
            }
            let id = self.symbols_.named(self.out_, &name)?;
            if line.absolute_assignment {
                self.symbols_
                    .define_absolute(self.out_, id, line.assignment)?;
            } else {
                self.assign(id, &mut cursor)?;
                cursor.finish()?;
            }
            return Ok(());
        }
        let name = name.as_bytes();
        if !label && line.absolute_assignment && module_assignment(name) {
            self.flush()?;
            let id = self.symbol(&mut cursor)?;
            if name == b".equiv" {
                self.symbols_.require_new(self.out_, id)?;
            }
            self.symbols_
                .define_absolute(self.out_, id, line.assignment)?;
            return Ok(());
        }
        if !label && name.starts_with(b".cfi_") {
            if self.out_.sections[self.section_ as usize].kind != SectionKind::Text {
                return Err(cursor.fail_literal(b"CFI requires a code section").into());
            }
            self.unwind_.record(
                line,
                (self.code_lines_.len() + 1) as u32,
                Some(&mut ModuleSymbolLookup(&mut self.symbols_, self.out_, None)),
            )?;
            // AArch64 code is in its section already.
            if self.syntax_.dialect == Dialect::AArch64 {
                self.flush()?;
            }
            return Ok(());
        }
        if self.syntax_.dialect == Dialect::AArch64 {
            if label {
                cursor.finish()?;
                let mut definition = ModuleCursor::with_symbols(line, uses);
                let symbol = self.symbol(&mut definition)?;
                self.symbols_
                    .define(self.out_, symbol, self.section_, self.offset())?;
                return Ok(());
            }
            if !name.starts_with(b".") || name == b".inst" {
                return self.append_aarch64(name, &mut cursor);
            }
            if matches!(name, b".intel_syntax" | b".att_syntax") {
                return Err(cursor
                    .fail_literal(b"x86 assembly syntax directive on AArch64")
                    .into());
            }
        }
        let syntax = !label && matches!(name, b".intel_syntax" | b".att_syntax");
        let kind = self.out_.sections[self.section_ as usize].kind;
        let bss = kind.zeroed();
        if syntax && bss {
            parse(
                &line.text,
                self.syntax_.dialect,
                &line.symbols,
                &line.labels,
                Some(&mut ModuleSymbolLookup(&mut self.symbols_, self.out_, None)),
                Some(&mut self.syntax_),
            )?;
            return Ok(());
        }
        let code_data = self.syntax_.dialect != Dialect::AArch64
            && kind == SectionKind::Text
            && ((matches!(name, b".p2align" | b".balign" | b".align")
                && !self.layout_.pending(self.section_)
                && cursor.numeric())
                || (matches!(name, b".byte" | b".short" | b".word" | b".long" | b".quad")
                    && cursor.numeric()
                    && cursor.current(0) != b'('
                    && cursor.symbol_use().is_none()));
        if name.first() == Some(&b'.') && !label && !syntax && !code_data {
            self.flush()?;
            if !self.directive(name, &mut cursor)? {
                let message = ByteString::concat(b"module directive is not implemented: ", name)
                    .map_err(Error::from)?;
                return Err(cursor.fail(&message).into());
            }
            cursor.finish()?;
            return Ok(());
        }
        if bss {
            if !label {
                return Err(cursor
                    .fail_literal(b"instructions require a file-backed section")
                    .into());
            }
            cursor.finish()?;
            let mut definition = ModuleCursor::with_symbols(line, uses);
            let symbol = self.symbol(&mut definition)?;
            let offset = self.offset();
            self.symbols_
                .define(self.out_, symbol, self.section_, offset)?;
            return Ok(());
        }
        if self.code_.len() + line.text.len() > 64 * 1024 * 1024 {
            return Err(cursor
                .fail_literal(b"module code exceeds the byte limit")
                .into());
        }
        vector::push(&mut self.code_lines_, line.line)?;
        let first = self.code_.len() as u32;
        self.code_
            .append(line.text.as_bytes())
            .map_err(Error::from)?;
        self.code_.append(b"\n").map_err(Error::from)?;
        for mut use_ in uses.iter().copied() {
            use_.first = use_.first.wrapping_add(first);
            vector::push(&mut self.uses_, use_)?;
        }
        Ok(())
    }

    pub fn begin(&mut self, dialect: Dialect) -> Result<(), EnvironmentError> {
        self.flush()?;
        self.syntax_.dialect = dialect;
        self.syntax_.register_prefix = dialect == Dialect::Att;
        Ok(())
    }

    pub fn expand(
        &mut self,
        expander: &mut ModuleExpander,
        lines: &[ModuleLine],
        unknown: Option<&mut UnknownNames>,
    ) -> Result<(), EnvironmentError> {
        self.layout_.enable_live_expressions();
        expander.expand(lines, Some(self), unknown)?;
        Ok(())
    }

    pub fn finish(
        &mut self,
        inline_subsections: Option<&mut Vec<ModuleSubsection>>,
    ) -> Result<(), EnvironmentError> {
        self.flush()?;
        if !self.section_stack_.is_empty() && (!is_aarch64(self.target_) || self.out_.assembly_text)
        {
            return Err(
                Error::from(BackendError::from_cstr(c"unbalanced module section stack")?).into(),
            );
        }
        self.literal_pools_.try_for_each_key(|&section| {
            Self::literal_pool(
                self.out_,
                &mut self.layout_,
                &mut self.symbols_,
                &mut self.section_,
                &self.literal_pools_,
                section,
            )
        })?;
        if self.target_ == Target::AArch64Linux {
            for section in 1..self.out_.sections.len() {
                let name = self.out_.sections[section].name;
                self.symbols_
                    .bind_section_symbol(self.out_, name, section as u32);
            }
        }
        self.layout_.finish(self.out_)?;
        self.finish_symbols()?;
        let renamed = self.symbols_.finish(self.out_)?;
        // Mach-O assembly describes a thread's variable itself, and its symbol
        // is that of the description.
        if !is_darwin(self.target_) {
            self.type_thread_symbols();
        }
        self.finish_data()?;
        self.name_targets(&renamed);
        self.finish_groups();
        self.unwind_.finish(self.out_, &self.layout_)?;
        self.finish_subsections(inline_subsections)?;
        if self.syntax_.dialect == Dialect::AArch64 {
            finish_assembly_branches(self.out_, is_darwin(self.target_))?;
        }
        Ok(())
    }

    /// Relocates against the symbol of another object where the source used a
    /// name that `.set` gave to it.
    fn name_targets(&mut self, renamed: &[Alias]) {
        if renamed.is_empty() {
            return;
        }
        for section in &mut self.out_.sections {
            for relocation in &mut section.relocations {
                if let Ok(i) = renamed.binary_search_by_key(&relocation.symbol, |a| a.symbol) {
                    relocation.symbol = renamed[i].target;
                    relocation.addend = relocation.addend.wrapping_add(renamed[i].addend);
                }
            }
        }
    }

    /// A symbol in a section of thread-local storage is a thread's variable,
    /// whatever its `.type` says.
    fn type_thread_symbols(&mut self) {
        let ObjectFile {
            sections, symbols, ..
        } = &mut *self.out_;
        let thread = |kind| matches!(kind, SectionKind::TlsData | SectionKind::TlsBss);
        if sections.iter().any(|section| thread(section.kind)) {
            for symbol in symbols {
                let section = sections.get(symbol.section as usize);
                if section.is_some_and(|section| thread(section.kind)) {
                    symbol.r#type = object::SymbolType::Tls;
                }
            }
        }
    }

    fn bind_c_symbols(&mut self, program: &Program, mapping: &[u32]) -> Result<(), Error> {
        for &id in &program.order {
            let source = &program.symbols[id as usize];
            let index = mapping[id as usize];
            if index != 0
                && source.metadata.facts.binding == SBM_INTERNAL
                && source.metadata.facts.linkage == LLM_C
                && is_function_kind(source.kind)
            {
                let name = object_string(self.out_, self.out_.symbols[index as usize].name);
                if name.first() == Some(&b'@') && name.len() > 1 {
                    self.symbols_.add_name(&name[1..], index)?;
                }
            }
        }
        Ok(())
    }
}

// The instruction parser alternates expression demands and register lookups
// on one symbol owner. Each demand receives a short reborrow of that owner.
struct InstructionSymbols<'a> {
    symbols: ModuleSymbolLookup<'a>,
    layout: &'a mut ModuleLayout,
    section: u32,
    site: u64,
    live: bool,
}

impl SymbolLookup for InstructionSymbols<'_> {
    fn lookup(
        &mut self,
        name: &ByteString,
        reference: &mut SymbolReference,
    ) -> Result<bool, ModuleError> {
        self.symbols.lookup(name, reference)
    }

    fn register_alias(&self, name: &ByteString, reg: &mut Register) -> bool {
        self.symbols.register_alias(name, reg)
    }
}

impl ExpressionSymbols for InstructionSymbols<'_> {
    fn expression_symbol(
        &mut self,
        cursor: &mut ModuleCursor<'_>,
    ) -> Result<ModuleValue, ModuleError> {
        self.symbols.expression_symbol(cursor)
    }

    fn fold_difference(&mut self, value: &mut ModuleValue) -> Result<(), ModuleError> {
        if self.live {
            self.layout
                .fold_for_expansion(self.symbols.1, value, self.section, self.site)
        } else {
            ModuleAssembler::fold_at(self.symbols.1, self.layout, value, self.section, self.site);
            Ok(())
        }
    }
}

struct LiveExpressions<'a, 'out>(&'a mut ModuleAssembler<'out>);

impl<'a, 'out> LiveExpressions<'a, 'out> {
    fn new(assembler: &'a mut ModuleAssembler<'out>) -> Self {
        Self(assembler)
    }
}

impl ExpressionSymbols for LiveExpressions<'_, '_> {
    fn expression_symbol(
        &mut self,
        cursor: &mut ModuleCursor<'_>,
    ) -> Result<ModuleValue, ModuleError> {
        self.0.expression_symbol(cursor)
    }

    fn fold_difference(&mut self, value: &mut ModuleValue) -> Result<(), ModuleError> {
        let offset = self.0.offset();
        self.0
            .layout_
            .fold_for_expansion(self.0.out_, value, self.0.section_, offset)
    }
}

impl ExpansionLayout for ModuleAssembler<'_> {
    fn emit_expanded(&mut self, line: &ModuleLine) -> Result<(), ModuleError> {
        ModuleAssembler::emit_expanded(self, line)
    }

    fn expansion_expression(&mut self, line: &ModuleLine, first: u32) -> Result<u64, ModuleError> {
        let uses = self.symbols_.numeric_uses(self.out_, line)?;
        let mut cursor = ModuleCursor::with_symbols(
            line,
            if uses.is_empty() {
                &line.symbols
            } else {
                &uses
            },
        );
        cursor.advance(first);
        module_expression_cursor(&mut cursor, Some(&mut LiveExpressions::new(self)))
    }

    fn expansion_condition(
        &mut self,
        kind: &[u8],
        line: &ModuleLine,
        first: u32,
    ) -> Result<bool, ModuleError> {
        let evaluate = |assembler: &mut Self, input: &ModuleLine| {
            let mut cursor = ModuleCursor::new(input);
            cursor.advance(first);
            module_condition(
                kind,
                &mut cursor,
                input,
                &mut LiveExpressions::new(assembler),
            )
        };
        if module_text_condition(kind) {
            return evaluate(self, line);
        }
        let uses = self.symbols_.numeric_uses(self.out_, line)?;
        if uses.is_empty() {
            return evaluate(self, line);
        }
        let mut prepared = line.copy()?;
        prepared.symbols = uses;
        evaluate(self, &prepared)
    }

    fn expansion_defined(&self, name: &[u8]) -> bool {
        self.symbols_.defined(self.out_, self.target_, name)
    }
}

impl Drop for ModuleAssembler<'_> {
    fn drop(&mut self) {
        drop(std::mem::take(&mut self.code_lines_));
        drop(std::mem::take(&mut self.uses_));
        drop(std::mem::replace(&mut self.code_, ByteString::new()));
        drop(std::mem::take(&mut self.raw_sizes_));
        drop(std::mem::take(&mut self.absolute_definitions_));
        drop(std::mem::take(&mut self.sizes_));
        drop(std::mem::take(&mut self.data_expressions_));
        drop(std::mem::take(&mut self.data_relocations_));
        drop(std::mem::take(&mut self.subsection_parents_));
        drop(std::mem::take(&mut self.subsections_));
        drop(std::mem::take(&mut self.section_stack_));
        drop(std::mem::take(&mut self.literal_pools_));
    }
}

pub fn emit_assembly_items(
    out: &mut ObjectFile,
    program: &Program,
    target: Target,
    mapping: &[u32],
    environment: &mut AssemblyEnvironment,
    code16gcc: bool,
) -> Result<(), Error> {
    let Some(module) = program.assembly.get() else {
        return Ok(());
    };
    if module.globals.is_empty() && module.functions.is_empty() {
        return Ok(());
    }
    let result = (|| -> Result<(), EnvironmentError> {
        let globals = environment.globals(program)?;
        let mut sources = Vec::new();
        sources
            .try_reserve_exact(globals.len())
            .map_err(|_| crate::compat::BadAlloc)?;
        for source in globals {
            sources.push(ModuleLine::copy_range(source)?);
        }
        for source in &mut sources {
            for line in source {
                remap_assembly_symbols(&mut line.symbols, mapping)?;
            }
        }
        let mut assembler = ModuleAssembler::new(out, target, code16gcc)?;
        if matches!(target, Target::Linux | Target::AArch64Linux) || is_i386(target) {
            assembler.bind_c_symbols(program, mapping)?;
        }
        for source in &sources {
            for line in source {
                assembler.declare(line)?;
            }
        }
        for function in &module.functions {
            emit_assembly_function(
                &mut assembler,
                program,
                module,
                function,
                mapping,
                environment,
            )?;
        }
        assembler.module_start()?;
        for (i, source) in sources.iter().enumerate() {
            assembler.begin(
                module.templates[module.globals[i].definition as usize]
                    .base_
                    .dialect,
            )?;
            for line in source {
                assembler.append(line)?;
            }
        }
        assembler.finish(None)
    })();
    match result {
        Ok(()) => Ok(()),
        Err(EnvironmentError::Native(error)) => Err(error),
        Err(EnvironmentError::Module(module)) => match module.into_kind() {
            ModuleErrorKind::Assembly(error) => Err(assembly_diagnostic(
                b"module assembly line ",
                error.line,
                error.message.as_bytes(),
            )),
            ModuleErrorKind::Allocation(error) => Err(error.into()),
            ModuleErrorKind::String(error) => Err(error.into()),
            ModuleErrorKind::Native(error) => Err(error),
        },
    }
}
