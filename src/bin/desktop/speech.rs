//! One local Windows speech session. Only a click can open the microphone.
use super::*;
use std::{
    os::windows::process::CommandExt,
    process::{Child, Command, Stdio},
    time::{Duration, Instant},
};

const LISTEN: &str = r#"
$r = New-Object System.Speech.Recognition.SpeechRecognitionEngine
try {
    $r.LoadGrammar((New-Object System.Speech.Recognition.DictationGrammar))
    $r.SetInputToDefaultAudioDevice()
    $result = $r.Recognize([TimeSpan]::FromSeconds(8))
    [Console]::Write($result.Text)
} finally { $r.Dispose() }
"#;
const READ: &str = r#"
$s = New-Object System.Speech.Synthesis.SpeechSynthesizer
try {
    $voices = @($s.GetInstalledVoices() | Where-Object { $_.Enabled })
    $s.SelectVoice($voices[[int]$env:IDEATE_SPEAKER % $voices.Count].VoiceInfo.Name)
    $s.Rate = [int]$env:IDEATE_RATE
    $s.Speak($env:IDEATE_SAY)
} finally { $s.Dispose() }
"#;

#[derive(Default)]
pub(super) struct Speech {
    feedback: Option<String>,
    running: Option<(Child, Instant, bool)>,
}

impl Drop for Speech {
    fn drop(&mut self) {
        self.stop();
    }
}

impl Speech {
    fn stop(&mut self) {
        if let Some((mut child, ..)) = self.running.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
    }

    fn begin(&mut self, read: Option<(usize, String)>) -> Result<(), String> {
        let windows = std::env::var_os("SystemRoot").ok_or("Cannot find Windows.")?;
        let mut cmd = Command::new(
            PathBuf::from(windows).join(r"System32\WindowsPowerShell\v1.0\powershell.exe"),
        );
        cmd.creation_flags(0x08000000)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null());
        let listening = read.is_none();
        let script = if let Some((speaker, text)) = read {
            cmd.env("IDEATE_SPEAKER", speaker.to_string())
                .env("IDEATE_RATE", ((speaker / 2 % 5) as i32 - 2).to_string())
                .env("IDEATE_SAY", text.chars().take(2000).collect::<String>());
            READ
        } else {
            LISTEN
        };
        // The command is fixed. A pitch is plain text and never part of the script.
        let child = cmd.args(["-NoProfile","-NonInteractive","-Command"])
            .arg(format!("$ErrorActionPreference='Stop'; [Console]::OutputEncoding=[Text.Encoding]::UTF8; Add-Type -AssemblyName System.Speech; {script}"))
            .spawn().map_err(|_| "Could not start Windows speech.")?;
        self.running = Some((child, Instant::now(), listening));
        Ok(())
    }
}

impl Desktop {
    pub(super) fn dictate_feedback(&mut self) {
        if self.speech.running.is_some() {
            self.notice = "Stop the current speech session first.".into();
            return;
        }
        self.notice = self.speech.begin(None).err().unwrap_or_default();
        self.speech.feedback = Some(self.session.current.id.clone());
    }

    pub(super) fn speech_button(&mut self, ui: &mut Ui, sheet: Option<&Sheet>) {
        if self.speech.running.is_some() {
            return;
        }
        let label = if sheet.is_some() {
            "Read pitch aloud"
        } else {
            "Dictate"
        };
        if ui
            .add(quiet(label))
            .on_hover_text("Uses installed Windows speech offline")
            .clicked()
        {
            let read = sheet.map(|s| {
                let who = s.pitcher().map(|i| s.who(i)[0].clone()).unwrap_or_default();
                let speaker = ideate::team::cast()
                    .iter()
                    .position(|c| c.id == who)
                    .unwrap_or_default();
                (speaker, format!("{}. {}", s.name(), s.notes.moment))
            });
            self.speech.feedback = None;
            self.notice = self.speech.begin(read).err().unwrap_or_default();
            ui.ctx().request_repaint();
        }
    }

    fn transcript(&mut self, words: &str) {
        let idea = match self.speech.feedback.take() {
            Some(id) if self.say.0 == id && self.session.current.id == id => &mut self.say.1,
            Some(_) => {
                self.notice = "Pitch changed. Dictation discarded.".into();
                return;
            }
            None => &mut self.kitchen.idea,
        };
        if !idea.is_empty() {
            idea.push(' ');
        }
        idea.push_str(words);
        *idea = idea.chars().take(600).collect();
    }

    pub(super) fn speech_status(&mut self, ui: &mut Ui) {
        let Some((child, start, listening)) = &mut self.speech.running else {
            return;
        };
        let listening = *listening;
        let label = if listening {
            "Stop listening"
        } else {
            "Stop reading"
        };
        if ui.button(label).clicked()
            || start.elapsed().as_secs() >= if listening { 25 } else { 180 }
        {
            self.speech.stop();
            return;
        }
        if matches!(child.try_wait(), Ok(None)) {
            ui.ctx().request_repaint_after(Duration::from_millis(120));
            return;
        }
        let (child, ..) = self.speech.running.take().unwrap();
        match child.wait_with_output() {
            Ok(out) if out.status.success() => {
                if listening {
                    let words = String::from_utf8_lossy(&out.stdout);
                    let words = words.trim_start_matches('\u{feff}').trim();
                    if words.is_empty() {
                        self.notice = "No speech heard. Try again.".into();
                    } else {
                        self.transcript(words);
                    }
                }
            }
            _ => self.notice = "Windows speech is unavailable. Check the installed speech language and audio device.".into(),
        }
    }
}

#[test]
fn feedback_is_only_inserted_into_the_original_pitch() {
    let mut app = Desktop::new(Session::new(72, Filter::default()).unwrap());
    let id = app.session.current.id.clone();
    app.say = (id.clone(), "Keep the mood.".into());
    app.speech.feedback = Some(id);
    app.transcript("Try two players.");
    assert_eq!(app.say.1, "Keep the mood. Try two players.");
    app.speech.feedback = Some("other".into());
    app.transcript("Wrong card");
    assert_eq!(app.say.1, "Keep the mood. Try two players.");
    assert!(app.kitchen.idea.is_empty());
    app.transcript("A new request");
    assert_eq!(app.kitchen.idea, "A new request");
}
