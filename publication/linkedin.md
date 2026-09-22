# Syntopic — LinkedIn draft

## Post

Syntopic explores how architectural geometry can become a queryable spatial graph.

The Rust core covers mesh cleaning, volume-centroid calculations, adjacency, bounded extrusion operations and shortest-path queries. Python and COMPAS bridges connect the results to a design workflow, while graph attributes can be exported as Cypher.

In the attached headless example, the solver selects route 0–2–4–3 and handles a zero-length edge between two distinct, coincident nodes. Both the graph data and the exported query statements are retained.

The scope is deliberate: the extrusion operations are not a general 3D Boolean kernel. I am sharing the implemented geometry contracts, tests and examples so the graph can be inspected as carefully as the geometry behind it.

#SpatialComputing #ComputationalDesign #GraphAlgorithms #RustLang

## Image

Attach `evidence.png` as the main image.

**Alt text:** The exported spatial graph chooses the shorter Euclidean route and correctly traverses a zero-length edge between distinct nodes. The same run retains the graph data and Cypher output.

**Posting note:** Add the actual repository link after the repository has been created. No URL or release DOI has been invented.
