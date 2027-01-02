//! The state that lowering keeps only for the Microsoft ABI: one group for the
//! program, one for the unit being lowered and one for the function.
use super::function_records_h::FunctionEntity;
use super::lowir_instruction_h::{BlockId, SymbolId, Value, kNoId};
use super::lowir_name_table_h::NameId;
use crate::compat::reentrant::Slot;
use std::cell::{Cell, RefCell};
use std::collections::{BTreeSet, HashMap, HashSet};

pub struct MicrosoftProgramState {
    /// The unit's on-demand check of Microsoft's thread-local initialization.
    pub(super) msvc_tls_check_: Slot<SymbolId>,
    /// Whether the object asks the linker for that initialization.
    pub(super) msvc_tls_include_: Slot<bool>,
    /// The `.drectve` text of the unit being lowered.
    pub(super) linker_directives_: RefCell<Vec<u8>>,
    pub(super) segment_changes_: RefCell<Vec<super::linker_pragma::SegmentChange>>,
    /// The `dllimport` variables, whose addresses no initializer can hold.
    pub(super) imported_data_: RefCell<BTreeSet<SymbolId>>,
    /// An initializer of the variable being lowered named an imported address,
    /// and whether its data may (see `ImportedScope`).
    pub(super) imported_named_: Cell<bool>,
    pub(super) imported_allowed_: Cell<bool>,
    /// The places that are to hold one.
    pub(super) imported_slots_: RefCell<Vec<super::microsoft_imported_slots_cpp::ImportedSlot>>,
    /// The `_GUID` objects `__uuidof` names, each with its bytes.
    pub(super) guid_objects_: RefCell<Vec<(SymbolId, NameId, [u8; 16])>>,
    pub(super) ms_numbers_: super::microsoft_local_numbers_cpp::MsNumberState,
    /// The marker function that holds an `__except` filter.
    pub(super) seh_filter_: Cell<Option<SymbolId>>,
    /// Each initializer has its own function, for Live Coding.
    pub(super) patchable_: Cell<bool>,
    /// See `set_takes_imported_bodies`.
    pub(super) takes_bodies_: Cell<bool>,
    /// The names that the object's literals have.
    pub(super) literal_names_: RefCell<HashSet<Vec<u8>>>,
}

impl Default for MicrosoftProgramState {
    fn default() -> Self {
        Self {
            msvc_tls_check_: Slot::new(kNoId),
            msvc_tls_include_: Slot::new(false),
            linker_directives_: Default::default(),
            segment_changes_: Default::default(),
            imported_data_: Default::default(),
            imported_named_: Default::default(),
            imported_allowed_: Default::default(),
            imported_slots_: Default::default(),
            guid_objects_: Default::default(),
            ms_numbers_: Default::default(),
            seh_filter_: Default::default(),
            patchable_: Default::default(),
            takes_bodies_: Default::default(),
            literal_names_: Default::default(),
        }
    }
}

/// Caches and queues of the unit. None of the maps is iterated.
#[derive(Default)]
pub struct MicrosoftUnitState<'u> {
    // Vftables, their symbols and thunks, and the deleting destructors the
    // unit still has to define.
    pub(super) vftable_cache_: RefCell<HashMap<usize, super::vftables_cpp::Vftables<'u>>>,
    /// Whether destroying a class runs no statement (destroys_trivially).
    pub(super) trivial_destruction_: RefCell<HashMap<usize, bool>>,
    pub(super) ms_table_paths_:
        RefCell<HashMap<(usize, bool), super::virtual_bases_cpp::TablePaths<'u>>>,
    pub(super) vftable_symbols_: RefCell<HashMap<(usize, u64), SymbolId>>,
    pub(super) msvc_thunks_: RefCell<HashMap<super::vftables_cpp::ThunkKey, SymbolId>>,
    /// Microsoft's names of class template specializations written so far.
    pub(super) ms_template_ids_: RefCell<HashMap<usize, Box<[u8]>>>,
    /// The declarations of large scopes, for Microsoft's names.
    pub(super) ms_declared_:
        RefCell<HashMap<usize, super::microsoft_mangling_cpp::DeclaredEntities<'u>>>,
    /// RTTI records and runtime functions, by object name.
    pub(super) ms_rtti_: RefCell<HashMap<Vec<u8>, SymbolId>>,
    pub(super) deleting_destructors_: RefCell<HashMap<usize, SymbolId>>,
    pub(super) deleting_queue_: RefCell<Vec<(&'u FunctionEntity, SymbolId)>>,
    /// The destructors whose deleting destructor has to destroy arrays too.
    pub(super) array_destructors_: RefCell<HashSet<usize>>,
    /// Those whose deleting destructor so far is the one that does not, with
    /// the symbols of both.
    pub(super) scalar_destructors_: RefCell<Vec<(&'u FunctionEntity, SymbolId, SymbolId)>>,
    /// `??_F` closures still to define, with their constructors.
    pub(super) closure_queue_: RefCell<Vec<(&'u FunctionEntity, SymbolId)>>,
    // Vbtables and vbase destructors.
    pub(super) vbtable_symbols_: RefCell<HashMap<(usize, u64), SymbolId>>,
    pub(super) vbase_destructors_: RefCell<HashMap<usize, SymbolId>>,
}

pub struct MicrosoftFunctionState {
    /// The `__try` statements of the function, for `seh_outlining`.
    pub(super) seh_: RefCell<Vec<super::seh_outlining_cpp::SehRegion>>,
    pub(super) seh_active_: RefCell<Vec<(usize, BlockId)>>,
    /// A constructor's or destructor's flag for its virtual bases.
    pub(super) most_derived_: Slot<Value>,
    /// The object handed to the constructor that this one delegates to.
    pub(super) delegated_object_: Slot<Value>,
}

impl Default for MicrosoftFunctionState {
    fn default() -> Self {
        Self {
            seh_: Default::default(),
            seh_active_: Default::default(),
            most_derived_: Slot::new(Value::none()),
            delegated_object_: Slot::new(Value::none()),
        }
    }
}
