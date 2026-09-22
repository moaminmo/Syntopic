# Implementation evidence

Reviewed 2026-09-16. A passing build is distinguished from executed numerical tests and interactive host validation.

| Capability | Implementation | Verification |
|---|---|---|
| Euclidean welding and volume centroid | [Code](src/lib.rs) | [Evidence](tests/test_mesh.py): Cross-cell welding, diagonal separation, uneven surface sampling and open-surface rejection |
| Extruded Boolean holes | [Code](src/lib.rs) | [Evidence](tests/test_mesh.py): Nested footprint partition preserves analytical volume and closed orientation |
| Wire crossing | [Code](src/lib.rs) | [Evidence](tests/test_mesh.py): Segment crosses a cell while its midpoint lies outside |
| Graph / Python integration | [Code](src/lib.rs) | [Evidence](tests/test_mesh.py): Paths, Cypher escaping and COMPAS bridge |

## Second-review corrections

Distance-based vertex welding; actual volume centroid; hole-preserving extrusion; segment-based wire contact; duplicate ray-hit consolidation; six new analytical regressions.

## Explicit boundaries

Boolean decomposition uses each input mesh’s first face as an XY footprint and a shared extrusion height. It is not a general 3D solid Boolean kernel. Plane slicing leaves open cut boundaries. Ray/segment checks use fan-triangulated faces and floating-point tolerances; use triangulated or convex faces and independently check boundary/coplanar cases. Contact projection is tolerance-based. The IFC reader supports a small textual subset, not general IFC. Cypher CREATE statements can duplicate data on repeated import. Shortest paths use a binary-heap Dijkstra search with O((V + E) log(V + E)) time including duplicate queue entries. No language-model GraphRAG pipeline is included.

## Evidence scope

20 Python tests. These checks cover the stated fixtures; they are not a proof of correctness on all inputs. No universal performance, state-of-the-art, production-readiness or scientific novelty claim is made. The repository includes CI configuration; remote CI execution has not been asserted.
