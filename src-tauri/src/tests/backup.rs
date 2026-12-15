use std::path::{Path, PathBuf};

use rusqlite_orm::database::{DatabasePool, builder::DatabaseConnectionBuilder};

use crate::{
    logic::app::helpers::backup::prepare_backup,
    schema_ddls,
    tests::common,
    utils::translations::{Languages, translate},
};

/// Path of a file unique to this process and `name`, with no leftovers from earlier runs.
fn temp_path(name: &str) -> PathBuf {
    let path =
        std::env::temp_dir().join(format!("gtrs-test-backup-{name}-{}.db", std::process::id()));
    remove(&path);
    path
}

fn remove(path: &Path) {
    for suffix in ["", "-wal", "-shm", "-journal"] {
        let mut file = path.as_os_str().to_owned();
        file.push(suffix);
        let _ = std::fs::remove_file(file);
    }
}

fn open(path: &Path) -> DatabasePool {
    DatabaseConnectionBuilder::default()
        .location(path)
        .pool_size(1)
        .min_idle(1)
        .build("test")
        .unwrap()
}

async fn user_version(path: &Path) -> u16 {
    let db = open(path);
    let version = db
        .run_in_connection(async |conn| {
            Ok(conn.pragma_query_value(None, "user_version", |r| r.get(0))?)
        })
        .await
        .unwrap();
    db.close().await;
    version
}

async fn execute(path: &Path, sql: &'static str) {
    let db = open(path);
    db.run_in_connection(async move |conn| Ok(conn.execute_batch(sql)?))
        .await
        .unwrap();
    db.close().await;
}

fn latest_version() -> u16 {
    schema_ddls().last().unwrap().version
}

#[tokio::test]
async fn a_backup_of_the_database_can_be_restored() {
    let path = temp_path("current");
    common::test_db().await.vacuum_into(&path).await.unwrap();

    assert_eq!(prepare_backup(&path, Languages::English).await, Ok(()));
    assert_eq!(user_version(&path).await, latest_version());

    remove(&path);
}

#[tokio::test]
async fn a_backup_of_an_older_version_is_migrated() {
    let path = temp_path("older");
    let db = open(&path);
    db.create_schema(&schema_ddls()[..1]).await.unwrap();
    db.close().await;
    assert!(user_version(&path).await < latest_version());

    assert_eq!(prepare_backup(&path, Languages::English).await, Ok(()));
    assert_eq!(user_version(&path).await, latest_version());

    remove(&path);
}

#[tokio::test]
async fn a_backup_of_a_newer_version_is_rejected() {
    let path = temp_path("newer");
    common::test_db().await.vacuum_into(&path).await.unwrap();
    let newer = latest_version() + 1;
    let db = open(&path);
    db.run_in_connection(async move |conn| Ok(conn.pragma_update(None, "user_version", newer)?))
        .await
        .unwrap();
    db.close().await;

    assert_eq!(
        prepare_backup(&path, Languages::English).await,
        Err(translate("backup_too_new", Languages::English))
    );
    // Left as it was
    assert_eq!(user_version(&path).await, newer);

    remove(&path);
}

#[tokio::test]
async fn another_database_is_rejected() {
    let path = temp_path("other");
    execute(&path, "CREATE TABLE OTHER (ID INTEGER PRIMARY KEY);").await;

    assert_eq!(
        prepare_backup(&path, Languages::English).await,
        Err(translate("backup_not_valid", Languages::English))
    );

    remove(&path);
}

#[tokio::test]
async fn a_file_that_is_not_a_database_is_rejected() {
    let path = temp_path("garbage");
    std::fs::write(
        &path,
        b"not a database at all, just some text to fill a page",
    )
    .unwrap();

    assert_eq!(
        prepare_backup(&path, Languages::English).await,
        Err(translate("backup_not_valid", Languages::English))
    );

    remove(&path);
}
