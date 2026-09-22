"""
Syntopic - Spatial adjacency and Cypher export example.
This script demonstrates:
1. Constructing a 3D Pyramid (non-extruded) and a Cube.
2. Building a spatial dual-graph and detecting contact area interface (4.0m²).
3. Attaching semantic BIM attributes inside Rust memory.
4. Exporting Cypher queries for a fresh Neo4j graph. No language-model retrieval is performed.
"""

import syntopic

def run_demo():
    print("==================================================================")
    print("      Syntopic - Spatial Adjacency & Cypher Export Example      ")
    print("==================================================================\n")

    # 1. GENERATE CLOSED SOLID GEOMETRIES
    # Room 0: Solid Cube representing the base zone (Z from 0.0 to 2.0)
    cube_vertices = [
        syntopic.Vector3D(0.0, 0.0, 0.0), syntopic.Vector3D(4.0, 0.0, 0.0),
        syntopic.Vector3D(4.0, 4.0, 0.0), syntopic.Vector3D(0.0, 4.0, 0.0),
        syntopic.Vector3D(0.0, 0.0, 2.0), syntopic.Vector3D(4.0, 0.0, 2.0),
        syntopic.Vector3D(4.0, 4.0, 2.0), syntopic.Vector3D(0.0, 4.0, 2.0)
    ]
    cube_faces = [
        [3, 2, 1, 0], [4, 5, 6, 7], [0, 1, 5, 4],
        [1, 2, 6, 5], [2, 3, 7, 6], [3, 0, 4, 7]
    ]
    room_cube = syntopic.Mesh(cube_vertices, cube_faces)

    # Room 1: Solid Pyramid sitting perfectly on top of Room 0 (Z from 2.0 to 4.0)
    pyramid_vertices = [
        syntopic.Vector3D(1.0, 1.0, 2.0), syntopic.Vector3D(3.0, 1.0, 2.0),
        syntopic.Vector3D(3.0, 3.0, 2.0), syntopic.Vector3D(1.0, 3.0, 2.0),
        syntopic.Vector3D(2.0, 2.0, 4.0)
    ]
    pyramid_faces = [
        [3, 2, 1, 0], [0, 1, 4], [1, 2, 4], [2, 3, 4], [3, 0, 4]
    ]
    room_pyramid = syntopic.Mesh(pyramid_vertices, pyramid_faces)

    print("[INFO] Registering meshes and building parallel spatial dual-graph...")
    registry = syntopic.SpatialRegistry([room_cube, room_pyramid], [], [])
    graph = registry.build_spatial_graph(0.001)

    print(f"  ● Spatial Dual-Graph Compiled: {len(graph.nodes)} Nodes, {len(graph.edges)} Edge Relations.")

    # 2. ENRICH SPATIAL GRAPH WITH SEMANTIC BIM METADATA
    print("\n[INFO] Adding example BIM attributes...")
    graph.nodes[0].set_attribute("zone_name", "Exhibition_Hall_Base")
    graph.nodes[0].set_attribute("insulation", "Polystyrene_100mm")
    
    graph.nodes[1].set_attribute("zone_name", "Glass_Dome_Roof")
    graph.nodes[1].set_attribute("insulation", "Rockwool_80mm")
    
    for edge in graph.edges:
        edge.set_attribute("mortar_spec", "Type_M_Cement")
        edge.set_attribute("thermal_conductivity", 0.035)

    # 3. GENERATE NATIVE CYPHER QUERIES FOR NEO4J GRAPH-RAG IMPORT
    print("[INFO] Executing native Rust Cypher compiler for Neo4j DB Integration...")
    queries = graph.to_cypher_queries()

    print(f"\n[NEO4J CYPHER STATEMENTS] Compiled {len(queries)} Cypher Queries:")
    for query in queries:
        print(f"  -> {query}")

    print("\n[SUCCESS] Pipeline completed successfully!")

if __name__ == "__main__":
    run_demo()