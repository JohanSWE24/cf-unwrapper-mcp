# Changelog

Format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [0.1.1] - 2026-12-30

- Add shell commands verify, list, forms, read and search. No arguments starts MCP.

- Read, search and edit open managed and ordinary form modules in XML sessions.
- Fall back to raw EPF records on incomplete XML exports. Report the session format and fallback flag.
- Add a PowerShell read-only smoke test and a Continue configuration for local Ollama.

## [0.1.0] - 2026-12-30

### Added

- Initial 0.1.0 preview with 15 stdio tools, per-process sessions and asynchronous exports.
- Designer XML for CF, CFE and EPF. Experimental raw container mode for ERF.
- Synthetic fixtures, integration tests, client examples and build workflows.
