mod diff;

pub use diff::{
    compare, DiffGranularity, DiffRequest, DiffResult, DiffRow, DiffRowKind, MAX_DIFF_BYTES,
};
