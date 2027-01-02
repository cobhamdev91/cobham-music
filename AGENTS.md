<!-- workflowhub:doc-conventions:start -->
## WorkflowHub Doc Conventions

WorkflowHub project docs live in the repository under contexts/ and are synced into the app automatically.
- Layout: contexts/<category>/<YYYY-MM-DD>/<HHMMSS>-<slug>.md, using the local date and time when the doc is written. Markdown files directly under contexts/ belong to category "general".
- Categories: task = execution logs and milestones; plan = implementation plans; specs = designs and architecture decisions; issue, bug, architecture = only if the project already uses them. Do not create a new category folder unless the user asks for it.
- Put the title on the first line as "# <Title>". Never add YAML frontmatter.
- Keep docs lean for Knowledge Graph & search: omit implementation snippets, step-by-step checklists, or commit logs from contexts/ once work is complete; preserve only Goal, Architecture/Design, File Map, and Decisions.
- Reserve level-2 headings ("## ") for domain concepts or architectural topics (avoid generic template titles like "Review Focus", "Summary", or "Verification" at "## " level).
- Mark superseded specs with "[Superseded by <path>]" at the top and never commit links pointing into .worktrees/.
- These locations override skill defaults: write specs to contexts/specs/<YYYY-MM-DD>/<HHMMSS>-<topic>-design.md and plans to contexts/plan/<YYYY-MM-DD>/<HHMMSS>-<feature>.md. Never write to docs/superpowers/.
- Docs synced from contexts/ are read-only inside WorkflowHub: change them by editing or deleting the file in the repository.

Categories currently present in contexts/: plan, release, specs
<!-- workflowhub:doc-conventions:end -->

<!-- workflowhub:mcp-context:start -->
## WorkflowHub MCP Context Bootstrap

- If the `workflowhub` MCP server is available in this session, call `context_brief` with `project_id="cms"` and read `onboarding` (identity, overview, active `work_state`, `key_documents`, `next_reads`, `data_coverage`) plus modules, linked repositories, memories, and codebase graph before reading files or making changes.
- Also use `memory_search`, `kg_query`, and `project_relations_list` when researching architecture decisions or cross-repository contracts.
- Fallback: if the `workflowhub` MCP server is not connected in your environment, skip the MCP calls above and read local files in `contexts/` and the repository directly.
<!-- workflowhub:mcp-context:end -->

<!-- workflowhub:project-context:start -->
## WorkflowHub Project Context: Cobham Music (`cms`)

- **Tech Stack:** Rust, Kotlin, Swift, Fluent, Python, Shell, C, HTML, Inno Setup, Nix

A full-featured native YouTube Music client written in **Rust**, combining the complete [`ytm-rs`](https://github.com/grapedjuice/ytm-rs) desktop engine (rebranded and localized for Cobham) with a decoupled pure-Rust mobile core (`crates/cobham-core`) and SwiftUI **iOS** app (`crates/cobham-ios-ffi` + `ios/`). Licensed under [GPL-3.0-only](LICENSE).
<!-- workflowhub:project-context:end -->

<!-- workflowhub:rules:start -->
## WorkflowHub Managed Rules

### Engineering Standards (`engineering-standards`)
> Tech-agnostic engineering standards covering SSOT, SOLID, modular feature boundaries, config/constants separation, i18n, contract docs, error resilience, security hygiene, and verification discipline across any repository.

_Trigger: `always_on` — full rule exceeds inline cap; read `.workflowhub/skills/engineering-standards/SKILL.md` before editing code._
<!-- workflowhub:rules:end -->
