# Roadmap: Trust Dependency Analyzer - Trustpkg

## MVP
- [x] **CLI:** Command-line handling and management
- [x] **Analyzer:** Determines analysis logic
- [x] **Sources:** Knows where to fetch data
- [x] **Score:** Scoring system
- [x] **Report:** Final results
- [x] **Software architecture**
- [x] **Documentation** (README, vision, roadmap)

## Future Features

### Phase 2: Sources, Performance and Project Scanning
- [x] Local caching of API responses (`--refresh` to bypass)
- [x] GitHub token support and explicit rate-limit handling
- [x] Scan a whole `Cargo.lock` (`trustpkg scan`)
- [x] Integration with the crates.io registry API
- [ ] `--fail-under <score>` to fail CI runs below a trust threshold
- [ ] Add more reliable information sources (OpenSSF Scorecard, crates.io owners)
- [ ] Maintenance data for non-GitHub hosts (Codeberg, GitLab)
- [ ] Integration with other registry APIs (npm, PyPI)

### Phase 3: Artificial Intelligence and Expansion
- [ ] Distinguish finished crates from abandoned ones
- [ ] Treat informational advisories (unmaintained, unsound) separately from vulnerabilities
- [ ] AI module for analyzing anomalous behavior in minor package updates (early detection of supply chain attacks).

### Phase 4: Database and Advanced Dashboards
- [ ] Persistent storage and an API
- [ ] Centralized dashboard (ASPM-lite) for Engineering Directors and CISOs.
- [ ] Organization-specific approval policies (exceptions, whitelists, SOC2/ISO27001 compliance audits).
- [ ] Executive supply chain audit reports.

### Under consideration
- [ ] Version comparison (`trustpkg compare`)
- [ ] Reuse cache entries written during the same `--refresh` run