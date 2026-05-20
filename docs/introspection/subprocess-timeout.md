# Bound subprocess tool execution

## Summary

The native subprocess executor currently waits for command completion without a runtime-owned timeout or bounded output policy. Because the loop records an approval receipt before dispatch and then awaits the executor, a long-running command can leave the task without a terminal result.

## Evidence

Related Introspection issue: /issues/2

The executor awaits `Command::output()` directly, and the loop awaits the executor result after an Allowed or Passthrough receipt has been appended.

## Recommended implementation

1. Add a subprocess execution policy to the native executor, with conservative defaults and optional deployment-level overrides if the project wants configurable limits.
2. Wrap subprocess execution in `tokio::time::timeout` and kill the child on timeout before returning an error-shaped tool result.
3. Capture stdout and stderr with maximum byte limits so a noisy command cannot exhaust runtime memory before the actor receives a bounded failure signal.
4. Preserve the existing working-directory scoping and return shape for successful commands.
5. Add tests for successful execution, nonzero exit, timeout, and output truncation/error behavior.

## Acceptance criteria

- [ ] Long-running subprocesses return a bounded tool error instead of blocking the run indefinitely.
- [ ] Large stdout/stderr cannot grow without a runtime-owned cap.
- [ ] The actor receives enough failure detail to refine or halt.
- [ ] Existing native exec behavior remains unchanged for ordinary short commands.
