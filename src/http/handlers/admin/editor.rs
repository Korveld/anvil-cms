use serde::Serialize;

/// Where the content editor sends each action, built from the routes so a renamed route can't break it...
#[derive(Serialize)]
pub struct EditorUrls {
    pub index: String,
    pub save: String,
    pub preview: String,
    pub media_library: String,
    pub publication: Option<String>,
    pub restoration: Option<String>,
    pub trash: Option<String>,
    pub delete_forever: Option<String>,
    pub public: Option<String>,
}
