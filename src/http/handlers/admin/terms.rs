use serde::Serialize;

/// What the term views shared by categories and tags need to know about the list they show...
#[derive(Serialize)]
pub struct Taxonomy {
    /// The route name prefix, as in `categories::index`...
    pub name: &'static str,
    pub title: &'static str,
    pub one: &'static str,
}

#[laravel::query]
#[derive(Serialize)]
pub struct TermFilters {
    #[validate(max_length(100))]
    pub search: Option<String>,
}
