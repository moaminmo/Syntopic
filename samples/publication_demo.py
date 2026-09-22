"""Compute and export an actual shortest-path fixture."""
import json
from pathlib import Path
from syntopic import Vector3D, GraphNode, GraphEdge, SpatialGraph

points = [(0,0,0),(0,3,0),(1,0,0),(2,0,0),(1,0,0)]
pairs = [(0,1),(1,3),(0,2),(2,4),(4,3)]
nodes = [GraphNode(i,Vector3D(*p)) for i,p in enumerate(points)]
edges = [GraphEdge(a,b,1,Vector3D(0,0,0),'route') for a,b in pairs]
graph = SpatialGraph(nodes,edges,[])
path = graph.find_shortest_path(0,3)
assert path == [0,2,4,3]
out=Path(__file__).resolve().parents[1]/'publication';out.mkdir(exist_ok=True)
(out/'demo.json').write_text(json.dumps({'points':points,'edges':pairs,'path':path,'length':2.0,
    'fixture':'Euclidean route with a zero-length edge between distinct nodes'},indent=2),encoding='utf-8')
(out/'graph.cypher').write_text('\n'.join(graph.to_cypher_queries()),encoding='utf-8')
print('PASS: computed route 0-2-4-3, including a zero-length edge.')
