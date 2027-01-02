//! Port discovery and management
//!
//! Provides cross-platform utilities for discovering which processes
//! are listening on network ports.

use crate::core::Process;
// the socket-table parsers and the Linux comm read escape names; Windows
// takes its names from the process list instead
#[cfg(any(not(windows), test))]
use crate::core::escape_control;
use crate::error::{ProcError, Result};
use serde::{Deserialize, Serialize};
#[cfg(target_os = "linux")]
use std::path::{Path, PathBuf};
// lsof on macOS, sockstat on FreeBSD and NetBSD, netstat on Windows; Linux
// reads /proc instead
#[cfg(not(target_os = "linux"))]
use std::process::Command;

/// Why proc found no holder of a port that may be in use
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unseen {
    /// Something listens on the port (the system's table of every socket
    /// lists it), and its holder is another user's process, whose sockets
    /// proc can't trace to a process unless it runs as root
    OtherUser,
    /// This system hides other users' sockets from everyone but root, through
    /// the setting named (`security.bsd.see_other_uids=0` on FreeBSD,
    /// `security.curtain=1` on NetBSD), so proc can't tell whether anything
    /// listens on the port
    Hidden(&'static str),
}

/// A port whose holder proc can't see, and why
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UnseenPort {
    /// The port
    pub port: u16,
    /// Why proc can't see its holder
    pub why: Unseen,
}

impl std::fmt::Display for UnseenPort {
    /// What proc knows about the port, in one line
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.why {
            Unseen::OtherUser => write!(
                f,
                "Port {} is in use, but proc can't see which process holds it: it belongs to another user",
                self.port
            ),
            Unseen::Hidden(setting) => write!(
                f,
                "proc can't tell whether port {} is in use: this system hides other users' sockets ({setting})",
                self.port
            ),
        }
    }
}

/// Network protocol
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Protocol {
    /// Transmission Control Protocol - reliable, ordered delivery
    Tcp,
    /// User Datagram Protocol - fast, connectionless delivery
    Udp,
}

/// Whether a listening port is reachable from the network
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Exposure {
    /// Bound to loopback only: this machine only
    Local,
    /// Bound to every address, or to one that is not loopback
    Exposed,
}

/// Information about a listening port
#[derive(Debug, Clone, Deserialize)]
pub struct PortInfo {
    /// Port number
    pub port: u16,
    /// Protocol (TCP/UDP)
    pub protocol: Protocol,
    /// Process ID using this port
    pub pid: u32,
    /// Process name
    pub process_name: String,
    /// Bind address (e.g., "0.0.0.0", "127.0.0.1", "::")
    #[serde(skip_serializing_if = "Option::is_none")]
    pub address: Option<String>,
}

/// One reading of the operating system's socket tables, which the list of
/// listening ports and the connections to them are both derived from, so a
/// command that shows both reads the tables once. The reading is the costly
/// part: every `/proc/<pid>/fd` on Linux, two `netstat` runs on Windows. macOS
/// and the BSDs list with a command of their own, and their reading is empty.
#[derive(Debug, Clone, Default)]
pub(crate) struct SocketTables {
    /// The text of /proc/net/tcp and tcp6, with whether it is the IPv6 table
    #[cfg(target_os = "linux")]
    pub(crate) net: Vec<(String, bool)>,
    /// The processes that have each socket (by inode) open
    #[cfg(target_os = "linux")]
    pub(crate) owners: std::collections::HashMap<u64, Vec<u32>>,
    /// Where the processes are read (/proc)
    #[cfg(target_os = "linux")]
    pub(crate) procs: PathBuf,
    /// What `netstat -ano` printed for IPv4 and for IPv6
    #[cfg(target_os = "windows")]
    pub(crate) netstat: [String; 2],
}

impl SocketTables {
    /// Reads the tables of this machine
    pub(crate) fn read() -> Result<Self> {
        #[cfg(target_os = "linux")]
        return Self::read_linux(Path::new("/proc/net"), Path::new("/proc"));
        #[cfg(target_os = "windows")]
        return Ok(Self {
            netstat: PortInfo::netstat_tables()?,
        });
        #[cfg(not(any(target_os = "linux", target_os = "windows")))]
        Ok(Self::default())
    }

    /// The tables under `net` (/proc/net) and the owners of their sockets under
    /// `procs` (/proc). Owners are looked up for every socket, whatever its
    /// state, in the one walk of /proc/<pid>/fd.
    #[cfg(target_os = "linux")]
    pub(crate) fn read_linux(net: &Path, procs: &Path) -> Result<Self> {
        let net = PortInfo::proc_net_tables(net)?;
        // a socket no process owns (TIME_WAIT) has inode 0, and no fd links to it
        let wanted: std::collections::HashSet<u64> = net
            .iter()
            .flat_map(|(text, _)| {
                text.lines()
                    .skip(1)
                    .filter_map(|line| line.split_whitespace().nth(9)?.parse().ok())
            })
            .filter(|inode| *inode != 0)
            .collect();
        let owners = PortInfo::socket_owners(&wanted, procs);
        Ok(Self {
            net,
            owners,
            procs: procs.to_path_buf(),
        })
    }
}

/// The listening ports of one lookup with the socket tables they came from, so
/// the connections to them are derived from the same reading. `tables` is
/// `None` for a listing made some other way, and the connections are then read
/// on their own.
#[derive(Debug, Clone)]
pub(crate) struct SocketReading {
    pub(crate) ports: Vec<PortInfo>,
    pub(crate) tables: Option<SocketTables>,
}

impl SocketReading {
    /// Reads the tables once and lists the listening ports in them
    pub(crate) fn read() -> Result<Self> {
        let tables = SocketTables::read()?;
        Ok(Self {
            ports: PortInfo::listening_in(&tables)?,
            tables: Some(tables),
        })
    }

    /// A listing with no tables behind it
    #[cfg(test)]
    pub(crate) fn of(ports: Vec<PortInfo>) -> Self {
        Self {
            ports,
            tables: None,
        }
    }
}

impl PortInfo {
    /// Get all listening ports on the system, port ascending and, for one port,
    /// PID ascending. The system lists them in its own order (lsof's on macOS,
    /// the kernel's socket table on Linux, netstat's on Windows), so the order
    /// is fixed here once for everything that reads ports: a process's ports are
    /// ascending in `on`, `for` and `why`, and the holders of a port are by PID.
    pub fn get_all_listening() -> Result<Vec<PortInfo>> {
        Self::listening_in(&SocketTables::read()?)
    }

    /// The listening ports in one reading of the socket tables, in the order
    /// [`get_all_listening`](Self::get_all_listening) gives. Reading the tables
    /// is the costly part (two `netstat` runs on Windows, every
    /// `/proc/<pid>/fd` on Linux), so a command that needs the connections too
    /// reads them once and derives both from it.
    pub(crate) fn listening_in(tables: &SocketTables) -> Result<Vec<PortInfo>> {
        #[cfg(target_os = "macos")]
        let mut ports = Self::get_listening_macos()?;
        #[cfg(target_os = "linux")]
        let mut ports = Self::listening_linux(tables);
        // netstat gives one row per socket: a process on `0.0.0.0` and `[::]`
        // is one entry, as on the other systems
        #[cfg(target_os = "windows")]
        let mut ports = one_per_port_and_process(Self::parse_netstat_output(
            &[&tables.netstat[0], &tables.netstat[1]],
            |_| None,
        ));
        #[cfg(any(target_os = "freebsd", target_os = "netbsd"))]
        let mut ports = Self::get_listening_bsd()?;
        // macOS and the BSDs list with their own command, not from the tables
        #[cfg(not(any(target_os = "linux", target_os = "windows")))]
        let _ = tables;
        // One name per process, whatever the socket table calls it
        let pids: Vec<u32> = ports.iter().map(|p| p.pid).collect();
        name_as_processes(&mut ports, &crate::core::process::names_by_pid(&pids));
        ports.sort_by_key(|p| (p.port, p.pid));
        Ok(ports)
    }

    /// Every process listening on a port, each once, PID ascending (empty when
    /// nothing listens). One port number can be held by several processes:
    /// `127.0.0.1` and `[::1]` are different sockets.
    pub fn holders_of(port: u16) -> Result<Vec<PortInfo>> {
        Ok(holders_in(Self::get_all_listening()?, port))
    }

    /// [`holders_of`](Self::holders_of), but a port with no holder proc can
    /// see while one may be there is an error, [`ProcError::PortUnseen`], not
    /// an empty list: an empty list says nobody holds the port, and proc can't
    /// back that
    pub fn holders_seen(port: u16) -> Result<Vec<PortInfo>> {
        visible_holders(port, Self::holders_of(port)?, Self::unseen)
    }

    /// Why `port` may have a holder proc can't see, asked once no holder was
    /// found; `None` when nothing does as far as proc can tell. A listening
    /// socket proc found no holder for is another user's process's (Linux and
    /// macOS, whose tables list every socket); on a BSD that hides other users'
    /// sockets (FreeBSD's `security.bsd.see_other_uids=0`, NetBSD's
    /// `security.curtain=1`), proc can't tell. Windows lists every
    /// socket with its process, so there it is always `None`
    pub fn unseen(port: u16) -> Option<Unseen> {
        unseen_reading(listening_everyone)(port)
    }

    /// [`PortInfo::unseen`] for each of several ports: the system's table of
    /// every socket is read once, when the first port asks (macOS runs
    /// `netstat` for it), not once for each
    pub fn unseen_reader() -> impl FnMut(u16) -> Option<Unseen> {
        unseen_reading(listening_everyone)
    }

    /// The ports something listens on that proc found no holder for, because
    /// their holders are other users' processes; `visible` is every listener
    /// proc found. Ascending. `None` where proc has no table of every socket
    /// to ask (Windows, the BSDs)
    pub fn listening_unseen(visible: &[PortInfo]) -> Option<Vec<u16>> {
        listening_everyone().map(|all| unseen_among(all, visible))
    }

    /// Get the full process info for this port's process
    pub fn get_process(&self) -> Result<Option<Process>> {
        Process::find_by_pid(self.pid)
    }

    /// FreeBSD and NetBSD: `sockstat`, in the base system of both, lists the
    /// listening sockets with the process that holds each one. NetBSD's has no
    /// `-P` (protocol) option, so its UDP rows are dropped by the parser, and
    /// needs `-n` for numeric addresses
    #[cfg(any(target_os = "freebsd", target_os = "netbsd"))]
    fn get_listening_bsd() -> Result<Vec<PortInfo>> {
        #[cfg(target_os = "freebsd")]
        let args = ["-4", "-6", "-l", "-P", "tcp"];
        #[cfg(target_os = "netbsd")]
        let args = ["-4", "-6", "-l", "-n"];
        let output = crate::ui::interrupt::unblocked_in_child(&mut Command::new("sockstat"))
            .args(args)
            .output()
            .map_err(|e| ProcError::SystemError(format!("Failed to run sockstat: {}", e)))?;

        // sockstat cuts names short (FreeBSD keeps 10 characters);
        // `get_all_listening` names each holder as the process list does
        Ok(Self::parse_sockstat_output(
            &String::from_utf8_lossy(&output.stdout),
            cfg!(target_os = "netbsd"),
        ))
    }

    /// The listening TCP ports in sockstat's output, one entry per port and
    /// process. `dotted`: the address and port are joined with a dot
    /// (`127.0.0.1.8080`, NetBSD) rather than a colon (`127.0.0.1:8080`,
    /// FreeBSD). Compiled on other systems for the tests only
    #[cfg(any(target_os = "freebsd", target_os = "netbsd", test))]
    fn parse_sockstat_output(stdout: &str, dotted: bool) -> Vec<PortInfo> {
        one_per_port_and_process(
            stdout
                .lines()
                .filter_map(|line| Self::parse_sockstat_line(line, dotted)),
        )
    }

    /// One sockstat row: `USER COMMAND PID FD PROTO LOCAL FOREIGN`. Read from
    /// the right, so a command name with a space in it stays whole; the header
    /// and anything that isn't a listening TCP socket give `None`
    #[cfg(any(target_os = "freebsd", target_os = "netbsd", test))]
    fn parse_sockstat_line(line: &str, dotted: bool) -> Option<PortInfo> {
        let parts: Vec<&str> = line.split_whitespace().collect();
        let n = parts.len();
        if n < 7 {
            return None;
        }
        let (proto, local, foreign) = (parts[n - 3], parts[n - 2], parts[n - 1]);
        if !proto.starts_with("tcp") || !foreign.starts_with('*') {
            return None;
        }
        let pid: u32 = parts[n - 5].parse().ok()?;
        let process_name = escape_control(&parts[1..n - 5].join(" ")).into_owned();
        let (address, port) = if dotted {
            let (host, port) = local.rsplit_once('.')?;
            split_listen_address(&format!("{host}:{port}"))?
        } else {
            split_listen_address(local)?
        };
        Some(PortInfo {
            port,
            protocol: Protocol::Tcp,
            pid,
            process_name,
            address: Some(address),
        })
    }

    #[cfg(target_os = "macos")]
    fn get_listening_macos() -> Result<Vec<PortInfo>> {
        // Use lsof on macOS - only TCP LISTEN sockets. `+c 0` prints the whole
        // command name; by default lsof cuts it to 9 characters
        let mut lsof = Command::new("lsof");
        crate::ui::interrupt::unblocked_in_child(&mut lsof).args([
            "+c",
            "0",
            "-iTCP",
            "-sTCP:LISTEN",
            "-P",
            "-n",
        ]);
        let output = crate::core::process::output_of(&mut lsof, "lsof")?;

        Ok(Self::parse_lsof_output(&String::from_utf8_lossy(
            &output.stdout,
        )))
    }

    /// The listening ports in lsof's output, one entry per port and process
    /// (compiled on other systems for the tests only)
    #[cfg(any(target_os = "macos", test))]
    fn parse_lsof_output(stdout: &str) -> Vec<PortInfo> {
        // the first line is the header
        one_per_port_and_process(stdout.lines().skip(1).filter_map(Self::parse_lsof_line))
    }

    /// lsof writes characters it can't print in a column, spaces included, as
    /// \xNN, so "Activity Monitor" arrives as "Activity\x20Monitor".
    ///
    /// Only printable ASCII is decoded. Control characters stay escaped, so a
    /// process name can't send escape sequences to the terminal, and the name is
    /// read as bytes, so a "\x" before a multi-byte character can't panic.
    #[cfg(any(target_os = "macos", test))]
    pub(crate) fn unescape_lsof(name: &str) -> String {
        fn hex(b: u8) -> Option<u8> {
            (b as char).to_digit(16).map(|d| d as u8)
        }
        let bytes = name.as_bytes();
        let mut out = Vec::with_capacity(bytes.len());
        let mut i = 0;
        while i < bytes.len() {
            if let [b'\\', b'x', hi, lo, ..] = bytes[i..] {
                if let (Some(hi), Some(lo)) = (hex(hi), hex(lo)) {
                    let decoded = hi << 4 | lo;
                    if (0x20..=0x7e).contains(&decoded) {
                        out.push(decoded);
                        i += 4;
                        continue;
                    }
                }
            }
            out.push(bytes[i]);
            i += 1;
        }
        String::from_utf8_lossy(&out).into_owned()
    }

    #[cfg(any(target_os = "macos", test))]
    fn parse_lsof_line(line: &str) -> Option<PortInfo> {
        // lsof output format:
        // COMMAND  PID USER  FD  TYPE  DEVICE  SIZE/OFF  NODE  NAME
        // rapportd 643 dev   8u  IPv4  0x...   0t0       TCP   *:52633 (LISTEN)
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() < 9 {
            return None;
        }

        let process_name = escape_control(&Self::unescape_lsof(parts[0])).into_owned();
        let pid: u32 = parts[1].parse().ok()?;

        // Find the NAME column - it's after the NODE (TCP/UDP) column
        // The NAME looks like "*:3000" or "127.0.0.1:8080" or "*:52633 (LISTEN)"
        // Find the column that contains a colon and looks like an address:port
        let name_col = parts.iter().skip(8).find(|p| p.contains(':'))?;

        // Remove any trailing state like "(LISTEN)" by taking just the address:port part
        let addr_port =
            name_col.trim_end_matches(|c: char| c == ')' || c.is_alphabetic() || c == '(');

        let (address, port) = split_listen_address(addr_port)?;

        Some(PortInfo {
            port,
            protocol: Protocol::Tcp,
            pid,
            process_name,
            address: Some(address),
        })
    }

    /// Linux: the kernel's socket tables, as `ss` reads them, so nothing needs to
    /// be installed. Listening sockets come from /proc/net/tcp and tcp6, and
    /// each socket's holders are all the processes with that socket open in
    /// /proc/<pid>/fd (a master and its workers share one).
    /// Sockets of other users' processes have no visible owner without root, so
    /// they are left out, as with `ss -p`.
    #[cfg(target_os = "linux")]
    fn listening_linux(tables: &SocketTables) -> Vec<PortInfo> {
        let procs = tables.procs.as_path();
        let mut sockets = Vec::new();
        for (text, v6) in &tables.net {
            sockets.extend(
                text.lines()
                    .skip(1)
                    .filter_map(|line| Self::parse_proc_net_line(line, *v6)),
            );
        }
        let owners = &tables.owners;

        let mut ports: Vec<PortInfo> = Vec::new();
        let mut index: std::collections::HashMap<(u16, u32), usize> =
            std::collections::HashMap::new();
        for (inode, port, address) in sockets {
            let Some(pids) = owners.get(&inode) else {
                continue;
            };
            // every process with the socket open holds the port (a master and
            // its forked workers share one listen socket)
            for &pid in pids {
                // Same port on IPv4 and IPv6 is listed once, as on macOS, with
                // the address that reaches furthest (see `PortInfo::widen`)
                if let Some(&i) = index.get(&(port, pid)) {
                    let listed: &mut PortInfo = &mut ports[i];
                    listed.widen(Some(address.clone()));
                    continue;
                }
                index.insert((port, pid), ports.len());
                // any process can set its own comm (prctl), escape sequences included
                let process_name = std::fs::read_to_string(procs.join(format!("{pid}/comm")))
                    .map(|name| {
                        let name = name.strip_suffix('\n').unwrap_or(&name);
                        escape_control(name).into_owned()
                    })
                    .unwrap_or_else(|_| "unknown".to_string());
                ports.push(PortInfo {
                    port,
                    protocol: Protocol::Tcp,
                    pid,
                    process_name,
                    address: Some(address.clone()),
                });
            }
        }
        ports
    }

    /// [`listening_linux`](Self::listening_linux) on the tables under `net`
    /// (/proc/net) and the processes under `procs` (/proc)
    #[cfg(all(target_os = "linux", test))]
    fn listening_from(net: &Path, procs: &Path) -> Result<Vec<PortInfo>> {
        Ok(Self::listening_linux(&SocketTables::read_linux(
            net, procs,
        )?))
    }

    /// The text of /proc/net/tcp and tcp6 (in `net`), each with whether it is
    /// the IPv6 table. An error when neither can be read; tcp6 is missing when
    /// IPv6 is disabled
    #[cfg(target_os = "linux")]
    pub(crate) fn proc_net_tables(net: &Path) -> Result<Vec<(String, bool)>> {
        let mut tables = Vec::new();
        for (table, v6) in [("tcp", false), ("tcp6", true)] {
            if let Ok(text) = std::fs::read_to_string(net.join(table)) {
                tables.push((text, v6));
            }
        }
        if tables.is_empty() {
            return Err(ProcError::SystemError(
                "Can't read /proc/net/tcp to look up ports".to_string(),
            ));
        }
        Ok(tables)
    }

    /// Parse a line of /proc/net/tcp or tcp6 into (socket inode, port, address),
    /// keeping only listening sockets. Addresses are hex in the kernel's byte
    /// order: 0100007F:1F90 is 127.0.0.1:8080.
    #[cfg(any(target_os = "linux", test))]
    fn parse_proc_net_line(line: &str, v6: bool) -> Option<(u64, u16, String)> {
        const LISTEN: &str = "0A";
        let fields: Vec<&str> = line.split_whitespace().collect();
        let (local, state, inode) = (fields.get(1)?, fields.get(3)?, fields.get(9)?);
        if *state != LISTEN {
            return None;
        }
        let inode: u64 = inode.parse().ok()?;
        let (address, port) = Self::parse_proc_net_endpoint(local, v6)?;
        Some((inode, port, address))
    }

    /// An `ADDRESS:PORT` pair of /proc/net/tcp or tcp6, both in hex, as
    /// (address, port). The kernel prints each 32-bit word of the address as a
    /// number in host byte order, so 0100007F:1F90 is 127.0.0.1:8080. An
    /// address of the wrong length for its table gives `None`
    #[cfg(any(target_os = "linux", test))]
    pub(crate) fn parse_proc_net_endpoint(endpoint: &str, v6: bool) -> Option<(String, u16)> {
        let (addr_hex, port_hex) = endpoint.split_once(':')?;
        let port = u16::from_str_radix(port_hex, 16).ok()?;

        // Each 32-bit word is printed as a number in host byte order
        let word = |i: usize| -> Option<[u8; 4]> {
            let hex = addr_hex.get(i * 8..i * 8 + 8)?;
            Some(u32::from_str_radix(hex, 16).ok()?.to_ne_bytes())
        };
        let address = if v6 {
            if addr_hex.len() != 32 {
                return None;
            }
            let mut bytes = [0u8; 16];
            for i in 0..4 {
                bytes[i * 4..i * 4 + 4].copy_from_slice(&word(i)?);
            }
            std::net::Ipv6Addr::from(bytes).to_string()
        } else {
            if addr_hex.len() != 8 {
                return None;
            }
            std::net::Ipv4Addr::from(word(0)?).to_string()
        };
        Some((address, port))
    }

    /// Map socket inodes to the PIDs that have them open, by reading the
    /// "socket:[inode]" links in /proc/<pid>/fd. Unreadable processes are skipped.
    #[cfg(target_os = "linux")]
    pub(crate) fn socket_owners(
        wanted: &std::collections::HashSet<u64>,
        procs: &Path,
    ) -> std::collections::HashMap<u64, Vec<u32>> {
        let mut owners = std::collections::HashMap::new();
        let Ok(procs) = std::fs::read_dir(procs) else {
            return owners;
        };
        for entry in procs.flatten() {
            let Some(pid) = entry
                .file_name()
                .to_str()
                .and_then(|s| s.parse::<u32>().ok())
            else {
                continue;
            };
            let Ok(fds) = std::fs::read_dir(entry.path().join("fd")) else {
                continue;
            };
            for fd in fds.flatten() {
                let Ok(target) = std::fs::read_link(fd.path()) else {
                    continue;
                };
                let inode = target
                    .to_str()
                    .and_then(|t| t.strip_prefix("socket:["))
                    .and_then(|t| t.strip_suffix(']'))
                    .and_then(|t| t.parse::<u64>().ok());
                if let Some(inode) = inode.filter(|i| wanted.contains(i)) {
                    // a process with the socket open on several fds counts once
                    let pids = owners.entry(inode).or_insert_with(Vec::new);
                    if !pids.contains(&pid) {
                        pids.push(pid);
                    }
                }
            }
        }
        for pids in owners.values_mut() {
            pids.sort_unstable();
        }
        owners
    }

    /// What `netstat -ano` prints for TCP: the IPv4 table and the IPv6 table
    #[cfg(target_os = "windows")]
    pub(crate) fn netstat_tables() -> Result<[String; 2]> {
        // `netstat -p TCP` lists IPv4 sockets only; IPv6 ones need `-p TCPv6`
        let v4 = crate::core::process::output_of(
            Command::new("netstat").args(["-ano", "-p", "TCP"]),
            "netstat",
        )?;
        // A machine without IPv6 may refuse the second call; that leaves the
        // IPv4 sockets, not an error
        let v6 = Command::new("netstat")
            .args(["-ano", "-p", "TCPv6"])
            .output()
            .ok()
            .filter(|o| o.status.success())
            .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
            .unwrap_or_default();
        Ok([String::from_utf8_lossy(&v4.stdout).into_owned(), v6])
    }

    /// The listening ports in the outputs of netstat, one per protocol
    /// (`-p TCP` and `-p TCPv6`); `name_of` says what a PID is called
    /// (compiled on other systems for the tests only)
    #[cfg(any(target_os = "windows", test))]
    fn parse_netstat_output(
        outputs: &[&str],
        name_of: impl Fn(u32) -> Option<String>,
    ) -> Vec<PortInfo> {
        let mut ports = Vec::new();

        for line in outputs.iter().flat_map(|o| o.lines()) {
            if line.contains("LISTENING") {
                if let Some(port_info) = Self::parse_netstat_line(line, &name_of) {
                    ports.push(port_info);
                }
            }
        }

        ports
    }

    #[cfg(any(target_os = "windows", test))]
    fn parse_netstat_line(
        line: &str,
        name_of: &impl Fn(u32) -> Option<String>,
    ) -> Option<PortInfo> {
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() < 5 {
            return None;
        }

        // Local address is column 2 (e.g., "0.0.0.0:135" or "[::]:135")
        let (address, port) = split_listen_address(parts[1])?;

        // PID is the last column
        let pid: u32 = parts.last()?.parse().ok()?;

        // Get process name from PID
        let process_name = name_of(pid).unwrap_or_else(|| "unknown".to_string());

        Some(PortInfo {
            port,
            protocol: Protocol::Tcp,
            pid,
            process_name,
            address: Some(address),
        })
    }

    /// Whether `address` reaches further than this entry's: every address (or
    /// one not known) beats a single address, which beats loopback. A process
    /// that listens on a port on several sockets (`::1` and `0.0.0.0`) is one
    /// entry, and it carries the address that reaches furthest, so its
    /// `exposure` answers "can another machine reach it?" for all of them
    fn reaches_further(&self, address: Option<&str>) -> bool {
        fn reach(address: Option<&str>) -> u8 {
            match address {
                Some("127.0.0.1" | "::1") => 0,
                None | Some("0.0.0.0" | "::" | "*") => 2,
                Some(_) => 1,
            }
        }
        reach(address) > reach(self.address.as_deref())
    }

    /// Keep `address` when it reaches further than the one this entry has
    /// (see [`PortInfo::reaches_further`])
    pub(crate) fn widen(&mut self, address: Option<String>) {
        if self.reaches_further(address.as_deref()) {
            self.address = address;
        }
    }

    /// Whether the port is open to the network: bound to every address. A port
    /// with no known address counts as open.
    pub fn is_exposed(&self) -> bool {
        self.address
            .as_ref()
            .map(|a| a == "0.0.0.0" || a == "::" || a == "*")
            .unwrap_or(true)
    }

    /// Whether the port is bound to loopback only
    pub fn is_local(&self) -> bool {
        self.address
            .as_ref()
            .map(|a| a == "127.0.0.1" || a == "::1")
            .unwrap_or(false)
    }

    /// Whether the port is reachable from the network, as `is_local` and
    /// `is_exposed` split it
    pub fn exposure(&self) -> Exposure {
        if self.is_local() {
            Exposure::Local
        } else {
            Exposure::Exposed
        }
    }

    /// The exposure in words for people: `this machine only`, `all interfaces,
    /// reachable from the network`, `network address <addr>`, or, with no
    /// address, that it is treated as reachable
    pub fn exposure_words(&self) -> String {
        match self.address.as_deref() {
            None => "address not known, treated as reachable from the network".to_string(),
            Some(_) if self.is_local() => "this machine only".to_string(),
            Some("0.0.0.0" | "::" | "*") => {
                "all interfaces, reachable from the network".to_string()
            }
            Some(address) => format!("network address {address}"),
        }
    }
}

/// A port as JSON: every field it has always had, in the same order, with
/// `exposure` added last
impl Serialize for PortInfo {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        #[derive(Serialize)]
        struct PortJson<'a> {
            port: u16,
            protocol: Protocol,
            pid: u32,
            process_name: &'a str,
            #[serde(skip_serializing_if = "Option::is_none")]
            address: Option<&'a str>,
            exposure: Exposure,
        }
        PortJson {
            port: self.port,
            protocol: self.protocol,
            pid: self.pid,
            process_name: &self.process_name,
            address: self.address.as_deref(),
            exposure: self.exposure(),
        }
        .serialize(serializer)
    }
}

/// Name each row as `names` (the process list's names, by PID) does. A PID
/// missing from `names` is already gone and keeps the name its socket table
/// gave it.
fn name_as_processes(ports: &mut [PortInfo], names: &std::collections::HashMap<u32, String>) {
    for port in ports {
        if let Some(name) = names.get(&port.pid) {
            port.process_name = name.clone();
        }
    }
}

/// `holders`, the holders of `port` proc found, or [`ProcError::PortUnseen`]
/// when there are none and `unseen` says why one may be there all the same
pub(crate) fn visible_holders(
    port: u16,
    holders: Vec<PortInfo>,
    unseen: impl FnOnce(u16) -> Option<Unseen>,
) -> Result<Vec<PortInfo>> {
    if holders.is_empty() {
        if let Some(why) = unseen(port) {
            return Err(ProcError::PortUnseen(UnseenPort { port, why }));
        }
    }
    Ok(holders)
}

/// The setting through which this system hides other users' sockets from
/// proc, as `name=value`, when it is on and proc isn't root (root sees every
/// socket). FreeBSD's `security.bsd.see_other_uids=0` and NetBSD's
/// `security.curtain=1` hide them from sockstat itself, so proc lists only its
/// own user's ports. `None` elsewhere
pub(crate) fn others_hidden() -> Option<&'static str> {
    #[cfg(target_os = "freebsd")]
    return hidden_by(
        sysctl_int(c"security.bsd.see_other_uids"),
        0,
        "security.bsd.see_other_uids=0",
        is_root(),
    );
    #[cfg(target_os = "netbsd")]
    return hidden_by(
        sysctl_int(c"security.curtain"),
        1,
        "security.curtain=1",
        is_root(),
    );
    #[cfg(not(any(target_os = "freebsd", target_os = "netbsd")))]
    None
}

/// `setting` when the system's value of it (`value`, `None` if it couldn't be
/// read) is `hides_at`, the value that hides other users' sockets, and proc
/// isn't `root`
#[cfg(any(target_os = "freebsd", target_os = "netbsd", test))]
fn hidden_by(
    value: Option<i32>,
    hides_at: i32,
    setting: &'static str,
    root: bool,
) -> Option<&'static str> {
    (!root && value == Some(hides_at)).then_some(setting)
}

/// The BSDs: an integer kernel setting by name; `None` if there is no such setting
#[cfg(any(target_os = "freebsd", target_os = "netbsd"))]
fn sysctl_int(name: &std::ffi::CStr) -> Option<i32> {
    let mut value: libc::c_int = 0;
    let mut len = std::mem::size_of::<libc::c_int>();
    // SAFETY: `name` is NUL-terminated, and sysctlbyname writes at most `len`
    // bytes, the size of `value`, into it
    let read = unsafe {
        libc::sysctlbyname(
            name.as_ptr(),
            (&mut value as *mut libc::c_int).cast(),
            &mut len,
            std::ptr::null(),
            0,
        )
    };
    (read == 0 && len == std::mem::size_of::<libc::c_int>()).then_some(value)
}

/// The BSDs: whether proc runs as root
#[cfg(any(target_os = "freebsd", target_os = "netbsd"))]
fn is_root() -> bool {
    // SAFETY: geteuid has no preconditions and cannot fail
    unsafe { libc::geteuid() == 0 }
}

/// Every port with a listening socket on this machine, whoever holds it. Linux's
/// tables in /proc/net, and macOS's `netstat`, list every socket whoever owns
/// it, while proc can read the owner only of its own user's processes (every
/// process as root). `None` where proc has no such table (Windows, the BSDs)
/// or can't read it
fn listening_everyone() -> Option<std::collections::BTreeSet<u16>> {
    #[cfg(target_os = "linux")]
    return PortInfo::proc_net_tables(Path::new("/proc/net"))
        .ok()
        .map(|tables| listening_ports_in(&tables));
    #[cfg(target_os = "macos")]
    return crate::ui::interrupt::unblocked_in_child(&mut std::process::Command::new("netstat"))
        .args(["-an", "-p", "tcp"])
        .output()
        .ok()
        .map(|output| netstat_listening_ports(&String::from_utf8_lossy(&output.stdout)));
    #[cfg(not(any(target_os = "linux", target_os = "macos")))]
    None
}

/// [`PortInfo::unseen`], as a function that reads the table of every socket
/// through `load` once, when it is first asked, and keeps it for every port
fn unseen_reading(
    load: fn() -> Option<std::collections::BTreeSet<u16>>,
) -> impl FnMut(u16) -> Option<Unseen> {
    let mut everyone = None;
    move |port| {
        let everyone = everyone.get_or_insert_with(load);
        if everyone.as_ref().is_some_and(|all| all.contains(&port)) {
            return Some(Unseen::OtherUser);
        }
        others_hidden().map(Unseen::Hidden)
    }
}

/// The ports in `all` that no listener in `visible` holds, ascending
fn unseen_among(all: std::collections::BTreeSet<u16>, visible: &[PortInfo]) -> Vec<u16> {
    all.into_iter()
        .filter(|port| !visible.iter().any(|listener| listener.port == *port))
        .collect()
}

/// The ports with a listening socket in `tables` (the text of /proc/net/tcp
/// and tcp6, each with whether it is the IPv6 table)
#[cfg(any(target_os = "linux", test))]
fn listening_ports_in(tables: &[(String, bool)]) -> std::collections::BTreeSet<u16> {
    tables
        .iter()
        .flat_map(|(text, v6)| {
            text.lines()
                .skip(1)
                .filter_map(|line| PortInfo::parse_proc_net_line(line, *v6))
                .map(|(_, port, _)| port)
        })
        .collect()
}

/// The ports macOS's `netstat -an -p tcp` lists a listening socket on. Its rows
/// are `PROTO RECV-Q SEND-Q LOCAL FOREIGN STATE`, the local address ending in
/// `.<port>` (`*.4790`, `127.0.0.1.8080`, `::1.631`)
#[cfg(any(target_os = "macos", test))]
fn netstat_listening_ports(stdout: &str) -> std::collections::BTreeSet<u16> {
    stdout
        .lines()
        .filter_map(|line| {
            let fields: Vec<&str> = line.split_whitespace().collect();
            if fields.get(5) != Some(&"LISTEN") {
                return None;
            }
            fields.get(3)?.rsplit_once('.')?.1.parse().ok()
        })
        .collect()
}

/// One entry per port and process, in the order first seen: a socket a
/// process holds on both IPv4 and IPv6, or on several addresses, or under
/// several descriptors, is one entry, with the address that reaches furthest
/// (see [`PortInfo::widen`])
fn one_per_port_and_process(entries: impl IntoIterator<Item = PortInfo>) -> Vec<PortInfo> {
    let mut ports: Vec<PortInfo> = Vec::new();
    let mut index: std::collections::HashMap<(u16, u32), usize> = std::collections::HashMap::new();
    for entry in entries {
        match index.get(&(entry.port, entry.pid)) {
            Some(&i) => ports[i].widen(entry.address),
            None => {
                index.insert((entry.port, entry.pid), ports.len());
                ports.push(entry);
            }
        }
    }
    ports
}

/// The first of `ports` whose address reaches furthest (see
/// [`PortInfo::reaches_further`]): for the holders of one port, the socket
/// that says whether another machine can reach it
pub(crate) fn reaching_furthest<'a>(
    ports: impl IntoIterator<Item = &'a PortInfo>,
) -> Option<&'a PortInfo> {
    ports.into_iter().fold(None, |best, port| match best {
        Some(best) if !best.reaches_further(port.address.as_deref()) => Some(best),
        _ => Some(port),
    })
}

/// The listeners in `listening` that hold `port`, one per process: a process
/// that listens on both an IPv4 and an IPv6 address is one holder, listed with
/// the address that reaches furthest
pub(crate) fn holders_in(listening: Vec<PortInfo>, port: u16) -> Vec<PortInfo> {
    one_per_port_and_process(listening.into_iter().filter(|p| p.port == port))
}

/// Split a listening socket's local address, as lsof and netstat print it, into
/// the bind address and the port. IPv6 addresses come in brackets (`[::1]:631`,
/// `[fe80::1%eth0]:22`) and are returned without them, as the kernel tables on
/// Linux are; `*`, every address, is returned as `0.0.0.0`. A scope suffix
/// (`%eth0`) stays.
#[cfg(any(
    target_os = "macos",
    target_os = "windows",
    target_os = "freebsd",
    target_os = "netbsd",
    test
))]
pub(crate) fn split_listen_address(local: &str) -> Option<(String, u16)> {
    let (host, port) = local.rsplit_once(':')?;
    let port = port.parse().ok()?;
    let host = host
        .strip_prefix('[')
        .and_then(|h| h.strip_suffix(']'))
        .unwrap_or(host);
    let address = if host.is_empty() || host == "*" {
        "0.0.0.0"
    } else {
        host
    };
    Some((address.to_string(), port))
}

/// Parse a port from various formats (":3000", "3000", etc.)
pub fn parse_port(input: &str) -> Result<u16> {
    let cleaned = input.trim().trim_start_matches(':');
    cleaned.parse().map_err(|_| {
        ProcError::InvalidInput(format!(
            "Invalid port: '{}'",
            crate::core::escape_control(input)
        ))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn port_at(address: Option<&str>) -> PortInfo {
        PortInfo {
            port: 3000,
            protocol: Protocol::Tcp,
            pid: 1,
            process_name: "node".to_string(),
            address: address.map(str::to_string),
        }
    }

    #[test]
    fn exposure_reads_the_bind_address() {
        let local = port_at(Some("127.0.0.1"));
        assert_eq!(local.exposure(), Exposure::Local);
        assert_eq!(local.exposure_words(), "this machine only");

        let local_v6 = port_at(Some("::1"));
        assert_eq!(local_v6.exposure(), Exposure::Local);
        assert_eq!(local_v6.exposure_words(), "this machine only");

        for wildcard in ["0.0.0.0", "::", "*"] {
            let all = port_at(Some(wildcard));
            assert_eq!(all.exposure(), Exposure::Exposed, "{wildcard}");
            assert_eq!(
                all.exposure_words(),
                "all interfaces, reachable from the network",
                "{wildcard}"
            );
        }

        let lan = port_at(Some("192.168.1.5"));
        assert_eq!(lan.exposure(), Exposure::Exposed);
        assert_eq!(lan.exposure_words(), "network address 192.168.1.5");

        // A port with no known address is treated as reachable, as is_exposed() does
        let unknown = port_at(None);
        assert_eq!(unknown.exposure(), Exposure::Exposed);
        assert_eq!(
            unknown.exposure_words(),
            "address not known, treated as reachable from the network"
        );
    }

    #[test]
    fn exposure_is_serialized_as_a_word() {
        let json = serde_json::to_value(port_at(Some("127.0.0.1"))).unwrap();
        assert_eq!(json["exposure"], "local");
        assert_eq!(json["address"], "127.0.0.1");

        let json = serde_json::to_value(port_at(Some("0.0.0.0"))).unwrap();
        assert_eq!(json["exposure"], "exposed");
    }

    #[test]
    fn test_parse_port() {
        assert_eq!(parse_port(":3000").unwrap(), 3000);
        assert_eq!(parse_port("3000").unwrap(), 3000);
        assert_eq!(parse_port("  :8080  ").unwrap(), 8080);
    }

    #[test]
    fn test_parse_port_invalid() {
        assert!(parse_port("abc").is_err());
        assert!(parse_port("").is_err());
    }

    #[test]
    fn test_parse_lsof_line_keeps_the_full_name() {
        // With `+c 0` lsof prints the whole name, escaping spaces as \x20; the
        // default 9-character column used to turn python3.14 into "python3.1"
        let line = "Activity\\x20Monitor  644  dev  8u  IPv4 0x3cc8c443bf3e8f62  0t0  TCP 127.0.0.1:7768 (LISTEN)";
        let info = PortInfo::parse_lsof_line(line).unwrap();
        assert_eq!(info.process_name, "Activity Monitor");
        assert_eq!(info.pid, 644);
        assert_eq!(info.port, 7768);
    }

    /// (port, pid, name, address) of each entry, for comparing parses
    fn rows(ports: &[PortInfo]) -> Vec<(u16, u32, &str, &str)> {
        ports
            .iter()
            .map(|p| {
                let address = p.address.as_deref().unwrap_or("");
                (p.port, p.pid, p.process_name.as_str(), address)
            })
            .collect()
    }

    #[test]
    fn freebsd_sockstat_rows_are_listening_ports() {
        // `sockstat -4 -6 -l -P tcp` on FreeBSD 15.1, plus a command with a
        // space in its name
        let out = "\
USER COMMAND     PID FD PROTO LOCAL ADDRESS         FOREIGN ADDRESS
proc nc         2651  3 tcp6  [::1]:45680           *:*
proc nc         2650  3 tcp4  *:45679               *:*
proc nc         2649  3 tcp4  127.0.0.1:45678       *:*
root sshd       2542  6 tcp6  *:22                  *:*
root sshd       2542  7 tcp4  *:22                  *:*
proc Web Content 2700 4 tcp46 *:8080                *:*
";
        assert_eq!(
            rows(&PortInfo::parse_sockstat_output(out, false)),
            vec![
                (45680, 2651, "nc", "::1"),
                (45679, 2650, "nc", "0.0.0.0"),
                (45678, 2649, "nc", "127.0.0.1"),
                // the IPv4 row of the same port and process adds nothing
                (22, 2542, "sshd", "0.0.0.0"),
                (8080, 2700, "Web Content", "0.0.0.0"),
            ]
        );
    }

    #[test]
    fn netbsd_sockstat_rows_are_listening_tcp_ports() {
        // `sockstat -4 -6 -l -n` on NetBSD 11.0: a dot before the port, UDP
        // and raw sockets mixed in (no -P), and a connected socket
        let out = "\
USER     COMMAND    PID   FD PROTO  LOCAL ADDRESS         FOREIGN ADDRESS
root     dhcpcd     545   13 2/0    *.*                   *.*
_mdnsd   mdnsd      555    3 udp    *.65535               *.*
proc     nc         3546   3 tcp    *.45679               *.*
root     sshd       5563   6 tcp6   *.22                  *.*
root     sshd       5563   7 tcp    *.22                  *.*
proc     nc         5715   3 tcp6   ::1.45680             *.*
proc     nc         11181  3 tcp    127.0.0.1.45678       *.*
proc     nc         11181  4 tcp    127.0.0.1.45678       127.0.0.1.65534
";
        assert_eq!(
            rows(&PortInfo::parse_sockstat_output(out, true)),
            vec![
                (45679, 3546, "nc", "0.0.0.0"),
                (22, 5563, "sshd", "0.0.0.0"),
                (45680, 5715, "nc", "::1"),
                (45678, 11181, "nc", "127.0.0.1"),
            ]
        );
    }

    #[test]
    fn a_sockstat_line_that_is_not_a_listener_is_skipped() {
        for (line, dotted) in [
            (
                "USER COMMAND PID FD PROTO LOCAL ADDRESS FOREIGN ADDRESS",
                false,
            ),
            ("proc nc 2654 3 tcp4 127.0.0.1:58879 127.0.0.1:45678", false),
            ("proc nc 2654 3 tcp4 127.0.0.1:http *:*", false),
            ("proc nc x 3 tcp4 127.0.0.1:80 *:*", false),
            // an unbound socket has no port
            ("proc nc 12 3 tcp *.* *.*", true),
            ("short line", false),
        ] {
            assert!(
                PortInfo::parse_sockstat_line(line, dotted).is_none(),
                "{line}"
            );
        }
    }

    #[test]
    fn test_split_listen_address() {
        for (local, address, port) in [
            ("0.0.0.0:22", "0.0.0.0", 22),
            ("127.0.0.1:8080", "127.0.0.1", 8080),
            ("*:80", "0.0.0.0", 80),
            ("[::]:80", "::", 80),
            ("[::1]:631", "::1", 631),
            ("[::ffff:127.0.0.1]:8080", "::ffff:127.0.0.1", 8080),
            ("[fe80::1%eth0]:22", "fe80::1%eth0", 22),
            ("127.0.0.53%lo:53", "127.0.0.53%lo", 53),
            // A bare IPv6 address with the port after the last colon
            (":::22", "::", 22),
        ] {
            assert_eq!(
                split_listen_address(local),
                Some((address.to_string(), port)),
                "{local}"
            );
        }
        for bad in ["[::1]", "[::1]:http", "3000", ""] {
            assert_eq!(split_listen_address(bad), None, "{bad}");
        }
    }

    #[test]
    fn test_parse_lsof_line_ipv6_has_no_brackets() {
        // lsof brackets IPv6 addresses; the address is reported without them on
        // every OS, so `ports --local` matches "::1"
        let line =
            "python3.12  4242  dev  3u  IPv6 0x3cc8c443bf3e8f62  0t0  TCP [::1]:8000 (LISTEN)";
        let info = PortInfo::parse_lsof_line(line).unwrap();
        assert_eq!(info.address.as_deref(), Some("::1"));
        assert_eq!(info.port, 8000);
        assert_eq!(info.pid, 4242);
        assert!(info.is_local() && !info.is_exposed());
    }

    #[test]
    fn test_parse_netstat_line_keeps_the_whole_ipv6_address() {
        // The address used to be the text between the last two colons, so
        // [::]:135 came back as "]" and [::1]:8080 as "]" too, and neither
        // `ports --exposed` nor `ports --local` kept them
        let any = "  TCP    [::]:135               [::]:0                 LISTENING       1092";
        let info = PortInfo::parse_netstat_line(any, &|_| None).unwrap();
        assert_eq!(info.address.as_deref(), Some("::"));
        assert_eq!(info.port, 135);
        assert_eq!(info.pid, 1092);
        assert!(info.is_exposed() && !info.is_local());

        let loopback =
            "  TCP    [::1]:8080             [::]:0                 LISTENING       4242";
        let info = PortInfo::parse_netstat_line(loopback, &|_| None).unwrap();
        assert_eq!(info.address.as_deref(), Some("::1"));
        assert_eq!(info.port, 8080);
        assert!(info.is_local() && !info.is_exposed());

        let v4 = "  TCP    127.0.0.1:8081        0.0.0.0:0              LISTENING       4242";
        let info = PortInfo::parse_netstat_line(v4, &|_| None).unwrap();
        assert_eq!(info.address.as_deref(), Some("127.0.0.1"));
        assert!(info.is_local() && !info.is_exposed());
    }

    #[test]
    fn exposed_and_local_read_the_address() {
        let on = |address: Option<&str>| PortInfo {
            port: 1,
            protocol: Protocol::Tcp,
            pid: 1,
            process_name: "x".to_string(),
            address: address.map(String::from),
        };
        for exposed in ["0.0.0.0", "::", "*"] {
            assert!(on(Some(exposed)).is_exposed(), "{exposed}");
            assert!(!on(Some(exposed)).is_local(), "{exposed}");
        }
        for local in ["127.0.0.1", "::1"] {
            assert!(on(Some(local)).is_local(), "{local}");
            assert!(!on(Some(local)).is_exposed(), "{local}");
        }
        // Bound to one address that is neither: in neither group
        let one = on(Some("192.168.1.5"));
        assert!(!one.is_exposed() && !one.is_local());
        // No known address: counts as open, never as local
        assert!(on(None).is_exposed() && !on(None).is_local());
    }

    #[test]
    fn test_unescape_lsof_is_safe_for_any_name() {
        // Control characters stay escaped, so a process name can't inject
        // terminal escape sequences (ESC [ 2 J clears the screen)
        assert_eq!(PortInfo::unescape_lsof("evil\\x1b[2J"), "evil\\x1b[2J");
        assert_eq!(PortInfo::unescape_lsof("a\\x7fb"), "a\\x7fb");
        assert_eq!(
            PortInfo::unescape_lsof("Activity\\x20Monitor"),
            "Activity Monitor"
        );
        // "\x" followed by a multi-byte character used to panic on a byte slice
        assert_eq!(PortInfo::unescape_lsof("x\\xé1"), "x\\xé1");
        assert_eq!(PortInfo::unescape_lsof("x\\x"), "x\\x");
        assert_eq!(PortInfo::unescape_lsof("x\\x4"), "x\\x4");
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn test_parse_proc_net_tcp_lines() {
        // 127.0.0.1:8080 listening (state 0A), socket inode 123456
        let v4 = "   0: 0100007F:1F90 00000000:0000 0A 00000000:00000000 00:00000000 00000000  1000        0 123456 1 0000000000000000 100 0 0 10 0";
        assert_eq!(
            PortInfo::parse_proc_net_line(v4, false),
            Some((123456, 8080, "127.0.0.1".to_string()))
        );
        // 0.0.0.0:22
        let any = "   1: 00000000:0016 00000000:0000 0A 00000000:00000000 00:00000000 00000000     0        0 777 1 0000000000000000 100 0 0 10 0";
        assert_eq!(
            PortInfo::parse_proc_net_line(any, false),
            Some((777, 22, "0.0.0.0".to_string()))
        );
        // An established connection (state 01) is not a listening port
        let established = "   2: 0100007F:1F90 0100007F:D431 01 00000000:00000000 00:00000000 00000000  1000        0 888 1 0000000000000000 20 4 30 10 -1";
        assert_eq!(PortInfo::parse_proc_net_line(established, false), None);
        // [::]:80 and [::1]:3000 from /proc/net/tcp6
        let v6_any = "   0: 00000000000000000000000000000000:0050 00000000000000000000000000000000:0000 0A 00000000:00000000 00:00000000 00000000     0        0 222 1 0000000000000000 100 0 0 10 0";
        assert_eq!(
            PortInfo::parse_proc_net_line(v6_any, true),
            Some((222, 80, "::".to_string()))
        );
        let v6_local = "   1: 00000000000000000000000001000000:0BB8 00000000000000000000000000000000:0000 0A 00000000:00000000 00:00000000 00000000  1000        0 333 1 0000000000000000 100 0 0 10 0";
        assert_eq!(
            PortInfo::parse_proc_net_line(v6_local, true),
            Some((333, 3000, "::1".to_string()))
        );
        // Malformed lines are skipped, never a panic
        assert_eq!(PortInfo::parse_proc_net_line("garbage", false), None);
        assert_eq!(
            PortInfo::parse_proc_net_line("  0: ZZ:1F90 0:0 0A", false),
            None
        );
        // An address of the wrong length for its table
        assert_eq!(PortInfo::parse_proc_net_line(v4, true), None);
        assert_eq!(PortInfo::parse_proc_net_line(v6_any, false), None);
    }

    /// A fake /proc: `net/tcp`, `net/tcp6` and one directory per process
    #[cfg(target_os = "linux")]
    struct FakeProc {
        dir: tempfile::TempDir,
    }

    #[cfg(target_os = "linux")]
    impl FakeProc {
        const HEADER: &'static str = "  sl  local_address rem_address   st tx_queue rx_queue tr tm->when retrnsmt   uid  timeout inode\n";

        fn new() -> Self {
            let dir = tempfile::tempdir().unwrap();
            std::fs::create_dir(dir.path().join("net")).unwrap();
            FakeProc { dir }
        }

        fn table(&self, name: &str, rows: &[(&str, u64)]) {
            let mut text = Self::HEADER.to_string();
            for (local, inode) in rows {
                text.push_str(&format!(
                    "   0: {local} 00000000:0000 0A 00000000:00000000 00:00000000 00000000  1000        0 {inode} 1 0000000000000000 100 0 0 10 0\n"
                ));
            }
            std::fs::write(self.dir.path().join("net").join(name), text).unwrap();
        }

        /// A process with `comm` (if any) and one fd link per target
        fn process(&self, pid: &str, comm: Option<&str>, fds: &[&str]) {
            let p = self.dir.path().join(pid);
            std::fs::create_dir_all(p.join("fd")).unwrap();
            if let Some(comm) = comm {
                std::fs::write(p.join("comm"), comm).unwrap();
            }
            for (i, target) in fds.iter().enumerate() {
                std::os::unix::fs::symlink(target, p.join("fd").join(i.to_string())).unwrap();
            }
        }

        fn listening(&self) -> Result<Vec<PortInfo>> {
            PortInfo::listening_from(&self.dir.path().join("net"), self.dir.path())
        }
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn listening_ports_are_matched_to_the_process_holding_the_socket() {
        let fake = FakeProc::new();
        fake.table(
            "tcp",
            &[
                ("0100007F:1F90", 100), // 127.0.0.1:8080, held by 4242
                ("00000000:0016", 200), // 0.0.0.0:22, held by nobody we can see
                ("00000000:2328", 300), // 0.0.0.0:9000, held by 4243, which has no comm
            ],
        );
        // the same port on IPv6 is the same listener
        fake.table("tcp6", &[("00000000000000000000000000000000:1F90", 101)]);
        fake.process(
            "4242",
            Some("myapp\n"),
            &["socket:[100]", "socket:[101]", "/dev/null", "socket:[x]"],
        );
        fake.process("4243", None, &["socket:[300]", "socket:[999]"]);
        // not a process, and a process whose fds can't be listed
        std::fs::create_dir(fake.dir.path().join("self")).unwrap();
        std::fs::create_dir(fake.dir.path().join("4244")).unwrap();

        let mut ports = fake.listening().unwrap();
        ports.sort_by_key(|p| p.port);
        let seen: Vec<_> = ports
            .iter()
            .map(|p| (p.port, p.pid, p.process_name.as_str(), p.address.as_deref()))
            .collect();
        // 8080 is one entry with the address that reaches furthest: `::`, not 127.0.0.1
        assert_eq!(
            seen,
            vec![
                (8080, 4242, "myapp", Some("::")),
                (9000, 4243, "unknown", Some("0.0.0.0")),
            ]
        );
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn every_process_with_a_listen_socket_open_holds_the_port() {
        let fake = FakeProc::new();
        fake.table("tcp", &[("0100007F:1F90", 100)]);
        // a master and two forked workers share the socket; the master has it
        // open twice; another process has nothing to do with it
        fake.process("4242", Some("nginx\n"), &["socket:[100]", "socket:[100]"]);
        fake.process("4250", Some("nginx\n"), &["socket:[100]"]);
        fake.process("4251", Some("nginx\n"), &["socket:[100]"]);
        fake.process("4300", Some("other\n"), &["socket:[555]"]);
        let ports = fake.listening().unwrap();
        let mut pids: Vec<u32> = ports.iter().map(|p| p.pid).collect();
        pids.sort_unstable();
        assert_eq!(pids, vec![4242, 4250, 4251]);
        assert!(ports.iter().all(|p| p.port == 8080));
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn a_missing_ipv6_table_is_not_an_error() {
        let fake = FakeProc::new();
        fake.table("tcp", &[("0100007F:1F90", 100)]);
        fake.process("4242", Some("myapp\n"), &["socket:[100]"]);
        let ports = fake.listening().unwrap();
        assert_eq!(ports.len(), 1);
        assert_eq!(ports[0].port, 8080);
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn no_socket_tables_is_an_error() {
        let fake = FakeProc::new();
        let err = fake.listening().unwrap_err();
        assert!(
            matches!(&err, ProcError::SystemError(m) if m == "Can't read /proc/net/tcp to look up ports"),
            "{err:?}"
        );
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn unreadable_processes_leave_no_owners() {
        let fake = FakeProc::new();
        fake.table("tcp", &[("0100007F:1F90", 100)]);
        let missing = fake.dir.path().join("no-such-proc-dir");
        let ports = PortInfo::listening_from(&fake.dir.path().join("net"), &missing).unwrap();
        assert!(ports.is_empty());
    }

    #[test]
    fn lsof_output_lists_each_listener_once() {
        let out = "\
COMMAND  PID USER   FD   TYPE DEVICE SIZE/OFF NODE NAME
node     100  dev   20u  IPv4 0xa    0t0      TCP  *:3000 (LISTEN)
node     100  dev   21u  IPv6 0xb    0t0      TCP  *:3000 (LISTEN)
node     100  dev   22u  IPv4 0xc    0t0      TCP  127.0.0.1:3001 (LISTEN)
Activity\\x20Monitor 7 dev 8u IPv6 0xd 0t0 TCP [::1]:3002 (LISTEN)
short line
node     abc  dev   23u  IPv4 0xe    0t0      TCP  *:3003 (LISTEN)
node     101  dev   24u  IPv4 0xf    0t0      TCP  noport (LISTEN)
node     101  dev   25u  IPv4 0xf    0t0      TCP  *:notaport (LISTEN)
";
        let ports = PortInfo::parse_lsof_output(out);
        let seen: Vec<_> = ports
            .iter()
            .map(|p| (p.port, p.pid, p.process_name.as_str(), p.address.as_deref()))
            .collect();
        assert_eq!(
            seen,
            vec![
                (3000, 100, "node", Some("0.0.0.0")),
                (3001, 100, "node", Some("127.0.0.1")),
                (3002, 7, "Activity Monitor", Some("::1")),
            ]
        );
    }

    /// A process on a port on loopback and on every address is one entry,
    /// exposed, whichever socket the system listed first; one on loopback and
    /// on a network address is one entry with the network address
    #[test]
    fn one_entry_per_port_and_process_carries_the_address_that_reaches_furthest() {
        let out = "\
COMMAND  PID USER   FD   TYPE DEVICE SIZE/OFF NODE NAME
node     100  dev   20u  IPv6 0xa    0t0      TCP  [::1]:3000 (LISTEN)
node     100  dev   21u  IPv4 0xb    0t0      TCP  *:3000 (LISTEN)
node     100  dev   22u  IPv4 0xc    0t0      TCP  127.0.0.1:3000 (LISTEN)
api      200  dev   23u  IPv4 0xd    0t0      TCP  127.0.0.1:8080 (LISTEN)
api      200  dev   24u  IPv4 0xe    0t0      TCP  192.0.2.10:8080 (LISTEN)
db       300  dev   25u  IPv4 0xf    0t0      TCP  127.0.0.1:5432 (LISTEN)
db       300  dev   26u  IPv6 0x10   0t0      TCP  [::1]:5432 (LISTEN)
";
        let ports = PortInfo::parse_lsof_output(out);
        let seen: Vec<_> = ports
            .iter()
            .map(|p| (p.port, p.pid, p.address.as_deref(), p.exposure()))
            .collect();
        assert_eq!(
            seen,
            vec![
                (3000, 100, Some("0.0.0.0"), Exposure::Exposed),
                (8080, 200, Some("192.0.2.10"), Exposure::Exposed),
                (5432, 300, Some("127.0.0.1"), Exposure::Local),
            ]
        );

        // the holders of one port, as `on :port` reads them, the same way
        let holders = holders_in(ports, 3000);
        assert_eq!(holders.len(), 1);
        assert_eq!(holders[0].address.as_deref(), Some("0.0.0.0"));
    }

    #[test]
    fn netstat_rows_of_one_process_on_one_port_become_one_entry() {
        // Windows lists `ports` from netstat, one row per socket
        let v4 = "\
  Proto  Local Address          Foreign Address        State           PID
  TCP    127.0.0.1:3000         0.0.0.0:0              LISTENING       4242
  TCP    127.0.0.1:5432         0.0.0.0:0              LISTENING       5000
";
        let v6 = "\
  Proto  Local Address          Foreign Address        State           PID
  TCP    [::]:3000              [::]:0                 LISTENING       4242
  TCP    [::1]:5432             [::]:0                 LISTENING       5000
";
        let ports = one_per_port_and_process(PortInfo::parse_netstat_output(&[v4, v6], |_| None));
        let seen: Vec<_> = ports
            .iter()
            .map(|p| (p.port, p.pid, p.address.as_deref(), p.exposure()))
            .collect();
        assert_eq!(
            seen,
            vec![
                (3000, 4242, Some("::"), Exposure::Exposed),
                (5432, 5000, Some("127.0.0.1"), Exposure::Local),
            ]
        );
    }

    #[test]
    fn the_holders_of_a_port_answer_for_reach_with_the_socket_that_reaches_furthest() {
        let out = "\
COMMAND  PID USER   FD   TYPE DEVICE SIZE/OFF NODE NAME
api      100  dev   20u  IPv4 0xa    0t0      TCP  127.0.0.1:3000 (LISTEN)
api      200  dev   21u  IPv4 0xb    0t0      TCP  192.0.2.10:3000 (LISTEN)
api      300  dev   22u  IPv4 0xc    0t0      TCP  *:3000 (LISTEN)
db       400  dev   23u  IPv4 0xd    0t0      TCP  127.0.0.1:5432 (LISTEN)
db       500  dev   24u  IPv6 0xe    0t0      TCP  [::1]:5432 (LISTEN)
";
        let ports = PortInfo::parse_lsof_output(out);
        let furthest = |port: u16| {
            let holders = holders_in(ports.clone(), port);
            reaching_furthest(&holders).map(|p| (p.pid, p.address.clone(), p.exposure()))
        };
        // the lowest PID is loopback only, a later holder listens everywhere
        assert_eq!(
            furthest(3000),
            Some((300, Some("0.0.0.0".to_string()), Exposure::Exposed))
        );
        // all loopback: the first holder, still local
        assert_eq!(
            furthest(5432),
            Some((400, Some("127.0.0.1".to_string()), Exposure::Local))
        );
        assert_eq!(furthest(9), None);
    }

    #[test]
    fn netstat_output_lists_the_listening_rows() {
        let out = "\
Active Connections

  Proto  Local Address          Foreign Address        State           PID
  TCP    0.0.0.0:135            0.0.0.0:0              LISTENING       1032
  TCP    127.0.0.1:8080         0.0.0.0:0              LISTENING       4242
  TCP    127.0.0.1:50000        127.0.0.1:8080         ESTABLISHED     5000
  TCP    0.0.0.0:99 LISTENING
  TCP    0.0.0.0:notaport       0.0.0.0:0              LISTENING       1
  TCP    0.0.0.0:136            0.0.0.0:0              LISTENING       notapid
";
        let name_of = |pid: u32| (pid == 1032).then(|| "svchost.exe".to_string());
        let ports = PortInfo::parse_netstat_output(&[out], name_of);
        let seen: Vec<_> = ports
            .iter()
            .map(|p| (p.port, p.pid, p.process_name.as_str(), p.address.as_deref()))
            .collect();
        assert_eq!(
            seen,
            vec![
                (135, 1032, "svchost.exe", Some("0.0.0.0")),
                (8080, 4242, "unknown", Some("127.0.0.1")),
            ]
        );
    }

    #[test]
    fn netstat_lists_ipv4_and_ipv6_listeners_from_both_calls() {
        // What `netstat -ano -p TCP` and `-p TCPv6` print: IPv6 rows only come
        // from the second call
        let v4 = "\
Active Connections

  Proto  Local Address          Foreign Address        State           PID
  TCP    0.0.0.0:135            0.0.0.0:0              LISTENING       1032
  TCP    127.0.0.1:8080         0.0.0.0:0              LISTENING       4242
";
        let v6 = "\
Active Connections

  Proto  Local Address          Foreign Address        State           PID
  TCP    [::]:135               [::]:0                 LISTENING       1032
  TCP    [::1]:8080             [::]:0                 LISTENING       4242
  TCP    [fe80::1%12]:9000      [::]:0                 LISTENING       4242
  TCP    [::1]:50000            [::1]:8080             ESTABLISHED     5000
";
        let name_of = |pid: u32| (pid == 1032).then(|| "svchost.exe".to_string());
        let ports = PortInfo::parse_netstat_output(&[v4, v6], name_of);
        let seen: Vec<_> = ports
            .iter()
            .map(|p| (p.port, p.address.as_deref().unwrap()))
            .collect();
        assert_eq!(
            seen,
            vec![
                (135, "0.0.0.0"),
                (8080, "127.0.0.1"),
                (135, "::"),
                (8080, "::1"),
                (9000, "fe80::1%12"),
            ]
        );
        assert!(ports[2].is_exposed() && ports[3].is_local());

        // No IPv6 output (netstat refused the call): the IPv4 listeners remain
        let ports = PortInfo::parse_netstat_output(&[v4, ""], |_| None);
        assert_eq!(ports.len(), 2);
    }

    #[test]
    fn a_port_held_through_two_sockets_has_two_holders() {
        let listener = |port: u16, pid: u32, address: &str| PortInfo {
            port,
            protocol: Protocol::Tcp,
            pid,
            process_name: format!("p{pid}"),
            address: Some(address.to_string()),
        };
        let listening = vec![
            listener(8080, 10, "127.0.0.1"),
            listener(9000, 12, "0.0.0.0"),
            listener(8080, 11, "::1"),
            // the same process on the IPv6 address too (netstat lists both)
            listener(8080, 10, "::1"),
        ];
        let holders = holders_in(listening.clone(), 8080);
        let seen: Vec<_> = holders
            .iter()
            .map(|p| (p.pid, p.address.as_deref().unwrap()))
            .collect();
        assert_eq!(seen, vec![(10, "127.0.0.1"), (11, "::1")]);
        assert!(holders_in(listening, 7).is_empty());
    }

    // An empty list says nobody holds the port; proc says so only when the
    // kernel's tables agree
    #[test]
    fn a_port_in_use_by_a_holder_proc_cannot_see_is_an_error_not_nobody() {
        let held = PortInfo {
            port: 80,
            protocol: Protocol::Tcp,
            pid: 1,
            process_name: "nginx".to_string(),
            address: Some("0.0.0.0".to_string()),
        };
        // a holder proc can see is returned whatever the tables say
        let seen = visible_holders(80, vec![held], |_| Some(Unseen::OtherUser)).unwrap();
        assert_eq!(seen.len(), 1);
        // no holder, and nothing listens: nobody holds it
        assert!(visible_holders(80, vec![], |_| None).unwrap().is_empty());
        // no holder, but something listens: another user's process holds it
        let unseen = visible_holders(80, vec![], |port| (port == 80).then_some(Unseen::OtherUser));
        let other = UnseenPort {
            port: 80,
            why: Unseen::OtherUser,
        };
        assert!(
            matches!(unseen, Err(ProcError::PortUnseen(found)) if found == other),
            "{unseen:?}"
        );
        // no holder, on a system that hides other users' sockets: can't tell
        let hidden = visible_holders(22, vec![], |_| Some(Unseen::Hidden("x=0")));
        let cant_tell = UnseenPort {
            port: 22,
            why: Unseen::Hidden("x=0"),
        };
        assert!(
            matches!(hidden, Err(ProcError::PortUnseen(found)) if found == cant_tell),
            "{hidden:?}"
        );
    }

    #[test]
    fn the_table_of_every_socket_is_read_once_for_every_port_asked() {
        static READS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        fn load() -> Option<std::collections::BTreeSet<u16>> {
            READS.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            Some([80, 443].into_iter().collect())
        }
        let mut unseen = unseen_reading(load);
        // nothing is read until a port asks
        assert_eq!(READS.load(std::sync::atomic::Ordering::SeqCst), 0);
        assert_eq!(unseen(80), Some(Unseen::OtherUser));
        // a port the table lacks is unseen only where the system hides sockets
        assert_eq!(unseen(81), others_hidden().map(Unseen::Hidden));
        assert_eq!(unseen(443), Some(Unseen::OtherUser));
        assert_eq!(READS.load(std::sync::atomic::Ordering::SeqCst), 1);
        // the public ones ask the system's own table: this one runs the closure
        let mut own = PortInfo::unseen_reader();
        assert_eq!(own(1), PortInfo::unseen(1));
    }

    #[test]
    fn a_setting_hides_other_users_sockets_only_at_its_value_and_not_from_root() {
        let setting = "security.bsd.see_other_uids=0";
        assert_eq!(hidden_by(Some(0), 0, setting, false), Some(setting));
        // the default, which shows them
        assert_eq!(hidden_by(Some(1), 0, setting, false), None);
        // root sees every socket whatever the setting
        assert_eq!(hidden_by(Some(0), 0, setting, true), None);
        // a system without the setting
        assert_eq!(hidden_by(None, 0, setting, false), None);
        // NetBSD's curtain hides at 1
        assert_eq!(
            hidden_by(Some(1), 1, "security.curtain=1", false),
            Some("security.curtain=1")
        );
    }

    #[test]
    fn an_unseen_port_says_what_proc_knows_about_it() {
        let other = UnseenPort {
            port: 80,
            why: Unseen::OtherUser,
        };
        assert_eq!(
            other.to_string(),
            "Port 80 is in use, but proc can't see which process holds it: it belongs to another user"
        );
        let hidden = UnseenPort {
            port: 22,
            why: Unseen::Hidden("security.curtain=1"),
        };
        assert_eq!(
            hidden.to_string(),
            "proc can't tell whether port 22 is in use: this system hides other users' sockets (security.curtain=1)"
        );
        // only the BSDs have such a setting
        #[cfg(not(any(target_os = "freebsd", target_os = "netbsd")))]
        assert_eq!(others_hidden(), None);
    }

    #[test]
    fn the_kernel_tables_say_whether_anything_listens_on_a_port() {
        // root's sshd on 0.0.0.0:22 (inode 777, which proc as a user can't
        // trace to a PID), an established connection from 8080, and an IPv6
        // listener on [::]:80
        let v4 = "  sl  local_address rem_address   st tx_queue rx_queue tr tm->when retrnsmt   uid  timeout inode\n\
            \x20  1: 00000000:0016 00000000:0000 0A 00000000:00000000 00:00000000 00000000     0        0 777 1 0000000000000000 100 0 0 10 0\n\
            \x20  2: 0100007F:1F90 0100007F:D431 01 00000000:00000000 00:00000000 00000000  1000        0 888 1 0000000000000000 20 4 30 10 -1\n";
        let v6 = "  sl  local_address remote_address st tx_queue rx_queue tr tm->when retrnsmt   uid  timeout inode\n\
            \x20  0: 00000000000000000000000000000000:0050 00000000000000000000000000000000:0000 0A 00000000:00000000 00:00000000 00000000     0        0 222 1 0000000000000000 100 0 0 10 0\n";
        let tables = vec![(v4.to_string(), false), (v6.to_string(), true)];
        // 22 and 80 listen; the established connection from 8080 is not a listener
        let ports: Vec<u16> = listening_ports_in(&tables).into_iter().collect();
        assert_eq!(ports, vec![22, 80]);
        assert!(listening_ports_in(&[]).is_empty());
    }

    #[test]
    fn the_ports_with_no_holder_proc_found_are_the_unseen_ones() {
        let listener = |port: u16| PortInfo {
            port,
            protocol: Protocol::Tcp,
            pid: 7,
            process_name: "node".to_string(),
            address: Some("127.0.0.1".to_string()),
        };
        let all: std::collections::BTreeSet<u16> = [22, 80, 3000, 8080].into_iter().collect();
        assert_eq!(
            unseen_among(all.clone(), &[listener(3000), listener(8080)]),
            vec![22, 80]
        );
        assert!(unseen_among(
            all.clone(),
            &[listener(22), listener(80), listener(3000), listener(8080)]
        )
        .is_empty());
        assert_eq!(unseen_among(all, &[]), vec![22, 80, 3000, 8080]);
    }

    #[test]
    fn netstat_says_whether_anything_listens_on_a_port() {
        // as macOS 15 printed it, with root's listener on *.4790
        let netstat = "Active Internet connections (including servers)\n\
            Proto Recv-Q Send-Q  Local Address          Foreign Address        (state)\n\
            tcp46      0      0  *.4790                 *.*                    LISTEN\n\
            tcp4       0      0  127.0.0.1.8080         *.*                    LISTEN\n\
            tcp6       0      0  ::1.631                *.*                    LISTEN\n\
            tcp4       0      0  192.168.1.5.52100      140.82.112.4.443       ESTABLISHED\n";
        // the connection from 52100 is not a listener; the headers are no rows
        let ports: Vec<u16> = netstat_listening_ports(netstat).into_iter().collect();
        assert_eq!(ports, vec![631, 4790, 8080]);
        assert!(netstat_listening_ports("").is_empty());
    }

    #[test]
    fn a_port_gives_its_own_process() {
        let me = PortInfo {
            port: 1,
            protocol: Protocol::Tcp,
            pid: std::process::id(),
            process_name: "me".to_string(),
            address: None,
        };
        assert_eq!(me.get_process().unwrap().unwrap().pid, std::process::id());
    }

    fn row(pid: u32, name: &str) -> PortInfo {
        PortInfo {
            port: 8000 + pid as u16,
            protocol: Protocol::Tcp,
            pid,
            process_name: name.to_string(),
            address: None,
        }
    }

    #[test]
    fn a_gone_pid_keeps_the_socket_tables_name() {
        let mut ports = vec![row(1, "python3.14"), row(2, "gone-name")];
        let mut names = std::collections::HashMap::new();
        names.insert(1, "python3".to_string());
        name_as_processes(&mut ports, &names);
        assert_eq!(ports[0].process_name, "python3", "a running PID is renamed");
        assert_eq!(
            ports[1].process_name, "gone-name",
            "a PID the process list lacks keeps the socket table's name"
        );
    }

    #[test]
    fn test_get_listening_ports() {
        // This test may or may not find ports depending on the system
        let result = PortInfo::get_all_listening();
        assert!(result.is_ok());
    }

    #[test]
    fn listening_ports_come_by_port_then_pid_and_a_process_has_its_ports_ascending() {
        // bound in the order the system hands them out, which is no rule
        let held: Vec<std::net::TcpListener> = (0..4)
            .map(|_| std::net::TcpListener::bind("127.0.0.1:0").unwrap())
            .collect();
        let ports = PortInfo::get_all_listening().unwrap();

        let keys: Vec<(u16, u32)> = ports.iter().map(|p| (p.port, p.pid)).collect();
        assert!(keys.windows(2).all(|w| w[0] <= w[1]), "{keys:?}");

        let me = std::process::id();
        let mine: Vec<u16> = ports
            .iter()
            .filter(|p| p.pid == me)
            .map(|p| p.port)
            .collect();
        assert!(mine.windows(2).all(|w| w[0] <= w[1]), "{mine:?}");
        for listener in &held {
            let port = listener.local_addr().unwrap().port();
            assert!(mine.contains(&port), "{port} is not in {mine:?}");
            let holders: Vec<u32> = PortInfo::holders_of(port)
                .unwrap()
                .iter()
                .map(|h| h.pid)
                .collect();
            assert!(holders.windows(2).all(|w| w[0] < w[1]), "{holders:?}");
        }
    }
}
