# Architecture

This sandbox holds several independent toys, each in its own folder.

```
sandbox-alpha/
├── hello.py          # Python greeting CLI
├── server/           # Go HTTP service
├── wordcount/        # Rust CLI
└── docs/             # You are here
```

## Principles

1. **No shared code.** Every component builds on its own.
2. **Zero dependencies** where possible — standard library only.
3. **Tests live next to code** (`*_test.go`, `#[cfg(test)]`, `tests/`).

## Request flow (server)

```mermaid
sequenceDiagram
    Client->>Server: GET /healthz
    Server->>Middleware: log request
    Middleware->>Handler: healthHandler
    Handler-->>Client: {"status":"ok"}
```

> **Note**
> This repository exists only for experiments. Nothing here is production code.
