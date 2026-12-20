//! Núcleo do Pomar (sem interface). Usado pelo app desktop e testado contra casos de referência (`tests/referencia.json`).
pub mod casa;
pub mod clean;
pub mod dados;
pub mod dates;
pub mod model;
pub mod nba;
pub mod stats;
pub mod store;
pub mod treino;
pub use clean::clean;
pub use model::*;
