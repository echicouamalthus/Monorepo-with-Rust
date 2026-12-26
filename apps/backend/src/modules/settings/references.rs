use laravel::model::model;
use laravel::time::Timestamp;

/// Les listes du socle (05 §3.6). Le libellé d'une liste vient du code, pas de la base.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReferenceList {
    JobTitles,
    Sites,
    SuspensionReasons,
    DepartureReasons,
}

impl ReferenceList {
    pub const ALL: [ReferenceList; 4] = [
        Self::JobTitles,
        Self::Sites,
        Self::SuspensionReasons,
        Self::DepartureReasons,
    ];

    pub fn code(self) -> &'static str {
        match self {
            Self::JobTitles => "job_titles",
            Self::Sites => "sites",
            Self::SuspensionReasons => "suspension_reasons",
            Self::DepartureReasons => "departure_reasons",
        }
    }
}

/// Une valeur d'une liste. Elle se désactive au lieu de disparaître une fois utilisée (RG-12).
#[model]
pub struct ReferenceValue {
    pub id: u64,
    pub list_code: String,
    pub code: String,
    pub label_fr: String,
    pub label_en: String,
    pub position: i32,
    #[default]
    pub active: bool,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

impl ReferenceValue {
    /// Les valeurs actives de `list`, dans l'ordre choisi.
    pub async fn active_in(list: ReferenceList) -> laravel::Result<Vec<Self>> {
        Self::query()
            .filter(Self::list_code.eq(list.code()) & Self::active.eq(true))
            .order_by(Self::position.asc())
            .get()
            .await
    }

    /// La valeur `id` si elle appartient à `list` (active ou non).
    pub async fn find_in(list: ReferenceList, id: u64) -> laravel::Result<Option<Self>> {
        Self::query()
            .filter(Self::id.eq(id) & Self::list_code.eq(list.code()))
            .first()
            .await
    }

    pub fn label(&self, locale: &str) -> &str {
        if locale == "en" { &self.label_en } else { &self.label_fr }
    }
}
