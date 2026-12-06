---
name: starter-gain
description: Configure the Starter Gain Rudiment, change its stereo level, or diagnose silence in a graph using this effect.
---

Starter Gain is module `org.example.starter.gain` from package
`your-github-username/hyprzero-rudiment-starter`. It multiplies both stereo channels by
the linear `gain` parameter: 0 is silent, 1 is unity, default 1. It is an effect,
not a source: connect stereo audio → Audio in → Audio out → output. There is
no Play command or source slot. Abrupt gain changes are not smoothed.

Use the ordinary project SDK through `project_script`. Discover the target
object/node IDs from the current project; names are not IDs. Read the current
`rudiment-node` query and `set-rudiment-parameter` command schemas with
`project.describeModel` when needed. The query's summary identifies the module;
its `parameters` part returns the current gain.

For a gain edit, read [references/example.py](references/example.py). It shows
one prepare/apply batch and immediate parameter read-back, using the same owner
and Undo as the Inspector. Copy the function into a Python `project_script`
and call it with the actual object/node IDs and requested gain. It does not
need a filesystem import or a separately installed Python module.

If the graph is silent, inspect connections, gain and the package/runtime
state. An authored node can exist while its package is disabled. This effect
cannot start an upstream source or enable native code. Report missing routing
or activation separately from a successful parameter edit.
