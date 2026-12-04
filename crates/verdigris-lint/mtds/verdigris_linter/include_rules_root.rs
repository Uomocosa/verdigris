use lele_lint::Entry;
use lele_lint::Error;
use lele_lint::ModuleInfo;
use lele_lint::Project;
use lele_lint::config;

use crate::rules;
use crate::verdigris_linter::VerdigrisLinter;

pub fn include_rules_root(
    project: &mut Project,
    config_dir: &std::path::Path,
) -> Result<(), Error> {
    let dir = rules::verdigris_config::VerdigrisConfig::config_dir_for(config_dir);
    let lele_path = dir.join(config::CONFIG_FILENAME);
    let verdigris = rules::verdigris_config::VerdigrisConfig::try_from(lele_path.as_path())
        .map_err(|error| Error::Prepare(Box::new(error)))?;
    let Some(prefix) = VerdigrisLinter::configured_dir(project, &verdigris.rules_dir) else {
        return Ok(());
    };
    let source = dir.join(&verdigris.rules_dir);
    if !source.is_dir() {
        return Ok(());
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
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use lele_lint::Project;

    use super::include_rules_root;

    #[test]
    fn test_usage() {
        let root = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(root.path().join("__rules__")).unwrap();
        std::fs::write(
            root.path().join("__rules__").join("r100_1_probe.rs"),
            "pub fn r100_1_probe() {}\n",
        )
        .unwrap();
        std::fs::write(
            root.path().join("lele.toml"),
            "[verdigris.lint]\nrules_dir = \"__rules__\"\nkeywords_dir = \"__keywords__\"\n",
        )
        .unwrap();
        let mut project = Project {
            root: root.path().to_path_buf(),
            ..Project::default()
        };
        include_rules_root(&mut project, root.path()).unwrap();
        assert!(project.parsed_files.contains_key(&PathBuf::from("__rules__/r100_1_probe.rs")));
        assert_eq!(project.extra_src_dirs.len(), 1);
    }

    #[test]
    fn test_usage_crate_without_rules_root_is_unchanged() {
        let root = tempfile::tempdir().unwrap();
        std::fs::write(
            root.path().join("lele.toml"),
            "[verdigris.lint]\nrules_dir = \"__rules__\"\nkeywords_dir = \"__keywords__\"\n",
        )
        .unwrap();
        let mut project = Project {
            root: root.path().to_path_buf(),
            ..Project::default()
        };
        include_rules_root(&mut project, root.path()).unwrap();
        assert_eq!(project.parsed_files.len(), 0);
        assert_eq!(project.extra_src_dirs.len(), 0);
    }

    #[test]
    fn custom_rules_dir_name_is_used_as_prefix() {
        let root = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(root.path().join("custom_rules")).unwrap();
        std::fs::write(
            root.path().join("custom_rules").join("r100_1_probe.rs"),
            "pub fn r100_1_probe() {}\n",
        )
        .unwrap();
        std::fs::write(
            root.path().join("lele.toml"),
            "[verdigris.lint]\nrules_dir = \"custom_rules\"\nkeywords_dir = \"custom_keywords\"\n",
        )
        .unwrap();
        let mut project = Project {
            root: root.path().to_path_buf(),
            ..Project::default()
        };
        include_rules_root(&mut project, root.path()).unwrap();
        assert!(project.parsed_files.contains_key(&PathBuf::from("custom_rules/r100_1_probe.rs")));
        assert_eq!(project.extra_src_dirs.len(), 1);
    }

    #[test]
    fn rules_dir_outside_the_crate_root_is_skipped() {
        let root = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(root.path().join("elsewhere_rules")).unwrap();
        std::fs::write(
            root.path().join("elsewhere_rules").join("r100_1_probe.rs"),
            "pub fn r100_1_probe() {}\n",
        )
        .unwrap();
        std::fs::write(
            root.path().join("lele.toml"),
            "[verdigris.lint]\nrules_dir = \"elsewhere_rules\"\nkeywords_dir = \"__keywords__\"\n",
        )
        .unwrap();
        let mut project = Project {
            root: root.path().join("crates").join("demo"),
            config_dir: root.path().to_path_buf(),
            ..Project::default()
        };
        std::fs::create_dir_all(&project.root).unwrap();
        include_rules_root(&mut project, root.path()).unwrap();
        assert_eq!(project.parsed_files.len(), 0);
        assert_eq!(project.extra_src_dirs.len(), 0);
    }

    #[test]
    fn nested_rules_dir_is_used_by_full_path() {
        let root = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(root.path().join("outer").join("__rules__")).unwrap();
        std::fs::write(
            root.path().join("outer").join("__rules__").join("r100_1_probe.rs"),
            "pub fn r100_1_probe() {}\n",
        )
        .unwrap();
        std::fs::write(
            root.path().join("lele.toml"),
            "[verdigris.lint]\nrules_dir = \"outer/__rules__\"\nkeywords_dir = \"__keywords__\"\n",
        )
        .unwrap();
        let mut project = Project {
            root: root.path().to_path_buf(),
            ..Project::default()
        };
        include_rules_root(&mut project, root.path()).unwrap();
        assert!(
            project
                .parsed_files
                .contains_key(&std::path::PathBuf::from("outer/__rules__/r100_1_probe.rs"))
        );
        assert_eq!(project.extra_src_dirs.len(), 1);
    }

    #[test]
    fn workspace_config_resolves_rules_dir_relative_to_the_workspace() {
        let root = tempfile::tempdir().unwrap();
        let member = root.path().join("crates").join("demo");
        std::fs::create_dir_all(member.join("__rules__")).unwrap();
        std::fs::write(
            member.join("__rules__").join("r100_1_probe.rs"),
            "pub fn r100_1_probe() {}\n",
        )
        .unwrap();
        std::fs::write(
            root.path().join("lele.toml"),
            "[workspace]\nmembers = [\"crates/demo\"]\n[verdigris.lint]\nrules_dir = \"crates/demo/__rules__\"\nkeywords_dir = \"crates/demo/__keywords__\"\n",
        )
        .unwrap();
        std::fs::write(member.join("lele.toml"), "[package]\n").unwrap();
        let mut project = Project {
            root: member.clone(),
            config_dir: member,
            ..Project::default()
        };
        include_rules_root(&mut project, root.path()).unwrap();
        assert!(project.parsed_files.contains_key(&PathBuf::from("__rules__/r100_1_probe.rs")));
        assert_eq!(project.extra_src_dirs.len(), 1);
    }
}
