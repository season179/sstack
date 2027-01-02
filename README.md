# sstack

A marketplace of Claude Code plugins for AI development, web app UX, observability, and productivity.

## Installation

Add this marketplace to Claude Code:

```
/plugin marketplace add season179/sstack
```

Then install individual plugins:

```
/plugin install <plugin-name>@sstack
```

## Available Plugins

### AI Development

| Plugin | Description |
|--------|-------------|
| **ai-elements** | React components and hooks for AI chat interfaces with Vercel AI SDK |
| **ai-sdk-agents** | Building AI agents with Vercel AI SDK (tools, workflows, loop control) |
| **exa-search** | Exa semantic search API integration for RAG and web search |
| **using-tavily-search** | Tavily search, extract, crawl APIs for LLM tools |
| **langfuse-observability-typescript** | Langfuse TypeScript SDK v4 for LLM observability |

### Design & UX

| Plugin | Description |
|--------|-------------|
| **designing-web-app-ux** | Web application UI/UX patterns and accessibility |
| **design-system-extractor** | Extract design tokens from websites/screenshots |
| **data-table-patterns** | TanStack Table patterns with shadcn/ui (grouping, pinning, filtering) |
| **creating-mermaid-diagrams** | MermaidJS diagrams with proper layout |
| **[web-design-craft](web-design-craft/SKILL.md)** | Build, redesign, and review web interfaces and dashboards with 32 mandatory design checks (validator needs [Rust 1.88+ and Cargo](#web-design-craft-requirements)) |

### Developer Tools

| Plugin | Description |
|--------|-------------|
| **biome-lint-advisor** | Context-aware Biome linting analysis |
| **[code-architecture](code-architecture/SKILL.md)** | Choose design patterns, organize modules and refactor shared rules while preserving each workflow’s exceptions |
| **pino-logger** | Pino logger patterns for TypeScript/Bun |
| **solution-architect-skill** | System design with Cloudflare/Hono stack |

### Automation & Productivity

| Plugin | Description |
|--------|-------------|
| **n8n-workflow-builder** | n8n workflow configuration guidance |
| **xlsx** | Excel spreadsheet operations with formulas |

### Finance

| Plugin | Description |
|--------|-------------|
| **[options-trading](options-trading/README.md)** | Find, size and manage options trades, with an offline calculator for the worst case after estimated fees (needs Rust 1.88+ and Cargo). Education only, not financial advice |

## Web Design Craft Requirements

The checklist validator, `web-design-craft/scripts/validate_checklist`, needs a POSIX shell, [Rust 1.88 or later and Cargo](https://www.rust-lang.org/tools/install). Check both versions before the first run.

```sh
rustc --version
cargo --version
```

You can run the launcher directly. The first run builds the validator with locked dependencies in your user cache, so it takes longer and may need network access. Later runs reuse the build.

## Documentation

- [Claude Code Plugin Marketplaces](https://code.claude.com/docs/en/plugin-marketplaces)
- [Marketplace Configuration](.claude-plugin/marketplace.json)

## License

MIT
