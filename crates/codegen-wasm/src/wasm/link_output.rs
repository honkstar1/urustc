use super::{
    target_model_h::Target,
    wasm_bytes_h::Bytes,
    wasm_linker_h::{Linker, ObjectRef, kAbsent},
    wasm_mir_h::{Error, WasmError},
    wasm_module_h::Signature,
    wasm_object_code_cpp::has_vectors,
    wasm_object_h::ObjectCustom,
    wasm_object_writer_cpp::custom,
};
use crate::compat::{byte_string::ByteString, ordered_map::OrderedMap, vector};
use std::collections::BTreeSet;

/// The bytes of a page of memory, and how many pages 32 bits can address.
const PAGE: u64 = 65536;
const PAGES: u64 = 65536;
/// The feature of a host that has vectors.
const VECTORS: &[u8] = b"simd128";

fn type_section(types: &[Signature], output: &mut Bytes) -> Result<(), Error> {
    let mut contents = Bytes::default();
    contents.unsigned_leb(types.len() as u64)?;
    for signature in types {
        contents.byte(0x60)?;
        contents.unsigned_leb(signature.parameters.len() as u64)?;
        for ty in &signature.parameters {
            contents.byte(ty.0)?;
        }
        contents.unsigned_leb(signature.results.len() as u64)?;
        for ty in &signature.results {
            contents.byte(ty.0)?;
        }
    }
    output.section(1, &contents)
}

impl Linker<'_> {
    fn tag_imports(&self, output: &mut Bytes) -> Result<(), Error> {
        for &reference in &self.ordered_tags[..self.imported_tags as usize] {
            let tag = &self.objects[reference.0 as usize].tags[reference.1 as usize];
            output.string(tag.module.as_bytes())?;
            output.string(tag.name.as_bytes())?;
            output.byte(4)?;
            output.byte(0)?;
            output.unsigned_leb(u64::from(
                self.type_indices[reference.0 as usize][tag.r#type as usize],
            ))?;
        }
        Ok(())
    }

    fn tag_section(&self, output: &mut Bytes) -> Result<(), Error> {
        if self.ordered_tags.len() == self.imported_tags as usize {
            return Ok(());
        }
        let mut tags = Bytes::default();
        tags.unsigned_leb((self.ordered_tags.len() - self.imported_tags as usize) as u64)?;
        for &reference in &self.ordered_tags[self.imported_tags as usize..] {
            tags.byte(0)?;
            let tag = &self.objects[reference.0 as usize].tags[reference.1 as usize];
            tags.unsigned_leb(u64::from(
                self.type_indices[reference.0 as usize][tag.r#type as usize],
            ))?;
        }
        output.section(13, &tags)
    }

    fn table_exported(&self) -> bool {
        if self.options.wasm_link.export_table {
            return true;
        }
        for name in &self.options.exports {
            if let Some(&reference) = self.definitions.get(name.as_bytes())
                && self.symbol(reference).kind == 5
            {
                return true;
            }
        }
        for (index, object) in self.objects.iter().enumerate() {
            if !self.active.get(index) {
                continue;
            }
            if object.exports.iter().any(|entry| entry.kind == 1) {
                return true;
            }
            if object
                .symbols
                .iter()
                .any(|symbol| symbol.kind == 5 && (symbol.flags & 0x20) != 0)
            {
                return true;
            }
        }
        false
    }

    /// What the module exports besides its memory: the kind and the index of
    /// each.
    fn exports(&self) -> Result<OrderedMap<ByteString, (u8, u32)>, Error> {
        let mut exported = OrderedMap::<ByteString, (u8, u32)>::new();
        let add_export = |exported: &mut OrderedMap<ByteString, (u8, u32)>,
                          name: &[u8],
                          reference: ObjectRef|
         -> Result<(), Error> {
            let kind = self.symbol(reference).kind;
            if !matches!(kind, 0 | 1 | 2 | 4 | 5) || name == b"memory" {
                return Err(WasmError::new(&ByteString::concat(
                    b"Wasm export has an unsupported kind or conflicts with memory: ",
                    name,
                )?)?
                .into());
            }
            let entry = (
                match kind {
                    5 => 1,
                    1 | 2 => 3,
                    _ => kind,
                },
                if kind == 1 {
                    // prepare_data_exports registered each exported data name.
                    self.data_exports
                        .find_ref_by(|key| key.as_bytes().cmp(name))
                        .unwrap()
                        .0
                } else if kind == 0 {
                    self.function_index(reference)?
                } else {
                    self.symbol_value(reference)?
                },
            );
            let (value, inserted) = exported.emplace_copy_entry(name, || {
                Ok::<_, Error>((ByteString::from_bytes(name)?, entry))
            })?;
            if !inserted && *value != entry {
                return Err(WasmError::new(&ByteString::concat(
                    b"conflicting Wasm export: ",
                    name,
                )?)?
                .into());
            }
            Ok(())
        };
        for name in &self.options.exports {
            if let Some(address) = self.data_exports.find(name) {
                if name.as_bytes() == b"memory" {
                    return Err(WasmError::new(&ByteString::concat(
                        b"Wasm data export conflicts with memory: ",
                        name.as_bytes(),
                    )?)?
                    .into());
                }
                exported.emplace_copy(name, || {
                    Ok::<_, Error>((ByteString::from_bytes(name.as_bytes())?, (3, address.0)))
                })?;
            } else {
                // collect resolved each option export without a synthetic address.
                add_export(
                    &mut exported,
                    name.as_bytes(),
                    self.definitions.get(name.as_bytes()).copied().unwrap(),
                )?;
            }
        }
        if self.options.target == Target::Wasi && !self.options.no_startfiles {
            let name = b"_start";
            let reference = *self.definitions.get(name.as_slice()).unwrap();
            add_export(&mut exported, name, reference)?;
        }
        let mut explicitly_named = OrderedMap::<ObjectRef, ()>::new();
        for (index, object) in self.objects.iter().enumerate() {
            if self.active.get(index) {
                for entry in &object.exports {
                    let reference = self.indexed_symbol(
                        index as u32,
                        match entry.kind {
                            1 => 5,
                            3 => 2,
                            kind => kind,
                        },
                        entry.index,
                    )?;
                    add_export(&mut exported, entry.name.as_bytes(), reference)?;
                    let selected = self.selected(reference);
                    explicitly_named.insert_set_copy(
                        &selected,
                        || Ok::<_, Error>(selected),
                        false,
                    )?;
                }
            }
        }
        for (object, source) in self.objects.iter().enumerate() {
            if self.active.get(object) {
                for (s, _) in source.symbols.iter().enumerate() {
                    let reference = (object as u32, s as u32);
                    if (self.symbol(reference).flags & 0x20) != 0
                        && explicitly_named
                            .find_ref(&self.selected(reference))
                            .is_none()
                    {
                        add_export(
                            &mut exported,
                            self.symbol(reference).name.as_bytes(),
                            reference,
                        )?;
                    }
                }
            }
        }
        let mut synthetic_export = |name: ByteString, kind: u8, index: u32| -> Result<(), Error> {
            let entry = (kind, index);
            let (value, inserted) = exported.emplace_copy_entry(&name, || {
                Ok::<_, Error>((ByteString::from_bytes(name.as_bytes())?, entry))
            })?;
            if !inserted && *value != entry {
                return Err(WasmError::new(&ByteString::concat(
                    b"conflicting Wasm runtime export: ",
                    name.as_bytes(),
                )?)?
                .into());
            }
            Ok(())
        };
        if self.options.wasm_link.export_table {
            synthetic_export(ByteString::from_bytes(b"__indirect_function_table")?, 1, 0)?;
        }
        if self.options.wasm_link.export_constructors {
            synthetic_export(
                ByteString::from_bytes(b"__wasm_call_ctors")?,
                0,
                self.ctor_index,
            )?;
        }
        Ok(exported)
    }

    /// The functions that stand for the exported ones and call the
    /// constructors first, as LLVM's linker makes them where nothing else
    /// does: for each the type and the function that it then calls. `exported`
    /// gets their indices.
    fn wrap_exports(
        &self,
        exported: &mut OrderedMap<ByteString, (u8, u32)>,
    ) -> Result<Vec<(u32, u32)>, Error> {
        let mut wrappers = Vec::new();
        let options = &self.options.wasm_link;
        if !options.wrap_exports
            || options.export_constructors
            || self.needs_ctors
            || self.ctor_index == kAbsent
        {
            return Ok(wrappers);
        }
        let names: Vec<(ByteString, u32)> = {
            let mut names = Vec::new();
            exported.try_for_each_entry(|name, &(kind, index)| {
                if kind == 0 && index >= self.imported {
                    names.push((ByteString::from_bytes(name.as_bytes())?, index));
                }
                Ok::<_, Error>(())
            })?;
            names
        };
        for (name, index) in names {
            let reference = self.ordered_functions[index as usize];
            let function = &self.objects[reference.0 as usize].functions[reference.1 as usize];
            let ty = self.type_indices[reference.0 as usize][function.r#type as usize];
            let wrapper = self.ctor_index + 1 + wrappers.len() as u32;
            vector::push(&mut wrappers, (ty, index))?;
            if let Some(entry) = exported.find_mut(&name) {
                entry.1 = wrapper;
            }
        }
        Ok(wrappers)
    }

    /// How many pages the memory has at the start.
    pub(super) fn initial_pages(&self) -> u64 {
        let needed = u64::from(self.heap_base).div_ceil(PAGE);
        let asked = self.options.wasm_link.memory.initial;
        asked.map_or(needed, |bytes| bytes / PAGE)
    }

    /// The limits of the memory, if they are possible.
    fn memory_limits(&self) -> Result<Bytes, Error> {
        let asked = &self.options.wasm_link.memory;
        let limits = [
            (asked.initial, &b"initial"[..], u64::from(self.heap_base)),
            (asked.maximum, b"maximum", self.initial_pages() * PAGE),
        ];
        for (size, name, least) in limits {
            let Some(size) = size else { continue };
            let wrong = if !size.is_multiple_of(PAGE) {
                "is no multiple of 65536 bytes".to_owned()
            } else if size < least {
                format!("is too small: {least} bytes are needed")
            } else if size > PAGES * PAGE {
                "is more than 32 bits can address".to_owned()
            } else {
                continue;
            };
            let mut message = ByteString::concat(b"the ", name)?;
            message.append(b" Wasm memory ")?;
            message.append(wrong.as_bytes())?;
            return Err(WasmError::new(&message)?.into());
        }
        let mut limits = Bytes::default();
        limits.byte(u8::from(asked.maximum.is_some()))?;
        limits.unsigned_leb(self.initial_pages())?;
        if let Some(most) = asked.maximum {
            limits.unsigned_leb(most / PAGE)?;
        }
        Ok(limits)
    }

    /// The body of a function that makes those bytes of the data zero that no
    /// segment has, if there are any. Only the module's own memory starts so.
    fn clearing_body(&self, segments: &[(u32, Bytes)]) -> Result<Option<Bytes>, Error> {
        let mut body = Bytes::default();
        body.byte(0)?;
        let start = body.data.len();
        let mut at = self.data_base;
        let ends = segments
            .iter()
            .map(|(from, bytes)| (*from, *from + bytes.data.len() as u32));
        for (from, to) in ends.chain([(self.heap_base, self.heap_base)]) {
            if from > at {
                for value in [at, 0, from - at] {
                    body.byte(0x41)?;
                    body.signed_leb(i64::from(value as i32))?;
                }
                body.append(&Bytes {
                    data: vec![0xfc, 0x0b, 0],
                })?;
            }
            at = at.max(to);
        }
        let any = body.data.len() != start;
        body.byte(0x0b)?;
        Ok(any.then_some(body))
    }

    /// The body of a function that calls the constructors and then `callee`
    /// with its own arguments, of type `ty`.
    fn wrapping_body(&self, (ty, callee): (u32, u32)) -> Result<Bytes, Error> {
        let mut body = Bytes::default();
        body.byte(0)?;
        body.byte(0x10)?;
        body.unsigned_leb(u64::from(self.ctor_index))?;
        for parameter in 0..self.types[ty as usize].parameters.len() {
            body.byte(0x20)?;
            body.unsigned_leb(parameter as u64)?;
        }
        body.byte(0x10)?;
        body.unsigned_leb(u64::from(callee))?;
        body.byte(0x0b)?;
        Ok(body)
    }

    pub(super) fn emit(&mut self, output: &mut Bytes) -> Result<(), Error> {
        let mut exported = self.exports()?;
        let wrappers = self.wrap_exports(&mut exported)?;
        // The functions after the constructors', with their types.
        let mut added = Vec::new();
        for &wrapper in &wrappers {
            added.push((wrapper.0, self.wrapping_body(wrapper)?));
        }
        let segments = self.data_segments()?;
        let memory = self.options.wasm_link.memory;
        let clearing = match memory.imported {
            true => self.clearing_body(&segments)?,
            false => None,
        };
        let has_constructors = self.ctor_index != kAbsent;
        let init_type = self.types.len() as u32;
        if has_constructors || clearing.is_some() {
            vector::push(&mut self.types, Signature::default())?;
        }
        let clears = clearing.is_some();
        added.extend(clearing.map(|body| (init_type, body)));
        output.fixed(0x6d736100, 4)?;
        output.fixed(1, 4)?;
        type_section(&self.types, output)?;
        if self.imported != 0
            || self.imported_tags != 0
            || !self.imported_globals.is_empty()
            || memory.imported
        {
            let mut imports = Bytes::default();
            imports.unsigned_leb(
                u64::from(self.imported + self.imported_tags)
                    + self.imported_globals.len() as u64
                    + u64::from(memory.imported),
            )?;
            if memory.imported {
                imports.string(b"env")?;
                imports.string(b"memory")?;
                imports.byte(2)?;
                imports.append(&self.memory_limits()?)?;
            }
            for &reference in &self.ordered_functions[..self.imported as usize] {
                let function = &self.objects[reference.0 as usize].functions[reference.1 as usize];
                imports.string(function.module.as_bytes())?;
                imports.string(function.name.as_bytes())?;
                imports.byte(0)?;
                imports.unsigned_leb(u64::from(
                    self.type_indices[reference.0 as usize][function.r#type as usize],
                ))?;
            }
            self.tag_imports(&mut imports)?;
            self.global_imports(&mut imports)?;
            output.section(2, &imports)?;
        }
        let mut functions = Bytes::default();
        functions.unsigned_leb(
            (self.ordered_functions.len() - self.imported as usize
                + usize::from(has_constructors)
                + added.len()) as u64,
        )?;
        for &reference in &self.ordered_functions[self.imported as usize..] {
            let function = &self.objects[reference.0 as usize].functions[reference.1 as usize];
            functions.unsigned_leb(u64::from(
                self.type_indices[reference.0 as usize][function.r#type as usize],
            ))?;
        }
        if has_constructors {
            functions.unsigned_leb(u64::from(init_type))?;
        }
        for (ty, _) in &added {
            functions.unsigned_leb(u64::from(*ty))?;
        }
        output.section(3, &functions)?;
        let table_size = (self.table_functions.len() + 1) as u64;
        let mut table = Bytes::default();
        table.unsigned_leb(1)?;
        table.byte(0x70)?;
        if self.table_exported() || self.growable_table || self.options.wasm_link.growable_table {
            table.byte(0)?;
            table.unsigned_leb(table_size)?;
        } else {
            table.byte(1)?;
            table.unsigned_leb(table_size)?;
            table.unsigned_leb(table_size)?;
        }
        output.section(4, &table)?;
        if !memory.imported {
            let mut own = Bytes::default();
            own.unsigned_leb(1)?;
            own.append(&self.memory_limits()?)?;
            output.section(5, &own)?;
        }
        self.tag_section(output)?;
        self.global_section(output)?;

        let mut exports = Bytes::default();
        let shows_memory = !memory.imported || memory.exported;
        exports.unsigned_leb((exported.len() + usize::from(shows_memory)) as u64)?;
        if shows_memory {
            exports.string(b"memory")?;
            exports.byte(2)?;
            exports.unsigned_leb(0)?;
        }
        exported.try_for_each_entry(|name, &(kind, index)| {
            exports.string(name.as_bytes())?;
            exports.byte(kind)?;
            exports.unsigned_leb(u64::from(index))?;
            Ok::<_, Error>(())
        })?;
        output.section(7, &exports)?;
        let starts_constructors = has_constructors
            && self.options.target != Target::Wasi
            && !self.options.wasm_link.export_constructors
            && !self.options.wasm_link.wrap_exports;
        if starts_constructors || clears {
            let first = self.ordered_functions.len() + usize::from(has_constructors);
            let mut start = Bytes::default();
            start.unsigned_leb(match clears {
                true => (first + added.len() - 1) as u64,
                false => u64::from(self.ctor_index),
            })?;
            output.section(8, &start)?;
        }
        self.emit_elements_code_and_data(&added, &segments, output)
    }

    fn emit_elements_code_and_data(
        &mut self,
        added: &[(u32, Bytes)],
        data: &[(u32, Bytes)],
        output: &mut Bytes,
    ) -> Result<(), Error> {
        let mut extra_declared = Vec::new();
        for &index in &self.declared_functions {
            if self.table_slots.get(index as usize).copied().unwrap_or(0) == 0 {
                vector::push(&mut extra_declared, index)?;
            }
        }
        let segments =
            u64::from(!self.table_functions.is_empty()) + u64::from(!extra_declared.is_empty());
        if segments != 0 {
            let mut elements = Bytes::default();
            elements.unsigned_leb(segments)?;
            if !self.table_functions.is_empty() {
                elements.byte(0)?;
                elements.byte(0x41)?;
                elements.signed_leb(1)?;
                elements.byte(0x0b)?;
                elements.unsigned_leb(self.table_functions.len() as u64)?;
                for &index in &self.table_functions {
                    elements.unsigned_leb(u64::from(index))?;
                }
            }
            if !extra_declared.is_empty() {
                elements.byte(3)?;
                elements.byte(0x00)?;
                elements.unsigned_leb(extra_declared.len() as u64)?;
                for &index in &extra_declared {
                    elements.unsigned_leb(u64::from(index))?;
                }
            }
            output.section(9, &elements)?;
        }
        let mut code = Bytes::default();
        code.unsigned_leb(
            (self.ordered_functions.len() - self.imported as usize
                + usize::from(self.ctor_index != kAbsent)
                + added.len()) as u64,
        )?;
        for i in self.imported as usize..self.ordered_functions.len() {
            let reference = self.ordered_functions[i];
            let body = if self.weak_functions.find_ref(&reference).is_some() {
                let mut body = Bytes::default();
                body.byte(0)?;
                body.byte(0x00)?;
                body.byte(0x0b)?;
                body
            } else if !self.folded_functions.is_empty() && self.folded_functions[i] != i as u32 {
                self.forwarding_body(self.folded_functions[i])?
            } else {
                self.relocated(
                    reference.0,
                    &self.objects[reference.0 as usize].functions[reference.1 as usize].code,
                    false,
                    true,
                )?
            };
            code.unsigned_leb(body.data.len() as u64)?;
            code.append(&body)?;
        }
        if self.ctor_index != kAbsent {
            let mut body = Bytes::default();
            body.byte(0)?;
            for &(_, reference) in &self.initializers {
                body.byte(0x10)?;
                body.unsigned_leb(u64::from(self.function_index(reference)?))?;
            }
            body.byte(0x0b)?;
            code.unsigned_leb(body.data.len() as u64)?;
            code.append(&body)?;
        }
        for (_, body) in added {
            code.unsigned_leb(body.data.len() as u64)?;
            code.append(body)?;
        }
        output.section(10, &code)?;
        data_section(data, output)?;
        self.custom_sections(output)?;
        if let Some(names) = &self.options.wasm_link.features {
            self.feature_section(names, output)?;
        }
        Ok(())
    }

    /// The section by which other tools know what the module may use.
    fn feature_section(&self, more: &[ByteString], output: &mut Bytes) -> Result<(), Error> {
        let mut all: BTreeSet<_> = more.iter().map(|name| name.as_bytes().to_vec()).collect();
        self.features.try_for_each_key(|feature| {
            if feature.as_bytes() != VECTORS {
                all.insert(feature.as_bytes().to_vec());
            }
            Ok::<_, Error>(())
        })?;
        if !all.contains(VECTORS) && self.has_vectors()? {
            all.insert(VECTORS.to_vec());
        }
        let mut features = Bytes::default();
        features.unsigned_leb(all.len() as u64)?;
        for feature in all {
            features.byte(b'+')?;
            features.string(&feature)?;
        }
        custom(output, b"target_features", &features)
    }

    /// Whether a linked function needs vectors. The library has some that do.
    fn has_vectors(&self) -> Result<bool, Error> {
        for (at, object) in self.objects.iter().enumerate() {
            let mut stated = object.features.iter().map(|(_, name)| name.as_bytes());
            if self.active.get(at) && stated.any(|name| name == VECTORS) {
                let linked = self.ordered_functions.iter();
                let linked = linked.filter(|function| function.0 as usize == at);
                let linked: Vec<u32> = linked.map(|function| function.1).collect();
                if has_vectors(object, &linked)? {
                    return Ok(true);
                }
            }
        }
        Ok(false)
    }

    /// The custom sections of the linked objects. Those of one name are one
    /// section, in the order of the objects. An empty one is left out.
    fn custom_sections(&self, output: &mut Bytes) -> Result<(), Error> {
        let mut sections = Vec::new();
        for (i, object) in self.objects.iter().enumerate() {
            if self.active.get(i) {
                let kept = |section: &&ObjectCustom| {
                    !section.contents.data.is_empty() && ObjectCustom::kept(section.name.as_bytes())
                };
                for section in object.customs.iter().filter(kept) {
                    ObjectCustom::named(&mut sections, section.name.as_bytes())?
                        .append(&section.contents)?;
                }
            }
        }
        for section in &sections {
            custom(output, section.name.as_bytes(), &section.contents)?;
        }
        Ok(())
    }

    /// The bytes of the data, by address, without most that are zero.
    fn data_segments(&self) -> Result<Vec<(u32, Bytes)>, Error> {
        let mut segments = Vec::<(u32, Bytes)>::new();
        let mut previous_section = ByteString::new();
        for &reference in &self.ordered_data {
            let source = &self.objects[reference.0 as usize].data[reference.1 as usize];
            let complete_section = self.named_sections.find_ref(&source.name).is_some();
            let mut contents = self.relocated(reference.0, &source.contents, false, false)?;
            // Preserve named sections' full file image. Ordinary trailing
            // zero initialization needs no bytes in defined linear memory.
            while !complete_section && contents.data.last() == Some(&0) {
                contents.data.pop();
            }
            if contents.data.is_empty() {
                continue;
            }
            // collect placed every entry in ordered_data.
            let address = self.data.find(&reference).unwrap();
            if let Some(previous) = segments.last_mut() {
                let end = u64::from(previous.0) + previous.1.data.len() as u64;
                if end <= u64::from(address)
                    && (u64::from(address) - end <= 8
                        || (complete_section && previous_section == source.name))
                {
                    vector::resize(&mut previous.1.data, (address - previous.0) as usize, 0)?;
                    previous.1.append(&contents)?;
                    let section = ByteString::from_bytes(if complete_section {
                        source.name.as_bytes()
                    } else {
                        b""
                    })?;
                    previous_section.assign(section.as_bytes())?;
                    continue;
                }
            }
            vector::push(&mut segments, (address, contents))?;
            let section = ByteString::from_bytes(if complete_section {
                source.name.as_bytes()
            } else {
                b""
            })?;
            previous_section.assign(section.as_bytes())?;
        }
        Ok(segments)
    }
}

fn data_section(segments: &[(u32, Bytes)], output: &mut Bytes) -> Result<(), Error> {
    if segments.is_empty() {
        return Ok(());
    }
    let mut data = Bytes::default();
    data.unsigned_leb(segments.len() as u64)?;
    for (address, contents) in segments {
        data.byte(0)?;
        data.byte(0x41)?;
        data.signed_leb(i64::from(*address))?;
        data.byte(0x0b)?;
        data.unsigned_leb(contents.data.len() as u64)?;
        data.append(contents)?;
    }
    output.section(11, &data)
}
