use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};

use everything_core::config::{Config, normalize_roots};
use everything_core::engine::Engine;
use everything_core::model::QueryOptions;
use everything_core::sdk::LocalEngine;

fn temp_dir(tag: &str) -> PathBuf {
    let p = std::env::temp_dir().join(format!(
        "everything-settings-{tag}-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir_all(&p).unwrap();
    p
}

fn make_root(base: &Path, name: &str, file: &str) -> PathBuf {
    let dir = base.join(name);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join(file), b"x").unwrap();
    dir
}

fn config_for(root: &Path, exe: Option<&Path>, base: &Path) -> Config {
    Config {
        roots: vec![root.to_path_buf()],
        exclude: vec!["keep-me".into()],
        follow_symlinks: false,
        index_hidden: true,
        snapshot_path: base.join("db.eldb"),
        socket_path: base.join("sock"),
        watch_enabled: false,
        watch_limit: None,
        watch_warn_percent: 80,
        debounce_ms: 0,
        rescan_interval_secs: 0,
        snapshot_interval_secs: 0,
        threads: 2,
        max_results: 1000,
        auto_root: exe.is_some(),
        exe_path: exe.map(Path::to_path_buf),
        config_file: Some(base.join("config.toml")),
    }
}

fn count(sdk: &LocalEngine, query: &str) -> usize {
    sdk.search_slots(query, QueryOptions::default())
        .unwrap()
        .total_matched
}

#[test]
fn normalize_roots_validates_dedupes_and_rejects_nested() {
    let base = temp_dir("validate");
    let a = make_root(&base, "A", "a.txt");
    let b = make_root(&base, "B", "b.txt");
    let nested = a.join("nested");
    std::fs::create_dir_all(&nested).unwrap();
    let file = base.join("file.txt");
    std::fs::write(&file, b"x").unwrap();
    let missing = base.join("missing");
    let link = base.join("A-link");
    symlink(&a, &link).unwrap();

    assert!(normalize_roots(&[]).is_err());
    assert!(normalize_roots(&[missing]).is_err());
    assert!(normalize_roots(&[file]).is_err());
    assert!(normalize_roots(&[a.clone(), nested]).is_err());

    let ca = std::fs::canonicalize(&a).unwrap();
    let cb = std::fs::canonicalize(&b).unwrap();
    let got = normalize_roots(&[link, a.clone(), b.clone(), b.clone()]).unwrap();
    assert_eq!(got, vec![ca, cb]);

    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn config_save_is_atomic_and_load_from_reads_it_back() {
    let base = temp_dir("config-save");
    let a = make_root(&base, "A", "a.txt");
    let path = base.join("config.toml");
    let cfg = config_for(&a, None, &base);
    cfg.save_to(&path).unwrap();

    let loaded = Config::load_from(&path).unwrap();
    assert_eq!(loaded.roots, cfg.roots);
    assert_eq!(loaded.exclude, vec!["keep-me".to_string()]);
    assert_eq!(loaded.config_file.as_deref(), Some(path.as_path()));
    assert!(!path.with_extension("toml.tmp").exists());

    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn replace_roots_swaps_index_and_persists_manual_roots() {
    let base = temp_dir("replace");
    let a = make_root(&base, "A", "a-only.txt");
    let b = make_root(&base, "B", "b-only.txt");
    let c = make_root(&base, "C", "c-only.txt");
    let exe = a.join("everything-gtk");

    let sdk = LocalEngine::open(config_for(&a, Some(&exe), &base), false).unwrap();
    assert_eq!(sdk.root_generation(), 1);
    assert_eq!(count(&sdk, "a-only"), 1);

    sdk.replace_roots(vec![b.clone(), c.clone()]).unwrap();
    assert_eq!(sdk.root_generation(), 2);
    assert_eq!(sdk.roots(), vec![b.clone(), c.clone()]);
    assert_eq!(count(&sdk, "a-only"), 0);
    assert_eq!(count(&sdk, "b-only"), 1);
    assert_eq!(count(&sdk, "c-only"), 1);
    assert_eq!(sdk.status().0, 2);

    let loaded = Config::load_from(&base.join("config.toml")).unwrap();
    assert_eq!(loaded.roots, vec![b, c]);
    assert!(!loaded.auto_root);
    assert_eq!(loaded.exe_path, None);
    assert_eq!(loaded.exclude, vec!["keep-me".to_string()]);

    let (result, epoch, watch) = sdk
        .search_slots_snapshot("b-only", QueryOptions::default())
        .unwrap();
    assert_eq!(result.total_matched, 1);
    assert_eq!(epoch, sdk.root_generation());
    assert_eq!(watch, None);

    drop(sdk);
    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn failed_replace_keeps_old_engine_epoch_and_config() {
    let base = temp_dir("replace-fail");
    let a = make_root(&base, "A", "a-only.txt");
    let exe = a.join("everything-gtk");
    let config = config_for(&a, Some(&exe), &base);
    config.save().unwrap();
    let config_path = base.join("config.toml");
    let before = std::fs::read(&config_path).unwrap();

    let sdk = LocalEngine::open(config, false).unwrap();
    let epoch = sdk.root_generation();
    let missing = base.join("does-not-exist");
    assert!(sdk.replace_roots(vec![missing]).is_err());
    assert_eq!(sdk.root_generation(), epoch);
    assert_eq!(sdk.roots(), vec![a.clone()]);
    assert_eq!(count(&sdk, "a-only"), 1);
    assert_eq!(std::fs::read(&config_path).unwrap(), before);

    let nested = a.join("nested");
    std::fs::create_dir_all(&nested).unwrap();
    assert!(sdk.replace_roots(vec![a.clone(), nested]).is_err());
    assert_eq!(sdk.root_generation(), epoch);
    assert_eq!(sdk.roots(), vec![a.clone()]);
    assert_eq!(count(&sdk, "a-only"), 1);

    drop(sdk);
    let _ = std::fs::remove_dir_all(&base);
}

fn engine_count(engine: &Engine, query: &str) -> usize {
    engine
        .query(query, QueryOptions::default())
        .unwrap()
        .total_matched
}

#[test]
fn startup_prunes_snapshot_roots_not_in_config() {
    let base = temp_dir("prune");
    let a = make_root(&base, "A", "old-only.txt");
    let b = make_root(&base, "B", "new-only.txt");

    {
        let mut old = Engine::open(config_for(&a, None, &base), false).unwrap();
        old.scan_configured_roots().unwrap();
        assert_eq!(engine_count(&old, "old-only"), 1);
    }

    let mut new = Engine::open(config_for(&b, None, &base), true).unwrap();
    new.scan_configured_roots().unwrap();
    assert_eq!(engine_count(&new, "old-only"), 0);
    assert_eq!(engine_count(&new, "new-only"), 1);
    let roots: Vec<PathBuf> = new
        .store
        .read()
        .roots
        .iter()
        .map(|r| r.path.clone())
        .collect();
    assert_eq!(roots, vec![b.clone()]);

    drop(new);
    let _ = std::fs::remove_dir_all(&base);
}
