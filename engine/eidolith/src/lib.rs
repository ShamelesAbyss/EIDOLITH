//! EIDOLITH Engine — From mathematics, worlds emerge.
#![forbid(unsafe_code)]

pub mod aegis;
pub mod agent_budget;
pub mod biosphere_v2;
pub mod boss_engine;
pub mod cataclysm;
pub mod chunk;
pub mod combat;
pub mod content_pack;
pub mod cortex;
pub mod ecosystem;
pub mod frame;
pub mod genesis;
pub mod hereditas;
pub mod hyperion;
pub mod infinitum_expedition;
pub mod kinetic;
pub mod kinetic_bodies;
pub mod kinetics_v2;
pub mod living_terrain;
pub mod lumen_atmosphere;
pub mod lumen_v2;
pub mod mnemosyne;
pub mod noosphere_checkpoint;
pub mod noosphere_learning;
pub mod noosphere_neural;
pub mod noosphere_telemetry;
pub mod parallel;
pub mod projectiles;
pub mod render_cache;
pub mod resonance;
pub mod resonance_acoustics;
pub mod runtime;
pub mod sentinel;
pub mod strata;
pub mod synapse;
pub mod velocity;
/// Gameplay and VSPR persistence adapter for the original integration.
#[cfg(feature = "vesperwake-adapter")]
pub mod vesper_world;
pub mod visibility;
pub mod worldforge;
