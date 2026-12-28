use lgn_messages::types::MessageEnvelope;
use lgn_messages::types::MessageReplyEnvelope;

pub mod v1;

/// Prover trait.
///
/// Implementors of this trait shall support some of the message types, for each
/// support message types it must generate a proof.
pub trait LgnProver {
    fn run(
        &self,
        envelope: MessageEnvelope,
    ) -> anyhow::Result<MessageReplyEnvelope>;
}

/// Given a serializable circuit input, write it to a temporary file and log the
/// file path.
#[cfg(not(feature = "dummy-prover"))]
pub(crate) fn write_to_tmp<S: serde::Serialize>(s: &S) -> anyhow::Result<()> {
    use std::io::Write;

    use anyhow::Context;
    use tracing::warn;

    let mut tmp = tempfile::Builder::new()
        .prefix("inputs")
        .suffix(".json")
        .tempfile()
        .context("failed to create a temporary file")?;
    tmp.write_all(
        serde_json::to_string_pretty(s)
            .context("failed to serialize PIs to JSON")?
            .as_bytes(),
    )
    .context("failed to write serialized PIs to temporary file")?;
    let (_, path) = tmp.keep()?;
    warn!("circuit inputs written to `{}`", path.display());

    Ok(())
}
