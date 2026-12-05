use zed_extension_api::{
    self as zed,
    settings::{CommandSettings, LspSettings},
    Result,
};

const INSTALL_URL: &str = "https://raw.githubusercontent.com/diodeinc/pcb/main/install.sh";

struct ZenerExtension;

fn resolve_command(
    binary: Option<CommandSettings>,
    which_pcb: impl FnOnce() -> Option<String>,
) -> Result<(String, Vec<String>)> {
    let (path, arguments) = binary.map_or((None, None), |b| (b.path, b.arguments));
    let Some(command) = path.or_else(which_pcb) else {
        return Err(format!(
            "`pcb` not found in PATH. Install it with {INSTALL_URL} or set lsp.zener.binary.path in Zed settings."
        ));
    };
    let args = arguments.unwrap_or_else(|| vec!["lsp".to_string()]);
    Ok((command, args))
}

impl zed::Extension for ZenerExtension {
    fn new() -> Self {
        Self
    }

    fn language_server_command(
        &mut self,
        language_server_id: &zed::LanguageServerId,
        worktree: &zed::Worktree,
    ) -> Result<zed::Command> {
        let binary = LspSettings::for_worktree(language_server_id.as_ref(), worktree)
            .ok()
            .and_then(|s| s.binary);
        let (command, args) = resolve_command(binary, || worktree.which("pcb"))?;
        Ok(zed::Command {
            command,
            args,
            env: Default::default(),
        })
    }
}

zed::register_extension!(ZenerExtension);

#[cfg(test)]
mod tests {
    use super::*;

    fn settings(path: Option<&str>, arguments: Option<&[&str]>) -> Option<CommandSettings> {
        Some(CommandSettings {
            path: path.map(String::from),
            arguments: arguments.map(|a| a.iter().map(|s| s.to_string()).collect()),
            env: None,
        })
    }

    #[test]
    fn defaults_to_pcb_lsp_from_path() {
        let result = resolve_command(None, || Some("/bin/pcb".into()));
        assert_eq!(
            result,
            Ok(("/bin/pcb".to_string(), vec!["lsp".to_string()]))
        );
    }

    #[test]
    fn path_override_skips_which() {
        let result = resolve_command(settings(Some("/opt/pcb"), None), || {
            panic!("which must not be called")
        });
        assert_eq!(
            result,
            Ok(("/opt/pcb".to_string(), vec!["lsp".to_string()]))
        );
    }

    #[test]
    fn arguments_override_keeps_path_lookup() {
        let result = resolve_command(settings(None, Some(&["lsp", "--offline"])), || {
            Some("/bin/pcb".into())
        });
        assert_eq!(
            result,
            Ok((
                "/bin/pcb".to_string(),
                vec!["lsp".to_string(), "--offline".to_string()]
            ))
        );
    }

    #[test]
    fn missing_pcb_errors_with_installer_url() {
        let err = resolve_command(None, || None).unwrap_err();
        assert!(err.contains(INSTALL_URL), "{err}");
        assert!(err.contains("lsp.zener.binary.path"), "{err}");
    }

    #[test]
    fn path_override_works_without_pcb_in_path() {
        let result = resolve_command(settings(Some("/opt/pcb"), None), || None);
        assert_eq!(
            result,
            Ok(("/opt/pcb".to_string(), vec!["lsp".to_string()]))
        );
    }
}
