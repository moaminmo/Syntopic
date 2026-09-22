import pytest
from syntopic import Mesh, Vector3D, SpatialGraph, GraphNode, GraphEdge

def triangle():
    return Mesh([Vector3D(0,0,0),Vector3D(1,0,0),Vector3D(0,1,0)], [[0,1,2]])

@pytest.mark.parametrize('tolerance',[0,-1,float('nan'),float('inf')])
def test_bad_clean_tolerance(tolerance):
    with pytest.raises(ValueError): triangle().clean(tolerance)

def test_nonfinite_coordinate():
    with pytest.raises(ValueError): Mesh([Vector3D(float('nan'),0,0)], [])

def test_invalid_face_index():
    with pytest.raises(IndexError): Mesh([Vector3D(0,0,0)], [[0,1,2]])

def test_clean_preserves_triangle():
    mesh=triangle().clean(1e-6)
    assert len(mesh.vertices)==3 and mesh.faces==[[0,1,2]]

def test_shortest_path_singleton():
    graph=SpatialGraph([GraphNode(0,Vector3D(0,0,0))],[],[])
    assert graph.find_shortest_path(0,0)==[0]

def test_shortest_path_disconnected():
    graph=SpatialGraph([GraphNode(0,Vector3D(0,0,0)),GraphNode(1,Vector3D(1,0,0))],[],[])
    assert graph.find_shortest_path(0,1)==[]

def test_routing_prefers_shorter_route_and_handles_zero_edges():
    points = [(0,0,0),(0,10,0),(1,0,0),(2,0,0),(1,0,0)]
    nodes = [GraphNode(i,Vector3D(*p)) for i,p in enumerate(points)]
    edges = [GraphEdge(a,b,1,Vector3D(0,0,0),'test') for a,b in [(0,1),(1,3),(0,2),(2,4),(4,3)]]
    graph = SpatialGraph(nodes,edges,[])
    assert graph.find_shortest_path(0,3) == [0,2,4,3]
    assert graph.find_shortest_path(3,0) == [3,4,2,0]

def test_routing_rejects_nonfinite_edge_geometry():
    nodes = [GraphNode(0,Vector3D(0,0,0)),GraphNode(1,Vector3D(float('nan'),0,0))]
    graph = SpatialGraph(nodes,[GraphEdge(0,1,1,Vector3D(0,0,0),'test')],[])
    with pytest.raises(ValueError,match='finite'): graph.find_shortest_path(0,1)

def test_routing_large_finite_coordinates_do_not_overflow_squares():
    nodes = [GraphNode(0,Vector3D(0,0,0)),GraphNode(1,Vector3D(1e200,0,0))]
    graph = SpatialGraph(nodes,[GraphEdge(0,1,1,Vector3D(0,0,0),'test')],[])
    assert graph.find_shortest_path(0,1) == [0,1]

def test_cypher_attributes_escape_strings_and_keys():
    node=GraphNode(0,Vector3D(0,0,0))
    node.set_attribute('label`key', 'room "A"\\floor')
    node.set_attribute('enabled', True)
    node.set_attribute('optional', None)
    query=SpatialGraph([node],[],[]).to_cypher_queries()[0]
    assert '`label``key`' in query
    assert '\\"A\\"' in query
    assert '`enabled`: true' in query and '`optional`: null' in query

def test_compas_bridge_import():
    pytest.importorskip('compas')
    from syntopic.compas_bridge import from_compas_mesh
    from compas.datastructures import Mesh as CompasMesh
    mesh=CompasMesh.from_vertices_and_faces([[0,0,0],[1,0,0],[0,1,0]],[[0,1,2]])
    assert from_compas_mesh(mesh).faces==[[0,1,2]]


def test_volume_centroid_ignores_surface_sampling_density():
    vertices=[(0,0,0),(2,0,0),(2,2,0),(0,2,0),(0,0,2),(2,0,2),(2,2,2),(0,2,2),(1,1,0)]
    faces=[[0,8,1],[1,8,2],[2,8,3],[3,8,0],[4,5,6,7],[0,1,5,4],[1,2,6,5],[2,3,7,6],[3,0,4,7]]
    for oriented in (faces,[f[::-1] for f in faces]):
        c=Mesh([Vector3D(*v) for v in vertices],oriented).compute_volume_centroid()
        assert (c.x,c.y,c.z)==pytest.approx((1,1,1))

def test_volume_centroid_rejects_open_surface():
    with pytest.raises(ValueError): triangle().compute_volume_centroid()

def test_weld_uses_distance_across_cell_boundaries():
    mesh=Mesh([Vector3D(.99,0,0),Vector3D(1.01,0,0),Vector3D(3,0,0)],[])
    assert len(mesh.clean(.1).vertices)==2

def test_weld_does_not_merge_diagonal_outside_tolerance():
    mesh=Mesh([Vector3D(.01,.01,.01),Vector3D(.99,.99,.99)],[])
    assert len(mesh.clean(1).vertices)==2

def test_boolean_extrusion_preserves_hole_volume():
    from syntopic import boolean_join_extruded
    def square(lo,hi):
        return Mesh([Vector3D(lo,lo,0),Vector3D(hi,lo,0),Vector3D(hi,hi,0),Vector3D(lo,hi,0)],[[0,1,2,3]])
    pieces=boolean_join_extruded(square(0,4),square(1,3),0,1)
    def volume(mesh):
        total=0
        for face in mesh.faces:
            for i in range(1,len(face)-1):
                a,b,c=[mesh.vertices[j] for j in (face[0],face[i],face[i+1])]
                total+=a.x*(b.y*c.z-b.z*c.y)-a.y*(b.x*c.z-b.z*c.x)+a.z*(b.x*c.y-b.y*c.x)
        return abs(total/6)
    assert len(pieces)==2
    assert sum(volume(m) for m in pieces)==pytest.approx(16)
    for mesh in pieces: mesh.compute_volume_centroid()


def test_wire_crossing_is_detected_when_midpoint_is_outside():
    from syntopic import Wire, SpatialRegistry
    vertices=[(0,0,0),(1,0,0),(1,1,0),(0,1,0),(0,0,1),(1,0,1),(1,1,1),(0,1,1)]
    faces=[[0,3,2,1],[4,5,6,7],[0,1,5,4],[1,2,6,5],[2,3,7,6],[3,0,4,7]]
    mesh=Mesh([Vector3D(*v) for v in vertices],faces)
    wire=Wire(Vector3D(-10,.4,.4),Vector3D(2,.4,.4))
    graph=SpatialRegistry([mesh],[wire],[]).build_spatial_graph(1e-6)
    assert len(graph.wire_contacts)==1

