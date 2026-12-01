# Gain

Starter Gain multiplies both audio channels by one adjustable value. The default is 1.0. At 0.5 the output amplitude is halved.

[Build and install this example](../../docs/development.md#build-the-gain-example). The processor is in [src/gain.rs](src/gain.rs). The [manifest](rudiment.template.json) declares its ports and controls, and the [package skill](skills/starter-gain/SKILL.md) shows how an agent changes the same parameter.
