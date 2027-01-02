//! Security-critical kernels with machine-checked proofs.
//!
//! Code here is written in the subset of Rust that Aeneas translates to Lean: byte slices,
//! `Vec`, `while` loops without early returns, and no closures, iterators or trait generics.
//! `proofs/` holds the translation and the hand-written Lean proofs; production code calls
//! these functions directly, so the proven code is the code that runs. Change a kernel only
//! together with its extraction and proofs (`proofs/README.md`).

// Range `contains` goes through `RangeInclusive`, which Aeneas does not model.
#[allow(clippy::manual_range_contains)]
#[expect(
    clippy::indexing_slicing,
    reason = "Aeneas has no checked indexing; the Lean specs in proofs/Mdrs prove every index is in bounds"
)]
pub(crate) mod slug;
#[allow(clippy::manual_range_contains)]
#[expect(
    clippy::indexing_slicing,
    reason = "Aeneas has no checked indexing; the Lean specs in proofs/Mdrs prove every index is in bounds"
)]
pub(crate) mod url;
