#!/bin/bash
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
command -v docker >/dev/null || { echo 'A Linux Docker engine is required' >&2; exit 1; }
[[ $(docker info -f '{{.OSType}}') == linux ]] || { echo 'Select a Linux Docker engine' >&2; exit 1; }
[[ -z $(git status --porcelain) ]] || { echo 'Build from a clean commit' >&2; exit 1; }
out=$(pwd)/build/iso
mkdir -p "$out"
[[ -z $(ls -A "$out") ]] || { echo "Move previous artifacts out of $out before starting"; exit 1; }
tmp=$(mktemp -d)
volume=$(docker volume create)
cleanup() { docker volume rm "$volume" >/dev/null; rm -rf -- "$tmp"; }
trap cleanup EXIT
git archive HEAD | tar -x -C "$tmp"
tag=$(docker build --platform linux/amd64 -q -f "$tmp/system/config/Dockerfile" "$tmp")
opts=(--rm --platform linux/amd64 --mount "type=bind,src=$tmp,dst=/src,readonly")
docker run "${opts[@]}" -v "$volume:/inputs" "$tag" sh -ec 'free=$(df -Pk / | awk "END {print \$4}"); test "$free" -ge 8388608 || { echo "Need 8 GiB free inside Docker" >&2; exit 1; }; python3 /src/build/scripts/fetch.py'
for n in 1 2; do
    mkdir "$out/run$n"
    docker run "${opts[@]}" -v "$volume:/inputs:ro" --network none --cap-add SYS_ADMIN --cap-add SYS_CHROOT \
        --security-opt apparmor=unconfined --security-opt seccomp=unconfined \
        -e SOURCE_SHA="$(git rev-parse HEAD)" -e SOURCE_DATE_EPOCH="$(git log -1 --format=%ct)" \
        -e BUILDER_ID="$tag" -v "$out/run$n:/out" "$tag" bash -ec 'mkdir /work; bash /src/build/scripts/assemble.sh'
done
cmp "$out/run1/"*.iso.sha256 "$out/run2/"*.iso.sha256 || { echo 'Independent builds differ' >&2; exit 1; }
cp "$out/run2/"*.iso.sha256 "$out/rebuild.sha256"
mv "$out"/run1/* "$out/"
rm -rf "$out/run2"
rmdir "$out/run1"
mkdir -p "$out/tests"
kvm=()
[[ -r /dev/kvm && -w /dev/kvm ]] && kvm=(--device /dev/kvm)
docker run "${opts[@]}" --network none "${kvm[@]}" -v "$out:/out" "$tag" python3 /src/tests/vm/qualify.py
