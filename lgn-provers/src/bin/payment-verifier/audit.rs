use std::collections::BTreeMap;
use std::fs::File;
use std::io::stdin;
use std::io::stdout;
use std::io::BufRead;
use std::io::Read;
use std::io::Write;
use std::path::Path;
use std::path::PathBuf;

use alloy::primitives::keccak256;
use anyhow::bail;
use anyhow::ensure;
use anyhow::Context;
use anyhow::Result;
use clap::Parser;
use lgn_messages::types::v1::preprocessing::db_keys;
use lgn_messages::types::v1::preprocessing::db_tasks::DatabaseType;
use lgn_messages::types::v1::preprocessing::db_tasks::DbBlockType;
use lgn_messages::types::v1::preprocessing::db_tasks::DbCellType;
use lgn_messages::types::v1::preprocessing::db_tasks::DbRowType;
use lgn_messages::types::v1::preprocessing::ext_keys;
use lgn_messages::types::v1::preprocessing::ext_tasks::ExtractionType;
use lgn_messages::types::v1::preprocessing::ext_tasks::FinalExtraction;
use lgn_messages::types::v1::preprocessing::ext_tasks::FinalExtractionType;
use lgn_messages::types::v1::preprocessing::ext_tasks::MptType;
use lgn_messages::types::v1::preprocessing::WorkerTaskType;
use lgn_messages::types::MessageEnvelope;
use lgn_messages::types::MessageReplyEnvelope;
use lgn_messages::types::ReplyType;
use lgn_messages::types::TaskType;
use lgn_provers::provers::v1::preprocessing::euclid_prover::PreprocessingEuclidProver;
use lgn_provers::provers::v1::query::MAX_NUM_COLUMNS;
use mp2_common::eth::node_type;
use mp2_common::eth::NodeType;
use mp2_v1::api::PublicParameters;
use serde::Deserialize;
use serde::Serialize;
use verifiable_db::payment::PaymentVerifier;

type Params = PublicParameters<MAX_NUM_COLUMNS>;

/// Verify retained indexing work offline for prover payments.
#[derive(Parser, Debug)]
enum Cli {
    /// Export the verifier bundle from reviewed preprocessing parameters.
    Export {
        /// Path to the release's preprocessing_params.bin.
        params: PathBuf,
        /// BLAKE3 hex digest of preprocessing_params.bin
        expected_blake3: String,
        /// Destination file. Must not already exist.
        new_bundle: PathBuf,
    },
    /// Read length-prefixed audit requests from stdin and write PAYMENT-V1 verdicts to stdout.
    Verify {
        /// Bundle created by payment-verifier export.
        bundle: PathBuf,
        /// BLAKE3 hex digest printed by the approved payment-verifier export run.
        expected_blake3: String,
        /// Preprocessing parameters used to replay indexing work.
        params: PathBuf,
    },
}

/// Verification data for one release, keyed by terminal circuit variant.
/// The digest binds replay to the preprocessing file used during export.
#[derive(Serialize, Deserialize)]
struct Bundle {
    version: String,
    params_hash: String,
    verifiers: BTreeMap<String, PaymentVerifier>,
}

// Select the terminal circuit from the original request, never the worker's key.
// Unsupported paths are held for payment review even if a worker can prove them.
fn variant(task: &WorkerTaskType) -> Result<&'static str> {
    fn branch(children: usize) -> Result<&'static str> {
        Ok(match children {
            1..=2 => "values.b2",
            3..=9 => "values.b9",
            10..=16 => "values.b16",
            _ => bail!("unsupported MPT branch"),
        })
    }

    Ok(match task {
        WorkerTaskType::Extraction(input) => {
            match input {
                ExtractionType::MptExtraction(value) => {
                    match &value.mpt_type {
                        MptType::VariableLeaf(_) => "values.leaf_single",
                        MptType::MappingLeaf(_) => "values.leaf_mapping",
                        MptType::VariableBranch(b) => {
                            ensure!(
                                matches!(node_type(&b.node)?, NodeType::Branch),
                                "unsupported variable node"
                            );
                            branch(b.children_proofs.len())?
                        },
                        MptType::MappingBranch(b) => {
                            match node_type(&b.node)? {
                                NodeType::Branch => branch(b.children_proofs.len())?,
                                NodeType::Extension if b.children_proofs.len() == 1 => {
                                    "values.extension"
                                },
                                _ => bail!("unsupported mapping node"),
                            }
                        },
                    }
                },
                // The current prover discards intermediate length proofs. Replaying it
                // cannot independently establish the last root for a longer path.
                ExtractionType::LengthExtraction(l) if l.nodes.len() == 1 => "length.leaf",
                ExtractionType::LengthExtraction(_) => bail!("length path requires review"),
                ExtractionType::ContractExtraction(c) => {
                    let (_, parents) = c.nodes.split_first().context("missing contract path")?;
                    for parent in parents {
                        ensure!(
                            matches!(node_type(parent)?, NodeType::Branch),
                            "unsupported contract node"
                        );
                    }
                    if parents.is_empty() {
                        "contract.leaf"
                    } else {
                        "contract.branch"
                    }
                },
                ExtractionType::BlockExtraction(_) => "block",
                ExtractionType::FinalExtraction(f) => {
                    match f.as_ref() {
                        FinalExtraction::Single(s) => {
                            match s.extraction_type {
                                FinalExtractionType::Simple => "final.simple",
                                FinalExtractionType::Lengthed => "final.lengthed",
                            }
                        },
                        FinalExtraction::Merge(_) => "final.merge",
                        FinalExtraction::Offchain(_) => "final.offchain",
                    }
                },
            }
        },
        WorkerTaskType::Database(input) => {
            match input {
                DatabaseType::Cell(DbCellType::Leaf(_)) => "cell.leaf",
                DatabaseType::Cell(DbCellType::Partial(_)) => "cell.partial",
                DatabaseType::Cell(DbCellType::Full(_)) => "cell.full",
                DatabaseType::Row(DbRowType::Leaf(_)) => "row.leaf",
                DatabaseType::Row(DbRowType::Partial(_)) => "row.partial",
                DatabaseType::Row(DbRowType::Full(_)) => "row.full",
                DatabaseType::Index(index) => {
                    match index.inputs.as_slice() {
                        [] => bail!("empty index batch"),
                        // Membership consumes the preceding proof during replay.
                        [DbBlockType::Membership(_), ..] => {
                            bail!("index membership requires a preceding proof")
                        },
                        [.., DbBlockType::Leaf(_)] => "index.leaf",
                        [.., DbBlockType::Parent(_)] => "index.parent",
                        [.., DbBlockType::Membership(_)] => "index.membership",
                    }
                },
                DatabaseType::IVC(_) => "ivc",
            }
        },
    })
}

fn export(
    path: &Path,
    expected_hash: &str,
    output: &Path,
) -> Result<()> {
    // Pin the reviewed artifact before deserializing it, including on first export.
    let params = load_params(path, expected_hash)?;
    let mut verifiers = BTreeMap::new();
    for verifier in params.payment_verifiers() {
        ensure!(
            verifiers
                .insert(verifier.variant.clone(), verifier)
                .is_none(),
            "duplicate variant"
        );
    }
    let bundle = Bundle {
        version: verifiable_db::version().to_owned(),
        params_hash: expected_hash.to_owned(),
        verifiers,
    };
    let bytes = bincode::serialize(&bundle)?;
    let _: Bundle = bincode::deserialize(&bytes)?;
    let mut file = File::create_new(output)?;
    file.write_all(&bytes)?;
    file.sync_all()?;
    println!("{}", blake3::hash(&bytes));
    Ok(())
}

fn load_params(
    path: &Path,
    expected_hash: &str,
) -> Result<Params> {
    let file = File::open(path)?;
    // SAFETY: The operator must keep the file immutable while it is mapped.
    let bytes = unsafe { memmap2::Mmap::map(&file)? };
    let hash = blake3::Hasher::new().update_rayon(&bytes).finalize();
    ensure!(
        hash.to_hex().as_str() == expected_hash,
        "wrong preprocessing parameters"
    );
    Ok(bincode::deserialize(&bytes)?)
}

/// A completed check can identify a bad proof. Only `Passed` qualifies for payment.
/// Errors that prevent a verdict are reported separately as `hold`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum AuditVerdict {
    /// The proof decoded in check mode without full verification.
    Checked,
    Malformed,
    Invalid,
    WrongStatement,
    Passed,
}

impl AuditVerdict {
    fn as_str(self) -> &'static str {
        match self {
            Self::Checked => "checked",
            Self::Malformed => "malformed",
            Self::Invalid => "invalid",
            Self::WrongStatement => "wrong-statement",
            Self::Passed => "passed",
        }
    }
}

/// Checks retained indexing proofs against the tasks originally assigned to workers.
/// Loads the prover on the first task that needs replay and reuses it for later jobs.
struct Auditor {
    bundle: Bundle,
    prover: Option<PreprocessingEuclidProver>,
}

impl Auditor {
    fn check(
        &mut self,
        request: &[u8],
        response: &[u8],
        sample: bool,
        params: &Path,
    ) -> Result<AuditVerdict> {
        let message: MessageEnvelope = serde_json::from_slice(request)?;
        let reply: MessageReplyEnvelope = serde_json::from_slice(response)?;
        ensure!(message.version == self.bundle.version, "version mismatch");
        ensure!(
            message.task_id == reply.task_id && message.query_id == reply.query_id,
            "wrong reply"
        );
        let TaskType::V1Preprocessing(task) = message.inner else {
            bail!("unsupported task")
        };
        let Ok(ReplyType::V1Preprocessing(worker)) = reply.inner() else {
            bail!("unsupported reply")
        };
        let (key, bytes) = worker.proof.as_ref().context("missing proof")?;
        let expected_key = match &task.task_type {
            WorkerTaskType::Extraction(_) => ext_keys::ProofKey::from(&task).to_string(),
            WorkerTaskType::Database(_) => db_keys::ProofKey::from(&task).to_string(),
        };
        ensure!(
            worker.chain_id == task.chain_id && expected_key == *key,
            "receipt mismatch"
        );
        let kind = variant(&task.task_type)?;
        let verifier = self
            .bundle
            .verifiers
            .get(kind)
            .context("missing verifier")?;
        ensure!(verifier.variant == kind, "inconsistent verifier bundle");
        let Ok(proof) = verifier.decode(bytes) else {
            return Ok(AuditVerdict::Malformed);
        };
        if !sample {
            return Ok(AuditVerdict::Checked);
        }
        // Verification consumes the proof. Keep its public inputs for the statement check.
        let inputs = proof.public_inputs.clone();
        if verifier.verify(proof).is_err() {
            return Ok(AuditVerdict::Invalid);
        }

        // Compare statements, since proving the same task can produce different bytes.
        if let WorkerTaskType::Extraction(ExtractionType::BlockExtraction(block)) = &task.task_type
        {
            return Ok(
                if mp2_v1::block_extraction::matches_header(
                    &block.rlp_header,
                    &inputs,
                    task.block_nr,
                )? {
                    AuditVerdict::Passed
                } else {
                    AuditVerdict::WrongStatement
                },
            );
        }
        if self.prover.is_none() {
            self.prover = Some(PreprocessingEuclidProver::for_payment_audit(load_params(
                params,
                &self.bundle.params_hash,
            )?));
        }
        let replay = self
            .prover
            .as_ref()
            .context("missing replay prover")?
            .run_inner(task)?;
        let expected = verifier.decode(&replay)?;
        ensure!(expected.public_inputs == inputs, "replay disagreement");
        verifier.verify(expected)?;
        Ok(AuditVerdict::Passed)
    }
}

// Bound each allocation for a task or reply on the local verifier pipe.
const MAX_PAYLOAD_BYTES: usize = 256 * 1024 * 1024;

fn payload_len(len: &str) -> Result<usize> {
    let len = len.parse::<usize>()?;
    ensure!((1..=MAX_PAYLOAD_BYTES).contains(&len), "invalid frame size");
    Ok(len)
}

fn read_payload(
    input: &mut impl Read,
    len: &str,
) -> Result<Vec<u8>> {
    let mut bytes = vec![0; payload_len(len)?];
    input.read_exact(&mut bytes)?;
    Ok(bytes)
}

/// The rewards process streams database evidence through one verifier so jobs
/// share the replay prover without temporary evidence files or database access.
/// Each line `<id> <check|sample> <task bytes> <reply bytes>` precedes the two
/// raw payloads. The PAYMENT-V1 response echoes the ID and both payload hashes.
fn serve(
    mut auditor: Auditor,
    params: &Path,
) -> Result<()> {
    let mut input = stdin().lock();
    loop {
        let mut line = String::new();
        if input.read_line(&mut line)? == 0 {
            return Ok(());
        }
        let fields = line.split_whitespace().collect::<Vec<_>>();
        let [id, mode, request, response] = fields.as_slice() else {
            bail!("invalid audit frame")
        };
        let id: i64 = id.parse()?;
        ensure!(matches!(*mode, "check" | "sample"), "invalid audit mode");
        let request = read_payload(&mut input, request)?;
        let response = read_payload(&mut input, response)?;
        let verdict = auditor
            .check(&request, &response, *mode == "sample", params)
            .map(AuditVerdict::as_str)
            .unwrap_or("hold");
        println!(
            "PAYMENT-V1 {id} {} {} {verdict}",
            keccak256(&request),
            keccak256(&response)
        );
        stdout().flush()?;
    }
}

pub fn run() -> Result<()> {
    match Cli::parse() {
        Cli::Export {
            params,
            expected_blake3,
            new_bundle,
        } => export(&params, &expected_blake3, &new_bundle),
        Cli::Verify {
            bundle,
            expected_blake3,
            params,
        } => {
            let bytes = std::fs::read(bundle)?;
            ensure!(
                blake3::hash(&bytes).to_hex().as_str() == expected_blake3,
                "untrusted bundle"
            );
            let bundle: Bundle = bincode::deserialize(&bytes)?;
            ensure!(
                bundle.version == verifiable_db::version(),
                "unsupported verifier release"
            );
            serve(
                Auditor {
                    bundle,
                    prover: None,
                },
                &params,
            )
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn payload_lengths_are_bounded_before_allocation() -> Result<()> {
        assert_eq!(payload_len("1")?, 1);
        assert_eq!(
            payload_len(&MAX_PAYLOAD_BYTES.to_string())?,
            MAX_PAYLOAD_BYTES
        );
        assert!(payload_len("0").is_err());
        assert!(payload_len(&(MAX_PAYLOAD_BYTES + 1).to_string()).is_err());
        assert!(payload_len("invalid").is_err());
        assert!(read_payload(&mut &b"x"[..], "2").is_err());
        Ok(())
    }

    #[test]
    fn payment_v1_verdicts() {
        assert_eq!(AuditVerdict::Checked.as_str(), "checked");
        assert_eq!(AuditVerdict::Malformed.as_str(), "malformed");
        assert_eq!(AuditVerdict::Invalid.as_str(), "invalid");
        assert_eq!(AuditVerdict::WrongStatement.as_str(), "wrong-statement");
        assert_eq!(AuditVerdict::Passed.as_str(), "passed");
    }

    #[test]
    fn index_membership_requires_a_preceding_proof() -> Result<()> {
        use alloy::primitives::U256;
        use lgn_messages::types::v1::preprocessing::db_tasks::BlockLeafInput;
        use lgn_messages::types::v1::preprocessing::db_tasks::BlockMembershipInput;
        use lgn_messages::types::v1::preprocessing::db_tasks::IndexInputs;
        use mp2_common::types::HashOutput;

        let index =
            |inputs| WorkerTaskType::Database(DatabaseType::Index(IndexInputs::new(1, 2, inputs)));
        let leaf = DbBlockType::Leaf(BlockLeafInput::new(
            1,
            2,
            ext_keys::ProofKey::FinalExtraction {
                table_id: 1,
                block_nr: 2,
            },
            db_keys::ProofKey::Row(1, 2, "row".into()),
        ));
        let membership = DbBlockType::Membership(BlockMembershipInput::new(
            1,
            2,
            U256::ZERO,
            U256::ZERO,
            U256::ZERO,
            HashOutput::default(),
            HashOutput::default(),
            db_keys::ProofKey::Block(1, 2),
        ));
        assert!(variant(&index(vec![])).is_err());
        assert!(variant(&index(vec![membership.clone()])).is_err());
        assert!(variant(&index(vec![membership.clone(), leaf.clone()])).is_err());
        assert_eq!(variant(&index(vec![leaf.clone()]))?, "index.leaf");
        assert_eq!(variant(&index(vec![leaf, membership]))?, "index.membership");
        Ok(())
    }

    #[test]
    #[ignore = "builds the real block extraction circuit"]
    fn verified_block_must_match_the_submitted_header() -> Result<()> {
        use alloy::consensus::Header;
        use alloy::rlp::Encodable;
        use lgn_messages::routing::RoutingKey;
        use lgn_messages::types::v1::preprocessing::WorkerTask;
        use lgn_messages::types::ProofCategory;
        use lgn_messages::types::WorkerReply;
        use mp2_v1::block_extraction::CircuitInput;
        use mp2_v1::block_extraction::PublicParameters;

        let params = PublicParameters::build();
        let verifier = PaymentVerifier::plain("block", params.circuit_data());
        let bytes = bincode::serialize(&verifier)?;
        let mut auditor = Auditor {
            bundle: Bundle {
                version: verifiable_db::version().into(),
                params_hash: String::new(),
                verifiers: BTreeMap::from([("block".into(), bincode::deserialize(&bytes)?)]),
            },
            prover: None,
        };
        let mut header = Header {
            number: 20_000_000,
            ..Default::default()
        };
        let mut rlp = Vec::new();
        header.encode(&mut rlp);
        let proof = params.generate_proof(CircuitInput::from_block_header(rlp.clone()))?;
        let task = WorkerTask::new(1, header.number, WorkerTaskType::ext_block(rlp));
        let key = ext_keys::ProofKey::from(&task).to_string();
        let mut input = MessageEnvelope::new(
            String::new(),
            "block_1_20000000_1".into(),
            TaskType::V1Preprocessing(task),
            RoutingKey::combined("audit".into(), 0),
            verifiable_db::version().into(),
        );
        let response = |payload| {
            serde_json::to_vec(&MessageReplyEnvelope::new(
                String::new(),
                "block_1_20000000_1".into(),
                ReplyType::V1Preprocessing(WorkerReply::new(
                    1,
                    Some((key.clone(), payload)),
                    ProofCategory::Querying,
                )),
            ))
        };
        let mut corrupted = proof.clone();
        // Change one public input without changing any lengths or the key.
        let last_limb = corrupted.len() - 8;
        corrupted[last_limb] ^= 1;
        let reply = response(proof)?;
        let request = serde_json::to_vec(&input)?;
        let no_params = Path::new("");
        let dummy = bincode::serialize(&vec![0x55u8; 120])?;
        assert_eq!(
            auditor.check(&request, &response(dummy)?, true, no_params)?,
            AuditVerdict::Malformed
        );
        assert_eq!(
            auditor.check(&request, &response(corrupted)?, true, no_params)?,
            AuditVerdict::Invalid
        );
        assert_eq!(
            auditor.check(&request, &reply, false, no_params)?,
            AuditVerdict::Checked
        );
        assert_eq!(
            auditor.check(&request, &reply, true, no_params)?,
            AuditVerdict::Passed
        );
        header.timestamp += 1;
        let mut other = Vec::new();
        header.encode(&mut other);
        input.inner = TaskType::V1Preprocessing(WorkerTask::new(
            1,
            header.number,
            WorkerTaskType::ext_block(other),
        ));
        assert_eq!(
            auditor.check(&serde_json::to_vec(&input)?, &reply, true, no_params)?,
            AuditVerdict::WrongStatement
        );
        Ok(())
    }

    #[test]
    #[ignore = "builds real recursive cell circuits"]
    fn recursive_cell_proof_requires_its_terminal_key() -> Result<()> {
        use verifiable_db::cells_tree::build_circuits_params;
        use verifiable_db::cells_tree::CircuitInput;

        let params = build_circuits_params();
        let proof = params.generate_proof(CircuitInput::leaf(
            42,
            alloy::primitives::U256::from(7),
            false,
        ))?;
        let verifiers = params.payment_verifiers();
        assert_eq!(verifiers.len(), 3);
        for verifier in verifiers {
            let restored: PaymentVerifier = bincode::deserialize(&bincode::serialize(&verifier)?)?;
            if restored.variant == "cell.leaf" {
                restored.verify(restored.decode(&proof)?)?;
            } else {
                assert!(restored.decode(&proof).is_err());
            }
        }
        Ok(())
    }

    #[test]
    fn export_requires_a_pinned_parameter_file() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let file = dir.path().join("params");
        let output = dir.path().join("bundle");
        std::fs::write(&file, b"untrusted")?;
        let error = export(&file, &"0".repeat(64), &output).unwrap_err();
        assert!(error.to_string().contains("wrong preprocessing parameters"));
        assert!(!output.exists());
        Ok(())
    }

    #[test]
    fn terminal_variant_and_padding() -> Result<()> {
        use lgn_messages::types::v1::preprocessing::ext_tasks::Mpt;
        use lgn_messages::types::v1::preprocessing::ext_tasks::VariableBranchInput;

        let branch = |n| {
            // An RLP branch has 16 child slots and one value slot.
            let mut node = Vec::new();
            alloy::rlp::encode_list::<u8, u8>(&[0; 17], &mut node);
            let mut input = VariableBranchInput::new(1, node, vec![]);
            input.children_proofs = vec![vec![]; n];
            WorkerTaskType::Extraction(ExtractionType::MptExtraction(Mpt::new(
                1,
                2,
                Default::default(),
                MptType::VariableBranch(input),
            )))
        };
        for (n, expected) in [
            (1, "values.b2"),
            (2, "values.b2"),
            (3, "values.b9"),
            (9, "values.b9"),
            (10, "values.b16"),
            (16, "values.b16"),
        ] {
            assert_eq!(variant(&branch(n))?, expected);
        }
        assert!(variant(&branch(0)).is_err() && variant(&branch(17)).is_err());
        assert_eq!(variant(&WorkerTaskType::ext_block(vec![]))?, "block");
        let length = |n| WorkerTaskType::ext_length(1, 2, vec![vec![0]; n], 3, 4);
        assert_eq!(variant(&length(1))?, "length.leaf");
        assert!(variant(&length(2)).is_err());
        assert!(variant(&length(0)).is_err());
        Ok(())
    }
}
