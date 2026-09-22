# Validation

## Current review — 2026-09-16

**Executed suite:** 20 Python tests.

Reproduce with the build and test commands in [README.md](README.md). The local environment used Windows x64, CPython 3.14, Rust 1.96 and the installed .NET / native SDKs. Exact dependencies are recorded in package manifests and lockfiles. Native Python extensions were rebuilt in release mode before testing.

Distance-based vertex welding; actual volume centroid; hole-preserving extrusion; segment-based wire contact; duplicate ray-hit consolidation; six new analytical regressions.

See [CLAIMS.md](CLAIMS.md) for direct implementation-to-test links.

## Remaining validation boundaries

Boolean decomposition uses each input mesh’s first face as an XY footprint and a shared extrusion height. It is not a general 3D solid Boolean kernel. Plane slicing leaves open cut boundaries. Ray/segment checks use fan-triangulated faces and floating-point tolerances; use triangulated or convex faces and independently check boundary/coplanar cases. Contact projection is tolerance-based. The IFC reader supports a small textual subset, not general IFC. Cypher CREATE statements can duplicate data on repeated import. Shortest paths use a binary-heap Dijkstra search with O((V + E) log(V + E)) time including duplicate queue entries. No language-model GraphRAG pipeline is included.

Interactive Rhino/Revit behaviour, where applicable, has not been exercised in this review. Record host version, input model, expected geometry, observed output and logs when performing integration tests. Report benchmark inputs, hardware, release profile, repetitions and raw measurements before making comparative performance claims.

<details>
<summary>First-review historical record (superseded where the current review differs)</summary>

# Validation record

Date: 2026-09-16. Local platform: Windows x64, CPython 3.14.2, Rust/Cargo 1.96.0, .NET SDK 10.0.300. Native C++: MSVC 19.51. The .NET core-check projects target .NET 8.

## Observed results

Release stable-ABI module built and 11 Python checks passed, including invalid tolerances, mesh indices, paths, escaped Cypher values and COMPAS bridge import.

Automated test/check count: **11**. These are small regression suites, not complete correctness evidence. Build success and host runtime validation are separate. CI definitions are supplied; GitHub-hosted runs have not yet occurred.

## Corrections in this revision

- Fixed mixed Python/Rust packaging and enabled required PyO3 clone and extension-module features.
- Rejected nonfinite mesh coordinates and invalid cleaning/registry tolerances; checked graph endpoints.
- Fixed COMPAS Mesh import and escaped Cypher keys, strings, booleans and nulls.
- Documented quantised cleaning, vertex-average centroid, midpoint containment and limited IFC parsing.

## Remaining release gates

- Validate adjacency areas and normals, aperture subtraction and plane slicing against analytic fixtures and an independent kernel.
- Extrusion currently ignores polygon holes; do not use it where interior rings must survive.
- Cypher serialization is tested as text but not against a live Neo4j instance; imports are not idempotent.
- IFC support is a restricted parser; full IFC and GraphRAG support are not established.

## Reproduce

Run the commands in README.md from a fresh checkout. Record dependency lockfiles, operating system, host version and full test output. For benchmarks also report CPU, release profile, input generator, repetitions and raw timings. No general performance, novelty, manufacturability or security guarantee follows from the present tests.

Status: suitable for transparent source review as a research prototype. A stable production release is not certified by this record.


</details>
