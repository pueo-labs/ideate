#![forbid(unsafe_code)]
//! One offline generator for every interface.
pub mod agent;
pub mod audit;
mod batch;
pub use batch::{batch, batch_card, finalists};
mod cli;
mod engine;
pub mod fidelity;
pub mod handoff;
mod hunt;
pub mod later;
pub mod pantry;
pub mod pitch;
pub mod projects;
pub mod puppet;
mod session;
pub mod team;
#[cfg(feature = "tui")]
pub mod tui;
pub use cli::{ascii_json, dispatch};
pub use engine::*;
pub use session::{Session, home, relation};

#[cfg(feature = "local-ai")]
pub mod connect;
#[cfg(feature = "local-ai")]
pub mod local;
#[cfg(feature = "local-ai")]
pub mod studio;
#[cfg(feature = "local-ai")]
pub mod weights;
