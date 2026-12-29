//! Les secrets n'entrent jamais dans le journal (02 §5.2) : `"***"` à l'écriture.

use app::modules::audit::AuditLogEntry;
use app::modules::core::audit::Origin;
use laravel::testing::prelude::*;

#[laravel::test]
async fn secrets_are_masked_before_the_entry_is_written(_app: Application) -> laravel::Result<()> {
    Origin::system()
        .entry("user.updated")
        .before(json!({ "name": "Kofi", "password": "ancien" }))
        .after(json!({ "name": "Kofi Diallo", "password": "nouveau", "devices": [{ "token": "t0k3n" }] }))
        .record()
        .await?;

    let entry = AuditLogEntry::query().first().await?.expect("une entrée");
    assert_eq!(entry.before, Some(json!({ "name": "Kofi", "password": "***" })));
    assert_eq!(
        entry.after,
        Some(json!({ "name": "Kofi Diallo", "password": "***", "devices": [{ "token": "***" }] }))
    );
    Ok(())
}
