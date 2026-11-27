#!/usr/bin/env bash
# Build only: no dependency installation and no changes to the installed system.
set -euo pipefail

if (( $# < 2 || $# > 3 )); then
    echo "Usage: $0 SOURCE_ROOT OUTPUT_DIR [RELEASE_WITHOUT_DIST]" >&2
    exit 2
fi

source_root=$(realpath -- "$1")
output_dir=$(realpath -m -- "$2")
build_release=${3:-3.mouse.navigation.shm.overviewzoom}
script_dir=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)
binary="$source_root/target/release/niri"

if [[ ! $build_release =~ ^[[:alnum:]][[:alnum:].+_]*$ ]]; then
    echo "Invalid RPM release: $build_release" >&2
    exit 2
fi
# These paths are expanded by RPM and then quoted in its shell script.
for path in "$source_root" "$output_dir"; do
    if [[ $path == *$'\n'* || $path == *'"'* || $path == *'%'* || $path == *'`'* || $path == *'$'* || $path == *\\* ]]; then
        echo "Unsupported character in packaging path: $path" >&2
        exit 2
    fi
done
if [[ ! -x $binary ]]; then
    echo "Missing release binary: $binary" >&2
    exit 1
fi

rpm_name=$(rpmspec -q --qf '%{NAME}-%{VERSION}-%{RELEASE}.%{ARCH}.rpm' \
    --define "build_release $build_release" "$script_dir/niri.spec")
rpm_path="$output_dir/RPMS/$(rpm --eval '%{_arch}')/$rpm_name"
if [[ -e $rpm_path || -L $rpm_path ]]; then
    echo "Refusing to overwrite existing RPM: $rpm_path" >&2
    exit 1
fi

mkdir -p -- "$output_dir"/{BUILD,BUILDROOT,RPMS,SOURCES,SPECS,SRPMS,completions,tmp}
cp -- "$script_dir/niri.spec" "$output_dir/SPECS/niri.spec"
"$binary" --version > "$output_dir/binary-version.txt"
"$binary" completions bash > "$output_dir/completions/niri"
"$binary" completions fish > "$output_dir/completions/niri.fish"
"$binary" completions zsh > "$output_dir/completions/_niri"
sha256sum -- "$binary" "$source_root/Cargo.lock" > "$output_dir/source-inputs.sha256"
git_root=$(git -C "$source_root" rev-parse --show-toplevel 2>/dev/null || true)
if [[ $git_root == "$source_root" ]]; then
    git -C "$source_root" rev-parse --verify HEAD > "$output_dir/source-commit.txt"
    git -C "$source_root" status --short > "$output_dir/source-status.txt"
fi

rpmbuild -bb \
    --define "_topdir $output_dir" \
    --define "_tmppath $output_dir/tmp" \
    --define "source_root $source_root" \
    --define "completions_root $output_dir/completions" \
    --define "build_release $build_release" \
    "$output_dir/SPECS/niri.spec" 2>&1 | tee "$output_dir/rpmbuild.log"

test -f "$rpm_path"
rpm -qpi -- "$rpm_path" > "$output_dir/rpm-info.txt"
rpm -qpl -- "$rpm_path" > "$output_dir/rpm-files.txt"
rpm -qpR -- "$rpm_path" > "$output_dir/rpm-requires.txt"
# Local custom RPMs are unsigned; verify their header and payload digests.
rpm -K --nosignature -- "$rpm_path" > "$output_dir/rpm-integrity.txt"
sha256sum -- "$rpm_path" | tee "$output_dir/SHA256SUMS"
