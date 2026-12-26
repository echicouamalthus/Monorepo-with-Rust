use laravel::event::Event;

/// Un article vient d'être publié. Les effets de bord (audit, notification…) l'écoutent :
/// l'action qui publie n'en connaît aucun.
#[derive(Event, Clone, Debug)]
pub struct PostPublished {
    pub post_id: u64,
    pub author_id: u64,
    pub title: String,
    /// Le compte qui a publié.
    pub published_by: u64,
}
