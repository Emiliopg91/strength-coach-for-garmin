use crate::{
    ai::{
        registry::model_or_default,
        types::{Effort, ProviderId},
    },
    dao::assistant::Assistant,
    logic::assistant::helpers::providers::{active, providers, select, update},
    schema_ddls,
    tests::common::test_db,
};

/// The defaults of Codex, which the tests don't touch.
fn codex() -> Assistant {
    Assistant {
        provider: ProviderId::Codex,
        model: None,
        effort: Effort::Low,
        active: false,
    }
}

#[test]
fn uses_the_default_model_unless_the_chosen_one_is_offered() {
    let offered = ["new".to_string(), "old".to_string()];
    assert_eq!(model_or_default(&offered, Some("old")), "old");
    assert_eq!(model_or_default(&offered, Some("retired")), "new");
    assert_eq!(model_or_default(&offered, None), "new");
    // Not knowing what is offered
    assert_eq!(model_or_default(&[], Some("old")), "old");
    assert_eq!(model_or_default(&[], None), "");
}

#[tokio::test]
async fn keeps_the_choices_of_a_provider_while_off() {
    let pool = test_db().await;
    let mut expected = Assistant {
        provider: ProviderId::ClaudeCode,
        model: None,
        effort: Effort::Low,
        active: false,
    };
    assert_eq!(providers(&pool).await.unwrap(), [expected.clone(), codex()]);
    assert_eq!(active(&pool).await.unwrap(), None);

    select(&pool, Some(ProviderId::ClaudeCode)).await.unwrap();
    update(&pool, ProviderId::ClaudeCode, "sonnet".into(), Effort::High)
        .await
        .unwrap();
    expected.model = Some("sonnet".into());
    expected.effort = Effort::High;
    expected.active = true;
    assert_eq!(active(&pool).await.unwrap(), Some(expected.clone()));

    select(&pool, None).await.unwrap();
    assert_eq!(active(&pool).await.unwrap(), None);
    expected.active = false;
    assert_eq!(providers(&pool).await.unwrap(), [expected, codex()]);
}

/// What is stored after migrating the settings inserted with `values`, and how many of them are
/// left in the settings.
async fn migrated(name: &str, values: &'static str) -> (Vec<Assistant>, u32) {
    let db = rusqlite_orm::database::builder::DatabaseConnectionBuilder::default()
        .enable_foreign_keys()
        .build(name)
        .unwrap();
    let ddls = schema_ddls();
    db.create_schema(&ddls[..13]).await.unwrap();
    db.run_in_connection(async move |conn| {
        conn.execute_batch(&format!(
            "INSERT OR REPLACE INTO SETTINGS (name, value) VALUES {values};"
        ))?;
        Ok(())
    })
    .await
    .unwrap();
    // The next one drops the settings
    db.create_schema(&ddls[..14]).await.unwrap();
    let left = db
        .run_in_connection(async |conn| {
            Ok(conn.query_row(
                "SELECT COUNT(*) FROM SETTINGS WHERE name LIKE 'Ai%'",
                [],
                |r| r.get(0),
            )?)
        })
        .await
        .unwrap();
    (providers(&db).await.unwrap(), left)
}

#[tokio::test]
async fn the_provider_moves_from_the_settings_to_its_table() {
    let chosen = |model: Option<&str>, effort, active| Assistant {
        provider: ProviderId::ClaudeCode,
        model: model.map(str::to_string),
        effort,
        active,
    };
    assert_eq!(
        migrated(
            "assistant_all",
            "('AiProvider', 'ClaudeCode'), ('AiModel', 'haiku'), ('AiEffort', 'Medium')"
        )
        .await,
        (
            vec![chosen(Some("haiku"), Effort::Medium, true), codex()],
            0
        )
    );
    assert_eq!(
        migrated("assistant_only_provider", "('AiProvider', 'ClaudeCode')").await,
        (vec![chosen(None, Effort::Low, true), codex()], 0)
    );
    assert_eq!(
        migrated("assistant_off", "('AiProvider', ''), ('AiModel', 'sonnet')").await,
        (vec![chosen(Some("sonnet"), Effort::Low, false), codex()], 0)
    );
}
