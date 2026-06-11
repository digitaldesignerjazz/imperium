//! # Imperium
//!
//! Sovereign Decentralized Digital Empire Platform
//!
//! Core library for building resilient mesh networks, blockchain economies,
//! AI agent swarms, and hardware-secured digital sovereignty.
//!
//! This crate provides the foundational primitives and will evolve into a
//! Cargo workspace with dedicated crates for mesh, chain, agents, and governance.

pub mod prelude {
    //! Common imports and re-exports for convenient use across the platform.
    pub use anyhow::Result as ImperiumResult;
}

/// Current version of the Imperium platform.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Initialize core logging and tracing for an Imperium node or agent.
/// 
/// This sets up a subscriber suitable for both CLI and daemonized operation.
pub fn init_tracing(verbose: bool) {
    use tracing_subscriber::EnvFilter;
    let filter = if verbose {
        EnvFilter::new("debug")
    } else {
        EnvFilter::new("info")
    };
    tracing_subscriber::fmt()
        .with_env_filter(filter)
        .init();
}

// TODO: Re-export key modules as they are implemented
// pub mod mesh;
// pub mod chain;
// pub mod agents;
// pub mod gov;
// pub mod hw;

#[cfg(test)]
mod tests {
    #[test]
    fn it_works() {
        assert_eq!(2 + 2, 4);
    }
}
