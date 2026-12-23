#![feature(generic_const_exprs)]
#![allow(incomplete_features)]

use std::fs::File;
use std::io::BufReader;
use std::io::BufWriter;
use std::io::Write;
use std::path::Path;
use std::path::PathBuf;
use std::time::Instant;

use clap::Parser;
use groth16_framework::compile_and_generate_assets_for;
use groth16_framework::utils::clone_circuit_data;
use groth16_framework::Bls12381;
use groth16_framework::Bn254;
use groth16_framework::Curve;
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

/// Where the Groth16 assets are stored in a curve's PPs directory.
const GROTH16_ASSETS_PREFIX: &str = "groth16_assets";
/// Every curve `--groth16-curve` accepts.
const CURVES: [Curve; 2] = [Curve::Bn254, Curve::Bls12_381];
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
    /// Build the PPs directory of `curve`: `<root>/<version>/<curve>`, the layout workers
    /// download from (`params_base_url`).
    fn params_dir(
        &self,
        curve: Curve,
    ) -> String {
        Path::new(&self.version_dir())
            .join(curve.name())
            .to_string_lossy()
            .to_string()
    }

    /// Build the directory of this PPs version, a sub-path of mp2 major version or hash.
    fn version_dir(&self) -> String {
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

    /// Generate Groth16 parameters from existing query parameters: those of the first requested
    /// curve that has them, else of any other curve of the same version (they are
    /// curve-independent). They are then linked into the curves that lack them.
    #[arg(long)]
    only_groth16: bool,

    #[arg(short, long, value_parser = ["major", "hash"])]
    mode: String,

    /// Curves of the Groth16 assets, comma-separated: `bn254`, `bls12_381` or both. Each curve
    /// gets a complete set of PPs in `<version>/<curve>/` (the preprocessing and query
    /// parameters, shared by all the curves of a run, its Groth16 assets and its checksum file).
    /// Workers select the curve with `public_params.groth16_assets.curve`.
    #[arg(long, value_delimiter = ',', value_parser = parse_curve, default_value = "bn254")]
    groth16_curve: Vec<Curve>,
}

fn parse_curve(name: &str) -> Result<Curve, String> {
    CURVES
        .into_iter()
        .find(|curve| curve.name() == name)
        .ok_or_else(|| {
            let names: Vec<_> = CURVES.iter().map(|curve| curve.name()).collect();
            format!(
                "unknown curve `{name}`, expected one of {}",
                names.join(", ")
            )
        })
}

/// Walk the PPs directory `params_dir` and write the list of the relative path of the
/// contained files and their B3 hash to its hash file.
fn write_hashes(params_dir: &str) {
    let hash_file_path = Path::new(params_dir).join(PARAMS_CHECKSUM_FILENAME);
    let mut out_file = File::create(&hash_file_path).expect("failed to create hash file");

    for entry in walkdir::WalkDir::new(params_dir)
        .sort_by_file_name()
        .into_iter()
        .filter_map(|e| e.ok())
        .map(|e| e.path().to_path_buf())
        .filter(|p| p.is_file() && *p != hash_file_path)
    {
        let mut hasher = blake3::Hasher::new();
        hasher
            .update_mmap_rayon(entry.as_path())
            .expect("hashing failed");
        let hash_str = hasher.finalize().to_hex();
        println!(
            "{:50} {}",
            entry.strip_prefix(params_dir).unwrap().display(),
            hash_str
        );
        out_file
            .write_all(
                format!(
                    "{} {}\n",
                    entry.strip_prefix(params_dir).unwrap().display(),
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

    // The requested curves, in order, without duplicates.
    let mut curves: Vec<Curve> = Vec::new();
    for curve in &args.groth16_curve {
        if !curves.contains(curve) {
            curves.push(*curve);
        }
    }
    let curve_dirs: Vec<String> = curves
        .iter()
        .map(|curve| param_storage_settings.params_dir(*curve))
        .collect();

    println!(
        "serializing parameters to `{}`",
        param_storage_settings.version_dir()
    );

    // Each set of parameters is dropped as soon as what comes next no longer needs it, so the
    // peak memory is that of the largest step rather than the sum of the steps.
    let (query_params, source_dir) = if args.only_groth16 {
        let source_dir = find_query_params_dir(&param_storage_settings, &curves);
        let query_params = load_query_params_from_disk(&source_dir);
        report_peak_memory("load query params");
        (query_params, source_dir)
    } else {
        let source_dir = curve_dirs[0].clone();
        // TRICKY: The parameters have large size, we suppose to generate and drop it in a local
        // scope to avoid stack overflow, and also need to avoid passing into an async function.
        let preprocessing_params_info = {
            let preprocessing_params = build_preprocessing_params();
            report_peak_memory("build preprocessing params");
            let _ = store_preprocessing_params(&source_dir, &preprocessing_params);
            report_peak_memory("store preprocessing params");
            // The query parameters only need this summary of the preprocessing parameters.
            preprocessing_params.get_params_info().unwrap()
        };
        let query_params = build_query_parameters(&preprocessing_params_info);
        report_peak_memory("build query params");
        let _ = store_query_params(&source_dir, &query_params);
        report_peak_memory("store query params");

        (query_params, source_dir)
    };
    // Every curve's PPs directory gets the same preprocessing and query parameters.
    for dir in &curve_dirs {
        share_params(&source_dir, dir);
    }

    // Takes ownership of the query parameters, to drop them once their final circuit is copied.
    generate_groth16_assets(&param_storage_settings, query_params, &curves);
    report_peak_memory("groth16 assets");

    for dir in &curve_dirs {
        write_hashes(dir);
    }
    report_peak_memory("write hashes");
}

/// With `--only-groth16`: the PPs directory holding the query parameters to start from, the
/// first of the requested `curves` that has them, else any other curve of the same version.
fn find_query_params_dir(
    param_settings: &ParamGenerationSettings,
    curves: &[Curve],
) -> String {
    curves
        .iter()
        .chain(CURVES.iter())
        .map(|curve| param_settings.params_dir(*curve))
        .find(|dir| Path::new(dir).join(QP_BIN_KEY).is_file())
        .unwrap_or_else(|| {
            panic!(
                "--only-groth16: no {QP_BIN_KEY} in any curve directory of `{}`",
                param_settings.version_dir()
            )
        })
}

/// Make the preprocessing and query parameters of `source_dir` available in `dst_dir`, with a
/// hard link (a copy across file systems), unless they already are.
fn share_params(
    source_dir: &str,
    dst_dir: &str,
) {
    if source_dir == dst_dir {
        return;
    }
    std::fs::create_dir_all(dst_dir).expect("failed to create the PPs directory");
    for file in [PP_BIN_KEY, QP_BIN_KEY] {
        let src = Path::new(source_dir).join(file);
        let dst = Path::new(dst_dir).join(file);
        if !src.is_file() {
            // Only possible with --only-groth16: the worker will miss this file's checksum.
            println!("warning: no {} to share with `{dst_dir}`", src.display());
            continue;
        }
        if dst.exists() {
            std::fs::remove_file(&dst).expect("failed to replace the shared parameters");
        }
        if std::fs::hard_link(&src, &dst).is_err() {
            std::fs::copy(&src, &dst).unwrap_or_else(|err| {
                panic!(
                    "failed to copy {} to {}: {err}",
                    src.display(),
                    dst.display()
                )
            });
        }
    }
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
    params_dir: &str,
    preprocessing_params: &PublicParameters<MAX_NUM_COLUMNS>,
) -> PathBuf {
    let file_path = Path::new(params_dir).join(PP_BIN_KEY);
    serialize_to_file(&file_path, preprocessing_params);
    file_path
}

/// Serialize `value` straight into `file_path` (creating its parent dirs), without building
/// the multi-GB serialized form in memory first.
fn serialize_to_file<T: serde::Serialize + ?Sized>(
    file_path: &Path,
    value: &T,
) {
    if let Some(parent_dir) = file_path.parent() {
        std::fs::create_dir_all(parent_dir).expect("Parent dirs should be created");
    }
    let mut writer = BufWriter::new(File::create(file_path).unwrap());
    bincode::serialize_into(&mut writer, value)
        .unwrap_or_else(|err| panic!("Failed to serialize to {}: {err}", file_path.display()));
    writer.flush().unwrap();
}

/// Build query parameters from the preprocessing parameters' info
/// (`PublicParameters::get_params_info`)
fn build_query_parameters(preprocessing_params_info: &[u8]) -> QueryParams {
    let now = Instant::now();
    print!("Generating the querying  parameters...");
    let params = QueryParameters::build_params(preprocessing_params_info).unwrap();
    println!("done in {:?}s", now.elapsed().as_secs());
    params
}

/// Store query parameters on disk and return the saved file path
fn store_query_params(
    params_dir: &str,
    query_params: &QueryParams,
) -> PathBuf {
    let file_path = Path::new(params_dir).join(QP_BIN_KEY);
    serialize_to_file(&file_path, query_params);
    file_path
}

/// Load the query parameters of `params_dir`, deserializing while reading (the serialized form
/// is never held in memory as a whole).
fn load_query_params_from_disk(params_dir: &str) -> QueryParams {
    let now = Instant::now();
    print!("Loading querying parameters from `{params_dir}`...");

    let file_path = Path::new(params_dir).join(QP_BIN_KEY);
    let file = File::open(file_path).unwrap_or_else(|_| panic!("Failed to open {QP_BIN_KEY}"));
    let query_params: QueryParams = bincode::deserialize_from(BufReader::new(file))
        .expect("Failed to deserialize query parameters");

    println!("done in {:?}s", now.elapsed().as_secs());

    query_params
}

/// Generate the Groth16 asset files of each of `curves`, in `<curve dir>/groth16_assets`.
///
/// Takes ownership of the query parameters: only their final circuit is needed, so they are
/// dropped before the (memory-hungry) Groth16 setups, which run one after the other.
fn generate_groth16_assets(
    param_settings: &ParamGenerationSettings,
    query_params: QueryParams,
    curves: &[Curve],
) {
    let clone_failed = |err| panic!("Failed to clone the circuit data: {err}");
    // Get the final circuit data of the query parameters.
    let mut circuit_data = Some(
        clone_circuit_data(query_params.final_proof_circuit_data()).unwrap_or_else(clone_failed),
    );
    drop(query_params);

    for (i, curve) in curves.iter().enumerate() {
        let now = Instant::now();
        print!("Generating {} Groth16 assets...", curve.name());

        // Each setup consumes its circuit data: the last one gets the original, the others a copy.
        let circuit_data = if i + 1 == curves.len() {
            circuit_data.take().expect("taken by the last curve only")
        } else {
            clone_circuit_data(circuit_data.as_ref().expect("taken by the last curve only"))
                .unwrap_or_else(clone_failed)
        };

        // Compile and generate the Groth16 asset files.
        let assets_dir = Path::new(&param_settings.params_dir(*curve))
            .join(GROTH16_ASSETS_PREFIX)
            .to_string_lossy()
            .to_string();
        match curve {
            Curve::Bn254 => compile_and_generate_assets_for::<Bn254>(circuit_data, &assets_dir),
            Curve::Bls12_381 => {
                compile_and_generate_assets_for::<Bls12381>(circuit_data, &assets_dir)
            },
        }
        .unwrap();

        println!("done in {:?}s", now.elapsed().as_secs());
    }
}
