use serde::Deserialize;
use std::collections::BTreeSet;

const CRATES_IO_SOURCE: &str = "registry+https://github.com/rust-lang/crates.io-index";

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct LockedPackage {
    pub name: String,
    pub version: String,
}

#[derive(Debug)]
pub struct ParsedLock {
    pub packages: Vec<LockedPackage>,
    pub skipped: Vec<String>,
}

#[derive(Deserialize)]
struct LockFile {
    #[serde(default)]
    package: Vec<LockEntry>,
}

#[derive(Deserialize)]
struct LockEntry {
    name: String,
    version: String,
    source: Option<String>,
    #[serde(default)]
    dependencies: Vec<String>,
}

fn classify(entry: &LockEntry, packages: &mut BTreeSet<LockedPackage>, skipped: &mut BTreeSet<String>) {
    match entry.source.as_deref() {
        Some(CRATES_IO_SOURCE) => {
            packages.insert(LockedPackage {
                name: entry.name.clone(),
                version: entry.version.clone(),
            });
        }
        Some(_) => {
            skipped.insert(format!("{} {}", entry.name, entry.version));
        }
        None => {}
    }
}

pub fn parse_lockfile(content: &str, all: bool) -> Result<ParsedLock, Box<dyn std::error::Error>> {
    let lock: LockFile = toml::from_str(content)?;

    let mut packages = BTreeSet::new();
    let mut skipped = BTreeSet::new();

    if all {
        for entry in &lock.package {
            classify(entry, &mut packages, &mut skipped);
        }
    } else {
        for root in lock.package.iter().filter(|e| e.source.is_none()) {
            for dep in &root.dependencies {
                let mut parts = dep.split_whitespace();
                let Some(dep_name) = parts.next() else { continue };
                let dep_version = parts.next();

                for entry in lock
                    .package
                    .iter()
                    .filter(|e| e.name == dep_name && dep_version.is_none_or(|v| e.version == v))
                {
                    classify(entry, &mut packages, &mut skipped);
                }
            }
        }
    }

    Ok(ParsedLock {
        packages: packages.into_iter().collect(),
        skipped: skipped.into_iter().collect(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const LOCK: &str = r#"
    version = 4
    
    [[package]]
    name = "myapp"
    version = "0.1.0"
    dependencies = ["gitdep", "rand 0.8.5", "serde"]
    
    [[package]]
    name = "gitdep"
    version = "0.2.0"
    source = "git+https://github.com/example/gitdep#abc123"
    
    [[package]]
    name = "itoa"
    version = "1.0.0"
    source = "registry+https://github.com/rust-lang/crates.io-index"
    checksum = "aa"
    
    [[package]]
    name = "rand"
    version = "0.8.5"
    source = "registry+https://github.com/rust-lang/crates.io-index"
    checksum = "bb"
    
    [[package]]
    name = "rand"
    version = "0.9.0"
    source = "registry+https://github.com/rust-lang/crates.io-index"
    checksum = "cc"
    
    [[package]]
    name = "serde"
    version = "1.0.0"
    source = "registry+https://github.com/rust-lang/crates.io-index"
    checksum = "dd"
    dependencies = ["itoa"]
    "#;
    
    fn names(parsed: &ParsedLock) -> Vec<String> {
        parsed.packages.iter().map(|p| format!("{} {}", p.name, p.version)).collect()
    }

    #[test]
    fn direct_mode_returns_only_direct_registry_deps() {
        let parsed = parse_lockfile(LOCK, false).unwrap();
        assert_eq!(names(&parsed), vec!["rand 0.8.5", "serde 1.0.0"]);
        assert_eq!(parsed.skipped, vec!["gitdep 0.2.0"]);
    }

    #[test]
    fn all_mode_returns_every_registry_package() {
        let parsed = parse_lockfile(LOCK, true).unwrap();
        assert_eq!(
            names(&parsed),
            vec!["itoa 1.0.0", "rand 0.8.5", "rand 0.9.0", "serde 1.0.0"]
        );
        assert_eq!(parsed.skipped, vec!["gitdep 0.2.0"]);
    }

    #[test]
    fn invalid_toml_is_an_error() {
        assert!(parse_lockfile("esto no es toml {{{", false).is_err());
    }
}