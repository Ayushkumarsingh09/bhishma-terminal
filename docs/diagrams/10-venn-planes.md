# Data plane overlap

```mermaid
flowchart TB
  subgraph Shared[Shared terminal UX]
    UI[Badges · notices · RBAC]
  end
  DEMO --> Shared
  SANDBOX --> Shared
  LIVE --> Shared
```

LIVE never silently serves DEMO corpus.
