---
layout: page
title: Install
description: "Install proc-cli on macOS, Linux, Windows, FreeBSD or NetBSD, with Homebrew, winget, Scoop, apt, dnf, npm, cargo, pip and more. One binary, no dependencies."
permalink: /install
---

The latest version is **{{ site.data.release.version }}** ([what's new](changelog)). Every method below installs the same single binary, called `proc`. Each entry says who keeps it current: some channels update with your system's package manager, some take a command again.

## macOS

**Homebrew.** The command adds the `yazeed/proc` tap for you.

```bash
brew install yazeed/proc/proc
```

Each release updates the tap. Update with `brew upgrade`.

**Install script**, which downloads the release binary for your Mac and checks it against the release's `checksums.txt` before installing it:

```bash
curl -fsSL https://raw.githubusercontent.com/yazeed/proc-cli/main/install.sh | bash
```

Does not update itself. Run it again for a newer version.

## Windows

**winget**, the package manager that comes with Windows 11 and current versions of Windows 10.

```powershell
winget install yazeed.proc-cli
```

Each release goes to winget as a pull request, and reaches you once winget's moderators merge it, so a new version can arrive later than on the other channels. Update with `winget upgrade yazeed.proc-cli`.

**Scoop.**

```bash
scoop bucket add proc https://github.com/yazeed/scoop-bucket-proc
scoop install proc
```

Each release updates the bucket. Update with `scoop update proc`.

npm, pip and cargo work on Windows too: see [any system](#any-system-with-a-language-package-manager) below.

## Linux

### Debian, Ubuntu and derivatives

**proc-cli's apt repository**, signed, for amd64 and ARM64. [The apt page](apt/) has the setup commands. Every release lands there automatically, so `apt upgrade` keeps proc-cli current.

```bash
sudo apt install proc-cli
```

Run it after the setup on that page.

**Ubuntu PPA**, for Ubuntu 22.04, 24.04, 26.04 and 26.10 on amd64 and arm64:

```bash
sudo add-apt-repository ppa:yazeedaloyoun/proc-cli
sudo apt install proc-cli
```

Launchpad builds each release from source, and `apt upgrade` updates it.

**The `.deb` files** on the [releases page](https://github.com/yazeed/proc-cli/releases/latest), for amd64 and ARM64. The file names carry the version, so put the version you downloaded in the command:

```bash
# ARM64: proc-cli_X.Y.Z_arm64.deb
sudo apt install ./proc-cli_X.Y.Z_amd64.deb
```

A file is not a repository, so `apt upgrade` never updates it: download the new file for each release. The files are not signed.

### Fedora, RHEL and its rebuilds, Amazon Linux

**COPR**, for the Fedora releases Fedora still supports and rawhide, EPEL 9 and 10 (RHEL, AlmaLinux, Rocky) and Amazon Linux 2023, on x86_64 and aarch64. When a Fedora release reaches its end of life, COPR stops building for it, and the packages already there stay installable for 180 days:

```bash
sudo dnf copr enable yazeed/proc-cli
sudo dnf install proc-cli
```

Every release builds there automatically, and `dnf upgrade` updates it.

**The `.rpm` files** on the [releases page](https://github.com/yazeed/proc-cli/releases/latest), for x86_64 and aarch64:

```bash
# aarch64: proc-cli-X.Y.Z-1.aarch64.rpm
sudo dnf install ./proc-cli-X.Y.Z-1.x86_64.rpm
```

`dnf upgrade` never updates a file: download the new one for each release. The files are not signed, so `dnf` prints a warning that it skipped the OpenPGP check.

### Arch Linux

**AUR**, packaged by a community maintainer, not by this project. `proc-cli-bin` installs the release binary, `proc-cli` builds from source:

```bash
yay -S proc-cli-bin
yay -S proc-cli
```

It follows a release once the maintainer publishes it, which can take a few days. Check `proc --version` after installing.

### Any distribution

**Install script.** It works on any distribution, including Alpine and older releases such as Debian 10 and Ubuntu 20.04, because the binaries are static:

```bash
curl -fsSL https://raw.githubusercontent.com/yazeed/proc-cli/main/install.sh | bash
```

Does not update itself. Run it again for a newer version.

**Homebrew on Linux** works too: `brew install yazeed/proc/proc`, updated with `brew upgrade`.

## FreeBSD and NetBSD

**Install script.** It downloads the release binary (`proc-freebsd-x86_64` or `proc-netbsd-x86_64`) for x86_64. It needs `curl`, which is a package on both (`pkg install curl` on FreeBSD, `pkg_add curl` on NetBSD):

```bash
curl -fsSL https://raw.githubusercontent.com/yazeed/proc-cli/main/install.sh | sh
```

Does not update itself. Run it again for a newer version. `cargo binstall proc-cli` and `npm install -g proc-cli` download the same binaries. On other CPUs, build it with `cargo install proc-cli`.

**pkgsrc**: the package is `sysutils/proc-cli`, in pkgsrc since 2026-11-04. From a current pkgsrc tree: `cd /usr/pkgsrc/sysutils/proc-cli && make install`. The maintainer sends each release to pkgsrc, where a pkgsrc developer commits it.

**FreeBSD port and package**: `sysutils/proc-cli`, in the ports tree since 2026-12-11. On x86_64, FreeBSD's build servers make it a package in the `latest` package branch: `pkg install proc-cli`, updated with `pkg upgrade`. FreeBSD's default branch is `quarterly`, which gets it starting with 2027Q1; until then, switch pkg to `latest` as [the FreeBSD Handbook](https://docs.freebsd.org/en/books/handbook/ports/) shows. The repository is called `FreeBSD-ports` on FreeBSD 15 and `FreeBSD` on 14:

```sh
mkdir -p /usr/local/etc/pkg/repos
# FreeBSD 15
echo 'FreeBSD-ports: { url: "pkg+https://pkg.FreeBSD.org/${ABI}/latest" }' >> /usr/local/etc/pkg/repos/FreeBSD.conf
# FreeBSD 14
echo 'FreeBSD: { url: "pkg+https://pkg.FreeBSD.org/${ABI}/latest" }' >> /usr/local/etc/pkg/repos/FreeBSD.conf
```

A new version reaches the package once the build servers rebuild it, so it can trail the ports tree. On other CPUs (there is no aarch64 package yet), or for the newest version straight away, build the port from a ports tree on the main branch: `cd /usr/ports/sysutils/proc-cli && make install clean` (install the `rust` package first, or the port builds Rust too). The maintainer sends each release to FreeBSD, where a ports committer commits it.

proc-cli reads ports with `sockstat` and open files with `fstat`, both in the base system, so it needs nothing else installed. Once a directory is deleted, the kernel forgets that it was a process's working directory, so `proc in` a deleted directory exits 4 here, where Linux and macOS still find the processes in it.

## Any system, with a language package manager

**npm, yarn, pnpm or bun.** The package downloads the binary for your platform the first time you run `proc`, and checks its SHA-256 checksum.

```bash
npm install -g proc-cli
yarn global add proc-cli
pnpm add -g proc-cli
bun install -g proc-cli
```

Update with `npm update -g proc-cli` (or your tool's equivalent).

**Cargo**, from source with [Rust](https://rustup.rs), or as a pre-built binary with [cargo-binstall](https://github.com/cargo-bins/cargo-binstall):

```bash
cargo install proc-cli
cargo binstall proc-cli
```

Run the same command again to update.

**PyPI.** The wheel holds the release binary, so no Python code runs. Wheels exist for macOS (Apple silicon and Intel), Linux (x86_64 and ARM64, glibc and musl) and Windows (x86_64):

```bash
pip install proc-cli
pipx install proc-cli
uv tool install proc-cli
```

Update with `pip install --upgrade proc-cli`, `pipx upgrade proc-cli` or `uv tool upgrade proc-cli`.

## Nix

nixpkgs has proc-cli, built for Linux and Apple-silicon Macs, with its man pages (`man proc`, and one per command: `man proc-kill`) and shell completions. NixOS 26.11 has `man proc` only:

```bash
# install it
nix profile install nixpkgs#proc-cli
# or run it once without installing
nix run nixpkgs#proc-cli -- on :3000
```

On NixOS or with home-manager, add `pkgs.proc-cli` to `environment.systemPackages` or `home.packages`. `nixpkgs#` in a command reads the nixpkgs-unstable channel; NixOS has it on the nixos-unstable channel and in NixOS 26.11. Update with `nix profile upgrade proc-cli` (or your system's rebuild). nixpkgs' update bot brings each release, so a new version arrives there after its update is merged, not the moment it is tagged.

The flake in this repository installs a release as soon as it is tagged, on Linux and Apple-silicon Macs. nixpkgs no longer builds for Intel Macs, so on an Intel Mac the last version the flake builds is 2.5.0 (`nix profile install github:yazeed/proc-cli/v2.5.0`, built from nixpkgs 26.05, which nixpkgs supports until the end of 2026); later versions come from Homebrew or the release binary.

```bash
# install the latest release, with the man pages and shell completions
nix profile install github:yazeed/proc-cli/v{{ site.data.release.version }}
# or run it once without installing
nix run github:yazeed/proc-cli/v{{ site.data.release.version }} -- on :3000
```

Does not update itself. Without `/v{{ site.data.release.version }}` the flake builds the main branch, which can be ahead of the latest release.

## Docker

`--pid=host` lets proc-cli see the host's processes, and `--net=host` its ports (for `on :port`, `ports` and `free`). `--cap-add SYS_PTRACE --security-opt apparmor=unconfined` lets it see which process holds a port or a file when that process belongs to a user other than root, as most dev servers do: Docker drops that capability by default, and on a host with AppArmor (Ubuntu and Debian have it on) Docker's default profile blocks those reads even with the capability. Without both, proc-cli can't read those processes' open files and sockets. On Docker Desktop, which has no AppArmor, the second flag changes nothing. The image is also published as `yazeed/proc`.

```bash
docker run --rm -it --pid=host --net=host --cap-add SYS_PTRACE --security-opt apparmor=unconfined yazeed/proc-cli
```

Update with `docker pull yazeed/proc-cli`.

The image is proc-cli's static Linux binary on [distroless](https://github.com/GoogleContainerTools/distroless), with nothing else in it: no shell and no package manager. To add proc-cli to an image of your own, copy the binary out of it:

```dockerfile
COPY --from=yazeed/proc-cli /usr/local/bin/proc /usr/local/bin/proc
```

## Release files

Every release on the [releases page](https://github.com/yazeed/proc-cli/releases/latest) has the binaries for macOS, Linux, Windows, FreeBSD and NetBSD, the `.deb` and `.rpm` files, and `checksums.txt`. Download a file and put the binary on your `PATH`. Nothing updates it.

## Check it works

```bash
proc --version
proc ports
```

## Teach your coding agent

The [agent skill](skill) teaches Claude Code, Codex, Cursor, Gemini CLI and others when to reach for proc-cli:

```bash
npx skills add yazeed/proc-cli
```

## Shell completions

The Nix package, the `.deb` and `.rpm` files, the apt repository (which holds the same `.deb` files), the Ubuntu PPA and COPR install the completions and the man pages (NixOS 26.11 installs `man proc` only). With any other install method, add them yourself:

```bash
proc completions bash > /etc/bash_completion.d/proc          # bash
proc completions zsh > ~/.zsh/completions/_proc               # zsh
proc completions fish > ~/.config/fish/completions/proc.fish  # fish
```

## Man page

```bash
sudo proc manpage --dir /usr/local/share/man/man1
man proc        # every command, and the examples
man proc-kill   # one command, with all its flags
```

`proc manpage` alone prints `proc.1`; `--dir` writes it and a page for each command.
