# Changelog

## Unreleased — source release review, 2026-09-18

Use deterministic binary-heap routing, stable Euclidean distances and explicit rejection of nonfinite route lengths. Added three regressions.

Added a practical source-release guide, reproducible issue form and citation metadata; refreshed README navigation and evidence. See [SOURCE-RELEASE.md](SOURCE-RELEASE.md) for remaining acceptance gates.

## Unreleased — second review, 2026-09-16

Distance-based vertex welding; actual volume centroid; hole-preserving extrusion; segment-based wire contact; duplicate ray-hit consolidation; six new analytical regressions.

Added an illustrated README and a capability-to-evidence matrix.

## Unreleased — 2026-09-16

- Fixed mixed Python/Rust packaging and enabled required PyO3 clone and extension-module features.
- Rejected nonfinite mesh coordinates and invalid cleaning/registry tolerances; checked graph endpoints.
- Fixed COMPAS Mesh import and escaped Cypher keys, strings, booleans and nulls.
- Documented quantised cleaning, vertex-average centroid, midpoint containment and limited IFC parsing.

See VALIDATION.md for remaining release gates.
