use super::*;

#[test]
fn same_store_path_matches_identical_strings() {
    assert!(same_store_path("store.db", "store.db"));
}

#[test]
fn same_store_path_rejects_different_missing_paths() {
    assert!(!same_store_path("left.db", "right.db"));
}

#[test]
fn same_store_path_canonicalizes_existing_files() {
    let dir = std::env::temp_dir();
    let left = dir.join("rust_kv_store_left.db");
    let right = dir.join("rust_kv_store_right.db");
    std::fs::write(&left, b"").unwrap();
    std::fs::write(&right, b"").unwrap();

    assert!(!same_store_path(
        left.to_str().unwrap(),
        right.to_str().unwrap()
    ));

    let aliased = dir.join(".").join("rust_kv_store_left.db");
    assert!(same_store_path(
        aliased.to_str().unwrap(),
        left.to_str().unwrap()
    ));

    let _ = std::fs::remove_file(left);
    let _ = std::fs::remove_file(right);
}

#[test]
fn same_store_path_normalizes_missing_lexical_aliases() {
    assert!(same_store_path("missing.db", "./missing.db"));
    assert!(same_store_path("nested/../missing.db", "missing.db"));
    assert!(!same_store_path("nested/../missing.db", "other.db"));
}

#[test]
fn same_store_path_normalizes_existing_lexical_aliases() {
    let dir = std::env::temp_dir();
    let file = dir.join("rust_kv_store_alias.db");
    std::fs::write(&file, b"").unwrap();

    let alias = dir.join("nested").join("..").join("rust_kv_store_alias.db");
    assert!(same_store_path(
        alias.to_str().unwrap(),
        file.to_str().unwrap()
    ));

    let _ = std::fs::remove_file(file);
}

#[test]
fn same_store_path_resolves_aliases_through_existing_parents() {
    let dir = std::env::temp_dir().join("rust_kv_store_parents");
    let existing = dir.join("existing");
    std::fs::create_dir_all(&existing).unwrap();
    let file = existing.join("store.db");
    std::fs::write(&file, b"").unwrap();

    let alias = existing.join("nested").join("..").join("store.db");
    assert!(same_store_path(
        alias.to_str().unwrap(),
        file.to_str().unwrap()
    ));

    let missing = existing.join("missing.db");
    let missing_alias = existing.join("x").join("..").join("missing.db");
    assert!(same_store_path(
        missing_alias.to_str().unwrap(),
        missing.to_str().unwrap()
    ));

    let _ = std::fs::remove_file(file);
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn normalize_store_path_collapses_current_and_parent_components() {
    assert_eq!(
        normalize_store_path("a/./b/../c"),
        std::path::PathBuf::from("a/c")
    );
    assert_eq!(
        normalize_store_path("./missing.db"),
        std::path::PathBuf::from("missing.db")
    );
}

#[test]
fn normalize_store_path_keeps_parent_segments_outside_root() {
    assert_eq!(
        normalize_store_path("/../a"),
        std::path::PathBuf::from("/a")
    );
}

#[cfg(unix)]
#[test]
fn same_store_path_resolves_symlinked_prefix() {
    let dir = std::env::temp_dir().join("rust_kv_store_symlink_prefix");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();

    let real = dir.join("real");
    std::fs::create_dir_all(&real).unwrap();
    let link = dir.join("link");
    let _ = std::fs::remove_file(&link);
    std::os::unix::fs::symlink(&real, &link).unwrap();

    let left = link.join("missing.db");
    let right = real.join("missing.db");
    assert!(same_store_path(
        left.to_str().unwrap(),
        right.to_str().unwrap()
    ));

    let other = dir.join("other").join("missing.db");
    assert!(!same_store_path(
        left.to_str().unwrap(),
        other.to_str().unwrap()
    ));

    let traversal = link.join("nested").join("..").join("missing.db");
    assert!(same_store_path(
        traversal.to_str().unwrap(),
        right.to_str().unwrap()
    ));

    let _ = std::fs::remove_file(&link);
    let _ = std::fs::remove_dir_all(&dir);
}

#[cfg(unix)]
#[test]
fn same_store_path_resolves_symlinked_file() {
    let dir = std::env::temp_dir().join("rust_kv_store_symlink_file");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();

    let real = dir.join("real.db");
    std::fs::write(&real, b"").unwrap();
    let link = dir.join("link.db");
    let _ = std::fs::remove_file(&link);
    std::os::unix::fs::symlink(&real, &link).unwrap();

    assert!(same_store_path(
        link.to_str().unwrap(),
        real.to_str().unwrap()
    ));

    let _ = std::fs::remove_file(&link);
    let _ = std::fs::remove_file(&real);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn same_store_path_handles_empty_path_alias() {
    assert!(same_store_path("", "."));
    assert!(same_store_path("", "./"));
    assert!(!same_store_path("", "missing.db"));
}

#[test]
fn comparable_store_path_empty_uses_current_directory() {
    let current = std::fs::canonicalize(".").unwrap();
    assert_eq!(comparable_store_path(""), Some(current));
}

#[test]
fn normalize_store_path_empty_and_dot_use_current_directory() {
    assert_eq!(normalize_store_path(""), std::path::PathBuf::from("."));
    assert_eq!(normalize_store_path("."), std::path::PathBuf::from("."));
    assert_eq!(normalize_store_path("./"), std::path::PathBuf::from("."));
}

#[test]
fn comparable_store_path_dot_uses_current_directory() {
    let current = std::fs::canonicalize(".").unwrap();
    assert_eq!(comparable_store_path("."), Some(current.clone()));
    assert_eq!(comparable_store_path("./"), Some(current));
}

#[test]
fn comparable_store_path_missing_relative_is_anchored_to_current_directory() {
    let current = std::fs::canonicalize(".").unwrap();
    assert_eq!(
        comparable_store_path("missing.db"),
        Some(normalize_store_path(&current.join("missing.db").to_string_lossy()))
    );
}

#[test]
fn comparable_store_path_parent_relative_is_anchored_to_parent_directory() {
    let parent = std::fs::canonicalize("..").unwrap_or_else(|_| std::path::PathBuf::from("."));
    assert_eq!(
        comparable_store_path("../missing.db"),
        Some(normalize_store_path(&parent.join("missing.db").to_string_lossy()))
    );
}

#[test]
fn normalize_store_path_handles_redundant_separators() {
    assert_eq!(
        normalize_store_path("a//b"),
        std::path::PathBuf::from("a/b")
    );
    assert_eq!(
        normalize_store_path("/a/./b"),
        std::path::PathBuf::from("/a/b")
    );
}

#[test]
fn same_store_path_resolves_missing_tail_through_existing_parent() {
    let dir = std::env::temp_dir().join("rust_kv_store_existing_parent_extra");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let existing = dir.join("existing");
    std::fs::create_dir_all(&existing).unwrap();

    let left = existing.join("missing.db");
    let right = existing.join("nested").join("..").join("missing.db");
    assert!(same_store_path(
        left.to_str().unwrap(),
        right.to_str().unwrap()
    ));

    let _ = std::fs::remove_dir_all(&dir);
}

#[cfg(unix)]
#[test]
fn same_store_path_resolves_hard_links() {
    let dir = std::env::temp_dir().join("rust_kv_store_hard_link");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();

    let left = dir.join("left.db");
    let right = dir.join("right.db");
    std::fs::write(&left, b"").unwrap();
    let _ = std::fs::remove_file(&right);
    std::fs::hard_link(&left, &right).unwrap();

    assert!(same_store_path(
        left.to_str().unwrap(),
        right.to_str().unwrap()
    ));

    let _ = std::fs::remove_file(&left);
    let _ = std::fs::remove_file(&right);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn normalize_store_path_drops_parent_components_after_matching_segments() {
    assert_eq!(
        normalize_store_path("a/../b"),
        std::path::PathBuf::from("b")
    );
    assert_eq!(
        normalize_store_path("a/b/../../c"),
        std::path::PathBuf::from("c")
    );
    assert_eq!(
        normalize_store_path("a/../../b"),
        std::path::PathBuf::from("../b")
    );
    assert_eq!(
        normalize_store_path("../../a"),
        std::path::PathBuf::from("../../a")
    );
}

#[test]
fn normalize_store_path_is_idempotent_for_representative_paths() {
    for path in ["", ".", "./", "a/./b/../c", "a//b", "/../a", "a/../../b", "../../a"] {
        let once = normalize_store_path(path);
        let twice = normalize_store_path(&once.to_string_lossy());
        assert_eq!(twice, once, "normalization should be idempotent for {path}");
    }
}

#[test]
fn same_store_path_is_reflexive() {
    for path in ["", ".", "missing.db", "nested/../missing.db", "a/../../b"] {
        assert!(same_store_path(path, path), "path should match itself: {path}");
    }
}

#[test]
fn same_store_path_is_symmetric_for_aliases() {
    assert!(same_store_path("missing.db", "./missing.db"));
    assert!(same_store_path("./missing.db", "missing.db"));
    assert!(same_store_path("a/b/../../c", "c"));
    assert!(same_store_path("c", "a/b/../../c"));
}

#[test]
fn same_store_path_normalizes_absolute_lexical_aliases() {
    assert!(same_store_path("/a/../b/missing.db", "/b/missing.db"));
    assert!(!same_store_path("/a/../b/missing.db", "/c/missing.db"));
}

#[test]
fn same_store_path_is_reflexive_for_additional_paths() {
    for path in ["", ".", "./", "missing.db", "nested/../missing.db", "a/../../b", "/tmp/rust_kv_store_extra.db", "../missing.db"] {
        assert!(same_store_path(path, path), "path should match itself: {path}");
    }
}

#[test]
fn same_store_path_is_symmetric_for_additional_aliases() {
    let pairs = [
        ("", "."),
        ("", "./"),
        ("missing.db", "./missing.db"),
        ("a/b/../../c", "c"),
        ("c", "a/b/../../c"),
        ("/a/../b/missing.db", "/b/missing.db"),
    ];
    for (left, right) in pairs {
        assert!(same_store_path(left, right), "{left} should match {right}");
        assert!(same_store_path(right, left), "{right} should match {left}");
    }
}

#[test]
fn comparable_store_path_returns_some_for_common_paths() {
    for path in ["", ".", "./", "missing.db", "../missing.db", "a/b/c", "/a/b"] {
        assert!(comparable_store_path(path).is_some(), "expected comparable path for {path}");
    }
}

#[test]
fn normalize_store_path_is_idempotent_for_additional_paths() {
    for path in ["", ".", "./", "foo", "a/b", "/a", "../a", "a/../..", "/a/../..", "a//b//c"] {
        let once = normalize_store_path(path);
        let twice = normalize_store_path(&once.to_string_lossy());
        assert_eq!(twice, once, "normalization should be idempotent for {path}");
    }
}

#[test]
fn normalize_store_path_is_idempotent_for_more_paths() {
    for path in ["foo/bar", "a/././b", "/a/../b/./c", "x/../y/../z", "a/b/c/../../d", "a//b//c"] {
        let once = normalize_store_path(path);
        let twice = normalize_store_path(&once.to_string_lossy());
        assert_eq!(twice, once, "normalization should be idempotent for {path}");
    }
}

#[test]
fn same_store_path_is_reflexive_for_more_paths() {
    for path in ["foo", "a/./b", "a//b", "/a/b", "../x", "a/../../b", "./", "nested/../x/y"] {
        assert!(same_store_path(path, path), "path should match itself: {path}");
    }
}

#[test]
fn same_store_path_is_symmetric_for_more_aliases() {
    let pairs = [
        ("foo", "./foo"),
        ("a/b/../../c/d", "c/d"),
        ("a//b", "a/b"),
        ("/x/../y", "/y"),
    ];
    for (left, right) in pairs {
        assert!(same_store_path(left, right), "{left} should match {right}");
        assert!(same_store_path(right, left), "{right} should match {left}");
    }
}

#[test]
fn comparable_store_path_returns_some_for_more_paths() {
    for path in ["foo", "foo/bar", "../foo", "a/./b", "/a/b", "a//b"] {
        assert!(comparable_store_path(path).is_some(), "expected comparable path for {path}");
    }
}
