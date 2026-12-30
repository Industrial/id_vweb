//! id_vweb (binary `vweb`): web search and fetch for agents, over MCP or a shell.
//!
//! The source is Voltaic on id_effect:
//! - `src/cli.vlt`: the command line (pure).
//! - `src/search.vlt`, `src/extract.vlt`, `src/pdf.vlt`, `src/adapters.vlt`, `src/focus.vlt`,
//!   `src/redact.vlt`, `src/budget.vlt`,
//!   `src/cache.vlt`: the decisions (pure).
//! - `src/ports.vlt`: the capabilities: stdout, stderr, the exit status, stdin,
//!   HTTP, the cache directory, the clock.
//! - `src/tools.vlt`, `src/mcp.vlt`, `src/app.vlt`: the program over them,
//!   tested on the in-memory ones of `src/memory.vlt`.
//! - `src/live.vlt`: the real capabilities and the entry point.
//!
//! `build.rs` compiles them into `OUT_DIR`, and these `include!`s are the only Rust in the library.

// Lints on the shape of Voltaic's emitted Rust, not on decisions in the source.
#![allow(
    clippy::collapsible_if,
    clippy::collapsible_else_if,
    clippy::field_reassign_with_default,
    clippy::needless_borrow,
    clippy::needless_borrows_for_generic_args,
    clippy::needless_return,
    clippy::no_effect,
    clippy::question_mark,
    clippy::redundant_closure,
    clippy::redundant_pattern_matching,
    clippy::unused_unit,
    clippy::while_let_on_iterator,
    unused_parens
)]

macro_rules! voltaic {
    ($($name:ident),*) => {$(
        pub mod $name {
            include!(concat!(env!("OUT_DIR"), "/", stringify!($name), ".rs"));
        }
    )*};
}

voltaic!(
    cli, search, extract, pdf, adapters, focus, redact, budget, cache, ports, tools, mcp, app, live
);

#[cfg(test)]
pub mod memory {
    include!(concat!(env!("OUT_DIR"), "/memory.rs"));
}
