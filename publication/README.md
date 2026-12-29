# Syntopic — example

![Executed example](evidence.png)

The exported spatial graph chooses the shorter Euclidean route and correctly traverses a zero-length edge between distinct nodes. The same run retains the graph data and Cypher output.

## Reproduce the data

Run from the repository root after following its build instructions. The command writes into `publication/`; keep that directory present. 

```powershell
python samples/publication_demo.py
```

Primary retained data: [demo.json](demo.json). The figure is a rendering of these retained results, not a screenshot of the host application. Fixture inputs are in the linked demo source. Recorded locally on Windows x64 (2026-09-19).

## Regenerate the figure

```powershell
python -m pip install -r publication/requirements.txt
python publication/render_figure.py
```

The PNG is 1920 × 1080, suitable for README use; the SVG remains editable. Both use the same data. The data-generation programs assert the fixture results; the renderer reads the retained output.

## Scope

Footprint/extrusion Booleans and a limited IFC subset; not a general solid-modeling kernel or complete language-model GraphRAG pipeline.

## Publication assets

- `evidence.png`: prepared social/README image.
- `evidence.svg`: editable vector figure.
- `manifest.json`: SHA-256 identity of the demo source, data and graphics.


## Demo source

- [samples/publication_demo.py](../samples/publication_demo.py)
