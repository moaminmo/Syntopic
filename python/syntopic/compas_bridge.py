# python/syntopic/compas_bridge.py
from compas.datastructures import Mesh
import syntopic

def from_compas_mesh(compas_mesh: Mesh) -> syntopic.Mesh:
    """Converts an ETH COMPAS geometry Mesh object to a high-precision Syntopic Mesh."""
    vertices = []
    vertex_index_map = {}
    
    # Extract unique vertices from COMPAS mesh dictionary
    for i, (key, attr) in enumerate(compas_mesh.vertices(data=True)):
        x, y, z = compas_mesh.vertex_coordinates(key)
        vertices.append(syntopic.Vector3D(x, y, z))
        vertex_index_map[key] = i
        
    # Map face keys to sequential index arrays
    faces = []
    for face_key in compas_mesh.faces():
        face_vertices = compas_mesh.face_vertices(face_key)
        faces.append([vertex_index_map[v_key] for v_key in face_vertices])
        
    return syntopic.Mesh(vertices, faces)
