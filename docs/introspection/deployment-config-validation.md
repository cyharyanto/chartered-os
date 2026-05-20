# Reject ignored deployment settings

## Summary

The runtime composes actor prompts from the Charter and loads tools from the deployment's `tools/` directory, but current example deployment files still include top-level `system_prompt` and `tool_registry` settings. Because the config structs do not reject unknown fields, those settings can be edited without changing runtime behavior.

## Evidence

Related Introspection issue: /issues/4

The loaded Steward config only includes actor, evaluator, tester, and judge role tables. The demo `steward.toml` still includes top-level prompt and tool-list fields. Serde's documented default behavior is to ignore unknown fields unless `deny_unknown_fields` is enabled for the deserialized struct.

## Recommended implementation

1. Remove stale `system_prompt` and `tool_registry` fields from checked-in deployment examples and test fixtures, or migrate any still-needed data to the active Charter/tool surfaces.
2. Add strict unknown-field validation to deployment config structs once fixtures match the active schema.
3. Make the config error message explain the current control surface: Charter behavioral spec for prompt behavior and `tools/*.toml` plus Charter permitted tools for tool availability.
4. Add config-loader tests proving obsolete top-level fields fail fast.

## Acceptance criteria

- [ ] Editing a prompt-like field that the runtime ignores is no longer silently accepted.
- [ ] Checked-in deployment examples contain only active settings.
- [ ] Tool availability remains governed by the tool directory plus Charter permitted tools.
- [ ] Config errors point operators to the active replacement surface.
