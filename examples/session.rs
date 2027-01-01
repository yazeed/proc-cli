//! Holds a terminal's session for the pty tests (`tests/terminal.rs`,
//! `tests/human_output.rs`) and runs a program in it as the foreground job.
//!
//! portable-pty makes the program it starts the leader of the terminal's
//! session, and when a session leader exits, FreeBSD and NetBSD revoke its
//! terminal: what it wrote that the test had not read yet is gone (a leader
//! that wrote `hello` and exited left nothing to read, 3 runs of 3 on FreeBSD
//! 15.1, where a process that was not the leader left all of it), and a key
//! typed after that fails with EIO (NetBSD). So the tests start this instead,
//! and it does what a shell does: it keeps the session and runs
//! `session <program> [args...]` in a process group of its own, as the
//! terminal's foreground job, so keys, Ctrl+C and a resize reach the job
//! alone.
//!
//! `PROC_TEST_SESSION` names a directory the test owns. When the job ends,
//! this writes `status` there (`exited <code>` or `signaled <number>`) and
//! waits for the test to create `release`, so the test reads everything
//! first; then it ends the way the job did, with the same exit code or by the
//! same signal. `pid` there names the job, for a test that must kill it, and
//! `terminal` says how the terminal was handed to it (see `terminal_record`),
//! for a test whose job could not use the terminal.
//! TERM, INT, HUP, QUIT, USR1 and USR2 sent to this process go to the job.
//!
//! Not proc's own code: it may use the std print macros that `clippy.toml`
//! bans in proc itself.

#![allow(clippy::disallowed_macros)]

#[cfg(unix)]
fn main() {
    unix::main();
}

#[cfg(not(unix))]
fn main() {
    eprintln!("session: Unix only");
    std::process::exit(2);
}

#[cfg(unix)]
mod unix {
    use std::ffi::{CString, OsString};
    use std::os::unix::ffi::OsStrExt;
    use std::path::{Path, PathBuf};
    use std::sync::atomic::{AtomicI32, Ordering};
    use std::time::{Duration, Instant};

    /// Sent on to the job
    const FORWARDED: [libc::c_int; 6] = [
        libc::SIGTERM,
        libc::SIGINT,
        libc::SIGHUP,
        libc::SIGQUIT,
        libc::SIGUSR1,
        libc::SIGUSR2,
    ];

    /// The longest this waits for `release` after the job has ended
    const RELEASE_LIMIT: Duration = Duration::from_secs(60);

    /// The job's PID while it runs, 0 once it has been reaped
    static JOB: AtomicI32 = AtomicI32::new(0);

    /// Each signal this session got (up to `SEEN_MAX`): its number, who sent
    /// it, and the job it went to (0: none, the job had ended). Written to
    /// `forwarded` at the end, so a test that sees the wrong signal end proc
    /// can say where it came from
    const SEEN_MAX: usize = 16;
    static SEEN: AtomicI32 = AtomicI32::new(0);
    static SEEN_SIGNAL: [AtomicI32; SEEN_MAX] = [const { AtomicI32::new(0) }; SEEN_MAX];
    static SEEN_FROM: [AtomicI32; SEEN_MAX] = [const { AtomicI32::new(0) }; SEEN_MAX];
    static SEEN_JOB: [AtomicI32; SEEN_MAX] = [const { AtomicI32::new(0) }; SEEN_MAX];

    extern "C" fn forward(signal: libc::c_int, info: *mut libc::siginfo_t, _: *mut libc::c_void) {
        let job = JOB.load(Ordering::SeqCst);
        let n = SEEN.fetch_add(1, Ordering::SeqCst) as usize;
        if n < SEEN_MAX {
            SEEN_SIGNAL[n].store(signal, Ordering::SeqCst);
            // SAFETY: with SA_SIGINFO the kernel passes a valid siginfo
            SEEN_FROM[n].store(unsafe { (*info).si_pid() }, Ordering::SeqCst);
            SEEN_JOB[n].store(job, Ordering::SeqCst);
        }
        if job > 0 {
            // SAFETY: kill is async-signal-safe; `job` is our unreaped child
            unsafe {
                libc::kill(job, signal);
            }
        }
    }

    pub fn main() {
        let dir = PathBuf::from(
            std::env::var_os("PROC_TEST_SESSION")
                .expect("session: PROC_TEST_SESSION names the session's directory"),
        );
        let argv: Vec<CString> = std::env::args_os()
            .skip(1)
            .map(|arg: OsString| CString::new(arg.as_bytes()).expect("an argument without NUL"))
            .collect();
        assert!(!argv.is_empty(), "usage: session <program> [args...]");

        // Block the forwarded signals until their handlers are in place, so
        // one sent early is held, not taken by the default action
        let mut forwarded = empty_set();
        for signal in FORWARDED {
            // SAFETY: `forwarded` is an initialised set
            unsafe { libc::sigaddset(&mut forwarded, signal) };
        }
        let mut before = empty_set();
        // SAFETY: both sets are initialised
        unsafe { libc::sigprocmask(libc::SIG_BLOCK, &forwarded, &mut before) };

        // The job tells this process how its own setpgid and tcsetpgrp went,
        // just before it starts the program; see `terminal_record`
        let mut report = [0 as libc::c_int; 2];
        // SAFETY: `report` has room for the two descriptors
        if unsafe { libc::pipe(report.as_mut_ptr()) } != 0 {
            panic!("session: pipe: {}", std::io::Error::last_os_error());
        }
        let [from_job, to_session] = report;

        // SAFETY: this program has one thread here, so the child may run any code
        let job = unsafe { libc::fork() };
        if job < 0 {
            panic!("session: fork: {}", std::io::Error::last_os_error());
        }
        if job == 0 {
            // SAFETY: our copy of the pipe's reading end, unused in the job
            unsafe { libc::close(from_job) };
            run_job(&argv, &before, to_session);
        }
        // SAFETY: the job's end of the pipe; ours is `from_job`
        unsafe { libc::close(to_session) };

        // As a shell does, from both sides, so neither waits on the other.
        // Taking the terminal from the background would stop this process, so
        // SIGTTOU is ignored here (the job's handlers are its own after exec).
        // SAFETY: plain calls on our own child and our own terminal (stdin)
        let ours = unsafe {
            let joined = outcome(libc::setpgid(job, job));
            libc::signal(libc::SIGTTOU, libc::SIG_IGN);
            (joined, outcome(libc::tcsetpgrp(0, job)))
        };
        write_atomically(&dir.join("terminal"), &terminal_record(job, ours, from_job));
        JOB.store(job, Ordering::SeqCst);
        for signal in FORWARDED {
            // SAFETY: `forward` only stores into atomics and calls kill, which
            // is async-signal-safe
            unsafe {
                let mut action: libc::sigaction = std::mem::zeroed();
                action.sa_sigaction = forward
                    as extern "C" fn(libc::c_int, *mut libc::siginfo_t, *mut libc::c_void)
                    as libc::sighandler_t;
                action.sa_flags = libc::SA_RESTART | libc::SA_SIGINFO;
                libc::sigemptyset(&mut action.sa_mask);
                libc::sigaction(signal, &action, std::ptr::null_mut());
            }
        }
        // SAFETY: restores the mask saved above
        unsafe { libc::sigprocmask(libc::SIG_SETMASK, &before, std::ptr::null_mut()) };
        write_atomically(&dir.join("pid"), &job.to_string());

        let status = loop {
            let mut status = 0;
            // SAFETY: waits for our own child
            if unsafe { libc::waitpid(job, &mut status, 0) } == job {
                break status;
            }
            let error = std::io::Error::last_os_error();
            assert_eq!(
                error.kind(),
                std::io::ErrorKind::Interrupted,
                "session: waitpid: {error}"
            );
        };
        JOB.store(0, Ordering::SeqCst);

        let ended = if libc::WIFSIGNALED(status) {
            format!("signaled {}", libc::WTERMSIG(status))
        } else {
            format!("exited {}", libc::WEXITSTATUS(status))
        };
        write_atomically(&dir.join("status"), &ended);

        let release = dir.join("release");
        let until = Instant::now() + RELEASE_LIMIT;
        while !release.exists() && Instant::now() < until {
            std::thread::sleep(Duration::from_millis(5));
        }

        write_atomically(&dir.join("forwarded"), &seen());
        if libc::WIFSIGNALED(status) {
            end_by(libc::WTERMSIG(status));
        }
        std::process::exit(libc::WEXITSTATUS(status));
    }

    /// The child: a process group of its own, the terminal's foreground, the
    /// signal mask it was born with, then the program
    fn run_job(argv: &[CString], mask: &libc::sigset_t, to_session: libc::c_int) -> ! {
        // SAFETY: plain calls in the freshly forked child, before exec; the
        // report is two ints written to our end of the pipe, then closed
        unsafe {
            let joined = outcome(libc::setpgid(0, 0));
            // the child is in the background until the terminal is its
            let mut ttou = empty_set();
            libc::sigaddset(&mut ttou, libc::SIGTTOU);
            libc::sigprocmask(libc::SIG_BLOCK, &ttou, std::ptr::null_mut());
            let took = outcome(libc::tcsetpgrp(0, libc::getpid()));
            libc::sigprocmask(libc::SIG_SETMASK, mask, std::ptr::null_mut());
            let report = [joined, took];
            libc::write(
                to_session,
                report.as_ptr().cast(),
                std::mem::size_of_val(&report),
            );
            libc::close(to_session);

            let mut pointers: Vec<*const libc::c_char> =
                argv.iter().map(|arg| arg.as_ptr()).collect();
            pointers.push(std::ptr::null());
            libc::execvp(pointers[0], pointers.as_ptr());
        }
        eprintln!(
            "session: cannot run {:?}: {}",
            argv[0],
            std::io::Error::last_os_error()
        );
        // SAFETY: ends the child without running the parent's exit handlers
        unsafe { libc::_exit(127) }
    }

    /// End by `signal`, as the job did, without leaving a core file
    fn end_by(signal: libc::c_int) -> ! {
        // SAFETY: plain calls on this process alone
        unsafe {
            let none = libc::rlimit {
                rlim_cur: 0,
                rlim_max: 0,
            };
            libc::setrlimit(libc::RLIMIT_CORE, &none);
            libc::signal(signal, libc::SIG_DFL);
            let mut only = empty_set();
            libc::sigaddset(&mut only, signal);
            libc::sigprocmask(libc::SIG_UNBLOCK, &only, std::ptr::null_mut());
            libc::kill(libc::getpid(), signal);
        }
        std::process::exit(128 + signal);
    }

    /// 0 for a call that returned 0, else the errno it left (no allocation:
    /// the job calls this between fork and exec)
    fn outcome(result: libc::c_int) -> libc::c_int {
        if result == 0 {
            0
        } else {
            std::io::Error::last_os_error().raw_os_error().unwrap_or(-1)
        }
    }

    /// How the terminal was handed to the job, one line, for a test whose
    /// job could not use the terminal: the job's own `setpgid` and
    /// `tcsetpgrp` (read from `from_job`, which is closed), this process's
    /// two, then who holds the terminal once both have run. Each outcome is
    /// `ok` or `errno N`; `no report` means the job ended before it wrote one.
    /// `job 4830 pgrp 4830 sid 4821, foreground 4830` is a job that has the
    /// terminal.
    fn terminal_record(
        job: libc::pid_t,
        ours: (libc::c_int, libc::c_int),
        from_job: libc::c_int,
    ) -> String {
        let said = |errno: libc::c_int| match errno {
            0 => "ok".to_string(),
            n => format!("errno {n}"),
        };
        let mut report = [0 as libc::c_int; 2];
        let size = std::mem::size_of_val(&report);
        // SAFETY: reads at most `size` bytes into `report`, then closes our end
        let got = unsafe {
            let got = libc::read(from_job, report.as_mut_ptr().cast(), size);
            libc::close(from_job);
            got
        };
        let theirs = if got == size as isize {
            format!(
                "job: setpgid {}, tcsetpgrp {}",
                said(report[0]),
                said(report[1])
            )
        } else {
            "job: no report".to_string()
        };
        // SAFETY: plain queries about our own child and our own terminal
        let (pgrp, sid, foreground) =
            unsafe { (libc::getpgid(job), libc::getsid(job), libc::tcgetpgrp(0)) };
        format!(
            "{theirs}; session: setpgid {}, tcsetpgrp {}; \
             job {job} pgrp {pgrp} sid {sid}, foreground {foreground}\n",
            said(ours.0),
            said(ours.1)
        )
    }

    fn empty_set() -> libc::sigset_t {
        // SAFETY: sigemptyset initialises the whole set
        unsafe {
            let mut set: libc::sigset_t = std::mem::zeroed();
            libc::sigemptyset(&mut set);
            set
        }
    }

    /// Written whole or not at all, so the test never reads half a file
    /// The signals this session got, one line each:
    /// `signal 15 from 4821 to job 4830` (`to job 0`: it had ended)
    fn seen() -> String {
        (0..(SEEN.load(Ordering::SeqCst) as usize).min(SEEN_MAX))
            .map(|n| {
                format!(
                    "signal {} from {} to job {}\n",
                    SEEN_SIGNAL[n].load(Ordering::SeqCst),
                    SEEN_FROM[n].load(Ordering::SeqCst),
                    SEEN_JOB[n].load(Ordering::SeqCst)
                )
            })
            .collect()
    }

    fn write_atomically(path: &Path, text: &str) {
        let partial = path.with_extension("partial");
        std::fs::write(&partial, text).expect("session: write in the session's directory");
        std::fs::rename(&partial, path).expect("session: rename in the session's directory");
    }
}
