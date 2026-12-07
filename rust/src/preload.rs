use std::collections::BTreeSet;
use std::path::Path;
use std::{fs, io};

use laravel::config::Section;
use laravel::console::{Console, command};
use laravel::container::Inject;
use regex::Regex;

use crate::{IconConfig, IconRenderer};

/// Directories that hold dependencies and build output rather than the application's templates.
const SKIPPED_DIRECTORIES: [&str; 2] = ["node_modules", "target"];

/// Download the icons that your templates use.
#[command("icons:preload")]
pub(crate) async fn preload_icons(
    console: &mut Console,
    config: Section<IconConfig>,
    renderer: Inject<IconRenderer>,
) -> laravel::Result<()> {
    console.info("Looking for icons to preload in your templates...");

    let pattern = icon_pattern(&config.name)?;
    let mut icons = BTreeSet::new();
    find_icons(&laravel::config().app.base_path, &pattern, &mut icons)?;

    for icon in icons {
        console.info(format!("Preloading {icon}..."));

        if renderer.render(&icon).await?.is_none() {
            console.warn(format!("The icon {icon} couldn't be found."));
        }
    }

    Ok(())
}

/// Matches calls whose name is a whole string literal. Names that a template computes can't be
/// known without rendering it.
fn icon_pattern(function: &str) -> laravel::Result<Regex> {
    let function = regex::escape(function);

    Ok(Regex::new(&format!(
        r#"\b{function}\(\s*(?:"([^"]+)"|'([^']+)')\s*[,)]"#
    ))?)
}

fn find_icons(directory: &Path, pattern: &Regex, icons: &mut BTreeSet<String>) -> io::Result<()> {
    for entry in fs::read_dir(directory)? {
        let entry = entry?;
        let path = entry.path();
        let name = entry.file_name();
        let name = name.to_string_lossy();
        let kind = entry.file_type()?;

        if kind.is_dir() {
            if !name.starts_with('.') && !SKIPPED_DIRECTORIES.contains(&&*name) {
                find_icons(&path, pattern, icons)?;
            }
        } else if kind.is_file()
            && path
                .extension()
                .is_some_and(|extension| extension == "html")
        {
            let template = fs::read(&path)?;
            let template = String::from_utf8_lossy(&template);
            let names = pattern
                .captures_iter(&template)
                .filter_map(|call| call.get(1).or_else(|| call.get(2)))
                .map(|name| name.as_str().to_owned());
            icons.extend(names);
        }
    }

    Ok(())
}
