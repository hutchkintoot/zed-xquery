//! Zed extension for XQuery on BaseX. Highlighting comes from tree-sitter-xquery; the language
//! server is basex-tools (<https://github.com/hutchkintoot/basex-tools>), which uses the user's
//! own BaseX installation. It is started in this order:
//!
//! 1. `lsp.basex-ls.settings.jar`: that jar, run with Java;
//! 2. the `basex-tools` launcher on the PATH (`make install` in basex-tools puts it there);
//! 3. the jar from the latest basex-tools release, downloaded once per version.

use std::fs;

use zed_extension_api::{
    self as zed, DownloadedFileType, GithubReleaseOptions, LanguageServerId,
    LanguageServerInstallationStatus, Worktree, serde_json, settings::LspSettings,
};

const SERVER_ID: &str = "basex-ls";
const SERVER_REPO: &str = "hutchkintoot/basex-tools";
const LAUNCHER: &str = "basex-tools";
/// Downloaded jars are stored as `basex-tools-VERSION.jar` in the extension's working folder.
const JAR_PREFIX: &str = "basex-tools-";
const DEFAULT_JVM_ARGS: [&str; 2] = ["-Xss8m", "-XX:+UseSerialGC"];

#[derive(Default)]
struct XQueryExtension {
    /// The downloaded jar, once found or fetched in this session.
    cached_jar: Option<String>,
}

/// `lsp.basex-ls.settings`: `jar`, `java` and `jvm_args`.
struct Settings {
    jar: Option<String>,
    java: Option<String>,
    jvm_args: Option<Vec<String>>,
}

impl Settings {
    fn read(worktree: &Worktree) -> Settings {
        let lsp = LspSettings::for_worktree(SERVER_ID, worktree).ok();
        let custom = lsp.as_ref().and_then(|s| s.settings.clone());
        let get = |key: &str| -> Option<String> {
            custom
                .as_ref()
                .and_then(|v| v.get(key))
                .and_then(|v| v.as_str())
                .map(str::to_string)
        };
        Settings {
            jar: get("jar"),
            java: lsp
                .as_ref()
                .and_then(|s| s.binary.as_ref())
                .and_then(|b| b.path.clone())
                .or_else(|| get("java")),
            jvm_args: custom
                .as_ref()
                .and_then(|v| v.get("jvm_args"))
                .and_then(|v| v.as_array())
                .map(|a| {
                    a.iter()
                        .filter_map(|x| x.as_str().map(str::to_string))
                        .collect()
                }),
        }
    }
}

impl XQueryExtension {
    fn command(
        &mut self,
        id: &LanguageServerId,
        worktree: &Worktree,
    ) -> Result<zed::Command, String> {
        let settings = Settings::read(worktree);
        // The project's environment: basex-tools finds BaseX through BASEX_HOME or the PATH.
        let mut env: Vec<(String, String)> = worktree.shell_env();
        let home = env
            .iter()
            .find(|(k, _)| k == "HOME")
            .map(|(_, v)| v.clone())
            .unwrap_or_default();
        let expand = |p: String| -> String {
            match p.strip_prefix("~/") {
                Some(rest) => format!("{home}/{rest}"),
                None => p,
            }
        };

        if settings.jar.is_none()
            && settings.java.is_none()
            && let Some(launcher) = worktree.which(LAUNCHER)
        {
            if let Some(args) = &settings.jvm_args {
                env.push(("BASEX_TOOLS_JVM_OPTS".into(), args.join(" ")));
            }
            return Ok(zed::Command {
                command: launcher,
                args: vec!["lsp".into()],
                env,
            });
        }

        let java = settings
            .java
            .map(expand)
            .or_else(|| {
                env.iter()
                    .find(|(k, _)| k == "JAVA_HOME")
                    .map(|(_, v)| format!("{v}/bin/java"))
            })
            .or_else(|| worktree.which("java"))
            .ok_or_else(|| {
                "Java 21 or newer was not found. Install it, or set lsp.basex-ls.settings.java to the java binary."
                    .to_string()
            })?;
        let jar = match settings.jar {
            Some(j) => expand(j),
            None => self.server_jar(id)?,
        };
        let mut args: Vec<String> = settings
            .jvm_args
            .unwrap_or_else(|| DEFAULT_JVM_ARGS.iter().map(|s| s.to_string()).collect());
        args.extend(["-jar".into(), jar, "lsp".into()]);
        Ok(zed::Command {
            command: java,
            args,
            env,
        })
    }

    /// The jar from the latest basex-tools release, downloaded once per version. Offline, the
    /// newest jar downloaded earlier is used.
    fn server_jar(&mut self, id: &LanguageServerId) -> Result<String, String> {
        if let Some(jar) = &self.cached_jar
            && fs::metadata(jar).is_ok_and(|m| m.is_file())
        {
            return Ok(jar.clone());
        }
        let status = |s: LanguageServerInstallationStatus| {
            zed::set_language_server_installation_status(id, &s);
        };
        status(LanguageServerInstallationStatus::CheckingForUpdate);
        let jar = match Self::download_latest(&status) {
            Ok(jar) => jar,
            Err(e) => match Self::downloaded_jars().pop() {
                Some(jar) => jar,
                None => {
                    let msg = format!(
                        "basex-tools was not found: install it (the {LAUNCHER} command on the PATH), \
                         or set lsp.{SERVER_ID}.settings.jar to a basex-tools jar. \
                         Downloading it from github.com/{SERVER_REPO} failed: {e}"
                    );
                    status(LanguageServerInstallationStatus::Failed(msg.clone()));
                    return Err(msg);
                }
            },
        };
        status(LanguageServerInstallationStatus::None);
        // An absolute path: java runs in the project folder, not in the extension's.
        let abs = std::env::current_dir()
            .map_err(|e| format!("extension folder: {e}"))?
            .join(&jar)
            .to_string_lossy()
            .into_owned();
        self.cached_jar = Some(abs.clone());
        Ok(abs)
    }

    fn download_latest(
        status: &dyn Fn(LanguageServerInstallationStatus),
    ) -> Result<String, String> {
        let release = zed::latest_github_release(
            SERVER_REPO,
            GithubReleaseOptions {
                require_assets: true,
                pre_release: false,
            },
        )?;
        let version = release.version.trim_start_matches('v');
        let asset_name = format!("basex-tools-{version}-all.jar");
        let asset = release
            .assets
            .iter()
            .find(|a| a.name == asset_name)
            .ok_or_else(|| format!("release {} has no {asset_name}", release.version))?;
        let jar = format!("{JAR_PREFIX}{version}.jar");
        if !fs::metadata(&jar).is_ok_and(|m| m.is_file()) {
            status(LanguageServerInstallationStatus::Downloading);
            zed::download_file(&asset.download_url, &jar, DownloadedFileType::Uncompressed)
                .map_err(|e| format!("downloading {asset_name}: {e}"))?;
            for old in Self::downloaded_jars() {
                if old != jar {
                    fs::remove_file(&old).ok();
                }
            }
        }
        Ok(jar)
    }

    /// Jars downloaded earlier, oldest version first.
    fn downloaded_jars() -> Vec<String> {
        let mut jars: Vec<(Vec<u64>, String)> = fs::read_dir(".")
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|e| e.file_name().into_string().ok())
            .filter_map(|name| {
                let version = name.strip_prefix(JAR_PREFIX)?.strip_suffix(".jar")?;
                let key = version
                    .split(['.', '-'])
                    .map(|p| p.parse().unwrap_or(0))
                    .collect();
                Some((key, name))
            })
            .collect();
        jars.sort();
        jars.into_iter().map(|(_, name)| name).collect()
    }
}

impl zed::Extension for XQueryExtension {
    fn new() -> Self {
        XQueryExtension::default()
    }

    fn language_server_command(
        &mut self,
        id: &LanguageServerId,
        worktree: &Worktree,
    ) -> Result<zed::Command, String> {
        self.command(id, worktree)
    }

    /// `lsp.basex-ls.initialization_options`: validateDelayMs, compile, compileTimeoutMs,
    /// databaseCompletion (see the basex-tools README).
    fn language_server_initialization_options(
        &mut self,
        _id: &LanguageServerId,
        worktree: &Worktree,
    ) -> Result<Option<serde_json::Value>, String> {
        Ok(LspSettings::for_worktree(SERVER_ID, worktree)
            .ok()
            .and_then(|s| s.initialization_options))
    }
}

zed::register_extension!(XQueryExtension);
