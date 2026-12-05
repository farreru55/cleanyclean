use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Clone)]
pub(crate) struct Ecosystem {
    pub(crate) name: String,
    pub(crate) target_folders: Vec<String>,
    pub(crate) marker_files: Vec<String>,
    pub(crate) enabled: bool,
}

pub(crate) type ScanResults = BTreeMap<String, Vec<(PathBuf, bool)>>;

fn is_valid_project(folder_path: &Path, marker_files: &[String]) -> bool {
    if marker_files.is_empty() {
        return true;
    }

    if let Some(parent) = folder_path.parent() {
        return marker_files
            .iter()
            .any(|marker| marker_exists(parent, marker));
    }
    false
}

fn marker_exists(parent: &Path, marker: &str) -> bool {
    if let Some(extension) = marker.strip_prefix("*.") {
        return fs::read_dir(parent).is_ok_and(|entries| {
            entries.flatten().any(|entry| {
                entry.file_type().is_ok_and(|file_type| file_type.is_file())
                    && entry.path().extension().and_then(|value| value.to_str()) == Some(extension)
            })
        });
    }

    parent.join(marker).exists()
}

pub(crate) fn scan_recursively(dir: &Path, ecosystems: &[Ecosystem], results: &mut ScanResults) {
    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                if let Some(folder_name) = path.file_name().and_then(|name| name.to_str()) {
                    let mut matched = false;

                    for ecosystem in ecosystems {
                        if !ecosystem.enabled {
                            continue;
                        }

                        if ecosystem
                            .target_folders
                            .iter()
                            .any(|target| target == folder_name)
                            && is_valid_project(&path, &ecosystem.marker_files)
                        {
                            if let Ok(absolute_path) = fs::canonicalize(&path) {
                                results
                                    .entry(ecosystem.name.clone())
                                    .or_default()
                                    .push((absolute_path, true));
                            }
                            matched = true;
                            break;
                        }
                    }

                    if !matched {
                        scan_recursively(&path, ecosystems, results);
                    }
                }
            }
        }
    }
}

pub(crate) fn default_ecosystems() -> Vec<Ecosystem> {
    vec![
        Ecosystem {
            name: "Rust".to_string(),
            target_folders: vec!["target".to_string()],
            marker_files: vec!["Cargo.toml".to_string()],
            enabled: true,
        },
        Ecosystem {
            name: "Node.js".to_string(),
            target_folders: vec!["node_modules".to_string()],
            marker_files: vec!["package.json".to_string()],
            enabled: true,
        },
        Ecosystem {
            name: "PHP / Laravel".to_string(),
            target_folders: vec!["vendor".to_string()],
            marker_files: vec!["composer.json".to_string()],
            enabled: true,
        },
        Ecosystem {
            name: "Flutter / Dart".to_string(),
            target_folders: vec!["build".to_string(), ".dart_tool".to_string()],
            marker_files: vec!["pubspec.yaml".to_string()],
            enabled: true,
        },
        Ecosystem {
            name: "JVM (Java / Kotlin / Scala)".to_string(),
            target_folders: vec![
                "target".to_string(),
                "build".to_string(),
                ".gradle".to_string(),
                "out".to_string(),
            ],
            marker_files: vec![
                "pom.xml".to_string(),
                "build.gradle".to_string(),
                "build.gradle.kts".to_string(),
                "settings.gradle".to_string(),
                "settings.gradle.kts".to_string(),
                "build.sbt".to_string(),
            ],
            enabled: true,
        },
        Ecosystem {
            name: ".NET".to_string(),
            target_folders: vec!["bin".to_string(), "obj".to_string()],
            marker_files: vec![
                "*.csproj".to_string(),
                "*.fsproj".to_string(),
                "*.vbproj".to_string(),
                "*.sln".to_string(),
                "*.slnx".to_string(),
            ],
            enabled: true,
        },
        Ecosystem {
            name: "Go".to_string(),
            target_folders: vec!["bin".to_string()],
            marker_files: vec!["go.mod".to_string()],
            enabled: true,
        },
        Ecosystem {
            name: "C / C++".to_string(),
            target_folders: vec![
                "build".to_string(),
                "cmake-build-debug".to_string(),
                "cmake-build-release".to_string(),
            ],
            marker_files: vec![
                "CMakeLists.txt".to_string(),
                "Makefile".to_string(),
                "meson.build".to_string(),
            ],
            enabled: true,
        },
        Ecosystem {
            name: "Swift".to_string(),
            target_folders: vec![".build".to_string()],
            marker_files: vec!["Package.swift".to_string()],
            enabled: true,
        },
        Ecosystem {
            name: "Python".to_string(),
            target_folders: vec![
                "venv".to_string(),
                ".venv".to_string(),
                "__pycache__".to_string(),
            ],
            marker_files: vec![],
            enabled: true,
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn scan_finds_added_ecosystems_and_checks_project_markers() {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let root =
            std::env::temp_dir().join(format!("cleanyclean-test-{}-{nonce}", std::process::id()));

        let fixtures = [
            ("java/target", "java/pom.xml"),
            ("dotnet/bin", "dotnet/App.csproj"),
            ("go/bin", "go/go.mod"),
            ("cpp/cmake-build-debug", "cpp/CMakeLists.txt"),
            ("swift/.build", "swift/Package.swift"),
            ("unmarked/build", ""),
        ];

        for (target, marker) in fixtures {
            fs::create_dir_all(root.join(target)).unwrap();
            if !marker.is_empty() {
                fs::write(root.join(marker), "").unwrap();
            }
        }

        let ecosystems = default_ecosystems();
        let mut results = ScanResults::new();
        scan_recursively(&root, &ecosystems, &mut results);

        for ecosystem in [
            "JVM (Java / Kotlin / Scala)",
            ".NET",
            "Go",
            "C / C++",
            "Swift",
        ] {
            assert!(results.contains_key(ecosystem), "missing {ecosystem}");
        }
        assert_eq!(results.values().map(Vec::len).sum::<usize>(), 5);
        fs::remove_dir_all(root).unwrap();
    }
}
