use mitos_plugin::{Arg, PickerAction, PickerItem, Plugin};
use serde::Deserialize;

#[derive(Deserialize)]
struct Item {
    iid: u64,
    title: String,
    web_url: String,
    description: Option<String>,
    author: Option<Author>,
}
#[derive(Deserialize)]
struct Author {
    username: String,
}

fn setup(editor: &mut Plugin) {
    for (name, kind, title, prefix) in [
        ("issues", "issue", "GitLab issues", "#"),
        ("merge-requests", "mr", "GitLab merge requests", "!"),
    ] {
        editor
            .command(name, &format!("Browse {title}"), move |ctx, args| {
                let mut argv = vec!["glab", kind, "list", "--output=json", "--per-page=30"];
                if let Some(repo) = args.get("project") {
                    if !repo.split('/').all(|part| {
                        !matches!(part, "" | "." | "..")
                            && part
                                .bytes()
                                .all(|b| b.is_ascii_alphanumeric() || b"-_.".contains(&b))
                    }) || !repo.contains('/')
                        || repo.starts_with('-')
                    {
                        return Err("Use a GitLab project path such as group/project".into());
                    }
                    argv.extend(["--repo", repo]);
                }
                let out = ctx.process().run(&argv)?;
                if out.exit_code != Some(0) {
                    return Err(
                        "Cannot list GitLab items. Check glab auth status and the project path."
                            .into(),
                    );
                }
                let rows: Vec<Item> = serde_json::from_str(&out.stdout)
                    .map_err(|e| format!("Cannot read glab output: {e}"))?;
                if rows.is_empty() {
                    return ctx.ui().message(&format!("No open {title}"));
                }
                ctx.ui().pick(
                    title,
                    rows.into_iter().take(30).map(|row| {
                        let summary: String = row
                            .title
                            .chars()
                            .filter(|c| !c.is_control())
                            .take(140)
                            .collect();
                        let author = row
                            .author
                            .map(|a| format!(" @{}", a.username))
                            .unwrap_or_default();
                        let label = format!("{prefix}{} {summary}{author}", row.iid);
                        let body: String = row
                            .description
                            .unwrap_or_default()
                            .chars()
                            .filter(|c| !c.is_control() || matches!(c, '\n' | '\t'))
                            .take(1200)
                            .collect();
                        (
                            PickerItem::new(row.iid.to_string(), &label)
                                .preview(format!("{label}\n\n{body}")),
                            PickerAction::OpenUrl(row.web_url),
                        )
                    }),
                )
            })
            .optional(Arg::new("project"));
    }
}
mitos_plugin::export!(setup);
