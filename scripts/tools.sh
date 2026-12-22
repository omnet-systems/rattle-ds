# Sourced by the other scripts: where Rattle is, and the words that its steps share.
#
# RATTLE_HOME is an installation by rattleup (default: ~/.rattle), which holds the compiler and the proved
# standard library. README.md says how to get one.
shopt -s globstar nullglob
export LC_ALL=C GLIBC_TUNABLES=glibc.malloc.top_pad=67108864:glibc.malloc.hugetlb=1:glibc.malloc.tcache_count=1000
home=${RATTLE_HOME:-$HOME/.rattle}
[ -x "$home/bin/rattle" ] && [ -d "$home/toolchain/root" ] || {
  echo "no Rattle in $home; install it as README.md says, or set RATTLE_HOME" >&2
  exit 1
}
home=$(realpath "$home")
tools=$home/toolchain/root
made=$tools/$(sed -n 's/^BIN=//p' "$home/toolchain/steps/layout")
threads=${RATTLE_THREADS:-$(nproc)}
libraries=core,os,access,heap,global,alloc,std
below=(core os access global alloc heap std)

rattle() { (cd "$tools" && nice -n "${RATTLE_NICE:-10}" "$home/bin/rattle" "$@"); }

# each OPTION END: the option before each library crate's file with that end.
each() { local c; for c in "${below[@]}"; do printf '%s\n%s\n' "$1" "$made/library/$c/$c.$2"; done; }

# The logic's folders, as the installation lists them for a step.
mapfile -t logic < <(grep -A1 '^--logic$' "$home/toolchain/steps/theorem.args" | grep -v '^--$')
mapfile -t linux_logic < <(grep -A1 '^--logic$' "$home/toolchain/steps/verdict.args" | grep -v '^--$')
logic+=(--checked-logic "$made/bazel/checked_logic" --logic-hashes "$made/bazel/logic.hashes")
linux_logic+=(--checked-logic "$made/bazel/checked_linux_logic" --logic-hashes "$made/bazel/linux_logic.hashes")
interfaces=(--interface "$made/library/core/core.rti" --interface "$made/library/std/std.rti")
codegen=(--codegen-interface "$made/library/core/core.rtc" --codegen-interface "$made/library/std/std.rtc")
mapfile -t contracts < <(each --contracts contracts)

# files OPTION FOLDER: the crate's files of specs/ or proofs/, as the steps take them.
files() { local f; for f in "$here/$2"/**/*.antt; do printf '%s\n%s\n' "$1" "${f#"$here/$2/"}=$f"; done; }

# The library crates as `build` takes them.
built=()
for c in "${below[@]}"; do built+=("$c=$made/library/$c/$c.rti"); done
