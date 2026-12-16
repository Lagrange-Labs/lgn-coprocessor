use std::collections::HashMap;
use std::path::Path;

use anyhow::Context;
use anyhow::Result;
use groth16_framework::Bls12381;
use groth16_framework::Bn254;
use groth16_framework::Curve;
use groth16_framework::Groth16Curve;
use groth16_framework::Groth16Prover;
use tracing::debug;
use tracing::info;

use crate::params;

/// The Groth16 prover of one curve. A worker proves over a single curve: the Go prover keeps
/// its keys in process-wide globals, so one process cannot hold the keys of both curves.
#[derive(Debug)]
enum Inner {
    Bn254(Groth16Prover<Bn254>),
    Bls12381(Groth16Prover<Bls12381>),
}

#[derive(Debug)]
pub struct Groth16EuclidProver {
    inner: Inner,
}

impl Groth16EuclidProver {
    /// Download (if needed) and checksum the Groth16 assets generated over `curve`, then load
    /// the prover from them.
    #[allow(clippy::too_many_arguments)]
    pub(crate) async fn init(
        url: &str,
        dir: &str,
        circuit_file: &str,
        r1cs_file: &str,
        pk_file: &str,
        checksums: &HashMap<String, blake3::Hash>,
        curve: Curve,
    ) -> Result<Self> {
        let circuit_bytes_path =
            params::download_and_checksum(url, dir, circuit_file, checksums).await?;
        let r1cs_bytes_path = params::download_and_checksum(url, dir, r1cs_file, checksums).await?;
        let pk_bytes_path = params::download_and_checksum(url, dir, pk_file, checksums).await?;

        // Load the prover straight from the downloaded files: the Go prover streams the
        // R1CS and proving key from disk, so they are held in memory only once, parsed.
        // (`from_bytes` would also hold the raw bytes and their Base64 copies.)
        info!(curve = curve.name(), "Creating Groth16 prover");
        let inner = match curve {
            Curve::Bn254 => {
                Inner::Bn254(load(&r1cs_bytes_path, &pk_bytes_path, &circuit_bytes_path)?)
            },
            Curve::Bls12_381 => {
                Inner::Bls12381(load(&r1cs_bytes_path, &pk_bytes_path, &circuit_bytes_path)?)
            },
        };

        debug!("Groth16 prover created");
        Ok(Self { inner })
    }

    pub(super) fn prove(
        &self,
        revelation: &[u8],
    ) -> Result<Vec<u8>> {
        match &self.inner {
            Inner::Bn254(prover) => prover.prove(revelation),
            Inner::Bls12381(prover) => prover.prove(revelation),
        }
    }
}

fn load<G: Groth16Curve>(
    r1cs: &Path,
    pk: &Path,
    circuit: &Path,
) -> Result<Groth16Prover<G>> {
    Groth16Prover::<G>::from_files(r1cs, pk, circuit).with_context(|| {
        format!(
            "while loading the {} Groth16 prover from {}, {} and {}",
            G::CURVE.name(),
            r1cs.display(),
            pk.display(),
            circuit.display()
        )
    })
}
