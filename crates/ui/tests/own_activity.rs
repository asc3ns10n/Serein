use ui::MessagingUi;

#[test]
fn own_activity_panel_and_setting_render_and_clear() {
	for dark in [true, false] {
		for width in [760.0, 1120.0] {
			let ctx = egui::Context::default();
			ctx.set_theme(if dark {
				egui::ThemePreference::Dark
			} else {
				egui::ThemePreference::Light
			});
			ui::design::apply(&ctx);
			let mut state = test_support::demo_state();
			let mut view = MessagingUi::default();
			view.language = ui::i18n::Language::English;
			// The account panel shows the selected details; Registered Games names the game.
			view.own_game = Some(model::RichActivity {
				kind: 0,
				status_display_type: Some(model::StatusDisplayType::Details),
				name: "osu!".into(),
				details: Some("Map 3".into()),
				state: None,
				image: None,
				small_image: None,
				ends_at: None,
				started_at: None,
			});
			for settings in [false, true] {
				if settings {
					view.preview_settings("activity");
				}
				for enabled in [true, false] {
					view.share_game_activity = enabled;
					// Let the immediate-mode panel finish its sizing pass.
					for frame in 0..3 {
						let output = ctx.run_ui(
							egui::RawInput {
								screen_rect: Some(egui::Rect::from_min_size(
									egui::Pos2::ZERO,
									egui::vec2(width, 760.0),
								)),
								..Default::default()
							},
							|ui| {
								view.show(ui, &mut state);
							},
						);
						let text = output
							.shapes
							.iter()
							.filter_map(|shape| match &shape.shape {
								egui::Shape::Text(text) => Some(text.galley.job.text.as_str()),
								_ => None,
							})
							.collect::<Vec<_>>()
							.join("\n");
						output.drop_without_applying_deltas();
						if frame == 2 {
							if settings {
								assert_eq!(text.contains("Playing osu!"), enabled, "{text}");
								assert!(text.contains("Share game activity"), "{text}");
							} else {
								assert_eq!(text.contains("Playing Map 3"), enabled, "{text}");
								assert!(!text.contains("Playing osu!"), "{text}");
							}
						}
					}
				}
			}
		}
	}
}
