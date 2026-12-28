fn support_url(page: &str) -> Result<&'static str, String> {
    match page {
        "releases" => Ok("https://distro-migrator.vercel.app/downloads"),
        "guides" => Ok("https://distro-migrator.vercel.app/docs"),
        "community" => Ok("https://distro-migrator.vercel.app/forum"),
        _ => Err("Unknown support page".into()),
    }
}

#[tauri::command]
pub fn open_support_page(page: String) -> Result<(), String> {
    open::that(support_url(&page)?).map_err(|error| error.to_string())
}

#[cfg(test)]
mod tests {
    use super::support_url;

    #[test]
    fn opens_only_known_dashboard_pages() {
        for (page, path) in [
            ("releases", "downloads"),
            ("guides", "docs"),
            ("community", "forum"),
        ] {
            assert_eq!(
                support_url(page).unwrap(),
                format!("https://distro-migrator.vercel.app/{path}")
            );
        }
        for input in [
            "https://example.com",
            "file:///tmp/backup",
            "../../etc/passwd",
            "",
        ] {
            assert!(support_url(input).is_err());
        }
    }
}
