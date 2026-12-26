use app::bootstrap::contracts;

#[test]
fn generated_typescript_is_up_to_date() {
    let expected = contracts::all()
        .typescript()
        .expect("les contrats s'exportent en TypeScript");
    let written = std::fs::read_to_string(contracts::path()).unwrap_or_default();
    assert!(
        written.replace("\r\n", "\n") == expected,
        "packages/contracts/src/generated.ts n'est pas à jour : lance `laravel contracts:export`"
    );
}

#[test]
fn every_capability_and_page_is_exported() {
    let typescript = contracts::all().typescript().unwrap();
    for capability in app::modules::capabilities() {
        assert!(
            typescript.contains(&format!("'{capability}'")),
            "capability absente : {capability}"
        );
    }
    for page in [
        "core/home",
        "auth/login",
        "users/users/index",
        "blog/posts/edit",
        "blog/articles/show",
    ] {
        assert!(
            typescript.contains(&format!("'{page}': ")),
            "page absente de Pages : {page}"
        );
    }
}
