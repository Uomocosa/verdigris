use lele_lint::Entry;
use lele_lint::Error;
use lele_lint::ModuleInfo;
use lele_lint::Project;
use lele_lint::config;

use crate::rules;
use crate::verdigris_linter::VerdigrisLinter;

pub fn include_rule_roots(
    project: &mut Project,
    config_dir: &std::path::Path,
) -> Result<(), Error> {
    let dir = rules::verdigris_config::VerdigrisConfig::config_dir_for(config_dir);
    let lele_path = dir.join(config::CONFIG_FILENAME);
    let verdigris = rules::verdigris_config::VerdigrisConfig::try_from(lele_path.as_path())
        .map_err(|error| Error::Prepare(Box::new(error)))?;
    let mut listed: Vec<(&std::path::PathBuf, &'static str)> =
        verdigris.rules_dirs.iter().map(|configured| (configured, "rules_dirs")).collect();
    if let Some(configured) = verdigris.restrictions_dir.as_ref() {
        listed.push((configured, "restrictions_dir"));
    }
    let mut seen_prefixes = Vec::new();
    for (configured, key) in listed {
        let Some(prefix) = VerdigrisLinter::configured_dir(project, configured) else {
            continue;
        };
        if seen_prefixes.contains(&prefix) {
            continue;
        }
        seen_prefixes.push(prefix.clone());
        let source = dir.join(configured);
        if !source.is_dir() {
            return Err(Error::Prepare(Box::new(
                rules::verdigris_config_error::VerdigrisConfigError::MissingDir {
                    path: lele_path,
                    key,
                    dir: configured.display().to_string(),
                },
            )));
        }
        let inner = Entry::walk(&source, &source)?;
        let prefixed: Vec<Entry> = inner
            .into_iter()
            .map(|entry| Entry {
                relative_path: prefix.join(&entry.relative_path),
                absolute_path: entry.absolute_path,
                kind: entry.kind,
            })
            .collect();
        let modules = ModuleInfo::build(&prefixed);
        let (parsed, failures) = Entry::parse_all(&prefixed);
        project.extra_src_dirs.push(project.root.join(&prefix));
        project.entries.extend(prefixed);
        project.module_info.extend(modules);
        project.parsed_files.extend(parsed);
        project.parse_failures.extend(failures);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use lele_lint::Project;

    use super::include_rule_roots;

    #[test]
    fn test_usage() {
        let root = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(root.path().join("__comprehensive_rules__")).unwrap();
        std::fs::write(
            root.path().join("__comprehensive_rules__").join("r100_1_probe.rs"),
            "pub fn r100_1_probe() {}\n",
        )
        .unwrap();
        std::fs::write(
            root.path().join("lele.toml"),
            "[verdigris.lint]\nrules_dirs = [\"__comprehensive_rules__\"]\nkeywords_dir = \"__keywords__\"\n",
        )
        .unwrap();
        let mut project = Project {
            root: root.path().to_path_buf(),
            ..Project::default()
        };
        include_rule_roots(&mut project, root.path()).unwrap();
        assert!(
            project
                .parsed_files
                .contains_key(&PathBuf::from("__comprehensive_rules__/r100_1_probe.rs"))
        );
        assert_eq!(project.extra_src_dirs.len(), 1);
    }

    #[test]
    fn restrictions_dir_is_injected_like_rules_dirs() {
        let root = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(root.path().join("__comprehensive_rules__")).unwrap();
        std::fs::write(
            root.path().join("__comprehensive_rules__").join("r100_1_probe.rs"),
            "pub fn r100_1_probe() {}\n",
        )
        .unwrap();
        std::fs::create_dir_all(root.path().join("__restrictions__")).unwrap();
        std::fs::write(
            root.path().join("__restrictions__").join("r100_1_probe.rs"),
            "pub fn r100_1_probe() {}\n",
        )
        .unwrap();
        std::fs::write(
            root.path().join("lele.toml"),
            "[verdigris.lint]\nrules_dirs = [\"__comprehensive_rules__\"]\nkeywords_dir = \"__keywords__\"\nrestrictions_dir = \"__restrictions__\"\n",
        )
        .unwrap();
        let mut project = Project {
            root: root.path().to_path_buf(),
            ..Project::default()
        };
        include_rule_roots(&mut project, root.path()).unwrap();
        assert!(
            project
                .parsed_files
                .contains_key(&PathBuf::from("__comprehensive_rules__/r100_1_probe.rs"))
        );
        assert!(
            project.parsed_files.contains_key(&PathBuf::from("__restrictions__/r100_1_probe.rs"))
        );
        assert_eq!(project.extra_src_dirs.len(), 2);
    }

    #[test]
    fn several_rules_dirs_are_all_included() {
        let root = tempfile::tempdir().unwrap();
        for folder in ["__comprehensive_rules__", "other_rules"] {
            std::fs::create_dir_all(root.path().join(folder)).unwrap();
            std::fs::write(
                root.path().join(folder).join("r100_1_probe.rs"),
                "pub fn r100_1_probe() {}\n",
            )
            .unwrap();
        }
        std::fs::write(
            root.path().join("lele.toml"),
            "[verdigris.lint]\nrules_dirs = [\"__comprehensive_rules__\", \"other_rules\"]\nkeywords_dir = \"__keywords__\"\n",
        )
        .unwrap();
        let mut project = Project {
            root: root.path().to_path_buf(),
            ..Project::default()
        };
        include_rule_roots(&mut project, root.path()).unwrap();
        assert!(
            project
                .parsed_files
                .contains_key(&PathBuf::from("__comprehensive_rules__/r100_1_probe.rs"))
        );
        assert!(project.parsed_files.contains_key(&PathBuf::from("other_rules/r100_1_probe.rs")));
        assert_eq!(project.extra_src_dirs.len(), 2);
    }

    #[test]
    fn missing_listed_rules_dirs_entry_is_an_error() {
        let root = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(root.path().join("__comprehensive_rules__")).unwrap();
        std::fs::write(
            root.path().join("lele.toml"),
            "[verdigris.lint]\nrules_dirs = [\"__comprehensive_rules__\", \"missing_rules\"]\nkeywords_dir = \"__keywords__\"\n",
        )
        .unwrap();
        let mut project = Project {
            root: root.path().to_path_buf(),
            ..Project::default()
        };
        let error = include_rule_roots(&mut project, root.path()).unwrap_err();
        assert!(format!("{error:?}").contains("missing_rules"));
    }

    #[test]
    fn custom_rules_dirs_name_is_used_as_prefix() {
        let root = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(root.path().join("custom_rules")).unwrap();
        std::fs::write(
            root.path().join("custom_rules").join("r100_1_probe.rs"),
            "pub fn r100_1_probe() {}\n",
        )
        .unwrap();
        std::fs::write(
            root.path().join("lele.toml"),
            "[verdigris.lint]\nrules_dirs = [\"custom_rules\"]\nkeywords_dir = \"custom_keywords\"\n",
        )
        .unwrap();
        let mut project = Project {
            root: root.path().to_path_buf(),
            ..Project::default()
        };
        include_rule_roots(&mut project, root.path()).unwrap();
        assert!(project.parsed_files.contains_key(&PathBuf::from("custom_rules/r100_1_probe.rs")));
        assert_eq!(project.extra_src_dirs.len(), 1);
    }

    #[test]
    fn rules_dirs_outside_the_crate_root_are_skipped() {
        let root = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(root.path().join("elsewhere_rules")).unwrap();
        std::fs::write(
            root.path().join("elsewhere_rules").join("r100_1_probe.rs"),
            "pub fn r100_1_probe() {}\n",
        )
        .unwrap();
        std::fs::write(
            root.path().join("lele.toml"),
            "[verdigris.lint]\nrules_dirs = [\"elsewhere_rules\"]\nkeywords_dir = \"__keywords__\"\n",
        )
        .unwrap();
        let mut project = Project {
            root: root.path().join("crates").join("demo"),
            config_dir: root.path().to_path_buf(),
            ..Project::default()
        };
        std::fs::create_dir_all(&project.root).unwrap();
        include_rule_roots(&mut project, root.path()).unwrap();
        assert_eq!(project.parsed_files.len(), 0);
        assert_eq!(project.extra_src_dirs.len(), 0);
    }

    #[test]
    fn nested_rules_dirs_entry_is_used_by_full_path() {
        let root = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(root.path().join("outer").join("__comprehensive_rules__")).unwrap();
        std::fs::write(
            root.path().join("outer").join("__comprehensive_rules__").join("r100_1_probe.rs"),
            "pub fn r100_1_probe() {}\n",
        )
        .unwrap();
        std::fs::write(
            root.path().join("lele.toml"),
            "[verdigris.lint]\nrules_dirs = [\"outer/__comprehensive_rules__\"]\nkeywords_dir = \"__keywords__\"\n",
        )
        .unwrap();
        let mut project = Project {
            root: root.path().to_path_buf(),
            ..Project::default()
        };
        include_rule_roots(&mut project, root.path()).unwrap();
        assert!(project.parsed_files.contains_key(&std::path::PathBuf::from(
            "outer/__comprehensive_rules__/r100_1_probe.rs"
        )));
        assert_eq!(project.extra_src_dirs.len(), 1);
    }

    #[test]
    fn workspace_config_resolves_rules_dirs_relative_to_the_workspace() {
        let root = tempfile::tempdir().unwrap();
        let member = root.path().join("crates").join("demo");
        std::fs::create_dir_all(member.join("__comprehensive_rules__")).unwrap();
        std::fs::write(
            member.join("__comprehensive_rules__").join("r100_1_probe.rs"),
            "pub fn r100_1_probe() {}\n",
        )
        .unwrap();
        std::fs::write(
            root.path().join("lele.toml"),
            "[workspace]\nmembers = [\"crates/demo\"]\n[verdigris.lint]\nrules_dirs = [\"crates/demo/__comprehensive_rules__\"]\nkeywords_dir = \"crates/demo/__keywords__\"\n",
        )
        .unwrap();
        std::fs::write(member.join("lele.toml"), "[package]\n").unwrap();
        let mut project = Project {
            root: member.clone(),
            config_dir: member,
            ..Project::default()
        };
        include_rule_roots(&mut project, root.path()).unwrap();
        assert!(
            project
                .parsed_files
                .contains_key(&PathBuf::from("__comprehensive_rules__/r100_1_probe.rs"))
        );
        assert_eq!(project.extra_src_dirs.len(), 1);
    }
}
