"""Copy into project_script; call set_gain(project, object_id, node_id, 0.5).

Use IDs discovered in this session, as decimal strings. The host supplies
the synchronous project client. This function does not save or start playback.
"""


def set_gain(project, object_id, node_id, value):
    if not 0 <= value <= 1:
        raise ValueError("Starter Gain expects a linear value from 0 to 1")
    status = project.status({})
    summary = project.read({
        "base": status["current"], "object": object_id,
        "query": "rudiment-node", "arguments": {"id": node_id},
    })["value"]
    if summary["module"]["id"] != "org.example.starter.gain":
        raise ValueError("Select a Starter Gain node")
    prepared = project.prepare({
        "label": "Set Starter Gain", "base": status["current"],
        "edits": [{
            "type": "command", "target": {"type": "object", "id": object_id},
            "command": "set-rudiment-parameter",
            "arguments": {"id": node_id, "parameter": "gain", "value": value},
        }],
    })
    applied = project.apply({"ticket": prepared["ticket"]})
    current = project.status({})["current"]
    parameters = project.read({
        "base": current, "object": object_id, "query": "rudiment-node",
        "arguments": {"id": node_id, "part": {"type": "parameters"}},
    })["value"]
    return {"applied": applied, "parameters": parameters}
