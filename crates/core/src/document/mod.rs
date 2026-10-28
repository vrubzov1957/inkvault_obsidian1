pub mod coordinates;
pub mod editor_adapter;
pub mod encoding;
pub mod file_io;
pub mod model;
pub mod snapshot;
pub mod transform;

pub use coordinates::CoordinateMapper;
pub use editor_adapter::{EditOutcome, EditorAdapter, GuardedEdit, RangedEditError};
pub use encoding::{DecodedText, LineEnding, decode_utf8, encode_utf8};
pub use file_io::{LoadedTextFile, load_note_file, load_note_from_storage};
pub use model::{DiskState, Document, DocumentBacking};
pub use snapshot::DocumentSnapshot;
pub use transform::{BatchEditError, SourceTextEdit};
