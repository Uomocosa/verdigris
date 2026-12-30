use lele_lint::Project;
use lele_lint::RuleViolation;
use lele_lint::config;

use crate::rules;

pub fn load_verdigris_config(
    project: &Project,
    code: &'static str,
) -> Result<rules::verdigris_config::VerdigrisConfig, Vec<RuleViolation>> {
    let dir = rules::verdigris_config::VerdigrisConfig::config_dir_for(&project.config_base());
    let lele_path = dir.join(config::CONFIG_FILENAME);
    match rules::verdigris_config::VerdigrisConfig::try_from(lele_path.as_path()) {
        Ok(verdigris) => Ok(verdigris),
        Err(error) => Err(Vec::from([RuleViolation::from_file(
            lele_path,
            code,
            format!("could not load `[verdigris.lint]` dirs: {error}"),
        )])),
    }
}

#[cfg(test)]
mod tests {
    use super::load_verdigris_config;
    use crate::rules;
    use lele_lint::Project;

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
            ..Project::default()
        };
        let verdigris =
            load_verdigris_config(&project, rules::rule_file_name::RuleFileName::CODE).unwrap();
        assert_eq!(
            verdigris.rules_dirs,
            vec![std::path::PathBuf::from("__comprehensive_rules__")]
        );
        assert_eq!(
            verdigris.keywords_dir,
            std::path::PathBuf::from("__keywords__")
        );
    }

    #[test]
    fn missing_key_is_a_violation() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("lele.toml"), "[lele.lint]\n").unwrap();
        let project = Project {
            root: dir.path().to_path_buf(),
            config_dir: dir.path().to_path_buf(),
            ..Project::default()
        };
        let violations =
            load_verdigris_config(&project, rules::rule_file_name::RuleFileName::CODE).unwrap_err();
        assert_eq!(violations.len(), 1);
        assert_eq!(
            violations[0].code,
            rules::rule_file_name::RuleFileName::CODE
        );
        assert!(violations[0].message.contains("rules_dirs"));
    }
}
