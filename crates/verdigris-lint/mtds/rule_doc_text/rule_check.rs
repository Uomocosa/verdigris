use std::path::PathBuf;

use lele_lint::EntryKind;
use lele_lint::Project;
use lele_lint::RuleViolation;
use lele_lint::config;

use crate::rules;
use crate::verdigris_linter::VerdigrisLinter;

pub fn rule_check(
    _self: &rules::rule_doc_text::RuleDocText,
    project: &Project,
) -> Vec<RuleViolation> {
    let dir = rules::verdigris_config::VerdigrisConfig::config_dir_for(&project.config_base());
    let lele_path = dir.join(config::CONFIG_FILENAME);
    let loaded = match rules::comprehensive_rules::ComprehensiveRules::try_from(lele_path.as_path())
    {
        Ok(loaded) => loaded,
        Err(error) => {
            return Vec::from([RuleViolation::from_file(
                lele_path,
                rules::rule_doc_text::RuleDocText::CODE,
                format!("could not load the Comprehensive Rules: {error}"),
            )]);
        }
    };
    let verdigris = match VerdigrisLinter::load_verdigris_config(
        project,
        rules::rule_doc_text::RuleDocText::CODE,
    ) {
        Ok(verdigris) => verdigris,
        Err(violations) => return violations,
    };
    let rules_dirs = VerdigrisLinter::configured_dirs(project, &verdigris.rules_dirs);
    let keywords_dir = VerdigrisLinter::configured_dir(project, &verdigris.keywords_dir);
    let quoted_dirs: Vec<PathBuf> = verdigris
        .quoted_dirs
        .iter()
        .filter_map(|dir| VerdigrisLinter::configured_dir(project, dir))
        .collect();
    let mut violations = Vec::new();
    let keyword_files = VerdigrisLinter::keyword_files(project);
    for entry in project.entries.iter().chain(keyword_files.iter()) {
        if entry.kind != EntryKind::File {
            continue;
        }
        let parent = entry.relative_path.parent();
        let is_quoted = quoted_dirs.iter().any(|dir| parent == Some(dir.as_path()));
        if !rules_dirs.iter().any(|dir| parent == Some(dir.as_path()))
            && keywords_dir.as_deref().is_none_or(|dir| parent != Some(dir))
            && !is_quoted
        {
            continue;
        }
        let is_source = entry.relative_path.extension().is_some_and(|extension| extension == "rs");
        if !is_source {
            continue;
        }
        if is_quoted {
            let Some(file) = project.parsed_files.get(&entry.relative_path) else {
                continue;
            };
            violations.extend(rules::rule_doc_text::RuleDocText::quoted_file_violations(
                &loaded.texts,
                file,
                &entry.absolute_path,
            ));
            continue;
        }
        let Some(stem) = entry.relative_path.file_stem().and_then(|stem| stem.to_str()) else {
            continue;
        };
        if stem == "mod" {
            continue;
        }
        let Ok(parsed) = rules::rule_file_stem::RuleFileStem::try_from(stem) else {
            continue;
        };
        let is_keywords = keywords_dir.as_deref().is_some_and(|dir| parent == Some(dir));
        let doc = if is_keywords {
            let Ok(content) = std::fs::read_to_string(&entry.absolute_path) else {
                continue;
            };
            let Ok(parsed) = syn::parse_str::<syn::File>(content.as_str()) else {
                continue;
            };
            rules::rule_doc_text::RuleDocText::public_item_doc(&parsed)
        } else {
            let Some(file) = project.parsed_files.get(&entry.relative_path) else {
                continue;
            };
            rules::rule_doc_text::RuleDocText::system_fn_doc(file, stem)
        };
        let Some(doc) = doc else {
            continue;
        };
        for problem in rules::rule_doc_text::RuleDocText::doc_problems(
            &loaded.texts,
            &parsed.ids,
            doc.as_str(),
        ) {
            violations.push(RuleViolation::from_file(
                entry.absolute_path.clone(),
                rules::rule_doc_text::RuleDocText::CODE,
                problem,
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
            "[verdigris.lint]\ncomprehensive_rules = \"rules.txt\"\nrules_dirs = [\"__comprehensive_rules__\"]\nkeywords_dir = \"__keywords__\"\n",
        )
        .unwrap();
        std::fs::write(
            dir.path().join("rules.txt"),
            "117.4. If all players pass.\n",
        )
        .unwrap();
        let mut project = Project {
            root: dir.path().to_path_buf(),
            config_dir: dir.path().to_path_buf(),
            ..Project::default()
        };
        project.entries.push(Entry {
            relative_path: PathBuf::from("__comprehensive_rules__/r117_4_priority.rs"),
            absolute_path: PathBuf::from("/crate/__comprehensive_rules__/r117_4_priority.rs"),
            kind: EntryKind::File,
        });
        project.parsed_files.insert(
            PathBuf::from("__comprehensive_rules__/r117_4_priority.rs"),
            syn::parse_str("/// 117.4. If all players pass.\npub fn r117_4_priority() {}").unwrap(),
        );
        let violations = rule_check(&rules::rule_doc_text::RuleDocText, &project);
        assert_eq!(violations.len(), 0);
    }

    #[test]
    fn mismatched_doc_is_a_violation() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(
            dir.path().join("lele.toml"),
            "[verdigris.lint]\ncomprehensive_rules = \"rules.txt\"\nrules_dirs = [\"__comprehensive_rules__\"]\nkeywords_dir = \"__keywords__\"\n",
        )
        .unwrap();
        std::fs::write(
            dir.path().join("rules.txt"),
            "117.4. If all players pass.\n",
        )
        .unwrap();
        let mut project = Project {
            root: dir.path().to_path_buf(),
            config_dir: dir.path().to_path_buf(),
            ..Project::default()
        };
        project.entries.push(Entry {
            relative_path: PathBuf::from("__comprehensive_rules__/r117_4_priority.rs"),
            absolute_path: PathBuf::from("/crate/__comprehensive_rules__/r117_4_priority.rs"),
            kind: EntryKind::File,
        });
        project.parsed_files.insert(
            PathBuf::from("__comprehensive_rules__/r117_4_priority.rs"),
            syn::parse_str("/// 117.4 If all players pass.\npub fn r117_4_priority() {}").unwrap(),
        );
        let violations = rule_check(&rules::rule_doc_text::RuleDocText, &project);
        assert_eq!(violations.len(), 1);
        assert_eq!(violations[0].code, "VRDG003");
    }

    #[test]
    fn missing_config_key_is_a_violation() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("lele.toml"), "[lele.lint]\n").unwrap();
        let project = Project {
            root: dir.path().to_path_buf(),
            config_dir: dir.path().to_path_buf(),
            ..Project::default()
        };
        let violations = rule_check(&rules::rule_doc_text::RuleDocText, &project);
        assert_eq!(violations.len(), 1);
        assert!(violations[0].message.contains("comprehensive_rules"));
    }

    #[test]
    fn files_failing_vrdg001_are_skipped() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(
            dir.path().join("lele.toml"),
            "[verdigris.lint]\ncomprehensive_rules = \"rules.txt\"\nrules_dirs = [\"__comprehensive_rules__\"]\nkeywords_dir = \"__keywords__\"\n",
        )
        .unwrap();
        std::fs::write(
            dir.path().join("rules.txt"),
            "117.4. If all players pass.\n",
        )
        .unwrap();
        let mut project = Project {
            root: dir.path().to_path_buf(),
            config_dir: dir.path().to_path_buf(),
            ..Project::default()
        };
        project.entries.push(Entry {
            relative_path: PathBuf::from("__comprehensive_rules__/helpers.rs"),
            absolute_path: PathBuf::from("/crate/__comprehensive_rules__/helpers.rs"),
            kind: EntryKind::File,
        });
        project.parsed_files.insert(
            PathBuf::from("__comprehensive_rules__/helpers.rs"),
            syn::parse_str("/// 117.4. If all players pass.\npub fn helpers() {}").unwrap(),
        );
        let violations = rule_check(&rules::rule_doc_text::RuleDocText, &project);
        assert_eq!(violations.len(), 0);
    }

    #[test]
    fn keyword_file_with_matching_doc_is_clean() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(
            dir.path().join("lele.toml"),
            "[verdigris.lint]\ncomprehensive_rules = \"rules.txt\"\nrules_dirs = [\"__comprehensive_rules__\"]\nkeywords_dir = \"__keywords__\"\n",
        )
        .unwrap();
        std::fs::write(
            dir.path().join("rules.txt"),
            "702.9a Flying is an evasion ability.\n702.9b A creature with flying.\n",
        )
        .unwrap();
        std::fs::create_dir_all(dir.path().join("__keywords__")).unwrap();
        std::fs::write(
            dir.path().join("__keywords__").join("r702_9b_flying.rs"),
            "/// 702.9b A creature with flying.\n///\n/// # Restates\n///\n/// 702.9a Flying is an evasion ability.\npub struct Flying;\n",
        )
        .unwrap();
        let project = Project {
            root: dir.path().to_path_buf(),
            config_dir: dir.path().to_path_buf(),
            ..Project::default()
        };
        let violations = rule_check(&rules::rule_doc_text::RuleDocText, &project);
        assert_eq!(violations.len(), 0);
    }

    #[test]
    fn keyword_restates_mismatch_is_a_violation() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(
            dir.path().join("lele.toml"),
            "[verdigris.lint]\ncomprehensive_rules = \"rules.txt\"\nrules_dirs = [\"__comprehensive_rules__\"]\nkeywords_dir = \"__keywords__\"\n",
        )
        .unwrap();
        std::fs::write(
            dir.path().join("rules.txt"),
            "702.9a Flying is an evasion ability.\n702.9b A creature with flying.\n",
        )
        .unwrap();
        std::fs::create_dir_all(dir.path().join("__keywords__")).unwrap();
        std::fs::write(
            dir.path().join("__keywords__").join("r702_9b_flying.rs"),
            "/// 702.9b A creature with flying.\n///\n/// # Restates\n///\n/// 702.9a Flying is totally different.\npub struct Flying;\n",
        )
        .unwrap();
        let project = Project {
            root: dir.path().to_path_buf(),
            config_dir: dir.path().to_path_buf(),
            ..Project::default()
        };
        let violations = rule_check(&rules::rule_doc_text::RuleDocText, &project);
        assert_eq!(violations.len(), 1);
        assert_eq!(violations[0].code, "VRDG003");
    }

    #[test]
    fn keyword_files_failing_vrdg001_are_skipped() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(
            dir.path().join("lele.toml"),
            "[verdigris.lint]\ncomprehensive_rules = \"rules.txt\"\nrules_dirs = [\"__comprehensive_rules__\"]\nkeywords_dir = \"__keywords__\"\n",
        )
        .unwrap();
        std::fs::write(
            dir.path().join("rules.txt"),
            "702.9b A creature with flying.\n",
        )
        .unwrap();
        std::fs::create_dir_all(dir.path().join("__keywords__")).unwrap();
        std::fs::write(
            dir.path().join("__keywords__").join("flying.rs"),
            "/// 702.9b A creature with flying.\npub struct Flying;\n",
        )
        .unwrap();
        let project = Project {
            root: dir.path().to_path_buf(),
            config_dir: dir.path().to_path_buf(),
            ..Project::default()
        };
        let violations = rule_check(&rules::rule_doc_text::RuleDocText, &project);
        assert_eq!(violations.len(), 0);
    }

    #[test]
    fn vocabulary_doc_with_wrong_cr_quote_is_a_violation() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(
            dir.path().join("lele.toml"),
            "[verdigris.lint]\ncomprehensive_rules = \"rules.txt\"\nrules_dirs = [\"__comprehensive_rules__\"]\nkeywords_dir = \"__keywords__\"\nquoted_dirs = [\"terms\"]\n",
        )
        .unwrap();
        std::fs::write(
            dir.path().join("rules.txt"),
            "122.1. A counter is a marker placed on an object or player.\n",
        )
        .unwrap();
        let mut project = Project {
            root: dir.path().to_path_buf(),
            ..Project::default()
        };
        project.entries.push(Entry {
            relative_path: PathBuf::from("terms/counter.rs"),
            absolute_path: dir.path().join("terms/counter.rs"),
            kind: EntryKind::File,
        });
        project.parsed_files.insert(
            PathBuf::from("terms/counter.rs"),
            syn::parse_str("/// 122.1.\n///\n/// A counter is a token.\npub struct Counter;\n")
                .unwrap(),
        );
        let violations = rule_check(&rules::rule_doc_text::RuleDocText, &project);
        assert_eq!(violations.len(), 1);
        assert_eq!(violations[0].code, "VRDG003");
    }

    #[test]
    fn vocabulary_doc_with_a_matching_cr_quote_is_clean() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(
            dir.path().join("lele.toml"),
            "[verdigris.lint]\ncomprehensive_rules = \"rules.txt\"\nrules_dirs = [\"__comprehensive_rules__\"]\nkeywords_dir = \"__keywords__\"\nquoted_dirs = [\"logic\"]\n",
        )
        .unwrap();
        std::fs::write(
            dir.path().join("rules.txt"),
            "122.1. A counter is a marker placed on an object or player.\n",
        )
        .unwrap();
        let mut project = Project {
            root: dir.path().to_path_buf(),
            ..Project::default()
        };
        project.entries.push(Entry {
            relative_path: PathBuf::from("logic/counter.rs"),
            absolute_path: dir.path().join("logic/counter.rs"),
            kind: EntryKind::File,
        });
        project.parsed_files.insert(
            PathBuf::from("logic/counter.rs"),
            syn::parse_str(
                "/// 122.1.\n///\n/// A counter is a marker placed on an object or player.\npub struct Counter;\n",
            )
            .unwrap(),
        );
        let violations = rule_check(&rules::rule_doc_text::RuleDocText, &project);
        assert_eq!(violations.len(), 0);
    }

    #[test]
    fn vocabulary_doc_without_a_rule_number_is_not_checked() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(
            dir.path().join("lele.toml"),
            "[verdigris.lint]\ncomprehensive_rules = \"rules.txt\"\nrules_dirs = [\"__comprehensive_rules__\"]\nkeywords_dir = \"__keywords__\"\nquoted_dirs = [\"terms\"]\n",
        )
        .unwrap();
        std::fs::write(
            dir.path().join("rules.txt"),
            "122.1. A counter is a marker.\n",
        )
        .unwrap();
        let mut project = Project {
            root: dir.path().to_path_buf(),
            ..Project::default()
        };
        project.entries.push(Entry {
            relative_path: PathBuf::from("terms/counter.rs"),
            absolute_path: dir.path().join("terms/counter.rs"),
            kind: EntryKind::File,
        });
        project.parsed_files.insert(
            PathBuf::from("terms/counter.rs"),
            syn::parse_str("/// A counter is a token.\npub struct Counter;\n").unwrap(),
        );
        let violations = rule_check(&rules::rule_doc_text::RuleDocText, &project);
        assert_eq!(violations.len(), 0);
    }

    #[test]
    fn files_without_the_system_fn_are_skipped() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(
            dir.path().join("lele.toml"),
            "[verdigris.lint]\ncomprehensive_rules = \"rules.txt\"\nrules_dirs = [\"__comprehensive_rules__\"]\nkeywords_dir = \"__keywords__\"\n",
        )
        .unwrap();
        std::fs::write(
            dir.path().join("rules.txt"),
            "117.4. If all players pass.\n",
        )
        .unwrap();
        let mut project = Project {
            root: dir.path().to_path_buf(),
            config_dir: dir.path().to_path_buf(),
            ..Project::default()
        };
        project.entries.push(Entry {
            relative_path: PathBuf::from("__comprehensive_rules__/r117_4_priority.rs"),
            absolute_path: PathBuf::from("/crate/__comprehensive_rules__/r117_4_priority.rs"),
            kind: EntryKind::File,
        });
        project.parsed_files.insert(
            PathBuf::from("__comprehensive_rules__/r117_4_priority.rs"),
            syn::parse_str("pub fn wrong_name() {}").unwrap(),
        );
        let violations = rule_check(&rules::rule_doc_text::RuleDocText, &project);
        assert_eq!(violations.len(), 0);
    }
}
