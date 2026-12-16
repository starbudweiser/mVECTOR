//! Recherche des modèles déjà présents sur la machine et choix du dossier de rangement.

use crate::{models_dir, ModelKind};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};
use std::time::UNIX_EPOCH;

/// Noms usuels d'un dossier central de modèles, cherchés dans le dossier personnel.
const CENTRAL_NAMES: [&str; 6] = ["Modèles IA", "AI Models", "Modelos IA", "Modelli IA", "Models", "AI-Models"];
const SKIPPED: [&str; 4] = ["node_modules", "site-packages", "venv", "__pycache__"];
const MAX_DEPTH: usize = 6;

#[derive(Default, Serialize, Deserialize)]
struct State {
    /// Dossier choisi par l'utilisateur dans les réglages.
    custom_dir: Option<PathBuf>,
    /// Empreintes déjà calculées : chemin → (taille, date, SHA-256).
    hashes: HashMap<PathBuf, (u64, u64, String)>,
    #[serde(skip)]
    found: HashMap<ModelKind, Vec<PathBuf>>,
    #[serde(skip)]
    scanned: bool,
}

fn state_path() -> PathBuf {
    models_dir().with_file_name("models.json")
}

fn state() -> &'static Mutex<State> {
    static STATE: OnceLock<Mutex<State>> = OnceLock::new();
    STATE.get_or_init(|| {
        let saved = std::fs::read(state_path())
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_default();
        Mutex::new(saved)
    })
}

fn save(s: &State) {
    if let (Ok(json), Some(parent)) = (serde_json::to_vec_pretty(s), state_path().parent()) {
        let _ = std::fs::create_dir_all(parent).and_then(|_| std::fs::write(state_path(), json));
    }
}

fn central_dirs() -> Vec<PathBuf> {
    let Some(home) = dirs::home_dir() else { return Vec::new() };
    CENTRAL_NAMES.iter().map(|n| home.join(n)).filter(|p| p.is_dir()).collect()
}

/// Caches d'autres outils : on y lit, on n'y écrit jamais.
fn tool_caches() -> Vec<PathBuf> {
    let home = dirs::home_dir().unwrap_or_default();
    let hf = std::env::var_os("HF_HUB_CACHE")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HF_HOME").map(|h| PathBuf::from(h).join("hub")))
        .unwrap_or_else(|| home.join(".cache/huggingface/hub"));
    vec![hf, home.join("ComfyUI/models")]
}

/// Dossier partagé « défini » : choix de l'utilisateur, sinon dossier central détecté.
fn shared_dir(s: &State) -> Option<PathBuf> {
    s.custom_dir
        .clone()
        .filter(|p| p.is_dir())
        .or_else(|| central_dirs().into_iter().next())
}

/// Fichiers dont la taille correspond à l'un des fichiers attendus, par taille.
fn collect(dir: &Path, sizes: &[u64], depth: usize, out: &mut HashMap<u64, Vec<PathBuf>>) {
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        let path = entry.path();
        // Les dossiers liés ne sont pas suivis (boucles) ; les fichiers liés le sont.
        if entry.file_type().is_ok_and(|t| t.is_dir()) {
            if depth < MAX_DEPTH && !name.starts_with('.') && !SKIPPED.contains(&name.as_str()) {
                collect(&path, sizes, depth + 1, out);
            }
        } else if let Ok(meta) = std::fs::metadata(&path)
            && sizes.contains(&meta.len())
        {
            out.entry(meta.len()).or_default().push(path);
        }
    }
}

fn sha256_of(s: &mut State, path: &Path) -> Option<String> {
    let meta = std::fs::metadata(path).ok()?;
    let mtime = meta.modified().ok()?.duration_since(UNIX_EPOCH).ok()?.as_secs();
    if let Some((size, date, hash)) = s.hashes.get(path)
        && (*size, *date) == (meta.len(), mtime)
    {
        return Some(hash.clone());
    }
    let mut hasher = Sha256::new();
    std::io::copy(&mut std::fs::File::open(path).ok()?, &mut hasher).ok()?;
    let hash: String = hasher.finalize().iter().map(|b| format!("{b:02x}")).collect();
    s.hashes.insert(path.to_path_buf(), (meta.len(), mtime, hash.clone()));
    Some(hash)
}

/// Retrouve tous les fichiers d'un modèle. Les noms sont libres pour un modèle à un seul
/// fichier ; sinon les .onnx désignent leurs données par nom, dans le même dossier.
fn matching(s: &mut State, kind: ModelKind, by_size: &HashMap<u64, Vec<PathBuf>>) -> Option<Vec<PathBuf>> {
    let files = kind.files();
    let empty = Vec::new();
    for first in by_size.get(&files[0].size).unwrap_or(&empty) {
        if sha256_of(s, first).as_deref() != Some(files[0].sha256) {
            continue;
        }
        let mut found = vec![first.clone()];
        for f in &files[1..] {
            let path = first.with_file_name(f.name);
            // ONNX Runtime refuse des données externes liées hors du dossier du modèle.
            let real = std::fs::symlink_metadata(&path).is_ok_and(|m| m.is_file() && m.len() == f.size);
            if real && sha256_of(s, &path).as_deref() == Some(f.sha256) {
                found.push(path);
            }
        }
        if found.len() == files.len() {
            return Some(found);
        }
    }
    None
}

fn scan_locked(s: &mut State) {
    let kinds = [ModelKind::BiRefNet, ModelKind::Sam2Tiny, ModelKind::Rmbg2];
    let sizes: Vec<u64> = kinds.iter().flat_map(|k| k.files()).map(|f| f.size).collect();
    // Ordre de priorité : dossier partagé, dossier de l'appli, caches d'outils.
    let mut roots: Vec<PathBuf> = s.custom_dir.clone().into_iter().collect();
    roots.extend(central_dirs());
    roots.push(models_dir());
    roots.extend(tool_caches());

    s.found.clear();
    for root in roots {
        let mut by_size = HashMap::new();
        collect(&root, &sizes, 0, &mut by_size);
        for kind in kinds {
            if !s.found.contains_key(&kind)
                && let Some(paths) = matching(s, kind, &by_size)
            {
                s.found.insert(kind, paths);
            }
        }
    }
    s.scanned = true;
    save(s);
}

/// Relance la recherche sur tout le Mac (dossiers connus).
pub(crate) fn scan() {
    scan_locked(&mut state().lock().unwrap_or_else(|e| e.into_inner()));
}

/// Chemins des fichiers d'un modèle installé, dans l'ordre de `ModelKind::files`.
pub(crate) fn resolve(kind: ModelKind) -> Option<Vec<PathBuf>> {
    let mut s = state().lock().unwrap_or_else(|e| e.into_inner());
    let stale = s.found.get(&kind).is_some_and(|paths| {
        paths
            .iter()
            .zip(kind.files())
            .any(|(p, f)| !std::fs::metadata(p).is_ok_and(|m| m.len() == f.size))
    });
    if !s.scanned || stale {
        scan_locked(&mut s);
    }
    s.found.get(&kind).cloned()
}

/// Dossier où télécharger un modèle : le dossier partagé s'il existe, sinon celui de l'appli.
pub(crate) fn download_dir(kind: ModelKind) -> PathBuf {
    let s = state().lock().unwrap_or_else(|e| e.into_inner());
    match shared_dir(&s) {
        Some(dir) => dir.join(kind.folder()),
        None => models_dir(),
    }
}

/// Dossier partagé en cours, et s'il a été choisi à la main.
pub(crate) fn shared() -> (Option<PathBuf>, bool) {
    let s = state().lock().unwrap_or_else(|e| e.into_inner());
    let chosen = s.custom_dir.as_ref().is_some_and(|p| p.is_dir());
    (shared_dir(&s), chosen)
}

/// Définit (ou efface avec `None`) le dossier de modèles choisi par l'utilisateur.
pub fn set_models_folder(dir: Option<PathBuf>) {
    let mut s = state().lock().unwrap_or_else(|e| e.into_inner());
    s.custom_dir = dir;
    scan_locked(&mut s);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_with_the_right_size_but_wrong_content_is_rejected() {
        let dir = std::env::temp_dir().join(format!("mvector-locate-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let size = ModelKind::Rmbg2.files()[0].size;
        std::fs::File::create(dir.join("x.onnx")).unwrap().set_len(size).unwrap();
        let mut by_size = HashMap::new();
        collect(&dir, &[size], 0, &mut by_size);
        assert_eq!(by_size[&size].len(), 1);
        assert!(matching(&mut State::default(), ModelKind::Rmbg2, &by_size).is_none());
    }
}
