use crate::models::{ProviderSnapshot, UsageWindow};
use chrono::{DateTime, Utc};
use serde::Deserialize;
use serde_json::Value;
use std::{io::ErrorKind, path::PathBuf, process::Stdio, time::Duration};
use tokio::{process::Command, time::timeout};

const COMMAND_TIMEOUT: Duration = Duration::from_secs(4);
const REQUEST_TIMEOUT: Duration = Duration::from_secs(5);
const MAX_COMMAND_BYTES: usize = 1024 * 1024;
const MAX_RESPONSE_BYTES: u64 = 1024 * 1024;
const USER_STATUS_PATH: &str = "/exa.language_server_pb.LanguageServerService/GetUserStatus";

const SUMMARY_PATH: &str = "/exa.language_server_pb.LanguageServerService/RetrieveUserQuotaSummary";

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Hub {
    pid: u32,
    https_port: u16,
    csrf_token: String,
}

fn read_hubs(directory: &std::path::Path) -> Vec<Hub> {
    let Ok(files) = std::fs::read_dir(directory) else {
        return vec![];
    };
    files
        .flatten()
        .take(128)
        .filter_map(|file| {
            let name = file.file_name();
            let id = name.to_str()?.strip_prefix("hub_")?.strip_suffix(".json")?;
            if id.is_empty()
                || !id.bytes().all(|c| c.is_ascii_digit())
                || !file.file_type().ok()?.is_file()
            {
                return None;
            }
            let mut bytes = Vec::new();
            use std::io::Read;
            std::fs::File::open(file.path())
                .ok()?
                .take(8193)
                .read_to_end(&mut bytes)
                .ok()?;
            if bytes.len() > 8192 {
                return None;
            }
            let hub: Hub = serde_json::from_slice(&bytes).ok()?;
            (hub.pid > 0
                && hub.https_port > 0
                && !hub.csrf_token.trim().is_empty()
                && hub.csrf_token.len() <= 512)
                .then_some(hub)
        })
        .collect()
}

struct LocalServer {
    pid: u32,
    csrf_token: String,
    hinted_port: Option<u16>,
    hub: bool,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct UserStatusResponse {
    user_status: Option<UserStatus>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct UserStatus {
    plan_status: Option<PlanStatus>,
    user_tier: Option<UserTier>,
    cascade_model_config_data: Option<CascadeModelConfigData>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct UserTier {
    name: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct PlanStatus {
    plan_info: Option<PlanInfo>,
    available_prompt_credits: Option<f64>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct PlanInfo {
    plan_name: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct CascadeModelConfigData {
    #[serde(default)]
    client_model_configs: Vec<ClientModelConfig>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ClientModelConfig {
    quota_info: Option<QuotaInfo>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct QuotaInfo {
    remaining_fraction: Option<f64>,
    reset_time: Option<String>,
}

#[derive(Clone)]
struct QuotaCandidate {
    remaining_percent: f64,
    resets_at: Option<String>,
    seconds_until_reset: Option<i64>,
}

fn command(program: &str, args: &[&str]) -> Command {
    let mut command = Command::new(program);
    command
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .kill_on_drop(true);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.as_std_mut().creation_flags(0x0800_0000);
    }
    command
}

async fn command_output(program: &str, args: &[&str]) -> Result<Vec<u8>, ()> {
    let output = match timeout(COMMAND_TIMEOUT, command(program, args).output()).await {
        Ok(Ok(output)) => output,
        Ok(Err(error)) if error.kind() == ErrorKind::NotFound => return Err(()),
        Ok(Err(_)) | Err(_) => return Err(()),
    };
    if !output.status.success() || output.stdout.len() > MAX_COMMAND_BYTES {
        return Err(());
    }
    Ok(output.stdout)
}

fn argument(command_line: &str, name: &str) -> Option<String> {
    let start = command_line.find(name)? + name.len();
    let tail = command_line[start..].trim_start();
    let tail = tail.strip_prefix('=').unwrap_or(tail).trim_start();
    if tail.is_empty() {
        return None;
    }
    let (value, _) = match tail.as_bytes()[0] {
        b'"' => {
            let rest = &tail[1..];
            let end = rest.find('"').unwrap_or(rest.len());
            (&rest[..end], end)
        }
        b'\'' => {
            let rest = &tail[1..];
            let end = rest.find('\'').unwrap_or(rest.len());
            (&rest[..end], end)
        }
        _ => {
            let end = tail.find(char::is_whitespace).unwrap_or(tail.len());
            (&tail[..end], end)
        }
    };
    (!value.is_empty()).then(|| value.to_string())
}

fn server_from_parts(pid: u32, command_line: &str) -> Option<LocalServer> {
    let csrf_token = argument(command_line, "--csrf_token")?;
    let hinted_port = argument(command_line, "--extension_server_port")
        .and_then(|value| value.parse::<u16>().ok());
    Some(LocalServer {
        pid,
        csrf_token,
        hinted_port,
        hub: false,
    })
}

fn server_candidates(pid: u32, line: &str, hubs: &[Hub]) -> Vec<LocalServer> {
    let mut candidates: Vec<_> = hubs
        .iter()
        .filter(|hub| hub.pid == pid)
        .map(|hub| LocalServer {
            pid,
            csrf_token: hub.csrf_token.clone(),
            hinted_port: Some(hub.https_port),
            hub: true,
        })
        .collect();
    candidates.extend(server_from_parts(pid, line));
    candidates
}

#[cfg(windows)]
fn is_desktop_server(pid: u32) -> bool {
    use windows_sys::Win32::{
        Foundation::CloseHandle,
        System::Threading::{
            OpenProcess, QueryFullProcessImageNameW, PROCESS_QUERY_LIMITED_INFORMATION,
        },
    };
    let mut path = vec![0u16; 32768];
    let mut size = path.len() as u32;
    // SAFETY: only query the image path, using the buffer's actual capacity in
    // UTF-16 units. Close the acquired handle even if the process has exited.
    let ok = unsafe {
        let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if handle.is_null() {
            return false;
        }
        let ok = QueryFullProcessImageNameW(handle, 0, path.as_mut_ptr(), &mut size);
        CloseHandle(handle);
        ok
    };
    ok != 0
        && String::from_utf16_lossy(&path[..size as usize])
            .to_ascii_lowercase()
            .ends_with(r"\antigravity\resources\bin\language_server.exe")
}

#[cfg(windows)]
async fn discover_servers(hubs: &[Hub]) -> Vec<LocalServer> {
    // Desktop 2.x publishes its PID. Avoid launching PowerShell on each poll.
    let mut desktop = Vec::new();
    for hub in hubs {
        if is_desktop_server(hub.pid) {
            desktop.extend(server_candidates(hub.pid, "", std::slice::from_ref(hub)));
        }
    }
    if !desktop.is_empty() {
        return desktop;
    }
    // Only consider the Antigravity language server, never another IDE's process.
    let script = r#"[Console]::OutputEncoding=[Text.Encoding]::UTF8; Get-CimInstance Win32_Process -Filter "Name LIKE 'language_server%'" | Where-Object { $_.ExecutablePath -match '(?i)[\\/]antigravity(?: ide)?[\\/]' } | Select-Object ProcessId,CommandLine | ConvertTo-Json -Compress"#;
    let Ok(output) = command_output(
        "powershell",
        &["-NoProfile", "-NonInteractive", "-Command", script],
    )
    .await
    else {
        return vec![];
    };
    let Ok(value) = serde_json::from_slice::<Value>(&output) else {
        return vec![];
    };
    let entries = value
        .as_array()
        .map(Vec::as_slice)
        .unwrap_or(std::slice::from_ref(&value));
    entries
        .iter()
        .filter_map(|entry| {
            let pid = entry["ProcessId"].as_u64()?.try_into().ok()?;
            Some(server_candidates(
                pid,
                entry["CommandLine"].as_str().unwrap_or_default(),
                hubs,
            ))
        })
        .flatten()
        .collect()
}

#[cfg(any(target_os = "macos", target_os = "linux"))]
async fn discover_servers(hubs: &[Hub]) -> Vec<LocalServer> {
    let Ok(output) = command_output("ps", &["-ax", "-o", "pid=,command="]).await else {
        return vec![];
    };
    String::from_utf8_lossy(&output)
        .lines()
        .filter_map(|line| {
            let line = line.trim_start();
            let split = line.find(char::is_whitespace)?;
            let pid = line[..split].parse().ok()?;
            let cmd = line[split..].trim_start();
            let executable = cmd.split(" --").next()?.to_ascii_lowercase();
            if !executable.contains("antigravity")
                || !executable
                    .rsplit('/')
                    .next()?
                    .starts_with("language_server")
            {
                return None;
            }
            Some(server_candidates(pid, cmd, hubs))
        })
        .flatten()
        .collect()
}

#[cfg(not(any(windows, target_os = "macos", target_os = "linux")))]
async fn discover_servers(_hubs: &[Hub]) -> Vec<LocalServer> {
    vec![]
}

fn port_from_address(address: &str) -> Option<u16> {
    address
        .trim_matches(|character| character == '[' || character == ']')
        .rsplit(':')
        .next()?
        .parse()
        .ok()
}

#[cfg(windows)]
async fn listening_ports(pid: u32) -> Vec<u16> {
    let Ok(output) = command_output("netstat", &["-ano", "-p", "tcp"]).await else {
        return Vec::new();
    };
    String::from_utf8_lossy(&output)
        .lines()
        .filter_map(|line| {
            let parts: Vec<_> = line.split_whitespace().collect();
            (parts.len() >= 5
                && parts[0].eq_ignore_ascii_case("TCP")
                && (parts[1].starts_with("127.0.0.1:") || parts[1].starts_with("0.0.0.0:"))
                && parts[3].eq_ignore_ascii_case("LISTENING")
                && parts[4].parse::<u32>().ok() == Some(pid))
            .then(|| port_from_address(parts[1]))
            .flatten()
        })
        .collect()
}

#[cfg(any(target_os = "macos", target_os = "linux"))]
async fn listening_ports(pid: u32) -> Vec<u16> {
    let pid = pid.to_string();
    let Ok(output) =
        command_output("lsof", &["-nP", "-a", "-p", &pid, "-iTCP", "-sTCP:LISTEN"]).await
    else {
        return Vec::new();
    };
    String::from_utf8_lossy(&output)
        .lines()
        .filter_map(|line| {
            let parts: Vec<_> = line.split_whitespace().collect();
            let listen = parts.iter().position(|part| *part == "(LISTEN)")?;
            (listen > 0)
                .then(|| port_from_address(parts[listen - 1]))
                .flatten()
        })
        .collect()
}

#[cfg(not(any(windows, target_os = "macos", target_os = "linux")))]
async fn listening_ports(_pid: u32) -> Vec<u16> {
    Vec::new()
}

fn is_installed() -> bool {
    #[cfg(windows)]
    {
        std::env::var_os("LOCALAPPDATA")
            .map(PathBuf::from)
            .is_some_and(|root| {
                root.join("Programs")
                    .join("antigravity")
                    .join("Antigravity.exe")
                    .is_file()
            })
    }
    #[cfg(target_os = "macos")]
    {
        PathBuf::from("/Applications/Antigravity.app").is_dir()
            || dirs::home_dir()
                .is_some_and(|home| home.join("Applications").join("Antigravity.app").is_dir())
    }
    #[cfg(not(any(windows, target_os = "macos")))]
    {
        false
    }
}

async fn limited_json<T: serde::de::DeserializeOwned>(
    mut response: reqwest::Response,
) -> Result<T, ()> {
    if response
        .content_length()
        .is_some_and(|length| length > MAX_RESPONSE_BYTES)
    {
        return Err(());
    }
    let mut bytes = Vec::new();
    while let Some(chunk) = response.chunk().await.map_err(|_| ())? {
        if bytes.len().saturating_add(chunk.len()) as u64 > MAX_RESPONSE_BYTES {
            return Err(());
        }
        bytes.extend_from_slice(&chunk);
    }
    serde_json::from_slice(&bytes).map_err(|_| ())
}

async fn request_status<T: serde::de::DeserializeOwned>(
    path: &str,
    client: &reqwest::Client,
    protocol: &str,
    port: u16,
    csrf_token: &str,
) -> Result<T, reqwest::StatusCode> {
    let url = format!("{protocol}://127.0.0.1:{port}{path}");
    let response = client
        .post(url)
        .header("Content-Type", "application/json")
        .header("Connect-Protocol-Version", "1")
        .header("X-Codeium-Csrf-Token", csrf_token)
        .body(
            r#"{"metadata":{"ideName":"antigravity","extensionName":"antigravity","locale":"en"}}"#,
        )
        .send()
        .await
        .map_err(|_| reqwest::StatusCode::SERVICE_UNAVAILABLE)?;
    if !response.status().is_success() {
        return Err(response.status());
    }
    limited_json(response)
        .await
        .map_err(|_| reqwest::StatusCode::UNPROCESSABLE_ENTITY)
}

fn quota_candidate(quota: &QuotaInfo, now: DateTime<Utc>) -> Option<QuotaCandidate> {
    let fraction = quota
        .remaining_fraction
        .filter(|f| (0.0..=1.0).contains(f))?;
    let seconds_until_reset = quota
        .reset_time
        .as_deref()
        .and_then(|value| DateTime::parse_from_rfc3339(value).ok())
        .map(|reset| {
            reset
                .with_timezone(&Utc)
                .signed_duration_since(now)
                .num_seconds()
        });
    Some(QuotaCandidate {
        remaining_percent: fraction * 100.0,
        resets_at: quota
            .reset_time
            .clone()
            .filter(|_| seconds_until_reset.is_some_and(|v| v > 0)),
        seconds_until_reset,
    })
}

fn bottleneck(values: impl Iterator<Item = QuotaCandidate>) -> Option<QuotaCandidate> {
    values.min_by(|left, right| {
        left.remaining_percent
            .total_cmp(&right.remaining_percent)
            .then_with(|| {
                left.seconds_until_reset
                    .unwrap_or(i64::MAX)
                    .cmp(&right.seconds_until_reset.unwrap_or(i64::MAX))
            })
    })
}

fn usage_window(candidate: QuotaCandidate, window_seconds: u64) -> UsageWindow {
    UsageWindow {
        remaining_percent: candidate.remaining_percent,
        resets_at: candidate.resets_at,
        window_seconds,
    }
}

fn plan_name(status: &UserStatus) -> Option<String> {
    status
        .plan_status
        .as_ref()
        .and_then(|p| p.plan_info.as_ref())
        .and_then(|p| p.plan_name.clone())
        .or_else(|| status.user_tier.as_ref().and_then(|tier| tier.name.clone()))
}

fn prompt_credits(status: &UserStatus) -> Option<f64> {
    status
        .plan_status
        .as_ref()
        .and_then(|p| p.available_prompt_credits)
        .filter(|c| c.is_finite() && *c >= 0.0)
}

fn parse_snapshot(
    response: UserStatusResponse,
) -> Result<ProviderSnapshot, (&'static str, String)> {
    let status = response.user_status.ok_or_else(|| {
        (
            "signed_out",
            "Sign in to Antigravity to view quota.".to_owned(),
        )
    })?;
    let now = Utc::now();
    let quotas: Vec<_> = status
        .cascade_model_config_data
        .as_ref()
        .map(|data| {
            data.client_model_configs
                .iter()
                .filter_map(|config| config.quota_info.as_ref())
                .filter_map(|quota| quota_candidate(quota, now))
                .collect()
        })
        .unwrap_or_default();
    let short_window = bottleneck(
        quotas
            .iter()
            .filter(|quota| quota.seconds_until_reset.unwrap_or(0) <= 2 * 86_400)
            .cloned(),
    )
    .map(|quota| usage_window(quota, 5 * 3_600));
    let weekly_window = bottleneck(
        quotas
            .iter()
            .filter(|quota| {
                quota
                    .seconds_until_reset
                    .is_some_and(|seconds| seconds > 2 * 86_400)
            })
            .cloned(),
    )
    .map(|quota| usage_window(quota, 7 * 86_400));
    let plan = plan_name(&status);
    let balance_remaining = prompt_credits(&status);
    if short_window.is_none() && weekly_window.is_none() && balance_remaining.is_none() {
        return Err((
            "unavailable",
            "Antigravity returned no measurable quota data.".into(),
        ));
    }
    Ok(ProviderSnapshot {
        provider: "antigravity".into(),
        display_name: "ANTIGRAVITY".into(),
        plan,
        short_window,
        weekly_window,
        monthly_window: None,
        reset_credits: None,
        reset_credit_expires_at: Vec::new(),
        balance_grants: Vec::new(),
        balance_remaining,
        balance_unit: balance_remaining.map(|_| "credits".into()),
        updated_at: now.to_rfc3339(),
        status: "ok".into(),
        message: None,
    })
}

// Desktop 2.x reports explicit windows per model group. Reset proximity
// is not a window type: a weekly limit may reset in a few minutes.
fn summary_windows(summary: &Value) -> (Option<UsageWindow>, Option<UsageWindow>) {
    let now = Utc::now();
    let mut short = vec![];
    let mut weekly = vec![];
    for group in summary
        .pointer("/response/groups")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        for bucket in group
            .get("buckets")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
        {
            let candidates = match bucket.get("window").and_then(Value::as_str) {
                Some("5h") => &mut short,
                Some("weekly") => &mut weekly,
                _ => continue,
            };
            if bucket.get("disabled").and_then(Value::as_bool) == Some(true) {
                continue;
            }
            let quota = QuotaInfo {
                remaining_fraction: bucket.get("remainingFraction").and_then(Value::as_f64),
                reset_time: bucket
                    .get("resetTime")
                    .and_then(Value::as_str)
                    .map(str::to_owned),
            };
            if let Some(candidate) = quota_candidate(&quota, now) {
                candidates.push(candidate);
            }
        }
    }
    (
        bottleneck(short.into_iter()).map(|q| usage_window(q, 18000)),
        bottleneck(weekly.into_iter()).map(|q| usage_window(q, 604800)),
    )
}

fn failure(status: &str, message: &str) -> ProviderSnapshot {
    ProviderSnapshot::provider_failure("antigravity", "ANTIGRAVITY", status, message)
}

fn summary_snapshot(summary: &Value) -> Option<ProviderSnapshot> {
    let (short, weekly) = summary_windows(summary);
    if short.is_none() && weekly.is_none() {
        return None;
    }
    Some(ProviderSnapshot {
        provider: "antigravity".into(),
        display_name: "ANTIGRAVITY".into(),
        plan: None,
        short_window: short,
        weekly_window: weekly,
        monthly_window: None,
        reset_credits: None,
        reset_credit_expires_at: vec![],
        balance_grants: vec![],
        balance_remaining: None,
        balance_unit: None,
        updated_at: Utc::now().to_rfc3339(),
        status: "ok".into(),
        message: None,
    })
}

fn owned_ports(server: &LocalServer, mut listening: Vec<u16>) -> Vec<u16> {
    listening.retain(|p| *p != 0 && (!server.hub || Some(*p) == server.hinted_port));
    listening.sort_unstable_by_key(|p| (Some(*p) != server.hinted_port, *p));
    listening.dedup();
    listening
}

pub async fn fetch_snapshot() -> Option<ProviderSnapshot> {
    let hubs = tokio::task::spawn_blocking(|| {
        dirs::home_dir()
            .map(|home| read_hubs(&home.join(".gemini/antigravity/daemon")))
            .unwrap_or_default()
    })
    .await
    .unwrap_or_default();
    let mut servers = discover_servers(&hubs).await;
    if servers.is_empty() {
        return is_installed()
            .then(|| failure("unavailable", "Open Antigravity to view its live quota."));
    }
    servers.sort_by_key(|s| std::cmp::Reverse((s.hub, s.hinted_port.is_some(), s.pid)));
    let Ok(client) = reqwest::Client::builder()
        .timeout(REQUEST_TIMEOUT)
        .connect_timeout(Duration::from_secs(1))
        .redirect(reqwest::redirect::Policy::none())
        .no_proxy()
        .danger_accept_invalid_certs(true)
        .build()
    else {
        return Some(failure(
            "unavailable",
            "Antigravity quota connection could not be initialized.",
        ));
    };
    let mut unauthorized = false;
    let mut fallback = None;
    for server in servers.into_iter().take(8) {
        let ports = owned_ports(&server, listening_ports(server.pid).await);
        for port in ports.into_iter().take(8) {
            if server.hub {
                match request_status::<Value>(
                    SUMMARY_PATH,
                    &client,
                    "https",
                    port,
                    &server.csrf_token,
                )
                .await
                {
                    Ok(summary) => {
                        if let Some(mut snapshot) = summary_snapshot(&summary) {
                            // Plan metadata is optional; it must not override explicit buckets.
                            if let Ok(Ok(status)) = timeout(
                                Duration::from_secs(2),
                                request_status::<UserStatusResponse>(
                                    USER_STATUS_PATH,
                                    &client,
                                    "https",
                                    port,
                                    &server.csrf_token,
                                ),
                            )
                            .await
                            {
                                if let Some(status) = status.user_status {
                                    snapshot.plan = plan_name(&status);
                                    snapshot.balance_remaining = prompt_credits(&status);
                                    snapshot.balance_unit =
                                        snapshot.balance_remaining.map(|_| "credits".into());
                                }
                            }
                            return Some(snapshot);
                        }
                        fallback = Some(failure(
                            "unavailable",
                            "Antigravity returned no measurable quota data.",
                        ));
                        continue;
                    }
                    Err(reqwest::StatusCode::UNAUTHORIZED | reqwest::StatusCode::FORBIDDEN) => {
                        unauthorized = true;
                        continue;
                    }
                    Err(reqwest::StatusCode::NOT_FOUND | reqwest::StatusCode::NOT_IMPLEMENTED) => {}
                    Err(_) => continue,
                }
            }
            for protocol in ["https", "http"] {
                if server.hub && protocol == "http" {
                    continue;
                }
                match request_status(
                    USER_STATUS_PATH,
                    &client,
                    protocol,
                    port,
                    &server.csrf_token,
                )
                .await
                {
                    Ok(response) => match parse_snapshot(response) {
                        Ok(snapshot) => return Some(snapshot),
                        Err((status, message)) => {
                            fallback = Some(failure(status, &message));
                            break;
                        }
                    },
                    Err(reqwest::StatusCode::UNAUTHORIZED | reqwest::StatusCode::FORBIDDEN) => {
                        unauthorized = true;
                        break;
                    }
                    Err(_) => {}
                }
            }
        }
    }
    fallback.or_else(|| {
        Some(if unauthorized {
            failure("signed_out", "Sign in to Antigravity to view quota.")
        } else {
            failure(
                "unavailable",
                "Antigravity quota is temporarily unavailable.",
            )
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    #[ignore = "requires signed-in Antigravity desktop with live quota"]
    async fn live_desktop_quota() {
        let snapshot = fetch_snapshot().await.expect("Antigravity not detected");
        assert_eq!(snapshot.status, "ok");
        assert!(snapshot.short_window.is_some() || snapshot.weekly_window.is_some());
        println!(
            "Antigravity live: 5h={}, weekly={}, plan={}",
            snapshot.short_window.is_some(),
            snapshot.weekly_window.is_some(),
            snapshot.plan.is_some()
        );
    }

    #[test]
    fn hub_requires_matching_process_and_owned_https_port() {
        let hubs = [Hub {
            pid: 123,
            https_port: 40500,
            csrf_token: "fixture".into(),
        }];
        assert!(server_candidates(124, "--standalone", &hubs).is_empty());
        let servers = server_candidates(123, "--standalone", &hubs);
        assert!(owned_ports(&servers[0], vec![40499]).is_empty());
        assert_eq!(
            owned_ports(&servers[0], vec![40499, 40500, 40500]),
            vec![40500]
        );
    }

    #[test]
    fn desktop_groups_use_exact_windows_and_independent_minima() {
        let soon = (Utc::now() + chrono::Duration::minutes(15)).to_rfc3339();
        let data = serde_json::json!({"response":{"groups":[{"buckets":[
           {"window":"weekly","remainingFraction":0.21,"resetTime":soon},
           {"window":"5h","remainingFraction":0.9}
        ]},{"buckets":[
           {"window":"weekly","remainingFraction":0.8},
           {"window":"5h","remainingFraction":0.42,"resetTime":"1970-01-01T00:00:00Z"},
           {"window":"weekly","disabled":true,"remainingFraction":0.0},
           {"window":"5h","remainingFraction":-1},
           {"window":"5h","remainingFraction":"bad"}
        ]}]}});
        let snapshot = summary_snapshot(&data).unwrap();
        let short = snapshot.short_window.unwrap();
        assert_eq!(short.remaining_percent, 42.0);
        assert!(short.resets_at.is_none());
        let weekly = snapshot.weekly_window.unwrap();
        assert_eq!(weekly.remaining_percent, 21.0);
        assert_eq!(weekly.resets_at.as_deref(), Some(soon.as_str()));
    }

    #[test]
    fn partial_buckets_and_missing_values_are_not_false_zeroes() {
        let mut data = serde_json::json!({"response":{"groups":[{"buckets":[
            {"window":"weekly"},{"window":"5h","remainingFraction":1.5},{"window":"daily","remainingFraction":0.1}
        ]}]}});
        assert!(summary_snapshot(&data).is_none());
        data["response"]["groups"][0]["buckets"][0]["remainingFraction"] = serde_json::json!(0);
        let snapshot = summary_snapshot(&data).unwrap();
        assert_eq!(snapshot.weekly_window.unwrap().remaining_percent, 0.0);
        assert!(snapshot.short_window.is_none());
    }

    #[test]
    fn extracts_quoted_and_unquoted_server_arguments() {
        let line = r#"server.exe --csrf_token="safe token" --extension_server_port=42100"#;
        let server = server_from_parts(42, line).unwrap();
        assert_eq!(server.csrf_token, "safe token");
        assert_eq!(server.hinted_port, Some(42100));
    }

    #[test]
    fn parses_bottleneck_model_quota_and_plan() {
        let response: UserStatusResponse = serde_json::from_value(serde_json::json!({
            "userStatus": {
                "planStatus": {
                    "availablePromptCredits": 320,
                    "planInfo": {"planName": "Google AI Pro"}
                },
                "cascadeModelConfigData": {
                    "clientModelConfigs": [{
                        "quotaInfo": {
                            "remainingFraction": 0.72,
                            "resetTime": (Utc::now() + chrono::Duration::hours(4)).to_rfc3339()
                        }
                    }, {
                        "quotaInfo": {
                            "remainingFraction": 0.41,
                            "resetTime": (Utc::now() + chrono::Duration::hours(3)).to_rfc3339()
                        }
                    }]
                }
            }
        }))
        .unwrap();
        let snapshot = parse_snapshot(response).unwrap();
        assert_eq!(snapshot.plan.as_deref(), Some("Google AI Pro"));
        assert_eq!(snapshot.balance_remaining, Some(320.0));
        assert_eq!(
            snapshot.short_window.unwrap().remaining_percent.round(),
            41.0
        );
        assert!(snapshot.weekly_window.is_none());
    }

    #[test]
    fn separates_short_and_weekly_quota_windows() {
        let response: UserStatusResponse = serde_json::from_value(serde_json::json!({
            "userStatus": {
                "cascadeModelConfigData": {
                    "clientModelConfigs": [{
                        "quotaInfo": {
                            "remainingFraction": 0.8,
                            "resetTime": (Utc::now() + chrono::Duration::hours(5)).to_rfc3339()
                        }
                    }, {
                        "quotaInfo": {
                            "remainingFraction": 0.6,
                            "resetTime": (Utc::now() + chrono::Duration::days(5)).to_rfc3339()
                        }
                    }]
                }
            }
        }))
        .unwrap();
        let snapshot = parse_snapshot(response).unwrap();
        assert_eq!(
            snapshot.short_window.unwrap().remaining_percent.round(),
            80.0
        );
        assert_eq!(
            snapshot.weekly_window.unwrap().remaining_percent.round(),
            60.0
        );
    }
}
