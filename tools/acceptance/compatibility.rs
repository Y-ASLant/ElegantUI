//! Appended to the settings host only by tools/rehearse_upgrade.py.
use super::*;

#[test]
fn previous_settings_and_theme_survive_an_update_and_rollback() {
    let folder = PathBuf::from(std::env::var_os("ELEGANT_UPGRADE_DATA").unwrap());
    let config_path = folder.join("settings.bin");
    let theme_path = folder.join("theme.json");
    let expected = Options {
        reminders: true,
        dark: true,
    };
    let expected_style = ThemeStyle::default()
        .with_accent(ThemeColor::rgb(0, 116, 88), ThemeColor::rgb(81, 214, 163))
        .with_radius(7)
        .with_density(Density::Compact);
    if std::env::var("ELEGANT_UPGRADE_PHASE").unwrap() == "published" {
        assert!(!config_path.exists() && !theme_path.exists());
        expected.save(&config_path).unwrap();
        fs::write(&theme_path, serde_json::to_vec(&expected_style).unwrap()).unwrap();
    }

    let settings = Options::load(&config_path).unwrap();
    let style: ThemeStyle = serde_json::from_slice(&fs::read(&theme_path).unwrap()).unwrap();
    assert_eq!(settings, expected);
    assert_eq!(style, expected_style);
    let mut app = kit::TestAppContext::single();
    app.update(ui::init);
    let (view, cx) =
        app.add_window_view(|w, cx| Settings::new(config_path.clone(), settings, w, cx));
    cx.update(|w, cx| {
        style.apply(ThemeMode::Dark, w, cx);
        w.draw(cx).clear(cx);
        assert!(Palette::current(cx).dark);
        assert_eq!(ThemeStyle::current().radius, 7);
        assert_eq!(ThemeStyle::current().density, Density::Compact);
        view.update(cx, |s, _| {
            assert_eq!(s.draft, settings);
            s.save();
            assert!(s.problem.is_none());
        });
        w.remove_window();
    });
    fs::write(&theme_path, serde_json::to_vec(&style).unwrap()).unwrap();
    assert_eq!(Options::load(&config_path).unwrap(), expected);
}
