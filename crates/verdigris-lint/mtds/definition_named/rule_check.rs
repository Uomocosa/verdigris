use lele_lint::EntryKind;
use lele_lint::Project;
use lele_lint::RuleViolation;

use crate::rules;
use crate::rules::definition_dirs::DefinitionDirs;
use crate::verdigris_linter::VerdigrisLinter;

pub fn rule_check(
    _self: &rules::definition_named::DefinitionNamed,
    project: &Project,
) -> Vec<RuleViolation> {
    let verdigris = match VerdigrisLinter::load_verdigris_config(
        project,
        rules::definition_named::DefinitionNamed::CODE,
    ) {
        Ok(verdigris) => verdigris,
        Err(violations) => return violations,
    };
    let Some(dirs) = DefinitionDirs::try_from_keywords_dir(project, &verdigris.keywords_dir) else {
        return Vec::new();
    };
    let root = rules::verdigris_config::VerdigrisConfig::config_dir_for(&project.config_base());
    let absolute_of = |path: &std::path::Path| -> std::path::PathBuf {
        if path.is_absolute() {
            path.to_path_buf()
        } else {
            root.join(path)
        }
    };
    let mut violations = Vec::new();
    for entry in &project.entries {
        if entry.kind != EntryKind::File
            || entry.relative_path.extension().is_none_or(|extension| extension != "rs")
        {
            continue;
        }
        let absolute_path = absolute_of(&entry.absolute_path);
        let Ok(content) = std::fs::read_to_string(&absolute_path) else {
            continue;
        };
        let Ok(parsed) = syn::parse_str::<syn::File>(content.as_str()) else {
            continue;
        };
        if absolute_path.starts_with(&dirs.definitions) {
            let Some(stem) = entry.relative_path.file_stem().and_then(|stem| stem.to_str()) else {
                continue;
            };
            if stem == "mod" {
                continue;
            }
            for problem in
                rules::definition_named::DefinitionNamed::definition_file_problems(&parsed, stem)
            {
                violations.push(RuleViolation::from_file(
                    entry.absolute_path.clone(),
                    rules::definition_named::DefinitionNamed::CODE,
                    problem,
                ));
            }
        } else if !absolute_path.starts_with(&dirs.logic)
            && !absolute_path.starts_with(&dirs.definition_mtds)
        {
            for line in rules::definition_named::DefinitionNamed::inline_constructor_lines(&parsed)
            {
                violations.push(RuleViolation::from_site(
                    entry.absolute_path.clone(),
                    line,
                    0,
                    rules::definition_named::DefinitionNamed::CODE,
                    String::from(
                        "inline definition: name a definition in definitions/ instead of building it here",
                    ),
                ));
            }
        }
    }
    let Ok(mod_content) = std::fs::read_to_string(dirs.definitions.join("mod.rs")) else {
        return violations;
    };
    let Ok(mod_file) = syn::parse_str::<syn::File>(mod_content.as_str()) else {
        return violations;
    };
    for entry in &project.entries {
        if entry.kind != EntryKind::File
            || !absolute_of(&entry.absolute_path).starts_with(&dirs.definitions)
            || entry.relative_path.extension().is_none_or(|extension| extension != "rs")
        {
            continue;
        }
        let Some(stem) = entry.relative_path.file_stem().and_then(|stem| stem.to_str()) else {
            continue;
        };
        if stem == "mod" {
            continue;
        }
        let name = stem.to_uppercase();
        if !rules::definition_named::DefinitionNamed::is_exported(&mod_file, stem, &name) {
            violations.push(RuleViolation::from_file(
                entry.absolute_path.clone(),
                rules::definition_named::DefinitionNamed::CODE,
                format!("`definitions/mod.rs` does not re-export `{name}`"),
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

    const CONFIG: &str = "[verdigris.lint]\nrules_dirs = [\"crates/rule-engine/__comprehensive_rules__\"]\nkeywords_dir = \"plugins/magic/vocabulary/src/keywords\"\n";
    const GOOD_DEFINITION: &str = "/// 508.3a Attacks.\npub const ATTACK: Definition = Definition::new(ID, default);\nconst ID: DefinitionId = DefinitionId(\"508.3a/attack\");\nfn default() -> Definition { Definition::event() }\n";

    #[test]
    fn bad_example_is_reported() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("lele.toml"), CONFIG).unwrap();
        let mut entries = Vec::new();
        for example in rules::definition_named::DefinitionNamed::DOC.bad {
            let absolute_path = dir.path().join(example.path);
            std::fs::create_dir_all(absolute_path.parent().unwrap()).unwrap();
            std::fs::write(&absolute_path, example.source).unwrap();
            entries.push(Entry {
                relative_path: PathBuf::from(example.path),
                absolute_path,
                kind: EntryKind::File,
            });
        }
        let project = Project {
            root: dir.path().to_path_buf(),
            config_dir: dir.path().to_path_buf(),
            entries,
            ..Project::default()
        };
        let violations = rule_check(&rules::definition_named::DefinitionNamed, &project);
        assert!(
            violations.iter().any(|violation| violation.message.contains("inline definition")),
            "{violations:?}"
        );
    }

    #[test]
    fn test_usage() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("lele.toml"), CONFIG).unwrap();
        let mut entries = Vec::new();
        for example in rules::definition_named::DefinitionNamed::DOC.good {
            let absolute_path = dir.path().join(example.path);
            std::fs::create_dir_all(absolute_path.parent().unwrap()).unwrap();
            std::fs::write(&absolute_path, example.source).unwrap();
            entries.push(Entry {
                relative_path: PathBuf::from(example.path),
                absolute_path,
                kind: EntryKind::File,
            });
        }
        let project = Project {
            root: dir.path().to_path_buf(),
            config_dir: dir.path().to_path_buf(),
            entries,
            ..Project::default()
        };
        let violations = rule_check(&rules::definition_named::DefinitionNamed, &project);
        assert!(violations.is_empty(), "{violations:?}");
    }

    #[test]
    fn wrong_slug_is_reported() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("lele.toml"), CONFIG).unwrap();
        let definitions = dir.path().join("plugins/magic/vocabulary/src/definitions");
        std::fs::create_dir_all(&definitions).unwrap();
        let absolute_path = definitions.join("attack.rs");
        std::fs::write(
            &absolute_path,
            GOOD_DEFINITION.replace("508.3a/attack", "508.3a/attacks"),
        )
        .unwrap();
        let project = Project {
            root: dir.path().to_path_buf(),
            config_dir: dir.path().to_path_buf(),
            entries: vec![Entry {
                relative_path: PathBuf::from("definitions/attack.rs"),
                absolute_path,
                kind: EntryKind::File,
            }],
            ..Project::default()
        };
        let violations = rule_check(&rules::definition_named::DefinitionNamed, &project);
        assert!(
            violations.iter().any(|violation| violation.message.contains("slug")),
            "{violations:?}"
        );
    }

    #[test]
    fn cfg_test_inline_definition_is_exempt() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("lele.toml"), CONFIG).unwrap();
        let absolute_path =
            dir.path().join("plugins/magic/vocabulary/src/keywords/r702_9_flying.rs");
        std::fs::create_dir_all(absolute_path.parent().unwrap()).unwrap();
        std::fs::write(
            &absolute_path,
            "#[cfg(test)] mod tests { fn build() { let d = logic::Definition::event::<E>(); } }\n",
        )
        .unwrap();
        let project = Project {
            root: dir.path().to_path_buf(),
            config_dir: dir.path().to_path_buf(),
            entries: vec![Entry {
                relative_path: PathBuf::from("keywords/r702_9_flying.rs"),
                absolute_path,
                kind: EntryKind::File,
            }],
            ..Project::default()
        };
        let violations = rule_check(&rules::definition_named::DefinitionNamed, &project);
        assert!(violations.is_empty(), "{violations:?}");
    }

    #[test]
    fn inline_definition_in_a_card_file_is_reported() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("lele.toml"), CONFIG).unwrap();
        let absolute_path =
            dir.path().join("plugins/magic/vocabulary/src/testing/cards/test_card.rs");
        std::fs::create_dir_all(absolute_path.parent().unwrap()).unwrap();
        std::fs::write(
            &absolute_path,
            "fn build() { let d = logic::Definition::new(ID, default); }\n",
        )
        .unwrap();
        let project = Project {
            root: dir.path().to_path_buf(),
            config_dir: dir.path().to_path_buf(),
            entries: vec![Entry {
                relative_path: PathBuf::from("testing/cards/test_card.rs"),
                absolute_path,
                kind: EntryKind::File,
            }],
            ..Project::default()
        };
        let violations = rule_check(&rules::definition_named::DefinitionNamed, &project);
        assert_eq!(violations.len(), 1, "{violations:?}");
    }

    #[test]
    fn missing_export_is_reported() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("lele.toml"), CONFIG).unwrap();
        let definitions = dir.path().join("plugins/magic/vocabulary/src/definitions");
        std::fs::create_dir_all(&definitions).unwrap();
        let attack = definitions.join("attack.rs");
        std::fs::write(&attack, GOOD_DEFINITION).unwrap();
        let module = definitions.join("mod.rs");
        std::fs::write(&module, "mod attack;\n").unwrap();
        let project = Project {
            root: dir.path().to_path_buf(),
            config_dir: dir.path().to_path_buf(),
            entries: vec![
                Entry {
                    relative_path: PathBuf::from("definitions/attack.rs"),
                    absolute_path: attack,
                    kind: EntryKind::File,
                },
                Entry {
                    relative_path: PathBuf::from("definitions/mod.rs"),
                    absolute_path: module,
                    kind: EntryKind::File,
                },
            ],
            ..Project::default()
        };
        let violations = rule_check(&rules::definition_named::DefinitionNamed, &project);
        assert!(
            violations.iter().any(|violation| violation.message.contains("re-export")),
            "{violations:?}"
        );
    }
}
