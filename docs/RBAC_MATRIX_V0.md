# RBAC Matrix v0.1 (M1)

| Role | Description | Permissions (M1) |
|------|-------------|------------------|
| Admin | Full administrative access | `admin:*`, all Analyst scopes |
| Analyst | Research and analysis | `dashboard:read`, `search:read`, `auth:me` |
| Viewer | Read-only | `dashboard:read`, `search:read`, `auth:me` |
| DemoUser | Demo tenant marker role | Same as Analyst for demo org |

Demo user `demo@bhishma.local` has **Analyst + DemoUser** (not Admin).  
`GET /api/v1/admin/users` requires Admin → expected **403** for demo login.

Admin user `admin@bhishma.local` has **Admin + Analyst** (M7). Same password as demo.
