/// A byte count as people read it: `512 B`, `14.2 KB`, `3.1 MB`...
pub fn human_size(bytes: i64) -> String {
    const UNITS: [&str; 4] = ["KB", "MB", "GB", "TB"];

    if bytes < 1024 {
        return format!("{bytes} B");
    }

    let mut size = bytes as f64 / 1024.0;
    let mut unit = 0;

    while size >= 1024.0 && unit < UNITS.len() - 1 {
        size /= 1024.0;
        unit += 1;
    }

    format!("{size:.1} {}", UNITS[unit])
}

/// The path and query of an absolute URL, so content keeps working when the site moves to another domain...
pub fn site_relative(url: &str) -> &str {
    let Some((_, rest)) = url.split_once("://") else {
        return url;
    };

    rest.find('/').map_or("/", |start| &rest[start..])
}

#[cfg(test)]
mod tests {
    use super::{human_size, site_relative};

    #[test]
    fn sizes_read_like_people_write_them() {
        assert_eq!(human_size(512), "512 B");
        assert_eq!(human_size(14_540), "14.2 KB");
        assert_eq!(human_size(3 * 1024 * 1024 + 100_000), "3.1 MB");
    }

    #[test]
    fn addresses_drop_their_origin() {
        assert_eq!(site_relative("http://localhost:8000/media/a/b.png"), "/media/a/b.png");
        assert_eq!(site_relative("https://example.com"), "/");
        assert_eq!(site_relative("/media/x.png"), "/media/x.png");
    }
}
