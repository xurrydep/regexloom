pub mod diff;

#[allow(unused_imports)]
pub use diff::{
    compare, DiffGranularity, DiffRequest, DiffResult, DiffRow, DiffRowKind, MAX_DIFF_BYTES,
};
