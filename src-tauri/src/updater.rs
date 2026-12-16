//! Mise à jour depuis les releases GitHub : recherche, téléchargement, vérification de la
//! signature, remplacement puis relance.

use serde::Serialize;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};

const LATEST: &str = "https://api.github.com/repos/starbudweiser/mVECTOR/releases/latest";
const BUNDLE_ID: &str = "fr.stephan.mvector";
/// Seule équipe dont la signature est acceptée.
const TEAM_ID: &str = "35KLMK53PN";

#[derive(Debug, Serialize)]
pub struct UpdateStatus {
    pub available: bool,
    pub current_version: String,
    pub latest_version: String,
    /// Vrai si cette copie peut se remplacer elle-même (appli installée, pas l'édition de test).
    pub can_install: bool,
}

struct Release {
    version: String,
    zip_url: Option<String>,
}

fn parts(version: &str) -> Vec<u64> {
    let mut v: Vec<u64> = version
        .trim_start_matches(['v', 'V'])
        .split('.')
        .map(|p| p.parse().unwrap_or(0))
        .collect();
    while v.last() == Some(&0) {
        v.pop();
    }
    v
}

fn is_newer(candidate: &str, current: &str) -> bool {
    parts(candidate) > parts(current)
}

fn client() -> Result<reqwest::Client, String> {
    reqwest::Client::builder()
        .user_agent("mVECTOR")
        .build()
        .map_err(|e| e.to_string())
}

async fn latest() -> Result<Release, String> {
    let resp = client()?.get(LATEST).send().await.map_err(|e| e.to_string())?;
    if !resp.status().is_success() {
        return Err(format!("GitHub ({})", resp.status()));
    }
    let body = resp.text().await.map_err(|e| e.to_string())?;
    let json: serde_json::Value = serde_json::from_str(&body).map_err(|e| e.to_string())?;
    let version = json["tag_name"]
        .as_str()
        .ok_or("Réponse GitHub sans version")?
        .trim_start_matches('v')
        .to_string();
    let zip_url = json["assets"].as_array().and_then(|assets| {
        assets
            .iter()
            .filter_map(|a| a["browser_download_url"].as_str())
            .find(|u| u.ends_with(".zip"))
            .map(str::to_string)
    });
    Ok(Release { version, zip_url })
}

/// Paquet `.app` en cours d'exécution, s'il s'agit de l'appli installée.
fn installed_bundle() -> Option<PathBuf> {
    if !cfg!(target_os = "macos") {
        return None;
    }
    let exe = std::env::current_exe().ok()?;
    let app = exe.ancestors().nth(3)?.to_path_buf();
    (app.extension()? == "app" && plist(&app, "CFBundleIdentifier")? == BUNDLE_ID).then_some(app)
}

fn plist(app: &Path, key: &str) -> Option<String> {
    let out = Command::new("/usr/libexec/PlistBuddy")
        .arg("-c")
        .arg(format!("Print :{key}"))
        .arg(app.join("Contents/Info.plist"))
        .output()
        .ok()?;
    out.status
        .success()
        .then(|| String::from_utf8_lossy(&out.stdout).trim().to_string())
}

fn run(program: &str, args: &[&std::ffi::OsStr]) -> Result<(), String> {
    let status = Command::new(program).args(args).status().map_err(|e| e.to_string())?;
    status.success().then_some(()).ok_or_else(|| format!("{program} : échec"))
}

/// La nouvelle appli doit être intacte, signée par la même équipe, et plus récente.
fn verify(app: &Path, current: &str) -> Result<(), String> {
    let requirement = format!(
        "=anchor apple generic and identifier \"{BUNDLE_ID}\" and certificate leaf[subject.OU] = \"{TEAM_ID}\""
    );
    run(
        "/usr/bin/codesign",
        &["--verify".as_ref(), "--deep".as_ref(), "--strict".as_ref(), "-R".as_ref(), requirement.as_ref(), app.as_os_str()],
    )
    .map_err(|_| "Signature de la mise à jour refusée".to_string())?;
    let version = plist(app, "CFBundleShortVersionString").unwrap_or_default();
    is_newer(&version, current)
        .then_some(())
        .ok_or_else(|| "Version téléchargée non plus récente".to_string())
}

#[tauri::command]
pub async fn check_update() -> Result<UpdateStatus, String> {
    let current = env!("CARGO_PKG_VERSION");
    let release = latest().await?;
    Ok(UpdateStatus {
        available: is_newer(&release.version, current),
        current_version: current.to_string(),
        can_install: release.zip_url.is_some() && installed_bundle().is_some(),
        latest_version: release.version,
    })
}

#[tauri::command]
pub async fn install_update(app: tauri::AppHandle) -> Result<(), String> {
    static RUNNING: AtomicBool = AtomicBool::new(false);
    if RUNNING.swap(true, Ordering::SeqCst) {
        return Ok(());
    }
    let result = install().await;
    RUNNING.store(false, Ordering::SeqCst);
    result?;
    app.exit(0);
    Ok(())
}

async fn install() -> Result<(), String> {
    let target = installed_bundle().ok_or("Cette copie ne se met pas à jour seule")?;
    let url = latest().await?.zip_url.ok_or("Release sans archive")?;
    let work = std::env::temp_dir().join(format!("mVECTOR-update-{}", std::process::id()));
    let out = work.join("out");
    std::fs::create_dir_all(&out).map_err(|e| e.to_string())?;
    let bytes = client()?
        .get(url)
        .send()
        .await
        .and_then(|r| r.error_for_status())
        .map_err(|e| e.to_string())?
        .bytes()
        .await
        .map_err(|e| e.to_string())?;
    let zip = work.join("update.zip");
    std::fs::write(&zip, &bytes).map_err(|e| e.to_string())?;
    run("/usr/bin/ditto", &["-x".as_ref(), "-k".as_ref(), zip.as_os_str(), out.as_os_str()])?;
    let new = out.join("mVECTOR.app");
    verify(&new, env!("CARGO_PKG_VERSION"))?;

    // Script détaché : attend la fin de l'appli, met l'ancienne de côté (restaurée en cas
    // d'échec), installe la nouvelle et la relance. macOS videra le dossier temporaire.
    const SWAP: &str = r#"
while kill -0 "$1" 2>/dev/null; do sleep 0.3; done
mv "$3" "$4/ancienne.app" || exit 1
/usr/bin/ditto "$2" "$3" || mv "$4/ancienne.app" "$3"
/usr/bin/open -g "$3"
"#;
    Command::new("/bin/sh")
        .args(["-c", SWAP, "swap", &std::process::id().to_string()])
        .args([&new, &target, &work])
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .map_err(|e| e.to_string())?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::is_newer;

    #[test]
    fn versions_compare_as_numbers() {
        assert!(is_newer("v1.10.0", "1.9.0"));
        assert!(is_newer("1.0.1", "1.0"));
        assert!(!is_newer("v1.0.0", "1.0.0"));
        assert!(!is_newer("1.0", "1.0.0"));
        assert!(!is_newer("0.9", "1.0.0"));
    }
}
