# Source release review — 19 September 2026

## Corrections in this review

Binary-heap shortest paths replace quadratic vertex scans; stable hypot distances avoid unnecessary overflow and invalid distances are rejected.

## Intended use

**Spatial adjacency and architectural graph queries.** This is a source distribution for reproducible research and supervised evaluation. A public source release does not certify a machine, material, building or autonomous workflow.

| Contract | Current implementation |
|---|---|
| Input | Validated meshes in consistent units, wires and contact tolerance |
| Output | Attributed spatial graph, routes and Cypher statements |
| Executed local checks | 20 Python tests |
| Implementation | [Source](src/lib.rs) |
| Reproducible evidence | [Tests](tests/test_mesh.py) |

## Workshop or laboratory workflow

Use triangulated or convex faces for contact queries, check representative contact witnesses, and interpret route weights as centroid distances rather than traversable paths.

Record the input checksum, source revision, dependency versions, host version, units, tolerances, settings and output checksum for every evaluated specimen. The example fixtures establish specific behaviours; representative project data must be evaluated separately.

## Acceptance still required

Restricted footprint extrusion and IFC parsing are not general 3D Boolean/IFC support.

No comparison in this review establishes universal optimality or state-of-the-art superiority. Algorithm choice is justified by the task and tested numerical behaviour. Independent benchmarks should compare the same inputs, correctness criteria and hardware, retaining raw timings and failure cases.

## Publication package

- README, license, source, build metadata and regression tests are included.
- Publish each project as a separate repository, preserving third-party attribution.
- Build from the documented dependencies; proprietary SDKs and compiled outputs are excluded from the source archive.
- Run the provided CI on the actual repository before tagging a release. Local results are not GitHub-hosted CI results.
- Cite the exact version or commit used; no DOI, paper acceptance or external certification is asserted.

## Retained publication evidence

The [executed example](publication/README.md) includes raw results, a reproducible figure, source links and a SHA-256 manifest. The [introduction draft](publication/linkedin.md) describes this evidence within its tested scope.
