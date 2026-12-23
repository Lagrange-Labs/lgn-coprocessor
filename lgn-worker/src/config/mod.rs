use config::FileFormat;
use lazy_static_include::*;
use lgn_messages::types::TaskDifficulty;
use lgn_provers::params::PARAMS_CHECKSUM_FILENAME;
use redact::Secret;
use serde_derive::Deserialize;
use tracing::debug;

lazy_static_include_str! {
    DEFAULT_CONFIG => "src/config/default.toml",
}

#[derive(Deserialize, Debug, Clone, PartialEq)]
pub(crate) struct Config {
    /// Worker-specific settings.
    pub(crate) worker: WorkerConfig,
    /// Settings relative to the operator.
    pub(crate) avs: AvsConfig,
    /// Settings related to the reconstruction of the public parameters.
    pub(crate) public_params: PublicParamsConfig,
    /// Prometheus-specific settings.
    pub(crate) prometheus: PrometheusConfig,
    /// If present, name of the file path used to write the exit reason.
    pub(crate) exit_reason_path: Option<String>,
}

#[derive(Deserialize, Debug, Clone, PartialEq)]
pub(crate) struct PublicParamsConfig {
    /// the root URL over which we should fetch params.
    /// The FULL url is constructed from this one and the mp2 version.
    pub(crate) params_root_url: String,
    /// Where to store the public parameters on disk.
    pub(crate) dir: String,
    /// The files required to build the pre-processing public parameters.
    pub(crate) preprocessing_params: PreprocessingParams,
    /// The files required to build the querying public parameters.
    pub(crate) query_params: QueryParams,
    /// The files required to build the Groth16 public parameters.
    pub(crate) groth16_assets: Groth16Assets,
    /// If set, fetch the specified PPs version instead of the one linked to MP2
    /// major version.
    pub(crate) pps_override: Option<String>,
}

impl PublicParamsConfig {
    pub fn validate(&self) {
        assert!(!self.params_root_url.is_empty(), "URL is required");
        assert!(!self.dir.is_empty(), "Directory is required");
        self.preprocessing_params.validate();
        self.query_params.validate();
        self.groth16_assets.validate();
    }

    /// Build the base URL for downloading param files: the PPs version (mp2 major version, or
    /// `pps_override`), then the Groth16 curve, e.g. `https://base.com/3/bls12_381`. Each curve
    /// has its own complete set of PPs and checksum file (see `gen-params --groth16-curve`).
    pub fn params_base_url(&self) -> String {
        let curve: lgn_provers::provers::v1::groth16::Curve = self.groth16_assets.curve.into();
        let version_url =
            add_mp2_version_path_to_url(&self.params_root_url, self.pps_override.as_ref());
        format!("{version_url}/{}", curve.name())
    }

    /// Build the URL for downloading the checksum file.
    pub fn checksum_file_url(&self) -> String {
        let url = self.params_base_url();
        format!("{url}/{PARAMS_CHECKSUM_FILENAME}")
    }
}

#[derive(Deserialize, Debug, Clone, PartialEq)]
pub(crate) struct PreprocessingParams {
    pub(crate) file: String,
}

impl PreprocessingParams {
    pub fn validate(&self) {
        assert!(!self.file.is_empty(), "Preprocessing file is required");
    }
}

#[derive(Deserialize, Debug, Clone, PartialEq)]
pub(crate) struct QueryParams {
    pub(crate) file: String,
}

impl QueryParams {
    pub fn validate(&self) {
        assert!(!self.file.is_empty(), "Query2 file is required");
    }
}

#[derive(Deserialize, Debug, Clone, PartialEq)]
pub(crate) struct Groth16Assets {
    pub(crate) circuit_file: String,
    pub(crate) r1cs_file: String,
    pub(crate) pk_file: String,
    /// The curve the Groth16 proofs are generated over; the asset files must have been
    /// generated over it. Defaults to BN254.
    #[serde(default)]
    pub(crate) curve: Groth16CurveConfig,
}

/// The curve of the Groth16 proofs, as written in the config: `"bn254"` or `"bls12_381"`.
#[derive(Deserialize, Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) enum Groth16CurveConfig {
    #[default]
    #[serde(rename = "bn254")]
    Bn254,
    #[serde(rename = "bls12_381")]
    Bls12381,
}

impl From<Groth16CurveConfig> for lgn_provers::provers::v1::groth16::Curve {
    fn from(curve: Groth16CurveConfig) -> Self {
        match curve {
            Groth16CurveConfig::Bn254 => Self::Bn254,
            Groth16CurveConfig::Bls12381 => Self::Bls12_381,
        }
    }
}

impl Groth16Assets {
    pub fn validate(&self) {
        assert!(!self.circuit_file.is_empty(), "Circuit URL is required");
        assert!(!self.r1cs_file.is_empty(), "R1CS URL is required");
        assert!(!self.pk_file.is_empty(), "PK URL is required");
    }
}

#[derive(Deserialize, Debug, Clone, PartialEq)]
pub(crate) struct WorkerConfig {
    pub(crate) instance_type: TaskDifficulty,
    pub(crate) liveness_check_interval: u64,
}

#[derive(Deserialize, Debug, Clone, PartialEq)]
pub(crate) struct AvsConfig {
    pub(crate) gateway_url: String,
    pub(crate) max_grpc_message_size_mb: Option<usize>,
    pub(crate) issuer: String,
    pub(crate) worker_id: String,
    pub(crate) lagr_keystore: Option<String>,
    pub(crate) lagr_pwd: Option<Secret<String>>,
    pub(crate) lagr_private_key: Option<Secret<String>>,
}

#[derive(Deserialize, Debug, Clone, PartialEq)]
pub(crate) struct PrometheusConfig {
    pub(crate) port: u16,
}

impl AvsConfig {
    pub fn validate(&self) {
        assert!(!self.gateway_url.is_empty(), "Gateway URL is required");
        assert!(!self.issuer.is_empty(), "Issuer is required");
        assert!(!self.worker_id.is_empty(), "Worker ID is required");

        match (&self.lagr_keystore, &self.lagr_pwd, &self.lagr_private_key) {
            (Some(kpath), Some(pwd), _) => {
                assert!(!kpath.is_empty(), "Keystore path is empty");
                assert!(!pwd.expose_secret().is_empty(), "Password is empty");
            },
            (None, None, Some(pkey)) => {
                assert!(
                    !pkey.expose_secret().is_empty(),
                    "Private key value is empty"
                )
            },
            _ => (),
        }
    }
}

impl Config {
    pub fn load(local_file: Option<String>) -> Config {
        let mut config_builder = config::Config::builder();
        config_builder =
            config_builder.add_source(config::File::from_str(&DEFAULT_CONFIG, FileFormat::Toml));

        if let Some(local_file) = local_file {
            debug!("Loading local configuration from {}", local_file);
            config_builder = config_builder.add_source(config::File::with_name(&local_file));
        }

        let config_builder = config_builder
            .add_source(
                config::Environment::default()
                    .separator("__")
                    .ignore_empty(true),
            )
            .build()
            .expect("Could not load configuration");

        config_builder
            .try_deserialize()
            .expect("Could not deserialize configuration")
    }

    pub fn validate(&self) {
        self.public_params.validate();
        self.avs.validate();
    }
}

/// Add mp2 version as a path to the base URL.
/// e.g. https://base.com/MP2_VERSION
fn add_mp2_version_path_to_url(
    url: &str,
    pps_override: Option<&String>,
) -> String {
    let tag = match pps_override {
        Some(tag) => tag.to_owned(),
        None => {
            let mp2_version_str = verifiable_db::version();
            semver::Version::parse(mp2_version_str)
                .unwrap()
                .major
                .to_string()
        },
    };
    format!("{url}/{tag}")
}

#[cfg(test)]
mod tests {
    use config::File;

    use super::*;

    fn parse<T: serde::de::DeserializeOwned>(toml: &str) -> Result<T, config::ConfigError> {
        config::Config::builder()
            .add_source(File::from_str(toml, FileFormat::Toml))
            .build()?
            .try_deserialize()
    }

    const ASSETS: &str = r#"
        circuit_file = "groth16_assets/circuit.bin"
        r1cs_file = "groth16_assets/r1cs.bin"
        pk_file = "groth16_assets/pk.bin"
    "#;

    #[test]
    fn default_config_uses_bn254() {
        let config: Config = parse(&DEFAULT_CONFIG).unwrap();
        assert_eq!(
            config.public_params.groth16_assets.curve,
            Groth16CurveConfig::Bn254
        );
    }

    #[test]
    fn groth16_curve_defaults_to_bn254() {
        let assets: Groth16Assets = parse(ASSETS).unwrap();
        assert_eq!(assets.curve, Groth16CurveConfig::Bn254);
    }

    #[test]
    fn groth16_curve_is_configurable() {
        for (name, expected) in [
            ("bn254", lgn_provers::provers::v1::groth16::Curve::Bn254),
            (
                "bls12_381",
                lgn_provers::provers::v1::groth16::Curve::Bls12_381,
            ),
        ] {
            let assets: Groth16Assets = parse(&format!("{ASSETS}\ncurve = \"{name}\"")).unwrap();
            let curve: lgn_provers::provers::v1::groth16::Curve = assets.curve.into();
            assert_eq!(curve, expected);
        }
        assert!(parse::<Groth16Assets>(&format!("{ASSETS}\ncurve = \"bls12-377\"")).is_err());
    }

    #[test]
    fn params_urls_depend_on_the_curve() {
        let mut params = parse::<Config>(&DEFAULT_CONFIG).unwrap().public_params;
        params.params_root_url = "https://pps.example".to_string();
        params.pps_override = Some("abcdef".to_string());
        assert_eq!(params.params_base_url(), "https://pps.example/abcdef/bn254");
        assert_eq!(
            params.checksum_file_url(),
            "https://pps.example/abcdef/bn254/public_params.hash"
        );

        params.groth16_assets.curve = Groth16CurveConfig::Bls12381;
        assert_eq!(
            params.params_base_url(),
            "https://pps.example/abcdef/bls12_381"
        );

        // Without an override, the version is mp2's major version.
        params.pps_override = None;
        let major = semver::Version::parse(verifiable_db::version())
            .unwrap()
            .major;
        assert_eq!(
            params.params_base_url(),
            format!("https://pps.example/{major}/bls12_381")
        );
    }
}
