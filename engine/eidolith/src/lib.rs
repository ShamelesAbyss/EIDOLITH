//! EIDOLITH Engine — From mathematics, worlds emerge.
#![forbid(unsafe_code)]

pub mod aegis;
pub mod cataclysm;
pub mod chunk;
pub mod frame;
pub mod genesis;
pub mod kinetic;
pub mod kinetic_bodies;
pub mod render_cache;
pub mod resonance;
pub mod resonance_acoustics;
pub mod runtime;
pub mod sentinel;
pub mod strata;
pub mod velocity;
/// Gameplay and VSPR persistence adapter for the original integration.
#[cfg(feature = "vesperwake-adapter")]
pub mod vesper_world;
pub mod visibility;
pub mod worldforge;
