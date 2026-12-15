#!/usr/bin/env bash
# Reproduce CP14–CP14.2 formal checks without modifying the source tree.
set -euo pipefail
root=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)
version=$(lean --version)
printf '%s\n' "$version"
case "$version" in
  *'version 4.24.0,'*|*'version 4.24.0)'*) ;;
  *) printf '%s\n' 'Lean 4.24.0 is required; no toolchain was installed.' >&2; exit 1 ;;
esac
work=$(mktemp -d)
trap 'rm -rf -- "$work"' EXIT
cp "$root"/analysis/v0.2/cp9/formal/{A1IncR2,BQSAMV2Serialization,AuthorizationHistory}.lean "$work/"
cp "$root"/formal/{CanonicalCoverage,CanonicalSemanticClosure,CheckSemanticClosure,CanonicalImplementationCorrespondence,CheckImplementationCorrespondence}.lean "$work/"
cd "$work"
export LEAN_PATH="$PWD"
lean -o A1IncR2.olean A1IncR2.lean
lean -o BQSAMV2Serialization.olean BQSAMV2Serialization.lean
lean -o AuthorizationHistory.olean AuthorizationHistory.lean
lean -o CanonicalCoverage.olean CanonicalCoverage.lean
cat > CheckCoverage.lean <<'LEAN'
import CanonicalCoverage
#print axioms BQS.CP14.a1Win_of_acceptAt
#print axioms BQS.CP14.accept_post
#print axioms BQS.CP14.L_COV_conditional
#print axioms BQS.CP14.demoSem_premises
LEAN
lean CheckCoverage.lean
lean -o CanonicalSemanticClosure.olean CanonicalSemanticClosure.lean
lean CheckSemanticClosure.lean
lean -o CanonicalImplementationCorrespondence.olean CanonicalImplementationCorrespondence.lean
lean CheckImplementationCorrespondence.lean
