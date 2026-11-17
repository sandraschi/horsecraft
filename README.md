# HorseCraft

Demo advisor for horses. Eight breeds, hay at 17 g per kg of body weight per day, two care reminders, and one diary line for a demo horse named Mira.

This is the 0.1 demo from `mcp-central-docs/projects/craft-fleet/NEW_CRAFT_APPS.md`. It is not a feeding plan and it does not diagnose.

Double-click `start.bat`, or run `.\start.ps1`, to build the debug window and open it. `.\start.ps1 -Smoke` checks the window binary and the CLI without opening a window.

```powershell
cargo test --workspace --manifest-path D:\Dev\repos\horsecraft\Cargo.toml
cargo run --manifest-path D:\Dev\repos\horsecraft\Cargo.toml -p horsecraft-mcp -- demo
cargo run --manifest-path D:\Dev\repos\horsecraft\Cargo.toml -p horsecraft-app -- --smoke
```

`horsecraft mcp` speaks MCP 2024-11-05 on stdin. JSON-RPC replies go to stdout. Logs go to stderr.

The window is `horsecraft-app`. `--smoke` exits without opening it.

> Local-only until admission: no remote yet. See CRAFT_CONSOLIDATION_PLAN_2026-11 section 7.
