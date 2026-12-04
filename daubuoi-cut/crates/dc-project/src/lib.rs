//! **dc-project** — Project Engine: document model, định dạng `.dbcutwork`/`.dbcut`,
//! versioning + migration, autosave và crash recovery (`ENGINE_SPEC §1`).

pub mod document;
pub mod format;
pub mod migration;
pub mod persist;

pub use document::{
    PluginState, ProjectDocument, ProjectMetadata, ProjectSettings, ViewState, FORMAT_VERSION,
};
pub use format::{load_any, BundleManifest};
pub use migration::{MigrationRegistry, MigrationStep};
pub use persist::{recovery_check, AutosaveManager, RecoveryInfo};
