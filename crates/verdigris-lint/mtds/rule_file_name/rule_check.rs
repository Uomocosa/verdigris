use lele_lint::EntryKind;
use lele_lint::Project;
use lele_lint::RuleViolation;

use crate::rules;
use crate::verdigris_linter::VerdigrisLinter;

pub fn rule_check(
    _self: &rules::rule_file_name::RuleFileName,
    project: &Project,
) -> Vec<RuleViolation> {
    let verdigris = match VerdigrisLinter::load_verdigris_config(
        project,
        rules::rule_file_name::RuleFileName::CODE,
    ) {
        Ok(verdigris) => verdigris,
        Err(violations) => return violations,
    };
    let rules_dirs = VerdigrisLinter::configured_dirs(project, &verdigris.rules_dirs);
    let keywords_dir = VerdigrisLinter::configured_dir(project, &verdigris.keywords_dir);
    let restrictions_dir = verdigris
        .restrictions_dir
        .as_ref()
        .and_then(|dir| VerdigrisLinter::configured_dir(project, dir));
    let mut violations = Vec::new();
    let keyword_files = VerdigrisLinter::keyword_files(project);
    for entry in project.entries.iter().chain(keyword_files.iter()) {
        if entry.kind != EntryKind::File {
            continue;
        }
        let parent = entry.relative_path.parent();
        if !rules_dirs.iter().any(|dir| parent == Some(dir.as_path()))
            && keywords_dir.as_deref().is_none_or(|dir| parent != Some(dir))
            && restrictions_dir.as_deref().is_none_or(|dir| parent != Some(dir))
        {
            continue;
        }
        let is_source = entry.relative_path.extension().is_some_and(|extension| extension == "rs");
        if !is_source {
            continue;
        }
        let Some(stem) = entry.relative_path.file_stem().and_then(|stem| stem.to_str()) else {
            continue;
        };
        if stem == "mod" {
            continue;
        }
        if let Err(error) = rules::rule_file_stem::RuleFileStem::try_from(stem) {
            violations.push(RuleViolation::from_file(
                entry.absolute_path.clone(),
                rules::rule_file_name::RuleFileName::CODE,
                format!(
                    "{error}; rename the file to match `r<id>(_r<id>)*_<slug>.rs` (`id` is `<digits>_<digits><lowercase letters>`, `slug` is snake_case not starting with `r<digit>`)",
                ),
            ));
        }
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
        let project = Project {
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
                    relative_path: PathBuf::from("__comprehensive_rules__/helpers.rs"),
                    absolute_path: PathBuf::from("/crate/__comprehensive_rules__/helpers.rs"),
                    kind: EntryKind::File,
                },
            ],
            ..Project::default()
        };
        let violations = rule_check(&rules::rule_file_name::RuleFileName, &project);
        assert_eq!(violations.len(), 1);
        assert!(violations[0].message.contains("helpers"));
        assert!(violations[0].message.contains("r<id>"));
    }

    #[test]
    fn valid_rule_file_names_are_clean() {
        for stem in [
            "r117_4_priority",
            "r304_1_r304_2_name",
            "r305_6a_r305_6b_name",
            "r305_6_r605_3_basic_land_mana_ability",
        ] {
            let dir = tempfile::tempdir().unwrap();
            std::fs::write(
                dir.path().join("lele.toml"),
                "[verdigris.lint]\nrules_dirs = [\"__comprehensive_rules__\"]\nkeywords_dir = \"__keywords__\"\n",
            )
            .unwrap();
            let project = Project {
                root: dir.path().to_path_buf(),
                config_dir: dir.path().to_path_buf(),
                entries: vec![Entry {
                    relative_path: PathBuf::from(format!("__comprehensive_rules__/{stem}.rs")),
                    absolute_path: PathBuf::from(format!(
                        "/crate/__comprehensive_rules__/{stem}.rs"
                    )),
                    kind: EntryKind::File,
                }],
                ..Project::default()
            };
            assert_eq!(
                rule_check(&rules::rule_file_name::RuleFileName, &project).len(),
                0,
                "{stem}"
            );
        }
    }

    #[test]
    fn invalid_rule_file_names_are_violations() {
        for stem in [
            "helpers",
            "r117_priority",
            "r117_4",
            "r117_4_R2_x",
            "rule_117_4_x",
        ] {
            let dir = tempfile::tempdir().unwrap();
            std::fs::write(
                dir.path().join("lele.toml"),
                "[verdigris.lint]\nrules_dirs = [\"__comprehensive_rules__\"]\nkeywords_dir = \"__keywords__\"\n",
            )
            .unwrap();
            let project = Project {
                root: dir.path().to_path_buf(),
                config_dir: dir.path().to_path_buf(),
                entries: vec![Entry {
                    relative_path: PathBuf::from(format!("__comprehensive_rules__/{stem}.rs")),
                    absolute_path: PathBuf::from(format!(
                        "/crate/__comprehensive_rules__/{stem}.rs"
                    )),
                    kind: EntryKind::File,
                }],
                ..Project::default()
            };
            let violations = rule_check(&rules::rule_file_name::RuleFileName, &project);
            assert_eq!(violations.len(), 1, "{stem}");
            assert_eq!(
                violations[0].code,
                rules::rule_file_name::RuleFileName::CODE
            );
        }
    }

    #[test]
    fn keyword_files_follow_the_same_grammar() {
        let root = tempfile::tempdir().unwrap();
        std::fs::write(
            root.path().join("lele.toml"),
            "[verdigris.lint]\nrules_dirs = [\"__comprehensive_rules__\"]\nkeywords_dir = \"__keywords__\"\n",
        )
        .unwrap();
        std::fs::create_dir_all(root.path().join("__keywords__")).unwrap();
        std::fs::write(
            root.path().join("__keywords__").join("r702_9b_flying.rs"),
            "pub struct Flying;\n",
        )
        .unwrap();
        let project = Project {
            root: root.path().to_path_buf(),
            ..Project::default()
        };
        assert_eq!(
            rule_check(&rules::rule_file_name::RuleFileName, &project).len(),
            0
        );
    }

    #[test]
    fn legacy_keyword_files_are_violations() {
        let root = tempfile::tempdir().unwrap();
        std::fs::write(
            root.path().join("lele.toml"),
            "[verdigris.lint]\nrules_dirs = [\"__comprehensive_rules__\"]\nkeywords_dir = \"__keywords__\"\n",
        )
        .unwrap();
        std::fs::create_dir_all(root.path().join("__keywords__")).unwrap();
        std::fs::write(
            root.path().join("__keywords__").join("flying.rs"),
            "pub struct Flying;\n",
        )
        .unwrap();
        let project = Project {
            root: root.path().to_path_buf(),
            ..Project::default()
        };
        let violations = rule_check(&rules::rule_file_name::RuleFileName, &project);
        assert_eq!(violations.len(), 1);
        assert!(violations[0].message.contains("flying"));
    }

    #[test]
    fn badly_named_restriction_files_are_violations() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(
            dir.path().join("lele.toml"),
            "[verdigris.lint]\nrules_dirs = [\"__comprehensive_rules__\"]\nkeywords_dir = \"__keywords__\"\nrestrictions_dir = \"__restrictions__\"\n",
        )
        .unwrap();
        let project = Project {
            root: dir.path().to_path_buf(),
            config_dir: dir.path().to_path_buf(),
            entries: vec![
                Entry {
                    relative_path: PathBuf::from("__restrictions__/helpers.rs"),
                    absolute_path: PathBuf::from("/crate/__restrictions__/helpers.rs"),
                    kind: EntryKind::File,
                },
                Entry {
                    relative_path: PathBuf::from("__restrictions__/r117_4_priority.rs"),
                    absolute_path: PathBuf::from("/crate/__restrictions__/r117_4_priority.rs"),
                    kind: EntryKind::File,
                },
            ],
            ..Project::default()
        };
        let violations = rule_check(&rules::rule_file_name::RuleFileName, &project);
        assert_eq!(violations.len(), 1);
        assert_eq!(
            violations[0].code,
            rules::rule_file_name::RuleFileName::CODE
        );
        assert!(violations[0].message.contains("helpers"));
    }

    #[test]
    fn non_rule_files_are_skipped() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(
            dir.path().join("lele.toml"),
            "[verdigris.lint]\nrules_dirs = [\"__comprehensive_rules__\"]\nkeywords_dir = \"__keywords__\"\n",
        )
        .unwrap();
        let project = Project {
            root: dir.path().to_path_buf(),
            config_dir: dir.path().to_path_buf(),
            entries: vec![
                Entry {
                    relative_path: PathBuf::from("__comprehensive_rules__/mod.rs"),
                    absolute_path: PathBuf::from("/crate/__comprehensive_rules__/mod.rs"),
                    kind: EntryKind::File,
                },
                Entry {
                    relative_path: PathBuf::from("__comprehensive_rules__/__basic__/kinds.rs"),
                    absolute_path: PathBuf::from(
                        "/crate/__comprehensive_rules__/__basic__/kinds.rs",
                    ),
                    kind: EntryKind::File,
                },
                Entry {
                    relative_path: PathBuf::from("__comprehensive_rules__/notes.md"),
                    absolute_path: PathBuf::from("/crate/__comprehensive_rules__/notes.md"),
                    kind: EntryKind::File,
                },
                Entry {
                    relative_path: PathBuf::from("src/lib.rs"),
                    absolute_path: PathBuf::from("/crate/src/lib.rs"),
                    kind: EntryKind::File,
                },
            ],
            ..Project::default()
        };
        let violations = rule_check(&rules::rule_file_name::RuleFileName, &project);
        assert_eq!(violations.len(), 0);
    }

    #[test]
    fn unrelated_keywords_folder_is_not_the_configured_dir() {
        let root = tempfile::tempdir().unwrap();
        let configured = root
            .path()
            .join("plugins")
            .join("magic")
            .join("vocabulary")
            .join("src")
            .join("keywords");
        std::fs::create_dir_all(&configured).unwrap();
        let crate_root = root.path().join("crates").join("rule-engine");
        let crate_src = crate_root.join("src");
        let unrelated = crate_src.join("keywords");
        std::fs::create_dir_all(&unrelated).unwrap();
        std::fs::write(
            root.path().join("lele.toml"),
            "[verdigris.lint]\nrules_dirs = [\"crates/rule-engine/__comprehensive_rules__\"]\nkeywords_dir = \"plugins/magic/vocabulary/src/keywords\"\n",
        )
        .unwrap();
        let project = Project {
            root: crate_root,
            src_dir: crate_src.clone(),
            config_dir: root.path().to_path_buf(),
            entries: vec![Entry {
                relative_path: PathBuf::from("keywords/helpers.rs"),
                absolute_path: crate_src.join("keywords").join("helpers.rs"),
                kind: EntryKind::File,
            }],
            ..Project::default()
        };
        assert_eq!(
            rule_check(&rules::rule_file_name::RuleFileName, &project).len(),
            0
        );
    }

    #[test]
    fn configured_dir_names_replace_the_defaults() {
        let root = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(root.path().join("custom_keywords")).unwrap();
        std::fs::write(
            root.path().join("custom_keywords").join("r702_9b_flying.rs"),
            "pub struct Flying;\n",
        )
        .unwrap();
        std::fs::write(
            root.path().join("lele.toml"),
            "[verdigris.lint]\nrules_dirs = [\"custom_rules\"]\nkeywords_dir = \"custom_keywords\"\n",
        )
        .unwrap();
        let project = Project {
            root: root.path().to_path_buf(),
            entries: vec![Entry {
                relative_path: PathBuf::from("custom_rules/r117_4_priority.rs"),
                absolute_path: PathBuf::from("/crate/custom_rules/r117_4_priority.rs"),
                kind: EntryKind::File,
            }],
            ..Project::default()
        };
        let violations = rule_check(&rules::rule_file_name::RuleFileName, &project);
        assert_eq!(violations.len(), 0);
    }

    #[test]
    fn bad_file_name_in_the_second_rules_dir_is_a_violation() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(
            dir.path().join("lele.toml"),
            "[verdigris.lint]\nrules_dirs = [\"__comprehensive_rules__\", \"other_rules\"]\nkeywords_dir = \"__keywords__\"\n",
        )
        .unwrap();
        let project = Project {
            root: dir.path().to_path_buf(),
            config_dir: dir.path().to_path_buf(),
            entries: vec![Entry {
                relative_path: PathBuf::from("other_rules/helpers.rs"),
                absolute_path: PathBuf::from("/crate/other_rules/helpers.rs"),
                kind: EntryKind::File,
            }],
            ..Project::default()
        };
        let violations = rule_check(&rules::rule_file_name::RuleFileName, &project);
        assert_eq!(violations.len(), 1);
        assert!(violations[0].message.contains("helpers"));
    }
}
