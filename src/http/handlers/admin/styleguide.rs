use laravel::pagination::{self, Paginator};
use laravel::prelude::*;
use laravel::view::View;
use serde::Serialize;

#[laravel::query]
pub struct StyleguideQuery {
    fragment: Option<String>,
}

#[derive(Serialize)]
struct SampleRow {
    title: &'static str,
    author: &'static str,
    status: &'static str,
}

/// A living catalogue of the admin components in both themes, with sample data only...
pub async fn show(Query(query): Query<StyleguideQuery>) -> View {
    let rows = vec![
        SampleRow {
            title: "Hello, AnvilPress",
            author: "Admin",
            status: "published",
        },
        SampleRow {
            title: "Coming soon",
            author: "Editor",
            status: "scheduled",
        },
        SampleRow {
            title: "A draft nobody can see yet",
            author: "Author",
            status: "draft",
        },
    ];
    let paginator = Paginator::new(rows, 42, 3, pagination::current_page());
    let rendered_at = laravel::now().format("%H:%M:%S");

    let partial = query.fragment.as_deref() == Some("server_time");

    view("admin.styleguide", data! { paginator, rendered_at }).fragment_if(partial, "server_time")
}
