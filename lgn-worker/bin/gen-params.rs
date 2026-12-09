#![feature(generic_const_exprs)]
#![allow(incomplete_features)]

use std::fs::File;
use std::io::Read;
use std::io::Write;
use std::path::Path;
use std::path::PathBuf;
use std::time::Instant;

use clap::Parser;
use groth16_framework::compile_and_generate_assets_for;
use groth16_framework::utils::clone_circuit_data;
use groth16_framework::Bls12381;
use groth16_framework::Bn254;
use lgn_messages::types::v1::query::NUM_CHUNKS;
use lgn_messages::types::v1::query::NUM_ROWS;
use lgn_provers::params::PARAMS_CHECKSUM_FILENAME;
use lgn_provers::provers::v1::query::INDEX_TREE_MAX_DEPTH;
use lgn_provers::provers::v1::query::MAX_NUM_COLUMNS;
use lgn_provers::provers::v1::query::MAX_NUM_ITEMS_PER_OUTPUT;
use lgn_provers::provers::v1::query::MAX_NUM_OUTPUTS;
use lgn_provers::provers::v1::query::MAX_NUM_PLACEHOLDERS;
use lgn_provers::provers::v1::query::MAX_NUM_PREDICATE_OPS;
use lgn_provers::provers::v1::query::MAX_NUM_RESULT_OPS;
use lgn_provers::provers::v1::query::ROW_TREE_MAX_DEPTH;
use mp2_v1::api::build_circuits_params;
use mp2_v1::api::PublicParameters;
use verifiable_db::api::QueryParameters;

const GROTH16_ASSETS_PREFIX: &str = "groth16_assets";
/// Where BLS12-381 Groth16 assets are stored, next to the BN254 ones.
const GROTH16_BLS12_381_ASSETS_PREFIX: &str = "groth16_assets_bls12_381";
const PP_BIN_KEY: &str = "preprocessing_params.bin";
const QP_BIN_KEY: &str = "query_params.bin";

type QueryParams = QueryParameters<
    NUM_CHUNKS,
    NUM_ROWS,
    ROW_TREE_MAX_DEPTH,
    INDEX_TREE_MAX_DEPTH,
    MAX_NUM_COLUMNS,
    MAX_NUM_PREDICATE_OPS,
    MAX_NUM_RESULT_OPS,
    MAX_NUM_OUTPUTS,
    MAX_NUM_ITEMS_PER_OUTPUT,
    MAX_NUM_PLACEHOLDERS,
>;

/// The settings required to determine the location of the PP files on disk.
struct ParamGenerationSettings {
    /// Under which directory the PPs shall be saved
    root_dir: String,
    /// Whether PPs should be addressed by MP2 major version or git hash.
    mode: String,
}
impl ParamGenerationSettings {
    /// Build the params directory as a sub-path of mp2 major version or hash.
    fn params_dir(&self) -> String {
        let path = Path::new(&self.root_dir);
        let root = match self.mode.as_str() {
            "major" => {
                let mp2_version_str = verifiable_db::version();
                semver::Version::parse(mp2_version_str)
                    .unwrap()
                    .major
                    .to_string()
            },
            "hash" => verifiable_db::short_git_version(),
            _ => unreachable!("ensured by clap"),
        };

        path.join(root).to_string_lossy().to_string()
    }
}

/// Generate the public parameters for the current version of MR2.
#[derive(Debug, Parser)]
struct Args {
    /// Where to serialize the public parameters.
    #[arg(short, long, default_value = "./zkmr_params")]
    params_root_dir: String,

    /// Generate Groth16 parameters from existing query parameters
    #[arg(long)]
    only_groth16: bool,

    #[arg(short, long, value_parser = ["major", "hash"])]
    mode: String,

    /// Curve of the Groth16 assets: `bn254` (stored in groth16_assets/) or `bls12_381`
    /// (stored in groth16_assets_bls12_381/). Workers select it with
    /// `public_params.groth16_assets.curve`.
    #[arg(long, value_parser = ["bn254", "bls12_381"], default_value = "bn254")]
    groth16_curve: String,
}

/// Given a config, walk its PPs direct and write the list of the relative path
/// of the contained files and their B3 hash to the target hash file.
fn write_hashes(param_settings: &ParamGenerationSettings) {
    let hash_file_path =
        Path::new(param_settings.params_dir().as_str()).join(PARAMS_CHECKSUM_FILENAME);
    let mut out_file = File::create(hash_file_path).expect("failed to create hash file");

    for entry in walkdir::WalkDir::new(param_settings.params_dir())
        .into_iter()
        .filter_map(|e| e.ok())
        .map(|e| e.path().to_path_buf())
        .filter(|p| p.is_file())
    {
        let mut hasher = blake3::Hasher::new();
        hasher
            .update_mmap_rayon(entry.as_path())
            .expect("hashing failed");
        let hash_str = hasher.finalize().to_hex();
        println!(
            "{:50} {}",
            entry
                .strip_prefix(param_settings.params_dir())
                .unwrap()
                .display(),
            hash_str
        );
        out_file
            .write_all(
                format!(
                    "{} {}\n",
                    entry
                        .strip_prefix(param_settings.params_dir())
                        .unwrap()
                        .display(),
                    hash_str
                )
                .as_bytes(),
            )
            .expect("failed to write to hash file");
    }
}

/// Main entry point for the parameter generation tool
#[tokio::main]
async fn main() {
    // Parse the CLI arguments.
    let args = Args::parse();
    let param_storage_settings = ParamGenerationSettings {
        root_dir: args.params_root_dir.clone(),
        mode: args.mode.clone(),
    };

    println!("serializing parameters to `{}`", args.params_root_dir);

    let query_params = if args.only_groth16 {
        let query_params = load_query_params_from_disk(&param_storage_settings);
        report_peak_memory("load query params");
        query_params
    } else {
        // TRICKY: The parameters have large size, we suppose to generate and drop it in a local
        // scope to avoid stack overflow, and also need to avoid passing into an async function.
        let preprocessing_params = build_preprocessing_params();
        report_peak_memory("build preprocessing params");
        let query_params = build_query_parameters(&preprocessing_params);
        report_peak_memory("build query params");

        let _ = store_preprocessing_params(&param_storage_settings, &preprocessing_params);
        report_peak_memory("store preprocessing params");
        let _ = store_query_params(&param_storage_settings, &query_params);
        report_peak_memory("store query params");

        query_params
    };
    // Generated once for both modes, after the preprocessing parameters are dropped.
    generate_groth16_assets(&param_storage_settings, &query_params, &args.groth16_curve);
    report_peak_memory("groth16 assets");

    write_hashes(&param_storage_settings);
    report_peak_memory("write hashes");
}

/// Print the process' peak resident memory since the previous call (Linux `VmHWM`, which
/// includes the Go heap of the Groth16 step), then reset the peak so that each phase is
/// measured separately. Best effort: does nothing where `/proc` is unavailable.
fn report_peak_memory(phase: &str) {
    let Ok(status) = std::fs::read_to_string("/proc/self/status") else {
        return;
    };
    let kib = |name: &str| {
        status
            .lines()
            .find(|line| line.starts_with(name))
            .and_then(|line| line.split_whitespace().nth(1))
            .and_then(|value| value.parse::<u64>().ok())
    };
    if let (Some(peak), Some(current)) = (kib("VmHWM:"), kib("VmRSS:")) {
        let gib = |kib: u64| kib as f64 / (1024.0 * 1024.0);
        println!(
            "[memory] {phase}: peak {:.1} GiB, current {:.1} GiB",
            gib(peak),
            gib(current)
        );
    }
    // Writing 5 to clear_refs resets VmHWM to the current RSS.
    let _ = std::fs::write("/proc/self/clear_refs", "5");
}

/// Build preprocessing parameters
fn build_preprocessing_params() -> PublicParameters<MAX_NUM_COLUMNS> {
    let now = Instant::now();

    print!("Generating the preprocessing parameters...");
    let params = build_circuits_params();
    println!("done in {:?}s", now.elapsed().as_secs());

    params
}

/// Store preprocessing parameters on disk and return the saved file path
fn store_preprocessing_params<const MAX_NUM_COLUMNS: usize>(
    param_settings: &ParamGenerationSettings,
    preprocessing_params: &PublicParameters<MAX_NUM_COLUMNS>,
) -> PathBuf {
    let _now = Instant::now();

    // Serialize the preprocessing parameters.
    let data = bincode::serialize(&preprocessing_params).unwrap();

    // Store on disk
    let file_path = Path::new(param_settings.params_dir().as_str()).join(PP_BIN_KEY);

    // Try to create the parent dir if not exists.
    if let Some(parent_dir) = file_path.parent() {
        std::fs::create_dir_all(parent_dir).expect("Parent dirs should be created");
    }

    let mut buffer = File::create(file_path.clone()).unwrap();
    buffer.write_all(&data).unwrap();

    file_path
}

/// Build query parameters from preprocessing parameters
fn build_query_parameters<const MAX_NUM_COLUMNS: usize>(
    indexing_params: &PublicParameters<MAX_NUM_COLUMNS>
) -> QueryParams {
    let now = Instant::now();
    print!("Generating the querying  parameters...");
    let params =
        QueryParameters::build_params(&indexing_params.get_params_info().unwrap()).unwrap();
    println!("done in {:?}s", now.elapsed().as_secs());
    params
}

/// Store query parameters on disk and return the saved file path
fn store_query_params(
    param_settings: &ParamGenerationSettings,
    query_params: &QueryParams,
) -> PathBuf {
    let _now = Instant::now();

    // Serialize the preprocessing parameters.
    let data = bincode::serialize(query_params).unwrap();

    // Store on disk
    let file_path = Path::new(param_settings.params_dir().as_str()).join(QP_BIN_KEY);

    // Try to create the parent dir if not exists.
    if let Some(parent_dir) = file_path.parent() {
        std::fs::create_dir_all(parent_dir).expect("Parent dirs should be created");
    }

    let mut buffer = File::create(file_path.clone()).unwrap();
    buffer.write_all(&data).unwrap();

    file_path
}

/// Load query parameters from disk
fn load_query_params_from_disk(param_settings: &ParamGenerationSettings) -> QueryParams {
    let now = Instant::now();
    print!("Loading querying parameters from disk...");

    let file_path = Path::new(param_settings.params_dir().as_str()).join(QP_BIN_KEY);
    let mut file = File::open(file_path).unwrap_or_else(|_| panic!("Failed to open {QP_BIN_KEY}"));
    let mut buffer = Vec::new();
    file.read_to_end(&mut buffer).expect("Failed to read file");

    let query_params: QueryParams =
        bincode::deserialize(&buffer).expect("Failed to deserialize query parameters");

    println!("done in {:?}s", now.elapsed().as_secs());

    query_params
}

/// Generate Groth16 asset files and save to disk
fn generate_groth16_assets(
    param_settings: &ParamGenerationSettings,
    query_params: &QueryParams,
    curve: &str,
) {
    let now = Instant::now();

    print!("Generating {curve} Groth16 assets...");

    // Get the final circuit data of the query parameters.
    let circuit_data = query_params.final_proof_circuit_data();
    let circuit_data = clone_circuit_data(circuit_data)
        .unwrap_or_else(|err| panic!("Failed to clone the circuit data: {err}"));

    // Compile and generate the Groth16 asset files.
    let params_dir = param_settings.params_dir();
    match curve {
        "bn254" => {
            let assets_dir = format!("{params_dir}/{GROTH16_ASSETS_PREFIX}");
            compile_and_generate_assets_for::<Bn254>(circuit_data, &assets_dir)
        },
        "bls12_381" => {
            let assets_dir = format!("{params_dir}/{GROTH16_BLS12_381_ASSETS_PREFIX}");
            compile_and_generate_assets_for::<Bls12381>(circuit_data, &assets_dir)
        },
        _ => unreachable!("ensured by clap"),
    }
    .unwrap();

    print!("done in {:?}s", now.elapsed().as_secs());
}
