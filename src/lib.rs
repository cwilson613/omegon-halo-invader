mod contracts;

use async_trait::async_trait;
use contracts::{BuildPlanRequest, ConfigSnapshot, MapInspectRequest, ProbeRequest};
use omegon_extension::{Error, ErrorCode, Extension};
use serde::de::DeserializeOwned;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::{Arc, RwLock};
use std::time::Duration;
use tokio::io::AsyncReadExt;
use tokio::process::Command;

const QUALIFIED_VERSION: &str = "0.55.0";
const QUALIFIED_COMMIT: &str = "33518109f2d7d1694a41b4ea7e957d244eb1866f";
const MAX_CAPTURE_BYTES: usize = 256 * 1024;
const PROBE_TIMEOUT: Duration = Duration::from_secs(5);
const INSPECT_TIMEOUT: Duration = Duration::from_secs(30);

#[derive(Default)]
pub struct HaloInvader {
    config: Arc<RwLock<Option<ConfigSnapshot>>>,
}

#[async_trait]
impl Extension for HaloInvader {
    fn name(&self) -> &str {
        "omegon-halo-invader"
    }
    fn version(&self) -> &str {
        env!("CARGO_PKG_VERSION")
    }

    async fn on_config(&self, config: HashMap<String, Value>) {
        let parsed = parse_config(&config);
        match parsed {
            Ok(snapshot) => *self.config.write().expect("config lock poisoned") = Some(snapshot),
            Err(message) => eprintln!("rejected Invader configuration: {message}"),
        }
    }

    async fn handle_rpc(&self, method: &str, params: Value) -> omegon_extension::Result<Value> {
        match method {
            "bootstrap_config" => {
                let values: HashMap<String, Value> = decode(params)?;
                let snapshot = parse_config(&values).map_err(Error::invalid_params)?;
                *self
                    .config
                    .write()
                    .map_err(|_| Error::internal_error("configuration lock failed"))? =
                    Some(snapshot);
                Ok(json!({}))
            }
            "get_tools" => Ok(tool_definitions()),
            "execute_halo_invader_probe" => {
                let _: ProbeRequest = decode(params)?;
                self.probe().await
            }
            "execute_halo_invader_map_inspect" => self.map_inspect(decode(params)?).await,
            "execute_halo_invader_build_plan" => self.build_plan(decode(params)?),
            _ => Err(Error::method_not_found(method)),
        }
    }
}

impl HaloInvader {
    fn snapshot(&self) -> omegon_extension::Result<ConfigSnapshot> {
        self.config
            .read()
            .map_err(|_| Error::internal_error("configuration lock failed"))?
            .clone()
            .ok_or_else(|| Error::invalid_params("extension configuration has not been accepted"))
    }

    async fn probe(&self) -> omegon_extension::Result<Value> {
        let config = self.snapshot()?;
        let policy = config.policy().map_err(Error::invalid_params)?;
        let mut tools = Vec::new();
        for name in ["invader-info", "invader-build"] {
            let executable = policy.executable(name).map_err(Error::invalid_params)?;
            let output = run_bounded(&executable, &["-i"], PROBE_TIMEOUT).await?;
            let observed = first_nonempty_line(&output.stdout).unwrap_or_default();
            if !matches_qualified_identity(observed) {
                return Err(Error::new(
                    ErrorCode::VersionMismatch,
                    format!(
                        "{name} did not report qualified Invader identity {QUALIFIED_VERSION}.r4134.33518109"
                    ),
                ));
            }
            tools
                .push(json!({"executable": name, "version": QUALIFIED_VERSION, "available": true}));
        }
        Ok(json!({
            "schema_version": 1,
            "qualified_release": {"version": QUALIFIED_VERSION, "commit": QUALIFIED_COMMIT},
            "tools": tools,
            "capabilities": ["map_inspect", "build_plan"]
        }))
    }

    async fn map_inspect(&self, request: MapInspectRequest) -> omegon_extension::Result<Value> {
        let config = self.snapshot()?;
        let policy = config.policy().map_err(Error::invalid_params)?;
        let executable = policy
            .executable("invader-info")
            .map_err(Error::invalid_params)?;
        let map = policy
            .read_file(&request.map_path)
            .map_err(Error::invalid_params)?;
        let map_arg = path_as_utf8(&map, "map path")?;
        let output = run_bounded(
            &executable,
            &["--type", "overview", map_arg],
            INSPECT_TIMEOUT,
        )
        .await?;
        let fields = parse_info_fields(&output.stdout);
        let scenario_name = fields.get("scenario_name").cloned();
        let engine = fields.get("engine").cloned();
        let build_string = fields.get("build_string").cloned();
        Ok(json!({
            "schema_version": 1,
            "source": {"tool": "invader-info", "version": QUALIFIED_VERSION, "query": "overview"},
            "map": {"path": map, "scenario_name": scenario_name, "engine": engine, "build_string": build_string},
            "observations": fields
        }))
    }

    fn build_plan(&self, request: BuildPlanRequest) -> omegon_extension::Result<Value> {
        let config = self.snapshot()?;
        let policy = config.policy().map_err(Error::invalid_params)?;
        policy
            .executable("invader-build")
            .map_err(Error::invalid_params)?;
        let scenario = policy
            .read_file(&request.scenario_path)
            .map_err(Error::invalid_params)?;
        if scenario.extension().and_then(|value| value.to_str()) != Some("scenario") {
            return Err(Error::invalid_params(
                "build input must use the .scenario extension",
            ));
        }
        let tags_directory = policy
            .read_directory(&request.tags_directory)
            .map_err(Error::invalid_params)?;
        if !scenario.starts_with(&tags_directory) {
            return Err(Error::invalid_params(
                "scenario must be beneath the selected tags directory",
            ));
        }
        let relative_scenario = scenario
            .strip_prefix(&tags_directory)
            .map_err(|_| Error::invalid_params("scenario is outside tags directory"))?
            .with_extension("");
        let relative_scenario = path_as_utf8(&relative_scenario, "relative scenario path")?;
        let output = policy
            .write_path(&request.output_path)
            .map_err(Error::invalid_params)?;
        if output.extension().and_then(|v| v.to_str()) != Some("map") {
            return Err(Error::invalid_params(
                "build output must use the .map extension",
            ));
        }
        let invader_target = request.engine.invader_target();
        Ok(json!({
            "schema_version": 1,
            "operation": "cache_build",
            "executable": "invader-build",
            "normalized_request": {
                "scenario_path": scenario,
                "tags_directory": tags_directory,
                "relative_scenario": relative_scenario,
                "output_path": output,
                "engine": request.engine,
                "invader_target": invader_target
            },
            "invocation_preview": [
                "invader-build", "--game-engine", invader_target,
                "--tags", tags_directory,
                "--output", output,
                relative_scenario
            ],
            "read_only": true,
            "apply_available": false,
            "qualification": {"version": QUALIFIED_VERSION, "commit": QUALIFIED_COMMIT}
        }))
    }
}

#[derive(Debug)]
struct Captured {
    stdout: String,
}

async fn run_bounded(
    executable: &Path,
    args: &[&str],
    timeout: Duration,
) -> omegon_extension::Result<Captured> {
    let mut child = Command::new(executable)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true)
        .spawn()
        .map_err(|_| Error::internal_error("failed to start qualified Invader executable"))?;
    let stdout = child
        .stdout
        .take()
        .ok_or_else(|| Error::internal_error("failed to capture child stdout"))?;
    let stderr = child
        .stderr
        .take()
        .ok_or_else(|| Error::internal_error("failed to capture child stderr"))?;
    let stdout_task = tokio::spawn(read_limited(stdout));
    let stderr_task = tokio::spawn(read_limited(stderr));
    let status = match tokio::time::timeout(timeout, child.wait()).await {
        Ok(result) => result.map_err(|_| Error::internal_error("Invader process wait failed"))?,
        Err(_) => {
            let _ = child.kill().await;
            return Err(Error::new(
                ErrorCode::Timeout,
                "Invader operation timed out",
            ));
        }
    };
    let stdout = stdout_task
        .await
        .map_err(|_| Error::internal_error("stdout capture failed"))??;
    let stderr = stderr_task
        .await
        .map_err(|_| Error::internal_error("stderr capture failed"))??;
    if !status.success() {
        let detail = first_nonempty_line(&stderr).unwrap_or("no diagnostic");
        return Err(Error::internal_error(format!(
            "Invader operation failed: {detail}"
        )));
    }
    Ok(Captured { stdout })
}

async fn read_limited<R: tokio::io::AsyncRead + Unpin>(
    reader: R,
) -> omegon_extension::Result<String> {
    let mut bytes = Vec::new();
    let mut limited = reader.take((MAX_CAPTURE_BYTES + 1) as u64);
    limited
        .read_to_end(&mut bytes)
        .await
        .map_err(|_| Error::internal_error("failed reading child output"))?;
    if bytes.len() > MAX_CAPTURE_BYTES {
        return Err(Error::internal_error(
            "Invader output exceeded capture limit",
        ));
    }
    String::from_utf8(bytes).map_err(|_| Error::internal_error("Invader output was not UTF-8"))
}

fn decode<T: DeserializeOwned>(params: Value) -> omegon_extension::Result<T> {
    serde_json::from_value(params).map_err(|error| Error::invalid_params(error.to_string()))
}

fn parse_config(values: &HashMap<String, Value>) -> Result<ConfigSnapshot, String> {
    if values.keys().any(|key| {
        !matches!(
            key.as_str(),
            "invader_bin_dir" | "read_roots" | "write_roots"
        )
    }) {
        return Err("unknown configuration field".into());
    }
    let text = |name: &str| {
        values
            .get(name)
            .and_then(Value::as_str)
            .ok_or_else(|| format!("missing text configuration: {name}"))
    };
    let roots = |name: &str| -> Result<Vec<PathBuf>, String> {
        Ok(text(name)?
            .lines()
            .filter(|line| !line.trim().is_empty())
            .map(|line| PathBuf::from(line.trim()))
            .collect())
    };
    let snapshot = ConfigSnapshot {
        invader_bin_dir: PathBuf::from(text("invader_bin_dir")?),
        read_roots: roots("read_roots")?,
        write_roots: roots("write_roots")?,
    };
    snapshot.policy()?;
    Ok(snapshot)
}

fn path_as_utf8<'a>(path: &'a Path, label: &str) -> omegon_extension::Result<&'a str> {
    path.to_str()
        .ok_or_else(|| Error::invalid_params(format!("{label} must be UTF-8")))
}

fn matches_qualified_identity(line: &str) -> bool {
    line == "Invader 0.55.0.r4134.33518109"
}
fn first_nonempty_line(text: &str) -> Option<&str> {
    text.lines().map(str::trim).find(|line| !line.is_empty())
}
fn parse_info_fields(text: &str) -> std::collections::BTreeMap<String, String> {
    text.lines()
        .filter_map(|line| line.split_once(':'))
        .map(|(key, value)| {
            (
                key.trim().to_ascii_lowercase().replace(' ', "_"),
                value.trim().to_string(),
            )
        })
        .filter(|(key, value)| !key.is_empty() && !value.is_empty())
        .collect()
}

fn tool_definitions() -> Value {
    json!([
        {"name":"halo_invader_probe","label":"Probe Invader 0.55.0","description":"Verify exact qualified Invader executable identities and version.","parameters":{"type":"object","properties":{},"additionalProperties":false}},
        {"name":"halo_invader_map_inspect","label":"Inspect Halo map with Invader","description":"Run bounded invader-info metadata inspection.","parameters":{"type":"object","properties":{"map_path":{"type":"string"}},"required":["map_path"],"additionalProperties":false}},
        {"name":"halo_invader_build_plan","label":"Plan Invader cache build","description":"Validate and normalize a cache build without executing it.","parameters":{"type":"object","properties":{"scenario_path":{"type":"string"},"tags_directory":{"type":"string"},"output_path":{"type":"string"},"engine":{"type":"string","enum":["xbox","pc","mcc"]}},"required":["scenario_path","tags_directory","output_path","engine"],"additionalProperties":false}}
    ])
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::os::unix::fs::PermissionsExt;
    use tempfile::tempdir;

    fn synthetic_executable(body: &str) -> (tempfile::TempDir, PathBuf) {
        let directory = tempdir().expect("create temporary executable directory");
        let executable = directory.path().join("synthetic-invader");
        fs::write(&executable, format!("#!/bin/sh\nset -eu\n{body}\n"))
            .expect("write synthetic executable");
        let mut permissions = fs::metadata(&executable)
            .expect("read synthetic executable metadata")
            .permissions();
        permissions.set_mode(0o700);
        fs::set_permissions(&executable, permissions).expect("make synthetic executable runnable");
        (directory, executable)
    }

    #[tokio::test]
    async fn bounded_runner_times_out_and_kills_child() {
        let (_directory, executable) = synthetic_executable("while :; do :; done");
        let error = run_bounded(&executable, &[], Duration::from_millis(25))
            .await
            .expect_err("slow child must time out");
        assert_eq!(error.code(), ErrorCode::Timeout);
        assert_eq!(error.message(), "Invader operation timed out");
    }

    #[tokio::test]
    async fn bounded_runner_rejects_stdout_overflow() {
        let (_directory, executable) =
            synthetic_executable("head -c 262145 /dev/zero | tr '\\000' x");
        let error = run_bounded(&executable, &[], Duration::from_secs(5))
            .await
            .expect_err("oversized stdout must fail");
        assert_eq!(error.code(), ErrorCode::InternalError);
        assert_eq!(error.message(), "Invader output exceeded capture limit");
    }

    #[tokio::test]
    async fn bounded_runner_reports_bounded_failure_diagnostic() {
        let (_directory, executable) = synthetic_executable("echo 'synthetic failure' >&2; exit 7");
        let error = run_bounded(&executable, &[], Duration::from_secs(5))
            .await
            .expect_err("nonzero exit must fail");
        assert_eq!(error.code(), ErrorCode::InternalError);
        assert_eq!(
            error.message(),
            "Invader operation failed: synthetic failure"
        );
    }

    #[tokio::test]
    async fn bounded_runner_rejects_non_utf8_output() {
        let (_directory, executable) = synthetic_executable("printf '\\377'");
        let error = run_bounded(&executable, &[], Duration::from_secs(5))
            .await
            .expect_err("non-UTF-8 stdout must fail");
        assert_eq!(error.code(), ErrorCode::InternalError);
        assert_eq!(error.message(), "Invader output was not UTF-8");
    }

    #[test]
    fn qualified_identity_match_is_exact() {
        assert!(matches_qualified_identity("Invader 0.55.0.r4134.33518109"));
        assert!(!matches_qualified_identity("Invader 0.55.0"));
        assert!(!matches_qualified_identity("Invader 0.55.0.r4134.ffffffff"));
        assert!(!matches_qualified_identity(
            "Invader 0.55.0.r4134.33518109-dev"
        ));
    }
    #[test]
    fn parses_stable_key_value_observations() {
        let fields = parse_info_fields("Name: tutorial\nEngine: pc\nnoise\n");
        assert_eq!(fields.get("name").unwrap(), "tutorial");
    }
}
