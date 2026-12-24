//! What the operating system knows about a process: CPU time and peak memory.

use std::io;
use std::time::Duration;

/// What a running process has used so far, all threads included.
#[derive(Clone, Copy, Debug)]
pub struct Usage {
    /// User plus system time.
    pub cpu: Duration,
    /// Instructions and cycles, where the system counts them per process without special rights.
    pub counters: Option<(u64, u64)>,
    /// The most memory that ever belonged to this process alone, in bytes, where known.
    pub peak_footprint: Option<u64>,
}

#[cfg(target_os = "macos")]
pub fn usage(pid: libc::pid_t) -> io::Result<Usage> {
    let mut info = std::mem::MaybeUninit::<libc::rusage_info_v4>::zeroed();
    let mut timebase = mach2::mach_time::mach_timebase_info { numer: 0, denom: 0 };
    // SAFETY: the buffer has the type that this flavour fills in, and timebase is a valid pointer.
    let info = unsafe {
        if libc::proc_pid_rusage(pid, libc::RUSAGE_INFO_V4, info.as_mut_ptr().cast()) != 0 {
            return Err(io::Error::last_os_error());
        }
        mach2::mach_time::mach_timebase_info(&mut timebase);
        info.assume_init()
    };
    // These fields count Mach ticks, not nanoseconds. On Apple silicon one tick is 41.67 ns.
    let ticks = u128::from(info.ri_user_time + info.ri_system_time);
    let nanos = ticks * u128::from(timebase.numer) / u128::from(timebase.denom);
    Ok(Usage {
        cpu: Duration::from_nanos(nanos as u64),
        counters: Some((info.ri_instructions, info.ri_cycles)),
        peak_footprint: Some(info.ri_lifetime_max_phys_footprint),
    })
}

#[cfg(target_os = "linux")]
pub fn usage(pid: libc::pid_t) -> io::Result<Usage> {
    // The first number in schedstat is time on the CPU in nanoseconds. /proc/<pid>/stat only
    // counts in steps of 10 ms. Threads that already ended are missing here.
    let mut nanos = 0;
    for task in std::fs::read_dir(format!("/proc/{pid}/task"))? {
        let text = std::fs::read_to_string(task?.path().join("schedstat"))?;
        nanos += text.split(' ').next().and_then(|n| n.parse::<u64>().ok()).ok_or(io::ErrorKind::InvalidData)?;
    }
    Ok(Usage { cpu: Duration::from_nanos(nanos), counters: None, peak_footprint: None })
}

pub struct Exit {
    /// The exit code, or `None` when a signal ended the process.
    pub code: Option<i32>,
    /// User plus system time over the whole life of the process.
    pub cpu: Duration,
    pub peak_rss: u64,
}

/// Collects a child that has exited. Returns `None` while it is still running.
pub fn try_wait(pid: libc::pid_t) -> io::Result<Option<Exit>> {
    let mut status = 0;
    let mut usage = std::mem::MaybeUninit::<libc::rusage>::zeroed();
    // SAFETY: both pointers are valid, and pid is a child that has not been collected yet.
    let (result, usage) =
        unsafe { (libc::wait4(pid, &mut status, libc::WNOHANG, usage.as_mut_ptr()), usage.assume_init()) };
    match result {
        0 => Ok(None),
        -1 => Err(io::Error::last_os_error()),
        _ => {
            let time = |t: libc::timeval| Duration::new(t.tv_sec as u64, t.tv_usec as u32 * 1000);
            // macOS counts bytes, Linux counts KiB.
            let unit = if cfg!(target_os = "macos") { 1 } else { 1024 };
            Ok(Some(Exit {
                code: libc::WIFEXITED(status).then(|| libc::WEXITSTATUS(status)),
                cpu: time(usage.ru_utime) + time(usage.ru_stime),
                peak_rss: usage.ru_maxrss as u64 * unit,
            }))
        }
    }
}

pub fn kill(pid: libc::pid_t) {
    // SAFETY: pid is a child we started and have not collected, so it cannot have been reused.
    unsafe { libc::kill(pid, libc::SIGKILL) };
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::process::Command;

    /// Reads the CPU time of a busy process in both ways. A wrong unit would be off by 40 times.
    #[test]
    fn live_cpu_time_agrees_with_the_final_one() {
        let mut command = Command::new("/bin/sh");
        command.args(["-c", "i=0; while [ $i -lt 3000000 ]; do i=$((i+1)); done"]);
        let pid = command.spawn().unwrap().id() as libc::pid_t;
        std::thread::sleep(Duration::from_millis(400));
        let live = usage(pid).unwrap().cpu;
        kill(pid);
        let total = loop {
            if let Some(exit) = try_wait(pid).unwrap() {
                break exit.cpu;
            }
        };
        assert!(live > Duration::from_millis(50), "{live:?}");
        assert!(total >= live && total - live < Duration::from_millis(100), "live {live:?}, total {total:?}");
    }
}
