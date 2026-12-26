use laravel::Application;
use laravel::foundation::ApplicationBuilder;

/// Create a fresh application for tests, reading `.env.testing` or `.env` with the overrides below.
pub fn create() -> Application {
    configure().create()
}

pub fn configure() -> ApplicationBuilder {
    crate::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([
            ("APP_ENV", "testing"),
            ("APP_DEBUG", "true"),
            ("BCRYPT_ROUNDS", "4"),
            ("BROADCAST_CONNECTION", "discard"),
            ("CACHE_STORE", "memory"),
            ("FEATURE_STORE", "memory"),
            ("INERTIA_SSR", "false"),
            ("MAIL_MAILER", "log"),
            ("OTEL_SDK_DISABLED", "true"),
            ("QUEUE_CONNECTION", "sync"),
            ("SEARCH_ENGINE", "database"),
            ("SESSION_DRIVER", "memory"),
            ("SMS_SENDER", "log"),
            ("WORKFLOW_STORE", "memory"),
        ])
        .refresh_database()
}

/// Vérifie le composant d'une page Inertia **et** l'existence de son fichier dans le module.
///
/// Le `component(..)` du framework ne cherche que dans `resources/js/pages`, qui n'existe pas ici :
/// `"core/admin/home"` doit correspondre à `src/modules/core/ui/pages/admin/home.vue`.
#[track_caller]
pub fn assert_module_page(page: &laravel::inertia::AssertablePage, expected: &str) {
    page.component(expected);

    let (module, name) = expected.split_once('/').expect("nom de page attendu : <module>/<page>");
    let pages = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("src/modules/{module}/ui/pages"));
    let file = pages.join(format!("{name}.vue"));
    assert!(file.is_file(), "page de module manquante : {}", file.display());
}

/// Une visite Inertia (formulaire `useForm`) : corps JSON, mais réponse en redirection
/// (et erreurs de validation dans la session), comme dans le navigateur.
pub trait InertiaVisit {
    fn inertia(self, body: serde_json::Value) -> Self;
}

impl InertiaVisit for laravel::testing::TestRequest {
    fn inertia(self, body: serde_json::Value) -> Self {
        self.json(body)
            .header("accept", "text/html, application/xhtml+xml")
            .header("x-inertia", "true")
    }
}
