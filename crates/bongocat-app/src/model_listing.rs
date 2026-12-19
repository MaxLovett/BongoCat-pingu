//! Where a model sits on the Model library page, and which input mode it belongs
//! to.
//!

use bongocat_config::{ImportedModelMetadata, ModelInputMode};
use bongocat_model_store::{ModelStoreInputMode, MverInputMode};

/// The preset model that is always available as the final startup fallback.
pub(crate) const STANDARD_PRESET_MODEL_ID: &str = "standard";

/// The preset model activated on first launch when no model has been chosen yet.
pub(crate) const DEFAULT_STARTUP_PRESET_MODEL_ID: &str = "pingu-classic";

pub(crate) const fn model_input_mode_from_mver(mode: MverInputMode) -> ModelInputMode {
    match mode {
        MverInputMode::Standard => ModelInputMode::Standard,
        MverInputMode::Keyboard => ModelInputMode::Keyboard,
        MverInputMode::Gamepad => ModelInputMode::Gamepad,
    }
}

pub(crate) const fn model_input_mode_from_store(mode: ModelStoreInputMode) -> ModelInputMode {
    match mode {
        ModelStoreInputMode::Standard => ModelInputMode::Standard,
        ModelStoreInputMode::Keyboard => ModelInputMode::Keyboard,
        ModelStoreInputMode::Gamepad => ModelInputMode::Gamepad,
    }
}

pub(crate) fn preset_model_input_mode(id: &str) -> Option<ModelInputMode> {
    match id {
        "standard" | "pingu-classic" => Some(ModelInputMode::Standard),
        "keyboard" => Some(ModelInputMode::Keyboard),
        "gamepad" => Some(ModelInputMode::Gamepad),
        _ => None,
    }
}

/// Group presets by input mode. Keep the original first within each mode.
/// Unknown packages follow the built-ins, with ties sorted by id by the caller.
pub(crate) fn preset_model_order(id: &str) -> (usize, usize) {
    let input = preset_model_input_mode(id);
    let mode = MverInputMode::ALL
        .iter()
        .position(|mode| Some(model_input_mode_from_mver(*mode)) == input)
        .unwrap_or(MverInputMode::ALL.len());
    let variant = match id {
        "pingu-classic" => 1,
        _ => 0,
    };
    (mode, variant)
}

/// Where an installed model sits on the Model library page: the order the user
/// imported it in.
///
/// The configuration's record list is that order. An import appends its record
/// and a deletion only removes one, so a record's position is the model's place
/// on the page and a newly imported model always lands at the end.
///
/// An entry with no record — a package directory copied into the store root by
/// hand, which no import ever ran for — has no place in that order, so it sorts
/// after every model the user actually imported. Ordering those by id keeps the
/// page stable rather than dependent on the order the scan happened to walk the
/// directory in.
pub(crate) fn installed_model_order(records: &[ImportedModelMetadata], id: &str) -> usize {
    records
        .iter()
        .position(|record| record.id == id)
        .unwrap_or(usize::MAX)
}
