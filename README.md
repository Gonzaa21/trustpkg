# Trustpkg - Dependency Analyzer
> A Rust CLI that helps developers evaluate the trustworthiness of third-party dependencies before using them.

## Functionality
Trustpkg analyzes third-party dependencies by combining security, maintenance, reputation, and ecosystem data into a single report, helping developers make informed decisions before adding a package to their projects.

## Features

- Analyze Rust crates from crates.io
- Scan a whole `Cargo.lock` and rank every dependency by trust score
- Unified trust report, in terminal or JSON format
- Security insights: known advisories from [OSV.dev](https://osv.dev) (includes RustSec)
- Maintenance metrics: repository activity from GitHub
- Popularity metrics: download counts
- Explainable Trust Score with caps and a final verdict
- Local cache of API responses
- OpenSSF Scorecard results, shown next to the Trust Score (informational, not part of it)

## Usage
While developing, replace `trustpkg` with `cargo run --`.

### Analyze a library
```bash
trustpkg analyze <crate> [--version <version>] [--format <text|json>]
```

| Option | Description | Default |
|---|---|---|
| `<crate>` | Name of the crate to analyze | required |
| `--version` | Specific version to analyze | latest |
| `--format` | Output format: `text` or `json` | `text` |
| `--refresh` | fetch fresh data without using cached data | cache data |
| `--fail-under <score>` | Exit with code 1 if any package scores below this value (0-100) | disabled |

Example output (illustrative):
```
== 1. PACKAGE DETAILS ==
Name:        ansi_term v0.12.1
Description: Library for ANSI terminal colours and styles (bold, underline)
Repository:  https://github.com/ogham/rust-ansi-term
License:     MIT
Created:     2014-11-26 00:50:42.101172 UTC
Updated:     2019-09-02 10:16:04.908577 UTC
Is yanked:   false
Downloads:   232574994 (recent: 19443837)
Sources:     crates.io, osv.dev

== 2. SCORE ==
Maintenance  [####------] Inactive
Popularity   [##########] 100
Security     [#########-]  95 | 1 advisory (0 critical, 0 high)
----------------------------------------
TRUST SCORE  [######----] 60 / 100 (capped: inactive repository)

VERDICT      REVIEW

== 3. FINAL REPORT ==
[WARN] No repository activity in over a year (Date: 2024-08-01)
[WARN] 1 known advisories (0 critical, 0 high): RUSTSEC-2021-0139 (Count: 1)
```

### Scan a project

```bash
trustpkg scan [path/to/Cargo.lock] [--all] [--show-all] [--format <text|json>] [--refresh]
```

| Option | Description | Default |
|---|---|---|
| `[path]` | Lockfile to scan | `Cargo.lock` |
| `--all` | Scan the whole dependency tree, not only direct dependencies | direct only |
| `--show-all` | List every package, including trusted ones without warnings | hidden |
| `--format` | `text` or `json` (JSON always includes every package) | `text` |
| `--refresh` | Fetch fresh data without using cached data | cache |
| `--fail-under <score>` | Exit with code 1 if any package scores below this value (0-100) | disabled |

By default, `scan` analyzes the direct dependencies of your workspace members and shows only the packages that need attention, with a summary line on top. Example output (illustrative):

```
== SCAN: Cargo.lock (10 analyzed, 0 failed, 0 skipped) ==
8 TRUSTED, 1 REVIEW, 1 NOT RECOMMENDED

SCORE  VERDICT          PACKAGE
   20  NOT RECOMMENDED  serde 1.0.229 (capped: yanked version) [1 warning]
   75  REVIEW           rustls 0.23.44
   98  TRUSTED          tokio 1.53.1 [1 warning]

5 TRUSTED packages without warnings hidden; use --show-all to list them.

Inspect details with: trustpkg analyze <crate> --version <version>
```

Notes:
- Cargo.lock does not distinguish normal from dev or build dependencies, so "direct" includes all of them.
- Packages that do not come from crates.io (git, path, other registries) are skipped and listed.
- If a package fails to analyze, the scan continues and reports it under `FAILED`.
- crates.io asks for at most one request per second, so a cold `--all` scan takes about one second per crate (≈200 crates = 4 mins).
- Without a `GITHUB_TOKEN` GitHub allows only 60 requests per hour, if it cross the line, those packages get an `Unknown`.

### Exit codes

| Code | Meaning |
|---|---|
| 0 | Success (and, with `--fail-under`, every analyzed package met the threshold) |
| 1 | At least one package scored below `--fail-under` |
| 2 | Error: invalid arguments, unreadable lockfile, or no package could be analyzed |

The full report is always printed first; the list of packages below the threshold goes to stderr, so `--format json` output stays clean. Packages that failed to analyze or were skipped do not count against the threshold.

Useful values: `--fail-under 50` fails only on `NOT RECOMMENDED` packages, and `--fail-under 80` requires every package to be `TRUSTED`. Run `trustpkg scan` locally first and pick a threshold your project can actually meet.

### Use in CI (GitHub Actions)

```yaml
name: Dependency trust
on: [pull_request]

jobs:
  trust:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: dtolnay/rust-toolchain@stable
      - run: cargo install --git https://github.com/Gonzaa21/trustpkg --locked
      - name: Scan dependencies
        run: trustpkg scan --fail-under 50
        env:
          GITHUB_TOKEN: ${{ secrets.GITHUB_TOKEN }}
```

## How the score works

The Trust Score (0-100) combines three metrics:

| Metric | Weight | How it is computed |
|---|---|---|
| Security | 50% | Starts at 100; -40 per critical advisory, -20 per high, -5 per other known advisory |
| Maintenance | 30% | Based on the last push to the repository (active, inactive or unknown) |
| Popularity | 20% | Logarithmic scale of total downloads |

Severe findings put a **cap** on the overall score (the lowest applicable cap wins):

| Finding | Maximum score | If widely used* |
|---|---|---|
| Yanked version | 20 | 20 |
| Critical advisory | 30 | 30 |
| Archived repository | 40 | 60 |
| Inactive repository | 60 | 80 |

\* Widely used means no known advisories and a popularity score of 90 or more (roughly 16 million downloads). Small, stable crates are often finished rather than abandoned, so they get a softer cap; the finding is still reported.

The **verdict** comes from the final score: 80 or more is `TRUSTED`, 50 to 79 is `REVIEW`, and below 50 is `NOT RECOMMENDED`.

If a data source fails (for example, OSV.dev is unreachable), the score is computed with the remaining metrics and marked as `(Partial)`.

### OpenSSF Scorecard (informational)

When data exists, the report also shows the project's [OpenSSF Scorecard](https://scorecard.dev) result (0-10) and its weakest checks. Scorecard measures development practices (code review, branch protection, signed releases, fuzzing, CI hygiene).

The JSON output includes every check. Checks that Scorecard could not evaluate (`-1`) are reported as `null`, not as zero.

## Limitations

- Only crates from crates.io are supported for now.
- Maintenance data comes from the GitHub API, which allows 60 unauthenticated requests per hour. Crates without a GitHub repository get an `Unknown` maintenance status.
- Maintenance is only checked for GitHub repositories.
- Informational advisories (such as `unmaintained` or `unsound`) are counted like any other advisory.
- Trustpkg cannot tell a finished crate from an abandoned one; it only looks at repository activity.
- OpenSSF Scorecard data exists only for GitHub repositories included in its dataset; many small crates have none.
- The Trust Score does not evaluate development practices such as code review or the number of maintainers.

To raise the limit, set a [GitHub token](https://github.com/settings/tokens) (no scopes needed for public repositories):

```bash
export GITHUB_TOKEN=<your token>        # Linux/macOS
$env:GITHUB_TOKEN = "<your token>"      # PowerShell
```

## Cache

Responses from crates.io, GitHub and OSV.dev are cached locally, which makes repeated analyses faster and avoids GitHub's rate limit.

| Source | Time to live |
|---|---|
| crates.io | 24 hours |
| GitHub | 24 hours |
| OSV.dev | 1 hour |

The cache lives in the system cache directory (`%LOCALAPPDATA%\trustpkg` on Windows, `~/.cache/trustpkg` on Linux). Use `--refresh` to ignore it and fetch fresh data.

`scan` shares the cache across dependencies, so crates from the same repository reuse a single GitHub response.

## Installation

### Install from source
```bash
git clone https://github.com/Gonzaa21/trustpkg.git
cd trustpkg
cargo install --path .
```

## License
This project is licensed under the [MIT](LICENSE) license.