# Syntopic
<!-- publication-example -->

![Turn spatial relationships into queries](publication/evidence.png)

The exported spatial graph chooses the shorter Euclidean route and correctly traverses a zero-length edge between distinct nodes. The same run retains the graph data and Cypher output.

[Run this example](publication/README.md) · [Release scope](SOURCE-RELEASE.md) · [Introduction draft](publication/linkedin.md)

## Implemented workflow

- Mesh cleaning, volume centroids and spatial adjacency construction.
- Hole-preserving footprint/extrusion operations within their documented domain.
- Heap-based shortest paths, attributed graphs and COMPAS/Python integration.

<!-- /publication-example -->

[Source release and practical use](SOURCE-RELEASE.md) · [Report a reproducible issue](CONTRIBUTING.md)


**Research software · MIT · Source and validation available**

Build spatial adjacency graphs from architectural meshes and linear elements. Rust handles geometric calculations and graph construction; Python exposes mesh, graph and COMPAS integration APIs.

[Quick start](#build-and-test) · [Implementation evidence](CLAIMS.md) · [Validation](VALIDATION.md) · [Contributing](CONTRIBUTING.md)

## How it works

Vertex cleaning performs deterministic Euclidean tolerance welding across neighbouring spatial buckets. Closed consistently oriented surfaces use signed tetrahedral volume integrals for their centroids; open surfaces use an explicitly named vertex-average fallback in graph construction. Extruded planar Boolean partitions preserve interior rings. Wire contacts consider endpoints and segment–triangle crossings, rather than only midpoints.

```mermaid
flowchart LR
    A["Meshes + wires + apertures"]
    B["Spatial index + contact tests"]
    C["Attributed adjacency graph"]
    D["Paths / Cypher / COMPAS"]
    A --> B --> C --> D
```

## Build and test

```sh
python -m venv .venv
# Activate .venv for your shell.
python -m pip install maturin pytest
maturin develop --release
python -m pytest tests -q
```

The optional COMPAS bridge requires `pip install compas`. The distribution name is `syntopic-aec`; the import is `syntopic`. The native module uses the CPython 3.9 stable ABI. Local runtime checks used Python 3.14 on Windows x64.

```python
from syntopic import Mesh, Vector3D
mesh = Mesh([Vector3D(0,0,0), Vector3D(1,0,0), Vector3D(0,1,0)], [[0,1,2]])
cleaned = mesh.clean(1e-6)
print(cleaned.faces)
```

## Implementation and evidence

| Capability | Implementation | Verification |
|---|---|---|
| Euclidean welding and volume centroid | [Code](src/lib.rs) | [Evidence](tests/test_mesh.py): Cross-cell welding, diagonal separation, uneven surface sampling and open-surface rejection |
| Extruded Boolean holes | [Code](src/lib.rs) | [Evidence](tests/test_mesh.py): Nested footprint partition preserves analytical volume and closed orientation |
| Wire crossing | [Code](src/lib.rs) | [Evidence](tests/test_mesh.py): Segment crosses a cell while its midpoint lies outside |
| Graph / Python integration | [Code](src/lib.rs) | [Evidence](tests/test_mesh.py): Paths, Cypher escaping and COMPAS bridge |

**Local validation:** 20 Python tests. Tests were run on Windows x64; this is a local result, not a remote CI badge. See [VALIDATION.md](VALIDATION.md) for commands and untested integration boundaries.

## Scope and assumptions

Boolean decomposition uses each input mesh’s first face as an XY footprint and a shared extrusion height. It is not a general 3D solid Boolean kernel. Plane slicing leaves open cut boundaries. Ray/segment checks use fan-triangulated faces and floating-point tolerances; use triangulated or convex faces and independently check boundary/coplanar cases. Contact projection is tolerance-based. The IFC reader supports a small textual subset, not general IFC. Cypher CREATE statements can duplicate data on repeated import. Shortest paths use a binary-heap Dijkstra search with O((V + E) log(V + E)) time including duplicate queue entries. No language-model GraphRAG pipeline is included.

## Method references

[COMPAS](https://compas.dev/) · [geo Boolean operations](https://docs.rs/geo/0.29.3/geo/algorithm/bool_ops/trait.BooleanOps.html)

References identify underlying methods and platforms. They do not establish novelty or comparative superiority of this implementation.

## Development

Changes and validation are recorded in [CHANGELOG.md](CHANGELOG.md) and [CLAIMS.md](CLAIMS.md). Issues are most useful with a minimal input, expected output, actual output and environment versions. See [CONTRIBUTING.md](CONTRIBUTING.md).

Copyright Mohammad Amin Moradi. Distributed under the [MIT License](LICENSE).


## Current source release

[Current release checks](RELEASE_CHECK.md) - locally checked 22 September 2026; research source distribution.
