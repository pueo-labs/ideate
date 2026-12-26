//! The user's harness reviews public work. The app only receives a proposed profile.
use super::*;

#[derive(Default)]
pub(super) struct Suggestion {
    raw: String,
    restrict: bool,
    status: String,
}

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Profile {
    team: [String; 4],
    interests: String,
    #[serde(default)]
    language: String,
    #[serde(default)]
    platform: String,
}

fn review(
    raw: &str,
    roster: &ideate::team::Roster,
) -> Result<(Profile, Vec<ideate::team::Character>), String> {
    let p: Profile =
        serde_json::from_str(raw).map_err(|_| "Paste only the profile JSON from the skill.")?;
    if p.interests.trim().is_empty()
        || p.interests.chars().count() > 300
        || p.interests.chars().any(char::is_control)
    {
        return Err("Describe your interests in one line up to 300 characters.".into());
    }
    if p.team
        .iter()
        .any(|id| id.contains(',') || id.trim().is_empty())
    {
        return Err("Choose four distinct writers.".into());
    }
    let team = roster.pick(&p.team.join(","))?;
    Ok((p, team))
}

impl Desktop {
    pub(super) fn profile_settings(&mut self, ui: &mut Ui) {
        ui.collapsing("Personalize from public repos", |ui| self.profile_form(ui));
    }
    fn profile_form(&mut self, ui: &mut Ui) {
        ui.label("Ask your agent to review a public GitHub profile or repository you choose. Ideate only sees the suggestion you paste here.");
        if ui.button("Copy profile request").clicked() {
            ui.ctx().copy_text("Use the Ideate skill's public project review at https://github.com/pueo-labs/ideate/blob/main/skills/ideate/SKILL.md. Ask which public profile or repos to read. Suggest four writers, interests and optional filters with evidence. Give me profile JSON to review. Do not change files or settings.".into());
            self.suggestion.status = "Request copied".into();
        }
        if let Some(file) = self
            .settings
            .as_ref()
            .map(|p| p.with_file_name("profile-suggestion.json"))
            .filter(|f| f.is_file())
            && ui.button("Review local suggestion").clicked()
        {
            match read_bounded(&file, 4096)
                .and_then(|bytes| String::from_utf8(bytes).map_err(|e| e.to_string()))
            {
                Ok(raw) => {
                    self.suggestion = Suggestion {
                        raw,
                        ..Default::default()
                    }
                }
                Err(e) => self.suggestion.status = e,
            }
        }
        let label = ui.label("Suggested profile");
        if ui
            .add(
                egui::TextEdit::multiline(&mut self.suggestion.raw)
                    .char_limit(1200)
                    .desired_rows(3),
            )
            .labelled_by(label.id)
            .changed()
        {
            self.suggestion.restrict = false;
            self.suggestion.status.clear();
        }
        if !self.suggestion.raw.is_empty() {
            match review(&self.suggestion.raw, &self.cast.roster) {
                Err(e) => {
                    ui.weak(e);
                }
                Ok((profile, team)) => {
                    ui.strong(
                        team.iter()
                            .map(|c| c.name.as_str())
                            .collect::<Vec<_>>()
                            .join(", "),
                    );
                    ui.label(&profile.interests);
                    let stack = [profile.language.as_str(), profile.platform.as_str()]
                        .into_iter()
                        .filter(|v| !v.is_empty())
                        .collect::<Vec<_>>()
                        .join(" / ");
                    if !stack.is_empty() {
                        ui.checkbox(
                            &mut self.suggestion.restrict,
                            format!("Limit new ideas to {stack}"),
                        );
                    }
                    ui.weak("Replaces your team and interests. Leave the box unchecked to keep existing filters.");
                    if ui.button("Apply profile").clicked() {
                        let apply = || -> Result<(), String> {
                            if self.suggestion.restrict {
                                let mut filter = self.target();
                                filter.language = profile.language;
                                filter.platform = profile.platform;
                                self.session.configure(self.personalized(filter))?;
                                self.aim = None;
                            }
                            self.cast.sit(team)?;
                            self.seat_team();
                            self.local.likes = profile.interests;
                            self.save_look();
                            Ok(())
                        };
                        self.suggestion.status = match apply() {
                            Ok(()) => "Profile applied".into(),
                            Err(e) => e,
                        };
                    }
                }
            }
        }
        ui.label(&self.suggestion.status);
    }
}

#[test]
fn review_is_only_a_suggestion() {
    let roster = ideate::team::Roster::default();
    let sample = r#"{"team":["Hush","Bea","Pulse","Hem"],"interests":"HTML5 music games","language":"javascript","platform":"web"}"#;
    let (p, team) = review(sample, &roster).unwrap();
    assert_eq!(team[2].id, "echo");
    assert!(
        ideate::Deck::new(
            Filter {
                language: p.language,
                platform: p.platform,
                ..Default::default()
            },
            42
        )
        .is_ok()
    );
    assert!(review(&sample.replace("Hush", "Bea"), &roster).is_err());
    assert!(review(&sample.replace("language", "command"), &roster).is_err());
}
