# EC-03A — Registry Provenance and Integrity

**Finding:** `EC03-F-01` — `VERIFIED` (package-level Registry provenance and checksum integrity).  
**Scope:** all Registry-source packages in the four controlled lockfiles.  
**Not in scope:** security assessment, vulnerability status, license compliance or semantic review.

## Inventory

| Workspace | Registry lock packages |
|---|---:|
| root | 425 |
| flo-ui | 104 |
| flo-editor | 337 |
| plugins | 230 |
| **Unique Registry packages across workspaces** | **688** |
| **Unique crate names queried in official index** | **442** |

The 688 unique packages are de-duplicated by `(name, version, checksum)`; the same package can appear in multiple lockfiles.

## Procedure

1. Parsed all four `Cargo.lock` files and selected packages whose `source` starts with `registry+`.
2. For each unique locked package, located the corresponding local Cargo cache archive named `<name>-<version>.crate` under `~/.cargo/registry/cache/` (observed cache root in this environment: `~/.cargo/registry/cache/rsproxy.cn-e3de039b2554c837`).
3. Computed SHA-256 of every archive and compared it with the lockfile `checksum` field.
4. Queried the official crates.io sparse index at `https://index.crates.io/<prefix>/<name>` for every unique crate name (442 names) and compared every locked version's official checksum with the lockfile checksum.
5. Recorded the per-package results in `raw/registry-verification.tsv` and the index-query results in `raw/registry-index-results.json`.

No lockfile, manifest, cache archive or repository file was modified.

## Results

| Check | Result |
|---|---:|
| Unique Registry packages reconciled | 688 |
| Local `.crate` archive present | 688 / 688 |
| Cache archive SHA-256 matches lockfile checksum | 688 / 688 |
| Unique crate names queried in official index | 442 / 442 |
| Locked versions present in official index with matching checksum | 688 / 688 |
| Official index bad checksums | 0 |
| Official index query errors | 0 |
| Missing or mismatched source archives | 0 |

By workspace, every locked Registry package matched: root 425/425, flo-ui 104/104, flo-editor 337/337, plugins 230/230.

## Source identity and integrity assessment

- **Declared/locked identity:** `registry+https://github.com/rust-lang/crates.io-index` source with name, version and lock checksum in each workspace lockfile.
- **Retrieved artifact:** the local Cargo cache `.crate` archive was present for all 688 unique packages and its SHA-256 matched the locked checksum (and therefore the checksum returned by the official crates.io sparse index).
- **Integrity:** `VERIFIED` for the specific check "cached archive matches locked checksum and official index checksum".
- **Evidence references:** `raw/registry-verification.tsv` (one row per unique package), `raw/registry-verification-summary.json`, `raw/registry-index-results.json`, `raw/source-counts.json`.

## Limitations

- This review used the existing local Cargo cache; it did **not** perform a fresh download from the crates.io CDN (`static.crates.io`) for each archive. The official index was queried for metadata checksums, while the archive bytes compared were the cached copies. This is sufficient for locked-checksum verification of the cached artifact, but the mirror cache's acquisition history is outside this evidence.
- A matching checksum is an integrity observation only. It does not establish that the crate is free of malicious code, vulnerabilities or license issues; EC-01 security results and EC-02 license evidence remain separate.
- The sparse-index query checked name/version presence and checksum consistency; it did not mirror or retain full index responses beyond the recorded URLs/status/counts in `raw/registry-index-results.json`.

**Recommended next governance step (not authorization for remediation):** preserve this Registry reconciliation as a repeatable pre-release evidence check; if stronger artifact-retrieval assurance is required, an Owner-authorized follow-up may re-fetch archives directly from the registry and compare the same checksums.
