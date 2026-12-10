//! The PGO workload, run as a test so it keeps working: `just pgo` runs it with the release binary.

use std::path::Path;

use crate::{pgo, tests::common};

#[tokio::test(flavor = "multi_thread")]
async fn months_of_training_are_imported_browsed_and_edited() {
    let pool = common::test_db().await;
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/tests/fixtures");
    pgo::run(&pool, &fixtures).await;
}
