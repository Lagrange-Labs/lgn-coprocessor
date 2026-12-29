#![feature(generic_const_exprs)]
#![allow(incomplete_features)]

//! Offline verifier for indexing incentives. Never connects to the gateway.
#[cfg(not(feature = "dummy-prover"))]
mod audit;

#[cfg(feature = "dummy-prover")]
fn main() -> anyhow::Result<()> {
    anyhow::bail!("payment verification requires a real prover build")
}

#[cfg(not(feature = "dummy-prover"))]
fn main() -> anyhow::Result<()> {
    audit::run()
}
