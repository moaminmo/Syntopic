# Syntopic

Spatial adjacency graph and routing toolkit for architectural meshes and linear elements. Geometry and graph kernels are implemented in Rust (`syntopic-aec`) and exposed to Python (`import syntopic`) via PyO3 with an optional COMPAS bridge.

![Shortest-path routing over exported spatial graph](publication/evidence.png)

In the [retained example](publication/README.md), the exported spatial graph selects the shorter Euclidean route and traverses a zero-length edge between distinct nodes, retaining both graph data and Cypher output.

## How it works

- **Cleaning & centroids (`src/lib.rs`):** Deterministic Euclidean tolerance welding across neighboring spatial buckets. Closed, consistently oriented meshes use signed tetrahedral volume integrals for centroids; open meshes fall back explicitly to vertex averaging during graph construction.
- **Extruded planar Booleans:** Partitions XY footprints from each mesh's first face with a shared extrusion height while preserving interior holes.
- **Contact & routing:** Wire contacts test endpoints and segment-triangle crossings (not midpoints only). Shortest paths use binary-heap Dijkstra in `O((V + E) log(V + E))` time and reject non-finite lengths.

```mermaid
flowchart LR
    A["Meshes + wires + apertures"] --> B["Spatial index + contact tests"]
    B --> C["Attributed adjacency graph"]
    C --> D["Paths / Cypher / COMPAS"]
```

## Build and test

Package name: `syntopic-aec` (import as `syntopic`). Targets CPython 3.9+ stable ABI (`abi3-py39`).

```sh
python -m venv .venv
python -m pip install maturin pytest
maturin develop --release
python -m pytest tests -q
```

Quick example:

```python
from syntopic import Mesh, Vector3D

mesh = Mesh([Vector3D(0, 0, 0), Vector3D(1, 0, 0), Vector3D(0, 1, 0)], [[0, 1, 2]])
cleaned = mesh.clean(1e-6)
print(cleaned.faces)
```

Optional COMPAS integration: `pip install compas`.

## Limitations

- Extruded Booleans operate on each mesh's first face as an XY footprint with a shared height—not a general 3D solid Boolean kernel.
- Plane slicing leaves open cut boundaries; ray/segment checks fan-triangulate faces in floating point, so check boundary and coplanar cases separately.
- The IFC loader supports a minimal textual subset only.
- Cypher `CREATE` statements can duplicate nodes/edges if imported repeatedly.
- No LLM or GraphRAG pipeline is included.

See [CLAIMS.md](CLAIMS.md), [VALIDATION.md](VALIDATION.md), and [CHANGELOG.md](CHANGELOG.md).

## License

MIT License. See [LICENSE](LICENSE).
