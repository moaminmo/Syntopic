use geo::algorithm::area::Area;
use geo::algorithm::bool_ops::BooleanOps;
use geo::{Centroid, Coord, LineString, Polygon};
use pyo3::exceptions::{PyIndexError, PyValueError};
use pyo3::prelude::*;
use rayon::prelude::*;
use rstar::{RTree, RTreeObject, AABB};
use std::cmp::Ordering;
use std::collections::{BinaryHeap, HashMap};

#[derive(Clone, Copy, PartialEq)]
struct RouteEntry {
    distance: f64,
    node: usize,
}
impl Eq for RouteEntry {}
impl Ord for RouteEntry {
    fn cmp(&self, other: &Self) -> Ordering {
        other
            .distance
            .total_cmp(&self.distance)
            .then_with(|| other.node.cmp(&self.node))
    }
}
impl PartialOrd for RouteEntry {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

fn cypher_value(value: &Bound<'_, PyAny>) -> PyResult<String> {
    use pyo3::types::{PyBool, PyFloat, PyInt, PyList, PyString, PyTuple};
    if value.is_none() {
        return Ok("null".into());
    }
    if value.is_instance_of::<PyBool>() {
        return Ok(if value.extract::<bool>()? {
            "true"
        } else {
            "false"
        }
        .into());
    }
    if value.is_instance_of::<PyString>() {
        return Ok(serde_json::to_string(&value.extract::<String>()?)
            .map_err(|e| PyValueError::new_err(e.to_string()))?);
    }
    if value.is_instance_of::<PyInt>() {
        return Ok(value.extract::<i64>()?.to_string());
    }
    if value.is_instance_of::<PyFloat>() {
        let number = value.extract::<f64>()?;
        if !number.is_finite() {
            return Err(PyValueError::new_err("Non-finite graph attribute"));
        }
        return Ok(number.to_string());
    }
    if value.is_instance_of::<PyList>() || value.is_instance_of::<PyTuple>() {
        let values = value
            .try_iter()?
            .map(|v| cypher_value(&v?))
            .collect::<PyResult<Vec<_>>>()?;
        return Ok(format!("[{}]", values.join(", ")));
    }
    Err(PyValueError::new_err(
        "Graph attributes must be scalars or lists of scalars",
    ))
}

/// Standard 3D vector representation.
#[pyclass(from_py_object)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Vector3D {
    #[pyo3(get, set)]
    pub x: f64,
    #[pyo3(get, set)]
    pub y: f64,
    #[pyo3(get, set)]
    pub z: f64,
}

#[pymethods]
impl Vector3D {
    #[new]
    pub fn new(x: f64, y: f64, z: f64) -> Self {
        Self { x, y, z }
    }
}

/// A custom wrapper representing a face leaf in the spatial R*-Tree index.
#[derive(Debug, Clone)]
pub struct SpatialFaceLeaf {
    pub mesh_index: usize,
    pub face_index: usize,
    pub aabb: AABB<[f64; 3]>,
}

impl RTreeObject for SpatialFaceLeaf {
    type Envelope = AABB<[f64; 3]>;
    fn envelope(&self) -> Self::Envelope {
        self.aabb
    }
}

/// Represents a 1D linear element (columns, beams, or wires).
#[pyclass(from_py_object)]
#[derive(Debug, Clone)]
pub struct Wire {
    #[pyo3(get, set)]
    pub start: Vector3D,
    #[pyo3(get, set)]
    pub end: Vector3D,
}

#[pymethods]
impl Wire {
    #[new]
    pub fn new(start: Vector3D, end: Vector3D) -> Self {
        Self { start, end }
    }
}

/// Represents any entity inside the topological hierarchy.
#[pyclass(from_py_object)]
#[derive(Debug, Clone)]
pub struct TopologicalEntity {
    #[pyo3(get, set)]
    pub id: usize,
    #[pyo3(get, set)]
    pub entity_type: String, // "Cell", "Shell", "Face", "Wire", "Vertex"
    #[pyo3(get, set)]
    pub parent_id: Option<usize>,
}

#[pymethods]
impl TopologicalEntity {
    #[new]
    pub fn new(id: usize, entity_type: String, parent_id: Option<usize>) -> Self {
        Self {
            id,
            entity_type,
            parent_id,
        }
    }
}

/// Represents a node inside the spatial network with flexible metadata.
#[pyclass(from_py_object)]
#[derive(Debug, Clone)]
pub struct GraphNode {
    #[pyo3(get)]
    pub index: usize,
    #[pyo3(get)]
    pub centroid: Vector3D,
    pub attributes: HashMap<String, Py<PyAny>>,
}

#[pymethods]
impl GraphNode {
    #[new]
    pub fn new(index: usize, centroid: Vector3D) -> Self {
        Self {
            index,
            centroid,
            attributes: HashMap::new(),
        }
    }

    pub fn set_attribute(&mut self, key: String, value: Py<PyAny>) {
        self.attributes.insert(key, value);
    }

    /// Safely fetches attribute or returns Python None, bypassing ambiguous conversion traits.
    pub fn get_attribute<'py>(&self, py: Python<'py>, key: String) -> Bound<'py, PyAny> {
        match self.attributes.get(&key) {
            Some(obj) => obj.bind(py).clone(),
            None => py.None().into_bound(py),
        }
    }

    /// Packs all attributes into a standard Python dictionary in Rust memory.
    pub fn get_all_attributes<'py>(
        &self,
        py: Python<'py>,
    ) -> PyResult<Bound<'py, pyo3::types::PyDict>> {
        let dict = pyo3::types::PyDict::new(py);
        for (k, v) in &self.attributes {
            dict.set_item(k, v.bind(py))?;
        }
        Ok(dict)
    }
}

/// Represents an edge inside the spatial network with flexible metadata.
#[pyclass(from_py_object)]
#[derive(Debug, Clone)]
pub struct GraphEdge {
    #[pyo3(get)]
    pub node_a: usize,
    #[pyo3(get)]
    pub node_b: usize,
    #[pyo3(get)]
    pub shared_area: f64,
    #[pyo3(get)]
    pub contact_centroid: Vector3D,
    #[pyo3(get)]
    pub contact_type: String,
    pub attributes: HashMap<String, Py<PyAny>>,
}

#[pymethods]
impl GraphEdge {
    #[new]
    pub fn new(
        node_a: usize,
        node_b: usize,
        shared_area: f64,
        contact_centroid: Vector3D,
        contact_type: String,
    ) -> Self {
        Self {
            node_a,
            node_b,
            shared_area,
            contact_centroid,
            contact_type,
            attributes: HashMap::new(),
        }
    }

    pub fn set_attribute(&mut self, key: String, value: Py<PyAny>) {
        self.attributes.insert(key, value);
    }

    pub fn get_attribute<'py>(&self, py: Python<'py>, key: String) -> Bound<'py, PyAny> {
        match self.attributes.get(&key) {
            Some(obj) => obj.bind(py).clone(),
            None => py.None().into_bound(py),
        }
    }

    pub fn get_all_attributes<'py>(
        &self,
        py: Python<'py>,
    ) -> PyResult<Bound<'py, pyo3::types::PyDict>> {
        let dict = pyo3::types::PyDict::new(py);
        for (k, v) in &self.attributes {
            dict.set_item(k, v.bind(py))?;
        }
        Ok(dict)
    }
}

/// Represents intersection contacts between 1D linear elements (wires/columns) and 3D cells (meshes).
#[pyclass(from_py_object)]
#[derive(Debug, Clone)]
pub struct WireContact {
    #[pyo3(get)]
    pub wire_index: usize,
    #[pyo3(get)]
    pub mesh_index: usize,
}

/// A high-performance spatial topological network mapping rooms, boundaries, and routing logic.
#[pyclass(from_py_object)]
#[derive(Debug, Clone)]
pub struct SpatialGraph {
    #[pyo3(get)]
    pub nodes: Vec<Py<GraphNode>>,
    #[pyo3(get)]
    pub edges: Vec<Py<GraphEdge>>,
    #[pyo3(get)]
    pub wire_contacts: Vec<WireContact>,
}

#[pymethods]
impl SpatialGraph {
    #[new]
    pub fn new(
        nodes: Vec<Py<GraphNode>>,
        edges: Vec<Py<GraphEdge>>,
        wire_contacts: Vec<WireContact>,
    ) -> Self {
        Self {
            nodes,
            edges,
            wire_contacts,
        }
    }

    /// Generates high-performance database-ready Cypher Queries for direct importing into Neo4j GraphRAG.
    pub fn to_cypher_queries(&self, py: Python<'_>) -> PyResult<Vec<String>> {
        let mut queries = Vec::new();

        // 1. Create Room nodes with embedded spatial/semantic attributes
        for node_py in &self.nodes {
            let node = node_py.bind(py).borrow();
            let mut attrs = format!(
                "index: {}, centroid_x: {}, centroid_y: {}, centroid_z: {}",
                node.index, node.centroid.x, node.centroid.y, node.centroid.z
            );
            for (k, v) in &node.attributes {
                let repr_str = cypher_value(v.bind(py))?;
                attrs.push_str(&format!(", `{}`: {}", k.replace('`', "``"), repr_str));
            }
            queries.push(format!("CREATE (r{}:Room {{{}}})", node.index, attrs));
        }

        // 2. Create adjacency shared-wall boundaries in Graph DB
        for edge_py in &self.edges {
            let edge = edge_py.bind(py).borrow();
            let mut attrs = format!(
                "area: {}, centroid_x: {}, centroid_y: {}, centroid_z: {}, contact_type: {}",
                edge.shared_area,
                edge.contact_centroid.x,
                edge.contact_centroid.y,
                edge.contact_centroid.z,
                serde_json::to_string(&edge.contact_type)
                    .map_err(|e| PyValueError::new_err(e.to_string()))?
            );
            for (k, v) in &edge.attributes {
                let repr_str = cypher_value(v.bind(py))?;
                attrs.push_str(&format!(", `{}`: {}", k.replace('`', "``"), repr_str));
            }
            queries.push(format!(
                "MATCH (a:Room {{index: {}}}), (b:Room {{index: {}}}) CREATE (a)-[:SHARES_WALL {{{}}}]->(b)",
                edge.node_a, edge.node_b, attrs
            ));
        }
        Ok(queries)
    }

    /// Dijkstra routing with a binary heap and deterministic node-index tie breaks.
    pub fn find_shortest_path(
        &self,
        py: Python<'_>,
        start: usize,
        end: usize,
    ) -> PyResult<Vec<usize>> {
        let node_count = self.nodes.len();
        if start >= node_count || end >= node_count {
            return Err(PyValueError::new_err(
                "Start or End node index out of bounds.",
            ));
        }

        let mut adj = vec![Vec::new(); node_count];
        for edge_py in &self.edges {
            let edge = edge_py.bind(py).borrow();
            if edge.node_a >= node_count || edge.node_b >= node_count {
                return Err(PyValueError::new_err("Edge endpoint out of bounds"));
            }
            let p_a = self.nodes[edge.node_a].bind(py).borrow().centroid;
            let p_b = self.nodes[edge.node_b].bind(py).borrow().centroid;
            let dist = (p_a.x - p_b.x).hypot(p_a.y - p_b.y).hypot(p_a.z - p_b.z);
            if !dist.is_finite() {
                return Err(PyValueError::new_err(
                    "Routing requires finite edge lengths",
                ));
            }
            adj[edge.node_a].push((edge.node_b, dist));
            adj[edge.node_b].push((edge.node_a, dist));
        }

        let mut dists = vec![f64::INFINITY; node_count];
        let mut parent = vec![None; node_count];
        let mut visited = vec![false; node_count];

        dists[start] = 0.0;
        let mut queue = BinaryHeap::new();
        queue.push(RouteEntry {
            distance: 0.0,
            node: start,
        });
        while let Some(RouteEntry {
            distance,
            node: u_idx,
        }) = queue.pop()
        {
            if visited[u_idx] || distance > dists[u_idx] {
                continue;
            }

            if u_idx == end {
                break;
            }
            visited[u_idx] = true;

            for &(v_idx, weight) in &adj[u_idx] {
                if !visited[v_idx] {
                    let new_dist = dists[u_idx] + weight;
                    if !new_dist.is_finite() {
                        return Err(PyValueError::new_err("Routing distance overflow"));
                    }
                    if new_dist < dists[v_idx] {
                        dists[v_idx] = new_dist;
                        parent[v_idx] = Some(u_idx);
                        queue.push(RouteEntry {
                            distance: new_dist,
                            node: v_idx,
                        });
                    }
                }
            }
        }

        if dists[end].is_infinite() {
            return Ok(Vec::new());
        }

        let mut path = Vec::new();
        let mut curr = Some(end);
        while let Some(node) = curr {
            path.push(node);
            curr = parent[node];
        }
        path.reverse();
        Ok(path)
    }
}

/// A high-performance polygonal mesh representation tailored for architectural geometry.
#[pyclass(from_py_object)]
#[derive(Debug, Clone)]
pub struct Mesh {
    #[pyo3(get)]
    pub vertices: Vec<Vector3D>,
    #[pyo3(get)]
    pub faces: Vec<Vec<usize>>,
}

#[pymethods]
impl Mesh {
    #[new]
    pub fn new(vertices: Vec<Vector3D>, faces: Vec<Vec<usize>>) -> PyResult<Self> {
        let mesh = Self { vertices, faces };
        mesh.validate()?;
        Ok(mesh)
    }

    pub fn validate(&self) -> PyResult<()> {
        if self
            .vertices
            .iter()
            .any(|v| !v.x.is_finite() || !v.y.is_finite() || !v.z.is_finite())
        {
            return Err(PyValueError::new_err("Mesh coordinates must be finite"));
        }
        let vertex_count = self.vertices.len();
        for (idx, face) in self.faces.iter().enumerate() {
            if face.len() < 3 {
                return Err(PyValueError::new_err(format!(
                    "Face {} has < 3 vertices.",
                    idx
                )));
            }
            for &v_idx in face {
                if v_idx >= vertex_count {
                    return Err(PyIndexError::new_err(format!(
                        "Face {} references out-of-bounds index {}.",
                        idx, v_idx
                    )));
                }
            }
        }
        Ok(())
    }

    /// Performs O(N) vertex welding and filters out degenerate/collapsed faces.
    pub fn clean(&self, tolerance: f64) -> PyResult<Self> {
        self.validate()?;
        if !tolerance.is_finite() || tolerance <= 0.0 {
            return Err(PyValueError::new_err(
                "Tolerance must be finite and positive",
            ));
        }
        let mut unique_vertices: Vec<Vector3D> = Vec::new();
        let mut buckets: HashMap<(i64, i64, i64), Vec<usize>> = HashMap::new();
        let mut remap = Vec::with_capacity(self.vertices.len());
        for &v in &self.vertices {
            let scaled = [v.x / tolerance, v.y / tolerance, v.z / tolerance];
            if scaled
                .iter()
                .any(|x| !x.is_finite() || x.abs() > i64::MAX as f64 / 2.0)
            {
                return Err(PyValueError::new_err(
                    "Coordinates/tolerance exceed spatial hash range",
                ));
            }
            let key = (
                scaled[0].floor() as i64,
                scaled[1].floor() as i64,
                scaled[2].floor() as i64,
            );
            let mut found = None;
            for dx in -1..=1 {
                for dy in -1..=1 {
                    for dz in -1..=1 {
                        if let Some(candidates) = buckets.get(&(key.0 + dx, key.1 + dy, key.2 + dz))
                        {
                            for &index in candidates {
                                let u = unique_vertices[index];
                                if (u.x - v.x).hypot(u.y - v.y).hypot(u.z - v.z) <= tolerance
                                    && found.is_none_or(|old| index < old)
                                {
                                    found = Some(index);
                                }
                            }
                        }
                    }
                }
            }
            let index = found.unwrap_or_else(|| {
                let index = unique_vertices.len();
                unique_vertices.push(v);
                buckets.entry(key).or_default().push(index);
                index
            });
            remap.push(index);
        }
        let mut faces = Vec::new();
        let mut seen = std::collections::HashSet::new();
        for face in &self.faces {
            let mut mapped: Vec<usize> = face.iter().map(|&i| remap[i]).collect();
            mapped.dedup();
            if mapped.first() == mapped.last() {
                mapped.pop();
            }
            let mut signature = mapped.clone();
            signature.sort_unstable();
            signature.dedup();
            if signature.len() >= 3 && signature.len() == mapped.len() && seen.insert(signature) {
                faces.push(mapped);
            }
        }
        Ok(Self {
            vertices: unique_vertices,
            faces,
        })
    }

    /// Arithmetic mean of vertices; valid for open meshes as a representative point.
    pub fn compute_vertex_centroid(&self) -> PyResult<Vector3D> {
        if self.vertices.is_empty() {
            return Err(PyValueError::new_err("Empty mesh has no centroid"));
        }
        let n = self.vertices.len() as f64;
        Ok(Vector3D::new(
            self.vertices.iter().map(|p| p.x / n).sum(),
            self.vertices.iter().map(|p| p.y / n).sum(),
            self.vertices.iter().map(|p| p.z / n).sum(),
        ))
    }

    /// Signed tetrahedron volume integral for a consistently oriented closed surface.
    pub fn compute_volume_centroid(&self) -> PyResult<Vector3D> {
        self.validate()?;
        if self.faces.is_empty() {
            return Err(PyValueError::new_err("Closed surface required"));
        }
        let mut edges: HashMap<(usize, usize), (usize, i32)> = HashMap::new();
        for f in &self.faces {
            for i in 0..f.len() {
                let (a, b) = (f[i], f[(i + 1) % f.len()]);
                let e = edges.entry((a.min(b), a.max(b))).or_default();
                e.0 += 1;
                e.1 += if a < b { 1 } else { -1 };
            }
        }
        if edges
            .values()
            .any(|&(count, winding)| count != 2 || winding != 0)
        {
            return Err(PyValueError::new_err(
                "Closed, consistently oriented surface required",
            ));
        }
        let origin = self.vertices[0];
        let mut volume6 = 0.0;
        let mut moment = [0.0; 3];
        for face in &self.faces {
            for k in 1..face.len() - 1 {
                let points = [
                    self.vertices[face[0]],
                    self.vertices[face[k]],
                    self.vertices[face[k + 1]],
                ];
                let a = Vector3D::new(
                    points[0].x - origin.x,
                    points[0].y - origin.y,
                    points[0].z - origin.z,
                );
                let b = Vector3D::new(
                    points[1].x - origin.x,
                    points[1].y - origin.y,
                    points[1].z - origin.z,
                );
                let c = Vector3D::new(
                    points[2].x - origin.x,
                    points[2].y - origin.y,
                    points[2].z - origin.z,
                );
                let det = a.x * (b.y * c.z - b.z * c.y) - a.y * (b.x * c.z - b.z * c.x)
                    + a.z * (b.x * c.y - b.y * c.x);
                volume6 += det;
                moment[0] += det * (a.x + b.x + c.x) / 4.0;
                moment[1] += det * (a.y + b.y + c.y) / 4.0;
                moment[2] += det * (a.z + b.z + c.z) / 4.0;
            }
        }
        if !volume6.is_finite() || volume6.abs() < f64::MIN_POSITIVE {
            return Err(PyValueError::new_err("Degenerate mesh volume"));
        }
        Ok(Vector3D::new(
            origin.x + moment[0] / volume6,
            origin.y + moment[1] / volume6,
            origin.z + moment[2] / volume6,
        ))
    }

    /// True 3D Freeform Mesh Slicing Engine. Splits an arbitrary mesh using a 3D Plane.
    /// Returns a tuple of two valid 3D meshes (above_plane_mesh, below_plane_mesh).
    pub fn slice_by_plane(&self, normal: Vector3D, origin: Vector3D) -> PyResult<(Mesh, Mesh)> {
        let norm_length = (normal.x * normal.x + normal.y * normal.y + normal.z * normal.z).sqrt();
        if !norm_length.is_finite()
            || norm_length < 1e-8
            || !origin.x.is_finite()
            || !origin.y.is_finite()
            || !origin.z.is_finite()
        {
            return Err(PyValueError::new_err("Invalid plane normal vector."));
        }
        let n = Vector3D::new(
            normal.x / norm_length,
            normal.y / norm_length,
            normal.z / norm_length,
        );

        let mut above_vertices = Vec::new();
        let mut above_faces = Vec::new();
        let mut below_vertices = Vec::new();
        let mut below_faces = Vec::new();

        let mut above_v_map = HashMap::new();
        let mut below_v_map = HashMap::new();

        let signed_dists: Vec<f64> = self
            .vertices
            .iter()
            .map(|&v| (v.x - origin.x) * n.x + (v.y - origin.y) * n.y + (v.z - origin.z) * n.z)
            .collect();

        for face in &self.faces {
            for k in 1..face.len() - 1 {
                let idxs = [face[0], face[k], face[k + 1]];
                let dists = [
                    signed_dists[idxs[0]],
                    signed_dists[idxs[1]],
                    signed_dists[idxs[2]],
                ];
                let verts = [
                    self.vertices[idxs[0]],
                    self.vertices[idxs[1]],
                    self.vertices[idxs[2]],
                ];

                let positive_count = dists.iter().filter(|&&d| d >= 0.0).count();

                if positive_count == 3 {
                    let f: Vec<usize> = idxs
                        .iter()
                        .map(|&idx| {
                            *above_v_map.entry(idx).or_insert_with(|| {
                                let new_id = above_vertices.len();
                                above_vertices.push(self.vertices[idx]);
                                new_id
                            })
                        })
                        .collect();
                    above_faces.push(f);
                } else if positive_count == 0 {
                    let f: Vec<usize> = idxs
                        .iter()
                        .map(|&idx| {
                            *below_v_map.entry(idx).or_insert_with(|| {
                                let new_id = below_vertices.len();
                                below_vertices.push(self.vertices[idx]);
                                new_id
                            })
                        })
                        .collect();
                    below_faces.push(f);
                } else {
                    let mut order = [0, 1, 2];
                    if (dists[0] >= 0.0) != (dists[1] >= 0.0)
                        && (dists[0] >= 0.0) != (dists[2] >= 0.0)
                    {
                        // V0 is solo
                    } else if (dists[1] >= 0.0) != (dists[0] >= 0.0)
                        && (dists[1] >= 0.0) != (dists[2] >= 0.0)
                    {
                        order = [1, 2, 0];
                    } else {
                        order = [2, 0, 1];
                    }

                    let v_solo = verts[order[0]];
                    let v_b = verts[order[1]];
                    let v_c = verts[order[2]];

                    let d_solo = dists[order[0]];
                    let d_b = dists[order[1]];
                    let d_c = dists[order[2]];

                    let t_ab = d_solo / (d_solo - d_b);
                    let i_ab = Vector3D::new(
                        v_solo.x + t_ab * (v_b.x - v_solo.x),
                        v_solo.y + t_ab * (v_b.y - v_solo.y),
                        v_solo.z + t_ab * (v_b.z - v_solo.z),
                    );

                    let t_ac = d_solo / (d_solo - d_c);
                    let i_ac = Vector3D::new(
                        v_solo.x + t_ac * (v_c.x - v_solo.x),
                        v_solo.y + t_ac * (v_c.y - v_solo.y),
                        v_solo.z + t_ac * (v_c.z - v_solo.z),
                    );

                    if d_solo >= 0.0 {
                        let id_solo = above_vertices.len();
                        above_vertices.push(v_solo);
                        let id_i1 = above_vertices.len();
                        above_vertices.push(i_ab);
                        let id_i2 = above_vertices.len();
                        above_vertices.push(i_ac);
                        above_faces.push(vec![id_solo, id_i1, id_i2]);

                        let id_b = *below_v_map.entry(idxs[order[1]]).or_insert_with(|| {
                            let n_id = below_vertices.len();
                            below_vertices.push(v_b);
                            n_id
                        });
                        let id_c = *below_v_map.entry(idxs[order[2]]).or_insert_with(|| {
                            let n_id = below_vertices.len();
                            below_vertices.push(v_c);
                            n_id
                        });
                        let id_i_ab_b = below_vertices.len();
                        below_vertices.push(i_ab);
                        let id_i_ac_b = below_vertices.len();
                        below_vertices.push(i_ac);

                        below_faces.push(vec![id_i_ab_b, id_b, id_c]);
                        below_faces.push(vec![id_i_ab_b, id_c, id_i_ac_b]);
                    } else {
                        let id_solo = below_vertices.len();
                        below_vertices.push(v_solo);
                        let id_i_ab = below_vertices.len();
                        below_vertices.push(i_ab);
                        let id_i_ac = below_vertices.len();
                        below_vertices.push(i_ac);
                        below_faces.push(vec![id_solo, id_i_ab, id_i_ac]);

                        let id_b = *above_v_map.entry(idxs[order[1]]).or_insert_with(|| {
                            let n_id = above_vertices.len();
                            above_vertices.push(v_b);
                            n_id
                        });
                        let id_c = *above_v_map.entry(idxs[order[2]]).or_insert_with(|| {
                            let n_id = above_vertices.len();
                            above_vertices.push(v_c);
                            n_id
                        });
                        let id_i_ab_a = above_vertices.len();
                        above_vertices.push(i_ab);
                        let id_i_ac_a = above_vertices.len();
                        above_vertices.push(i_ac);

                        above_faces.push(vec![id_i_ab_a, id_b, id_c]);
                        above_faces.push(vec![id_i_ab_a, id_c, id_i_ac_a]);
                    }
                }
            }
        }

        let above_mesh = Mesh::new(above_vertices, above_faces)?;
        let below_mesh = Mesh::new(below_vertices, below_faces)?;

        Ok((above_mesh, below_mesh))
    }
}

/// Internal geometric calculations for topological analyses.
struct GeometryKernel;

impl GeometryKernel {
    pub fn compute_face_plane(vertices: &[Vector3D], face: &[usize]) -> Option<(Vector3D, f64)> {
        let mut nx = 0.0;
        let mut ny = 0.0;
        let mut nz = 0.0;
        let len = face.len();
        if len < 3 {
            return None;
        }
        for i in 0..len {
            let v1 = vertices[face[i]];
            let v2 = vertices[face[(i + 1) % len]];
            nx += (v1.y - v2.y) * (v1.z + v2.z);
            ny += (v1.z - v2.z) * (v1.x + v2.x);
            nz += (v1.x - v2.x) * (v1.y + v2.y);
        }
        let length = (nx * nx + ny * ny + nz * nz).sqrt();
        if length < 1e-8 {
            return None;
        }
        let normal = Vector3D::new(nx / length, ny / length, nz / length);
        let p = vertices[face[0]];
        let d = -(normal.x * p.x + normal.y * p.y + normal.z * p.z);
        Some((normal, d))
    }

    pub fn get_plane_basis(normal: Vector3D) -> (Vector3D, Vector3D) {
        let temp = if normal.x.abs() < 0.9 {
            Vector3D::new(1.0, 0.0, 0.0)
        } else {
            Vector3D::new(0.0, 1.0, 0.0)
        };
        let ux = normal.y * temp.z - normal.z * temp.y;
        let uy = normal.z * temp.x - normal.x * temp.z;
        let uz = normal.x * temp.y - normal.y * temp.x;
        let u_len = (ux * ux + uy * uy + uz * uz).sqrt();
        let u = Vector3D::new(ux / u_len, uy / u_len, uz / u_len);

        let vx = normal.y * u.z - normal.z * u.y;
        let vy = normal.z * u.x - normal.x * u.z;
        let vz = normal.x * u.y - normal.y * u.x;
        (u, Vector3D::new(vx, vy, vz))
    }

    pub fn project_and_build_polygon(
        vertices: &[Vector3D],
        face: &[usize],
        origin: Vector3D,
        u: Vector3D,
        v: Vector3D,
    ) -> Polygon<f64> {
        let mut coords: Vec<Coord<f64>> = face
            .iter()
            .map(|&idx| {
                let p = vertices[idx];
                let dx = p.x - origin.x;
                let dy = p.y - origin.y;
                let dz = p.z - origin.z;
                Coord {
                    x: dx * u.x + dy * u.y + dz * u.z,
                    y: dx * v.x + dy * v.y + dz * v.z,
                }
            })
            .collect();
        if !coords.is_empty() && coords.first() != coords.last() {
            coords.push(*coords.first().unwrap());
        }
        Polygon::new(LineString::new(coords), vec![])
    }

    pub fn reconstruct_3d(
        u_val: f64,
        v_val: f64,
        origin: Vector3D,
        u: Vector3D,
        v: Vector3D,
    ) -> Vector3D {
        Vector3D::new(
            origin.x + u_val * u.x + v_val * v.x,
            origin.y + u_val * u.y + v_val * v.y,
            origin.z + u_val * u.z + v_val * v.z,
        )
    }

    /// High-performance Möller-Trumbore 3D Ray-Triangle intersection.
    pub fn ray_intersects_triangle(
        ray_origin: Vector3D,
        ray_dir: Vector3D,
        v0: Vector3D,
        v1: Vector3D,
        v2: Vector3D,
    ) -> Option<f64> {
        let epsilon = 1e-8;
        let edge1 = Vector3D::new(v1.x - v0.x, v1.y - v0.y, v1.z - v0.z);
        let edge2 = Vector3D::new(v2.x - v0.x, v2.y - v0.y, v2.z - v0.z);

        let h_x = ray_dir.y * edge2.z - ray_dir.z * edge2.y;
        let h_y = ray_dir.z * edge2.x - ray_dir.x * edge2.z;
        let h_z = ray_dir.x * edge2.y - ray_dir.y * edge2.x;

        let a = edge1.x * h_x + edge1.y * h_y + edge1.z * h_z;
        if a.abs() < epsilon {
            return None;
        }

        let f = 1.0 / a;
        let s_x = ray_origin.x - v0.x;
        let s_y = ray_origin.y - v0.y;
        let s_z = ray_origin.z - v0.z;

        let u = (s_x * h_x + s_y * h_y + s_z * h_z) * f;
        if u < 0.0 || u > 1.0 {
            return None;
        }

        let q_x = s_y * edge1.z - s_z * edge1.y;
        let q_y = s_z * edge1.x - s_x * edge1.z;
        let q_z = s_x * edge1.y - s_y * edge1.x;

        let v = (ray_dir.x * q_x + ray_dir.y * q_y + ray_dir.z * q_z) * f;
        if v < 0.0 || u + v > 1.0 {
            return None;
        }

        let t = (edge2.x * q_x + edge2.y * q_y + edge2.z * q_z) * f;
        if t > epsilon {
            Some(t)
        } else {
            None
        }
    }

    /// Evaluates spatial containment of a 3D point inside an arbitrary freeform mesh utilizing Möller-Trumbore ray tracing.
    /// Incorporates a slightly perturbed ray direction to gracefully resolve edge-sharing and vertex anomalies.
    pub fn is_point_inside_mesh(p: Vector3D, mesh: &Mesh) -> bool {
        let ray_dir = Vector3D::new(0.0000001, 0.0000002, 1.0); // Micro-perturbed ray to avoid collinear alignment
        let mut intersections = Vec::new();

        for face in &mesh.faces {
            // Triangulate polygonal faces using basic fan triangulation
            for k in 1..face.len() - 1 {
                let v0 = mesh.vertices[face[0]];
                let v1 = mesh.vertices[face[k]];
                let v2 = mesh.vertices[face[k + 1]];

                if let Some(t) = Self::ray_intersects_triangle(p, ray_dir, v0, v1, v2) {
                    intersections.push(t);
                }
            }
        }
        intersections.sort_by(f64::total_cmp);
        intersections.dedup_by(|a, b| (*a - *b).abs() <= 1e-8);
        intersections.len() % 2 == 1
    }
}

/// Helper structure for Rayon parallel edge outputs prior to GIL instantiation
struct RawEdge {
    node_a: usize,
    node_b: usize,
    shared_area: f64,
    contact_centroid: Vector3D,
    contact_type: String,
}

/// The main high-performance workspace container managing multi-mesh and multi-dimensional spatial elements.
#[pyclass(from_py_object)]
#[derive(Debug, Clone)]
pub struct SpatialRegistry {
    #[pyo3(get, set)]
    pub meshes: Vec<Mesh>,
    #[pyo3(get, set)]
    pub wires: Vec<Wire>,
    #[pyo3(get, set)]
    pub apertures: Vec<Mesh>,
}

#[pymethods]
impl SpatialRegistry {
    #[new]
    pub fn new(meshes: Vec<Mesh>, wires: Vec<Wire>, apertures: Vec<Mesh>) -> Self {
        Self {
            meshes,
            wires,
            apertures,
        }
    }

    /// Compiles the spatial Dual Graph, executing O(N) vertex welding, O(log N) R*-Tree lookup,
    /// 3D ray-cast column detection, and exact 2D polygonal aperture subtractions.
    pub fn build_spatial_graph(&self, py: Python<'_>, tolerance: f64) -> PyResult<SpatialGraph> {
        if !tolerance.is_finite() || tolerance <= 0.0 {
            return Err(PyValueError::new_err(
                "Tolerance must be finite and positive",
            ));
        }
        for mesh in self.meshes.iter().chain(self.apertures.iter()) {
            mesh.validate()?;
            if mesh.vertices.is_empty() {
                return Err(PyValueError::new_err("Registry meshes must have vertices"));
            }
        }
        let mesh_count = self.meshes.len();

        let nodes: Vec<Py<GraphNode>> = self
            .meshes
            .iter()
            .enumerate()
            .map(|(idx, mesh)| {
                let node = GraphNode {
                    index: idx,
                    centroid: mesh
                        .compute_volume_centroid()
                        .or_else(|_| mesh.compute_vertex_centroid())?,
                    attributes: HashMap::new(),
                };
                Py::new(py, node)
            })
            .collect::<PyResult<_>>()?;

        let mut wire_contacts = Vec::new();
        for (w_idx, wire) in self.wires.iter().enumerate() {
            let direction = Vector3D::new(
                wire.end.x - wire.start.x,
                wire.end.y - wire.start.y,
                wire.end.z - wire.start.z,
            );
            for (m_idx, mesh) in self.meshes.iter().enumerate() {
                let crosses = mesh.faces.iter().any(|face| {
                    (1..face.len() - 1).any(|k| {
                        GeometryKernel::ray_intersects_triangle(
                            wire.start,
                            direction,
                            mesh.vertices[face[0]],
                            mesh.vertices[face[k]],
                            mesh.vertices[face[k + 1]],
                        )
                        .is_some_and(|t| t <= 1.0)
                    })
                });
                if crosses
                    || GeometryKernel::is_point_inside_mesh(wire.start, mesh)
                    || GeometryKernel::is_point_inside_mesh(wire.end, mesh)
                {
                    wire_contacts.push(WireContact {
                        wire_index: w_idx,
                        mesh_index: m_idx,
                    });
                }
            }
        }

        if mesh_count < 2 {
            return Ok(SpatialGraph::new(nodes, Vec::new(), wire_contacts));
        }

        let mut spatial_elements = Vec::new();
        for (m_idx, mesh) in self.meshes.iter().enumerate() {
            for (f_idx, face) in mesh.faces.iter().enumerate() {
                let points: Vec<Vector3D> = face.iter().map(|&idx| mesh.vertices[idx]).collect();
                let mut min_x = f64::MAX;
                let mut min_y = f64::MAX;
                let mut min_z = f64::MAX;
                let mut max_x = f64::MIN;
                let mut max_y = f64::MIN;
                let mut max_z = f64::MIN;
                for p in &points {
                    if p.x < min_x {
                        min_x = p.x;
                    }
                    if p.y < min_y {
                        min_y = p.y;
                    }
                    if p.z < min_z {
                        min_z = p.z;
                    }
                    if p.x > max_x {
                        max_x = p.x;
                    }
                    if p.y > max_y {
                        max_y = p.y;
                    }
                    if p.z > max_z {
                        max_z = p.z;
                    }
                }
                spatial_elements.push(SpatialFaceLeaf {
                    mesh_index: m_idx,
                    face_index: f_idx,
                    aabb: AABB::from_corners(
                        [min_x - tolerance, min_y - tolerance, min_z - tolerance],
                        [max_x + tolerance, max_y + tolerance, max_z + tolerance],
                    ),
                });
            }
        }

        let rtree = RTree::bulk_load(spatial_elements);

        let cached_planes: Vec<Vec<Option<(Vector3D, f64)>>> = self
            .meshes
            .iter()
            .map(|mesh| {
                mesh.faces
                    .iter()
                    .map(|face| GeometryKernel::compute_face_plane(&mesh.vertices, face))
                    .collect()
            })
            .collect();

        let parallel_raw_results: Vec<Vec<RawEdge>> = (0..mesh_count)
            .into_par_iter()
            .map(|i| {
                let mut local_raw_edges = Vec::new();
                let mesh_a = &self.meshes[i];
                let planes_a = &cached_planes[i];

                for (face_a_idx, face_a_verts_idx) in mesh_a.faces.iter().enumerate() {
                    let (norm_a, d_a) = match planes_a[face_a_idx] {
                        Some(val) => val,
                        None => continue,
                    };

                    let points_a: Vec<Vector3D> = face_a_verts_idx
                        .iter()
                        .map(|&idx| mesh_a.vertices[idx])
                        .collect();
                    let mut min_x = f64::MAX;
                    let mut min_y = f64::MAX;
                    let mut min_z = f64::MAX;
                    let mut max_x = f64::MIN;
                    let mut max_y = f64::MIN;
                    let mut max_z = f64::MIN;
                    for p in &points_a {
                        if p.x < min_x {
                            min_x = p.x;
                        }
                        if p.y < min_y {
                            min_y = p.y;
                        }
                        if p.z < min_z {
                            min_z = p.z;
                        }
                        if p.x > max_x {
                            max_x = p.x;
                        }
                        if p.y > max_y {
                            max_y = p.y;
                        }
                        if p.z > max_z {
                            max_z = p.z;
                        }
                    }

                    let query_aabb = AABB::from_corners(
                        [min_x - tolerance, min_y - tolerance, min_z - tolerance],
                        [max_x + tolerance, max_y + tolerance, max_z + tolerance],
                    );

                    let candidates = rtree.locate_in_envelope_intersecting(&query_aabb);

                    for candidate in candidates {
                        let j = candidate.mesh_index;
                        let face_b_idx = candidate.face_index;
                        if i >= j {
                            continue;
                        }

                        let mesh_b = &self.meshes[j];
                        let planes_b = &cached_planes[j];
                        let (norm_b, d_b) = match planes_b[face_b_idx] {
                            Some(val) => val,
                            None => continue,
                        };

                        let dot_product =
                            norm_a.x * norm_b.x + norm_a.y * norm_b.y + norm_a.z * norm_b.z;
                        if dot_product.abs() > 1.0 - tolerance {
                            let offset_diff = if dot_product > 0.0 {
                                (d_a - d_b).abs()
                            } else {
                                (d_a + d_b).abs()
                            };
                            if offset_diff < tolerance {
                                let (u, v) = GeometryKernel::get_plane_basis(norm_a);
                                let origin = mesh_a.vertices[face_a_verts_idx[0]];

                                let poly1 = GeometryKernel::project_and_build_polygon(
                                    &mesh_a.vertices,
                                    face_a_verts_idx,
                                    origin,
                                    u,
                                    v,
                                );
                                let poly2 = GeometryKernel::project_and_build_polygon(
                                    &mesh_b.vertices,
                                    &mesh_b.faces[face_b_idx],
                                    origin,
                                    u,
                                    v,
                                );

                                let intersection = poly1.intersection(&poly2);
                                let mut remaining_poly = intersection;

                                for ap_mesh in &self.apertures {
                                    for ap_face_idx in 0..ap_mesh.faces.len() {
                                        let ap_face = &ap_mesh.faces[ap_face_idx];
                                        let ap_plane = GeometryKernel::compute_face_plane(
                                            &ap_mesh.vertices,
                                            ap_face,
                                        );
                                        if let Some((ap_norm, ap_d)) = ap_plane {
                                            let ap_dot = norm_a.x * ap_norm.x
                                                + norm_a.y * ap_norm.y
                                                + norm_a.z * ap_norm.z;
                                            if ap_dot.abs() > 1.0 - tolerance {
                                                let ap_offset_diff = if ap_dot > 0.0 {
                                                    (d_a - ap_d).abs()
                                                } else {
                                                    (d_a + ap_d).abs()
                                                };
                                                if ap_offset_diff < tolerance {
                                                    let ap_poly =
                                                        GeometryKernel::project_and_build_polygon(
                                                            &ap_mesh.vertices,
                                                            ap_face,
                                                            origin,
                                                            u,
                                                            v,
                                                        );
                                                    remaining_poly =
                                                        remaining_poly.difference(&ap_poly);
                                                }
                                            }
                                        }
                                    }
                                }

                                let shared_area = remaining_poly.unsigned_area();

                                if shared_area > tolerance {
                                    let centroid_2d = remaining_poly.centroid();
                                    let contact_centroid = match centroid_2d {
                                        Some(coord) => GeometryKernel::reconstruct_3d(
                                            coord.x(),
                                            coord.y(),
                                            origin,
                                            u,
                                            v,
                                        ),
                                        None => Vector3D::new(0.0, 0.0, 0.0),
                                    };

                                    let adj_type = if norm_a.z.abs() > 0.707 {
                                        "HorizontalSlabContact".to_string()
                                    } else {
                                        "VerticalWallContact".to_string()
                                    };
                                    local_raw_edges.push(RawEdge {
                                        node_a: i,
                                        node_b: j,
                                        shared_area,
                                        contact_centroid,
                                        contact_type: adj_type,
                                    });
                                }
                            }
                        }
                    }
                }
                local_raw_edges
            })
            .collect();

        let mut edges = Vec::new();
        for list in parallel_raw_results {
            for raw in list {
                let edge = GraphEdge::new(
                    raw.node_a,
                    raw.node_b,
                    raw.shared_area,
                    raw.contact_centroid,
                    raw.contact_type,
                );
                edges.push(Py::new(py, edge).unwrap());
            }
        }

        Ok(SpatialGraph::new(nodes, edges, wire_contacts))
    }
}

/// Helper function to extrude a closed 2D polygon into a valid 3D Mesh volume.
fn extrude_polygon_to_mesh(poly: &Polygon<f64>, z_base: f64, height: f64) -> Mesh {
    use geo::TriangulateEarcut;
    let mut vertices = Vec::new();
    let mut faces = Vec::new();
    let key = |x: f64, y: f64| {
        (
            (if x == 0.0 { 0.0 } else { x }).to_bits(),
            (if y == 0.0 { 0.0 } else { y }).to_bits(),
        )
    };
    let mut map = HashMap::new();
    let mut rings = Vec::new();
    for (ring_index, ring) in std::iter::once(poly.exterior())
        .chain(poly.interiors().iter())
        .enumerate()
    {
        let mut coords = ring.0[..ring.0.len() - 1].to_vec();
        let area: f64 = (0..coords.len())
            .map(|i| {
                let a = coords[i];
                let b = coords[(i + 1) % coords.len()];
                a.x * b.y - b.x * a.y
            })
            .sum();
        if (area > 0.0) != (ring_index == 0) {
            coords.reverse();
        }
        let mut indices = Vec::new();
        for c in coords {
            let next = vertices.len();
            let i = *map.entry(key(c.x, c.y)).or_insert_with(|| {
                vertices.push(Vector3D::new(c.x, c.y, z_base));
                next
            });
            indices.push(i);
        }
        rings.push(indices);
    }
    let count = vertices.len();
    for i in 0..count {
        let p = vertices[i];
        vertices.push(Vector3D::new(p.x, p.y, z_base + height));
    }
    for triangle in poly.earcut_triangles() {
        let mut ids = vec![
            map[&key(triangle.v1().x, triangle.v1().y)],
            map[&key(triangle.v2().x, triangle.v2().y)],
            map[&key(triangle.v3().x, triangle.v3().y)],
        ];
        let a = vertices[ids[0]];
        let b = vertices[ids[1]];
        let c = vertices[ids[2]];
        if (b.x - a.x) * (c.y - a.y) - (b.y - a.y) * (c.x - a.x) < 0.0 {
            ids.swap(1, 2);
        }
        faces.push(ids.iter().map(|i| i + count).collect());
        ids.reverse();
        faces.push(ids);
    }
    for ring in rings {
        for i in 0..ring.len() {
            let a = ring[i];
            let b = ring[(i + 1) % ring.len()];
            faces.push(vec![a, b, b + count, a + count]);
        }
    }
    Mesh { vertices, faces }
}

/// Advanced non-manifold boolean decomposition for intersecting extruded meshes.
/// Solves room-to-room physical clashes by slicing them into mutually disjoint cells.
#[pyfunction]
fn boolean_join_extruded(
    mesh_a: Mesh,
    mesh_b: Mesh,
    z_base: f64,
    height: f64,
) -> PyResult<Vec<Mesh>> {
    mesh_a.validate()?;
    mesh_b.validate()?;
    if mesh_a.faces.is_empty()
        || mesh_b.faces.is_empty()
        || !z_base.is_finite()
        || !height.is_finite()
        || height <= 0.0
    {
        return Err(PyValueError::new_err(
            "Nonempty footprints and finite positive height required",
        ));
    }
    let (u, v) = (Vector3D::new(1.0, 0.0, 0.0), Vector3D::new(0.0, 1.0, 0.0));
    let poly_a = GeometryKernel::project_and_build_polygon(
        &mesh_a.vertices,
        &mesh_a.faces[0],
        Vector3D::new(0.0, 0.0, 0.0),
        u,
        v,
    );
    let poly_b = GeometryKernel::project_and_build_polygon(
        &mesh_b.vertices,
        &mesh_b.faces[0],
        Vector3D::new(0.0, 0.0, 0.0),
        u,
        v,
    );

    let intersection = poly_a.intersection(&poly_b);
    let mut results = Vec::new();

    for poly in intersection.iter() {
        if poly.unsigned_area() > 1e-5 {
            results.push(extrude_polygon_to_mesh(poly, z_base, height));
        }
    }
    let diff_a = poly_a.difference(&poly_b);
    for poly in diff_a.iter() {
        if poly.unsigned_area() > 1e-5 {
            results.push(extrude_polygon_to_mesh(poly, z_base, height));
        }
    }
    let diff_b = poly_b.difference(&poly_a);
    for poly in diff_b.iter() {
        if poly.unsigned_area() > 1e-5 {
            results.push(extrude_polygon_to_mesh(poly, z_base, height));
        }
    }
    Ok(results)
}

/// Native IFC Parser Engine. Parses points and wire loops directly inside Rust with O(N) performance.
#[pyclass]
pub struct IfcParser;

#[pymethods]
impl IfcParser {
    /// Extracts coordinate data and creates a compiled Mesh from raw IFC text streams.
    #[staticmethod]
    pub fn parse_ifc_points_and_faces(ifc_content: String) -> PyResult<Mesh> {
        let mut points_map: HashMap<usize, Vector3D> = HashMap::new();
        let mut faces = Vec::new();
        let mut vertices = Vec::new();
        let mut v_index_map = HashMap::new();

        for line in ifc_content.lines() {
            let line_trimmed = line.trim();
            if line_trimmed.starts_with('#') {
                if let Some(eq_idx) = line_trimmed.find('=') {
                    let id_str = &line_trimmed[1..eq_idx].trim();
                    if let Ok(id) = id_str.parse::<usize>() {
                        let content = &line_trimmed[eq_idx + 1..];
                        if content.contains("IFCCARTESIANPOINT") {
                            if let Some(start_bracket) = content.find("((") {
                                if let Some(end_bracket) = content.find("))") {
                                    let coords_str = &content[start_bracket + 2..end_bracket];
                                    let parts: Vec<&str> = coords_str.split(',').collect();
                                    if parts.len() >= 3 {
                                        let x = parts[0]
                                            .trim_matches(|c| c == '.' || c == ' ' || c == ';')
                                            .parse::<f64>()
                                            .unwrap_or(0.0);
                                        let y = parts[1]
                                            .trim_matches(|c| c == '.' || c == ' ' || c == ';')
                                            .parse::<f64>()
                                            .unwrap_or(0.0);
                                        let z = parts[2]
                                            .trim_matches(|c| c == '.' || c == ' ' || c == ';')
                                            .parse::<f64>()
                                            .unwrap_or(0.0);
                                        points_map.insert(id, Vector3D::new(x, y, z));
                                    }
                                }
                            }
                        } else if content.contains("IFCPOLYLOOP") {
                            if let Some(start_bracket) = content.find("((") {
                                if let Some(end_bracket) = content.find("))") {
                                    let ids_str = &content[start_bracket + 2..end_bracket];
                                    let mut face_verts = Vec::new();
                                    for ref_str in ids_str.split(',') {
                                        let pt_id_str = ref_str.trim().trim_start_matches('#');
                                        if let Ok(pt_id) = pt_id_str.parse::<usize>() {
                                            if let Some(&pt) = points_map.get(&pt_id) {
                                                let new_v_idx = *v_index_map
                                                    .entry(pt_id)
                                                    .or_insert_with(|| {
                                                        let idx = vertices.len();
                                                        vertices.push(pt);
                                                        idx
                                                    });
                                                face_verts.push(new_v_idx);
                                            }
                                        }
                                    }
                                    if face_verts.len() >= 3 {
                                        faces.push(face_verts);
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        Mesh::new(vertices, faces)
    }
}

#[pymodule]
fn syntopic(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<Vector3D>()?;
    m.add_class::<GraphNode>()?;
    m.add_class::<GraphEdge>()?;
    m.add_class::<WireContact>()?;
    m.add_class::<SpatialGraph>()?;
    m.add_class::<Wire>()?;
    m.add_class::<Mesh>()?;
    m.add_class::<TopologicalEntity>()?;
    m.add_class::<SpatialRegistry>()?;
    m.add_class::<IfcParser>()?;
    m.add_function(wrap_pyfunction!(boolean_join_extruded, m)?)?;
    Ok(())
}
