//! The integration suites, Voltaic like the rest: `tests/vlt/*.vlt`, compiled by `build.rs`.

// Lints on the shape of Voltaic's emitted Rust, as in src/lib.rs.
#![allow(
    clippy::needless_borrow,
    clippy::needless_borrows_for_generic_args,
    clippy::redundant_pattern_matching,
    clippy::while_let_on_iterator
)]

macro_rules! voltaic {
    ($($name:ident),*) => {$(
        mod $name {
            include!(concat!(env!("OUT_DIR"), "/tests/", stringify!($name), ".rs"));
        }
    )*};
}

voltaic!(cli, golden);
