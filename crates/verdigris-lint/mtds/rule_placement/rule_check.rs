use std::collections::HashMap;
use std::path::PathBuf;

use lele_lint::EntryKind;
use lele_lint::Project;
use lele_lint::RuleViolation;
use syn::visit::Visit;

use crate::rules;
use crate::verdigris_linter::VerdigrisLinter;

pub fn rule_check(
    _self: &rules::rule_placement::RulePlacement,
    project: &Project,
) -> Vec<RuleViolation> {
    let verdigris = match VerdigrisLinter::load_verdigris_config(
        project,
        rules::rule_placement::RulePlacement::CODE,
    ) {
        Ok(verdigris) => verdigris,
        Err(violations) => return violations,
    };
    let mut known: HashMap<&PathBuf, &PathBuf> = HashMap::new();
    for entry in &project.entries {
        if entry.kind == EntryKind::File {
            known.insert(&entry.relative_path, &entry.absolute_path);
        }
    }
    let mut sources: Vec<(PathBuf, PathBuf)> = known
        .iter()
        .map(|(relative, absolute)| ((*relative).clone(), (*absolute).clone()))
        .collect();
    for relative in project.parsed_files.keys().chain(project.methods_parsed_files.keys()) {
        if known.contains_key(relative) {
            continue;
        }
        sources.push((relative.clone(), project.root.join(relative)));
    }
    let rules_dirs = VerdigrisLinter::configured_dirs(project, &verdigris.rules_dirs);
    let keywords_dir = VerdigrisLinter::configured_dir(project, &verdigris.keywords_dir);
    let restrictions_dir = verdigris
        .restrictions_dir
        .as_ref()
        .and_then(|dir| VerdigrisLinter::configured_dir(project, dir));
    let mut violations = Vec::new();
    for (relative, absolute) in &sources {
        let in_rule_dir = rules_dirs.iter().any(|dir| relative.starts_with(dir))
            || keywords_dir.as_ref().is_some_and(|dir| relative.starts_with(dir))
            || restrictions_dir.as_ref().is_some_and(|dir| relative.starts_with(dir));
        if in_rule_dir
            || relative.components().any(|component| {
                matches!(
                    component.as_os_str().to_str(),
                    Some("rule_examples" | "tests")
                )
            })
        {
            continue;
        }
        if relative.extension().is_none_or(|extension| extension != "rs") {
            continue;
        }
        let Some(stem) = relative.file_stem().and_then(|stem| stem.to_str()) else {
            continue;
        };
        if stem == "mod" {
            continue;
        }
        if rules::rule_file_stem::RuleFileStem::try_from(stem).is_ok() {
            violations.push(RuleViolation::from_file(
                absolute.clone(),
                rules::rule_placement::RulePlacement::CODE,
                format!("rule file {stem}.rs must live in __comprehensive_rules__/{stem}.rs"),
            ));
            continue;
        }
        let file = project
            .parsed_files
            .get(relative)
            .or_else(|| project.methods_parsed_files.get(relative));
        let Some(file) = file else {
            continue;
        };
        let mut scan = rules::rule_placement_scan::RulePlacementScan {
            violations: Vec::new(),
            file: absolute.clone(),
        };
        scan.visit_file(file);
        violations.extend(scan.violations);
    }
    violations
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use lele_lint::Entry;
    use lele_lint::EntryKind;
    use lele_lint::Project;

    use super::rule_check;
    use crate::rules;

    #[test]
    fn test_usage() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(
            dir.path().join("lele.toml"),
            "[verdigris.lint]\nrules_dirs = [\"__comprehensive_rules__\"]\nkeywords_dir = \"__keywords__\"\n",
        )
        .unwrap();
        let mut project = Project {
            root: dir.path().to_path_buf(),
            config_dir: dir.path().to_path_buf(),
            entries: vec![
                Entry {
                    relative_path: PathBuf::from("__comprehensive_rules__/r117_4_priority.rs"),
                    absolute_path: PathBuf::from(
                        "/crate/__comprehensive_rules__/r117_4_priority.rs",
                    ),
                    kind: EntryKind::File,
                },
                Entry {
                    relative_path: PathBuf::from("src/rules_plugin.rs"),
                    absolute_path: PathBuf::from("/crate/src/rules_plugin.rs"),
                    kind: EntryKind::File,
                },
            ],
            ..Project::default()
        };
        project.parsed_files.insert(
            PathBuf::from("__comprehensive_rules__/r117_4_priority.rs"),
            syn::parse_str("pub fn r117_4_priority() {}").unwrap(),
        );
        project.parsed_files.insert(
            PathBuf::from("src/rules_plugin.rs"),
            syn::parse_str(
                "pub fn add_priority_systems() { rules::r117_4_priority::r117_4_priority(); }",
            )
            .unwrap(),
        );
        let violations = rule_check(&rules::rule_placement::RulePlacement, &project);
        assert_eq!(violations.len(), 0);
    }

    #[test]
    fn rule_named_fn_in_src_is_a_violation() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(
            dir.path().join("lele.toml"),
            "[verdigris.lint]\nrules_dirs = [\"__comprehensive_rules__\"]\nkeywords_dir = \"__keywords__\"\n",
        )
        .unwrap();
        let mut project = Project {
            root: dir.path().to_path_buf(),
            config_dir: dir.path().to_path_buf(),
            entries: vec![Entry {
                relative_path: PathBuf::from("src/rules_plugin.rs"),
                absolute_path: PathBuf::from("/crate/src/rules_plugin.rs"),
                kind: EntryKind::File,
            }],
            ..Project::default()
        };
        project.parsed_files.insert(
            PathBuf::from("src/rules_plugin.rs"),
            syn::parse_str("pub fn r117_4_priority() {}").unwrap(),
        );
        let violations = rule_check(&rules::rule_placement::RulePlacement, &project);
        assert_eq!(violations.len(), 1);
        assert!(violations[0].message.contains("r117_4_priority"));
        assert!(violations[0].message.contains("__comprehensive_rules__"));
    }

    #[test]
    fn rule_named_method_in_src_is_a_violation() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(
            dir.path().join("lele.toml"),
            "[verdigris.lint]\nrules_dirs = [\"__comprehensive_rules__\"]\nkeywords_dir = \"__keywords__\"\n",
        )
        .unwrap();
        let mut project = Project {
            root: dir.path().to_path_buf(),
            config_dir: dir.path().to_path_buf(),
            entries: vec![Entry {
                relative_path: PathBuf::from("src/rules_plugin.rs"),
                absolute_path: PathBuf::from("/crate/src/rules_plugin.rs"),
                kind: EntryKind::File,
            }],
            ..Project::default()
        };
        project.parsed_files.insert(
            PathBuf::from("src/rules_plugin.rs"),
            syn::parse_str("impl RulesPlugin { pub fn r117_4_priority() {} }").unwrap(),
        );
        let violations = rule_check(&rules::rule_placement::RulePlacement, &project);
        assert_eq!(violations.len(), 1);
        assert!(violations[0].message.contains("r117_4_priority"));
        assert!(violations[0].message.contains("__comprehensive_rules__"));
    }

    #[test]
    fn rule_named_file_in_src_is_a_violation() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(
            dir.path().join("lele.toml"),
            "[verdigris.lint]\nrules_dirs = [\"__comprehensive_rules__\"]\nkeywords_dir = \"__keywords__\"\n",
        )
        .unwrap();
        let mut project = Project {
            root: dir.path().to_path_buf(),
            config_dir: dir.path().to_path_buf(),
            entries: vec![Entry {
                relative_path: PathBuf::from("src/r117_4_priority.rs"),
                absolute_path: PathBuf::from("/crate/src/r117_4_priority.rs"),
                kind: EntryKind::File,
            }],
            ..Project::default()
        };
        project.parsed_files.insert(
            PathBuf::from("src/r117_4_priority.rs"),
            syn::parse_str("pub fn r117_4_priority() {}").unwrap(),
        );
        let violations = rule_check(&rules::rule_placement::RulePlacement, &project);
        assert_eq!(violations.len(), 1);
        assert!(violations[0].message.contains("r117_4_priority"));
        assert!(violations[0].message.contains("__comprehensive_rules__"));
    }

    #[test]
    fn rule_named_file_inside_keywords_is_clean() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(
            dir.path().join("lele.toml"),
            "[verdigris.lint]\nrules_dirs = [\"__comprehensive_rules__\"]\nkeywords_dir = \"__keywords__\"\n",
        )
        .unwrap();
        let mut project = Project {
            root: dir.path().to_path_buf(),
            config_dir: dir.path().to_path_buf(),
            entries: vec![Entry {
                relative_path: PathBuf::from("__keywords__/r702_9b_flying.rs"),
                absolute_path: PathBuf::from("/crate/__keywords__/r702_9b_flying.rs"),
                kind: EntryKind::File,
            }],
            ..Project::default()
        };
        project.parsed_files.insert(
            PathBuf::from("__keywords__/r702_9b_flying.rs"),
            syn::parse_str("pub fn r702_9b_flying() {}").unwrap(),
        );
        let violations = rule_check(&rules::rule_placement::RulePlacement, &project);
        assert_eq!(violations.len(), 0);
    }

    #[test]
    fn rule_named_file_inside_restrictions_is_clean() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(
            dir.path().join("lele.toml"),
            "[verdigris.lint]\nrules_dirs = [\"__comprehensive_rules__\"]\nkeywords_dir = \"__keywords__\"\nrestrictions_dir = \"__restrictions__\"\n",
        )
        .unwrap();
        let mut project = Project {
            root: dir.path().to_path_buf(),
            config_dir: dir.path().to_path_buf(),
            entries: vec![Entry {
                relative_path: PathBuf::from("__restrictions__/r117_4_priority.rs"),
                absolute_path: PathBuf::from("/crate/__restrictions__/r117_4_priority.rs"),
                kind: EntryKind::File,
            }],
            ..Project::default()
        };
        project.parsed_files.insert(
            PathBuf::from("__restrictions__/r117_4_priority.rs"),
            syn::parse_str("pub fn r117_4_priority() {}").unwrap(),
        );
        let violations = rule_check(&rules::rule_placement::RulePlacement, &project);
        assert_eq!(violations.len(), 0);
    }

    #[test]
    fn rule_named_fn_inside_rules_is_clean() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(
            dir.path().join("lele.toml"),
            "[verdigris.lint]\nrules_dirs = [\"__comprehensive_rules__\"]\nkeywords_dir = \"__keywords__\"\n",
        )
        .unwrap();
        let mut project = Project {
            root: dir.path().to_path_buf(),
            config_dir: dir.path().to_path_buf(),
            entries: vec![Entry {
                relative_path: PathBuf::from("__comprehensive_rules__/r117_4_priority.rs"),
                absolute_path: PathBuf::from("/crate/__comprehensive_rules__/r117_4_priority.rs"),
                kind: EntryKind::File,
            }],
            ..Project::default()
        };
        project.parsed_files.insert(
            PathBuf::from("__comprehensive_rules__/r117_4_priority.rs"),
            syn::parse_str("pub fn r117_4_priority() {}").unwrap(),
        );
        let violations = rule_check(&rules::rule_placement::RulePlacement, &project);
        assert_eq!(violations.len(), 0);
    }

    #[test]
    fn test_fn_in_tests_module_is_clean() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(
            dir.path().join("lele.toml"),
            "[verdigris.lint]\nrules_dirs = [\"__comprehensive_rules__\"]\nkeywords_dir = \"__keywords__\"\n",
        )
        .unwrap();
        let mut project = Project {
            root: dir.path().to_path_buf(),
            config_dir: dir.path().to_path_buf(),
            entries: vec![Entry {
                relative_path: PathBuf::from("src/rules_plugin.rs"),
                absolute_path: PathBuf::from("/crate/src/rules_plugin.rs"),
                kind: EntryKind::File,
            }],
            ..Project::default()
        };
        project.parsed_files.insert(
            PathBuf::from("src/rules_plugin.rs"),
            syn::parse_str(
                "#[cfg(test)] mod tests { #[test] fn r117_4_passing_resolves_the_spell() {} }",
            )
            .unwrap(),
        );
        let violations = rule_check(&rules::rule_placement::RulePlacement, &project);
        assert_eq!(violations.len(), 0);
    }

    #[test]
    fn rule_file_in_the_second_rules_dir_is_well_placed() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(
            dir.path().join("lele.toml"),
            "[verdigris.lint]\nrules_dirs = [\"__comprehensive_rules__\", \"other_rules\"]\nkeywords_dir = \"__keywords__\"\n",
        )
        .unwrap();
        let mut project = Project {
            root: dir.path().to_path_buf(),
            config_dir: dir.path().to_path_buf(),
            entries: vec![Entry {
                relative_path: PathBuf::from("other_rules/r117_4_priority.rs"),
                absolute_path: PathBuf::from("/crate/other_rules/r117_4_priority.rs"),
                kind: EntryKind::File,
            }],
            ..Project::default()
        };
        project.parsed_files.insert(
            PathBuf::from("other_rules/r117_4_priority.rs"),
            syn::parse_str("pub fn r117_4_priority() {}").unwrap(),
        );
        let violations = rule_check(&rules::rule_placement::RulePlacement, &project);
        assert_eq!(violations.len(), 0);
    }
}
