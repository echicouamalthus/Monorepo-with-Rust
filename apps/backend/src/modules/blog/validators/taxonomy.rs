use crate::modules::blog::policies::TaxonomyPolicy;

#[laravel::input]
#[derive(specta::Type)]
#[validate(authorize(TaxonomyPolicy::manage))]
pub struct StoreCategory {
    #[validate(
        required.message("core.validation.required"),
        max_length(100).message("core.validation.max_length?max=:max"),
        label = "nom"
    )]
    pub name: String,
}

#[laravel::input]
#[derive(specta::Type)]
#[validate(authorize(TaxonomyPolicy::manage))]
pub struct StoreTag {
    #[validate(
        required.message("core.validation.required"),
        max_length(50).message("core.validation.max_length?max=:max"),
        label = "nom"
    )]
    pub name: String,
}
