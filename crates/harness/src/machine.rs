//! Describes the machine, and warns about conditions that spoil measurements.

use std::process::Command;

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Machine {
    pub model: String,
    pub cpu: String,
    pub cores: usize,
    pub memory_gb: u64,
    pub os: String,
    pub rustc: String,
    pub commit: String,
    /// Changes in the working tree that the commit does not show.
    pub uncommitted_changes: bool,
    /// Hash of the exact dependency versions.
    pub lockfile: String,
    pub build: String,
    pub opentui_native: String,
}

/// The trimmed output, or an empty string when the command is missing or fails.
fn run(program: &str, args: &[&str]) -> String {
    match Command::new(program).args(args).output() {
        Ok(output) if output.status.success() => String::from_utf8_lossy(&output.stdout).trim().to_owned(),
        _ => String::new(),
    }
}

fn sysctl(name: &str) -> String {
    run("/usr/sbin/sysctl", &["-n", name])
}

fn read(path: &str) -> String {
    std::fs::read_to_string(path).unwrap_or_default().trim().to_owned()
}

/// The value of the first `name: value` or `name = value` line of a Linux information file.
fn field(text: &str, name: &str) -> String {
    let line = text.lines().find(|line| line.starts_with(name)).unwrap_or_default();
    line.split_once([':', '=']).map_or("", |(_, value)| value).trim().trim_matches('"').to_owned()
}

/// Must match `[profile.release]` in Cargo.toml.
const BUILD: &str = "opt-level 3, fat LTO, 1 codegen unit, default CPU, system allocator, default features";

fn opentui_native() -> String {
    let folder = std::env::var("OPENTUI_LIB_DIR").unwrap_or("vendor/opentui-native".into());
    let hash = run("git", &["hash-object", "--no-filters", &format!("{folder}/libopentui.a")]);
    format!("version 0.9.19, libopentui.a git hash {}", &hash[..hash.len().min(12)])
}

impl Machine {
    pub fn detect() -> Machine {
        let (model, cpu, memory, os);
        if cfg!(target_os = "macos") {
            model = sysctl("hw.model");
            cpu = sysctl("machdep.cpu.brand_string");
            memory = sysctl("hw.memsize").parse::<u64>().unwrap_or(0) >> 30;
            os = format!("macOS {}", run("/usr/bin/sw_vers", &["-productVersion"]));
        } else {
            model = read("/sys/devices/virtual/dmi/id/product_name");
            cpu = field(&read("/proc/cpuinfo"), "model name");
            let kib = field(&read("/proc/meminfo"), "MemTotal");
            memory = kib.trim_end_matches(" kB").parse::<u64>().unwrap_or(0) >> 20;
            os = format!("{}, Linux {}", field(&read("/etc/os-release"), "PRETTY_NAME"), run("uname", &["-r"]));
        }
        Machine {
            model,
            cpu,
            cores: std::thread::available_parallelism().map_or(0, usize::from),
            memory_gb: memory,
            os,
            rustc: run("rustc", &["--version"]),
            commit: run("git", &["rev-parse", "--short", "HEAD"]),
            uncommitted_changes: !run("git", &["status", "--porcelain"]).is_empty(),
            lockfile: run("git", &["hash-object", "Cargo.lock"]).chars().take(12).collect(),
            build: BUILD.to_owned(),
            opentui_native: opentui_native(),
        }
    }
}

/// Things to fix before trusting a run.
pub fn warnings() -> Vec<String> {
    let mut warnings = Vec::new();
    if cfg!(target_os = "macos") {
        let power = run("/usr/bin/pmset", &["-g", "batt"]);
        if power.contains("Battery Power") {
            warnings.push("running on battery; plug the machine in".to_owned());
        }
        let low_power = run("/usr/bin/pmset", &["-g"]);
        if low_power.lines().any(|line| line.trim_start().starts_with("lowpowermode") && line.trim_end().ends_with('1'))
        {
            warnings.push("Low Power Mode is on".to_owned());
        }
    } else {
        let governor = read("/sys/devices/system/cpu/cpu0/cpufreq/scaling_governor");
        if governor != "performance" {
            warnings.push(format!("CPU governor is {governor:?}, not \"performance\""));
        }
    }
    let mut load = [0.0];
    // SAFETY: the buffer has room for the one value asked for.
    let known = unsafe { libc::getloadavg(load.as_mut_ptr(), 1) } == 1;
    let cores = std::thread::available_parallelism().map_or(1, usize::from) as f64;
    if known && load[0] > cores / 4.0 {
        warnings.push(format!("the machine is busy (load {:.1}); close other programs", load[0]));
    }
    warnings
}

#[cfg(test)]
mod tests {
    use super::field;

    #[test]
    fn reads_linux_files() {
        assert_eq!(field("processor\t: 0\nmodel name\t: Fast CPU\n", "model name"), "Fast CPU");
        assert_eq!(field("NAME=x\nPRETTY_NAME=\"Debian 13\"\n", "PRETTY_NAME"), "Debian 13");
        assert_eq!(field("", "MemTotal"), "");
    }
}
