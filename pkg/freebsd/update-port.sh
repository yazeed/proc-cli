#!/bin/sh
# Moves the FreeBSD port sysutils/proc-cli to VERSION in a ports tree, builds
# and checks it, copies its files back to pkg/freebsd/ and writes the patch
# for Bugzilla (RELEASE.md, "After the tag: FreeBSD port"):
#   pkg/freebsd/update-port.sh VERSION OUT_DIR
# OUT_DIR gets proc-cli-VERSION-freebsd.patch and `kind`: "new" while the
# port is not in the tree (the patch adds it, with its SUBDIR line), "update"
# once it is (the patch moves the tree's port to VERSION). An update starts
# from the port in the tree and ends at this repository's Makefile and
# pkg-descr, so changes made here reach FreeBSD. FREEBSD_BASE names a
# directory with the Makefile and pkg-descr sent for the version the tree
# has: if the tree's differ from those, a committer changed them, and the
# script stops rather than undo it (bring the change into pkg/freebsd/ first).
# PORTREVISION is not compared: FreeBSD raises it on every Rust port when
# lang/rust moves, and a new DISTVERSION drops it. Runs as root on
# FreeBSD with git, portlint and the rust package from pkg's latest branch,
# the newest packaged Rust (it can trail the tree's lang/rust: see the
# build below). The release's
# update-freebsd job runs it in a vmactions VM; PORTS names an existing tree
# (default /usr/ports, cloned if missing). Before the tag, VERSION has no
# download: PROC_SOURCE then names a tarball of the checkout with
# proc-cli-VERSION/ at its top (git archive --prefix=proc-cli-VERSION/, as the
# release's dry run makes it), and the port takes it as its distfile.
set -eu

version=${1:?usage: update-port.sh VERSION OUT_DIR}
out=${2:?usage: update-port.sh VERSION OUT_DIR}
here=$(cd "$(dirname "$0")" && pwd)
ports=${PORTS:-/usr/ports}
port=$ports/sysutils/proc-cli
files="Makefile Makefile.crates distinfo pkg-descr"
# Written here; Makefile.crates and distinfo are generated below
ours="Makefile pkg-descr"
# The framework finds its makefiles through PORTSDIR (default /usr/ports)
# DEVELOPER=yes makes stage-qa run all its checks
export BATCH=yes DEVELOPER=yes LC_ALL=C PORTSDIR="$ports"

fail() { echo "update-port.sh: $*" >&2; exit 1; }

mkdir -p "$out"
out=$(cd "$out" && pwd)
[ -e "$ports/.git" ] || git clone --quiet --depth 1 https://git.FreeBSD.org/ports.git "$ports"

# A committed port must still be what was sent for its version, so starting
# from this repository's files undoes no committer's change
if [ -d "$port" ]; then
    kind=update
    base=${FREEBSD_BASE:?FREEBSD_BASE names the Makefile and pkg-descr sent for the version the ports tree has}
    for f in $ours; do
        if ! grep -v '^PORTREVISION=' "$port/$f" | diff -u "$base/$f" - >&2; then
            fail "the ports tree's $f differs from the one sent for its version (above): bring that change into pkg/freebsd/$f, then run this again"
        fi
    done
    for f in $ours; do cp "$here/$f" "$port/"; done
else
    kind=new
    mkdir "$port"
    for f in $files; do cp "$here/$f" "$port/"; done
fi

[ "$(grep -c '^DISTVERSION=' "$port/Makefile")" -eq 1 ] || fail "expected one DISTVERSION= line in the port's Makefile"
sed -i '' "s/^DISTVERSION=.*/DISTVERSION=	$version/" "$port/Makefile"

cd "$port"
# The name GitHub's download of the tag has in distinfo; a wrong one here
# would make makesum fetch it, and fail, since the tag doesn't exist yet
if [ -n "${PROC_SOURCE:-}" ]; then
    distdir=$(make -V DISTDIR)
    mkdir -p "$distdir"
    cp "$PROC_SOURCE" "$distdir/yazeed-proc-cli-v${version}_GH0.tar.gz"
fi
make makesum
# Extracted first: otherwise cargo-crates prints the framework's progress
# lines (===> ...) into the list too
make extract
make cargo-crates > Makefile.crates.new
head -n 1 Makefile.crates.new | grep -q '^CARGO_CRATES=' ||
    fail "make cargo-crates did not start with CARGO_CRATES=: $(head -n 1 Makefile.crates.new)"
! grep -q '^===>' Makefile.crates.new || fail "make cargo-crates printed progress lines into the crate list"
mv Makefile.crates.new Makefile.crates
make makesum

# The work directory was extracted with the old crate list: built there, proc
# would get the last release's crates, not the ones this Cargo.lock locks
# (2.4.0's dry run built itoa 1.0.18 against 1.0.19). Extracted again, it has
# the ones the port lists
make clean
# Built with the Rust installed, not the tree's lang/rust: when lang/rust
# moves, pkg's latest branch trails it until its next build, and the framework
# would build Rust and LLVM from source, past the job's 90 minutes (2.6.0's
# dry run: rust 1.99.1 packaged, the tree at 1.100.1). proc-cli needs Rust 1.88
# (Cargo.toml's rust-version), and cargo refuses an older one, so any packaged
# Rust builds it; FreeBSD's builders still use the tree's
make CARGO_BUILDDEP=any-version stage check-plist stage-qa package
pkg add -f "work/pkg/proc-cli-$version.pkg"
printed=$(/usr/local/bin/proc --version | head -n 1)
[ "$printed" = "proc $version" ] || fail "the installed proc prints '$printed', not 'proc $version'"
echo "installed and run: $printed"
make clean

# A new port is listed in sysutils/Makefile, in alphabetical order
if [ "$kind" = new ] && ! grep -q '^    SUBDIR += proc-cli$' "$ports/sysutils/Makefile"; then
    awk '!done && /^    SUBDIR \+= / && $3 > "proc-cli" { print "    SUBDIR += proc-cli"; done = 1 } { print }' \
        "$ports/sysutils/Makefile" > "$out/sysutils-Makefile"
    cp "$out/sysutils-Makefile" "$ports/sysutils/Makefile"
    rm "$out/sysutils-Makefile"
    grep -q '^    SUBDIR += proc-cli$' "$ports/sysutils/Makefile" || fail "found no place for proc-cli in sysutils/Makefile"
fi

for f in $files; do cp "$port/$f" "$here/"; done

# portlint checks the port's files are in git, so they are added first
cd "$ports"
git add sysutils/proc-cli sysutils/Makefile
(cd "$port" && portlint -AC)

if [ "$kind" = new ]; then
    printf 'sysutils/proc-cli: Add new port\n\n%s\n\nWWW: https://proc-cli.com/\n' "$(cat "$port/pkg-descr")" > "$out/message"
else
    printf 'sysutils/proc-cli: Update to %s\n' "$version" > "$out/message"
fi
git -c user.name="Yazeed Al Oyoun" -c user.email=me@yazeed.com commit --quiet -F "$out/message"
rm "$out/message"
git format-patch -1 --stdout > "$out/proc-cli-$version-freebsd.patch"
echo "$kind" > "$out/kind"
git show --stat HEAD
echo "patch ($kind): $out/proc-cli-$version-freebsd.patch"
