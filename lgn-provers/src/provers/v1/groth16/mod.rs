//! This module contains logic of generating the Groth16 proofs which could be verified on-chain.
use std::collections::HashMap;

use tracing::debug;
use tracing::info;

use crate::provers::LgnProver;

#[cfg(feature = "dummy-prover")]
mod dummy_prover;

#[cfg(not(feature = "dummy-prover"))]
mod euclid_prover;

#[cfg(not(feature = "dummy-prover"))]
mod task;

pub use groth16_framework::Curve;

/// Create the Groth16 prover over `curve`. The asset files (`circuit_file`, `r1cs_file`,
/// `pk_file`) must have been generated over the same curve (`gen-params --groth16-curve`).
#[allow(unused_variables)]
#[allow(clippy::too_many_arguments)]
pub async fn create_prover(
    url: &str,
    dir: &str,
    circuit_file: &str,
    checksums: &HashMap<String, blake3::Hash>,
    r1cs_file: &str,
    pk_file: &str,
    curve: Curve,
) -> anyhow::Result<impl LgnProver> {
    #[cfg(feature = "dummy-prover")]
    let prover = {
        info!("Creating Groth16DummyProver");
        dummy_prover::Groth16DummyProver
    };

    #[cfg(not(feature = "dummy-prover"))]
    let prover = {
        info!(curve = curve.name(), "Creating groth16 prover");
        euclid_prover::Groth16EuclidProver::init(
            url,
            dir,
            circuit_file,
            r1cs_file,
            pk_file,
            checksums,
            curve,
        )
        .await?
    };

    debug!("Groth16 prover created");
    Ok(prover)
}
