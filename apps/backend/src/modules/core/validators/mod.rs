use specta::Type;

/// Corps de `PUT /preferences/theme`.
#[laravel::input]
#[derive(Type)]
#[validate(anyone)]
pub struct UpdateTheme {
    #[validate(required.message("core.validation.required"), label = "thème")]
    pub theme: String,
}

/// Corps de `PUT /preferences/locale`.
#[laravel::input]
#[derive(Type)]
#[validate(anyone)]
pub struct UpdateLocale {
    #[validate(required.message("core.validation.required"), label = "langue")]
    pub locale: String,
}
