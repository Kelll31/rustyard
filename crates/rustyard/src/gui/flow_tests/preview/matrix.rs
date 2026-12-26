use super::*;

const SCALES: [(f32, &str); 2] = [(1.0, "100"), (1.5, "150")];

pub(super) fn render(run: &mut Run) -> Result<(), String> {
    #[cfg(not(windows))]
    eprintln!("Rendering 72 desktop pairs. The four setup pairs require Windows.");
    for (theme, shade) in [(ThemeChoice::Light, "light"), (ThemeChoice::Dark, "dark")] {
        for locale in [Locale::En, Locale::Ru] {
            let variant = format!("{shade}-{}", locale.code());
            for (size, width) in [(chrome::SIZE, "normal"), (chrome::MIN_SIZE, "narrow")] {
                let app = run.app(locale, theme, size);
                desktop(run, app, size, &format!("{width}-{variant}"))?;
            }
            #[cfg(windows)]
            for (scale, percent) in SCALES {
                let name = format!("setup-{variant}-{percent}");
                let state = json!({
                    "screen": "setup", "language": "system", "locale": locale.code(), "system": locale.code(),
                    "query": "", "count": 0
                });
                setup::preview(locale, |view, size| {
                    run.frame(
                        view,
                        style::theme(theme == ThemeChoice::Dark),
                        &name,
                        size,
                        scale,
                        state,
                    )
                })?;
            }
        }
    }
    Ok(())
}

fn desktop(run: &mut Run, mut app: Rustyard, size: Size, variant: &str) -> Result<(), String> {
    let capture = |run: &mut Run, app: &Rustyard, screen: &str| -> Result<(), String> {
        for (scale, percent) in SCALES {
            let name = format!("{screen}-{variant}-{percent}");
            run.capture(app, screen, &name, size, scale)?;
        }
        Ok(())
    };

    run.send(&mut app, Message::Nav(Page::Discover))?;
    capture(run, &app, "discover")?;
    run.send(&mut app, Message::Query("grep".into()))?;
    if app.found(1).0 == 0 || app.index.app("ripgrep").is_none() {
        return Err("The bundled catalog must contain ripgrep for the search and card previews".into());
    }
    capture(run, &app, "search")?;
    run.send(&mut app, Message::Query("ёжик_975999".into()))?;
    if app.found(1).0 != 0 {
        return Err("The empty search fixture unexpectedly matched a catalog entry".into());
    }
    capture(run, &app, "empty")?;
    run.send(&mut app, Message::Nav(Page::Browse))?;
    capture(run, &app, "browse")?;
    run.send(&mut app, Message::Open("ripgrep".into()))?;
    capture(run, &app, "card")?;
    run.send(&mut app, Message::Nav(Page::Settings))?;
    capture(run, &app, "settings")?;

    run.send(&mut app, Message::Nav(Page::Apps))?;
    app.receipts = vec![receipt("ripgrep", &[]), receipt("bat", &[])];
    app.pending = vec![install::Update {
        id: "ripgrep".into(),
        name: "ripgrep".into(),
        installed: "1".into(),
        latest: "2".into(),
    }];
    capture(run, &app, "updates")?;
    app.receipts.clear();
    app.pending.clear();

    run.send(&mut app, Message::Nav(Page::Discover))?;
    app.found = Some(vec![found("grep", "ripgrep", Relation::Partial, None)]);
    let plans = vec![Ok(plan("ripgrep", Format::Zip))];
    run.send(&mut app, Message::PlansReady(Vec::new(), plans, Intent::Replace, None))?;
    if !matches!(app.dialog, Some(Dialog::Install { choices: Some(_), .. })) || asked(&app) != Some("ripgrep") {
        return Err("Expected a replacement choice for ripgrep".into());
    }
    capture(run, &app, "replace")?;
    run.send(&mut app, Message::Cancel)?;
    app.found = None;

    let welcome = onboard::Walk::new();
    let at = welcome.opened_at() + Duration::from_secs(3);
    app.walk = Some(welcome);
    run.send(&mut app, Message::Tick(at))?;
    capture(run, &app, "intro")
}
