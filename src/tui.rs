//! Keyboard-only review. The terminal's own palette supplies the foreground and background.
use crossterm::{
    cursor::{Hide, MoveTo, Show},
    event::{self, Event, KeyCode, KeyEvent, KeyModifiers},
    execute, queue,
    style::{Attribute, Print, SetAttribute},
    terminal::{self, Clear, ClearType, EnterAlternateScreen, LeaveAlternateScreen},
};
use std::io::{self, IsTerminal, Write};

use crate::{Card, Session};

const PAGES: [&str; 6] = ["pitch", "details", "team", "questions", "rounds", "lab"];

#[derive(Default)]
struct View {
    collection: bool,
    editing: bool,
    query: String,
    selected: usize,
    scroll: usize,
    status: String,
    page: usize,
    revision: usize,
    read_only: bool,
    notes: Option<serde_json::Value>,
    angle: usize,
}

fn matches_query(card: &Card, query: &str) -> bool {
    query.is_empty()
        || [
            &card.title,
            &card.premise,
            &card.user,
            &card.language,
            &card.platform,
            &card.route.id,
            &card.tone,
            &card.id,
        ]
        .iter()
        .any(|text| text.to_lowercase().contains(query))
}

impl View {
    fn matches(&self, session: &Session) -> Vec<usize> {
        let query = self.query.to_lowercase();
        session
            .saved
            .iter()
            .enumerate()
            .filter_map(|(i, card)| matches_query(card, &query).then_some(i))
            .collect()
    }

    fn key(&mut self, session: &mut Session, key: KeyEvent) -> bool {
        use KeyCode::*;
        if !key.is_press() {
            return true;
        }
        if key.modifiers.contains(KeyModifiers::CONTROL) {
            return key.code != Char('c');
        }
        if key.modifiers.contains(KeyModifiers::ALT) {
            return true;
        }
        self.status.clear();
        if self.editing {
            match key.code {
                Esc => {
                    self.query.clear();
                    self.editing = false;
                }
                Enter => self.editing = false,
                Backspace => {
                    self.query.pop();
                }
                Char(c) if !c.is_control() && self.query.len() < 128 => self.query.push(c),
                _ => return true,
            }
            self.selected = 0;
            self.scroll = 0;
            return true;
        }
        let code = match key.code {
            Char(c) => Char(c.to_ascii_lowercase()),
            k => k,
        };
        if self.read_only
            && !matches!(
                code,
                Char('q' | '1'..='6' | 'a' | '[' | ']') | PageDown | PageUp | Home
            )
        {
            return true;
        }
        let result = match code {
            Char('q') => return false,
            Char(n @ '1'..='6') => {
                self.page = (n as u8 - b'1') as usize;
                self.revision = 0;
                self.scroll = 0;
                return true;
            }
            Char(key @ ('[' | ']')) if PAGES[self.page] == "rounds" => {
                self.revision = if key == '[' {
                    self.revision.saturating_sub(1)
                } else {
                    self.revision.saturating_add(1)
                };
                self.scroll = 0;
                return true;
            }
            Char('a') if !self.collection => {
                let card = &session.current;
                if !card.concepts().is_empty()
                    && self.notes.is_none()
                    && session.preview(card).is_none()
                {
                    self.angle = (self.angle + 1) % if card.filter.die == "d20" { 20 } else { 6 };
                    self.page = 0;
                    self.scroll = 0;
                } else {
                    self.status = "Angles are for raw combinations.".into();
                }
                return true;
            }
            PageDown => {
                self.scroll = self.scroll.saturating_add(1);
                return true;
            }
            PageUp => {
                self.scroll = self.scroll.saturating_sub(1);
                return true;
            }
            Home => {
                self.scroll = 0;
                return true;
            }
            Tab | BackTab => {
                self.collection = !self.collection;
                Ok("")
            }
            Char('/') => {
                self.collection = true;
                self.editing = true;
                Ok("")
            }
            Esc if self.collection => {
                if self.query.is_empty() {
                    self.collection = false
                } else {
                    self.query.clear();
                    self.selected = 0
                }
                Ok("")
            }
            Up | Left if self.collection => {
                self.selected = self.selected.saturating_sub(1);
                Ok("")
            }
            Down | Right if self.collection => {
                self.selected =
                    (self.selected + 1).min(self.matches(session).len().saturating_sub(1));
                Ok("")
            }
            Char('u') => session.undo().map(|_| "Undone"),
            Char('m') if !self.collection => {
                let before = session.current.clone();
                session
                    .more()
                    .map(|_| crate::relation(&before, &session.current))
            }
            Char('k') | Enter if !self.collection => session.decide(true).map(|_| "Kept"),
            Char('x') | Delete if self.collection => {
                match self.matches(session).get(self.selected) {
                    Some(&index) => session.remove(index).map(|_| "Deleted"),
                    None => Err("No matching card".into()),
                }
            }
            Char('x') | Delete => session.decide(false).map(|_| "Deleted"),
            _ => return true,
        };
        self.page = 0;
        self.angle = 0;
        self.status = match result {
            Ok(s) => s.to_owned(),
            Err(e) => e,
        };
        self.scroll = 0;
        if self.collection {
            self.selected = self
                .selected
                .min(self.matches(session).len().saturating_sub(1));
        }
        true
    }

    fn frame(&mut self, session: &Session, width: u16, height: u16) -> Vec<String> {
        let w = usize::from(width.saturating_sub(1)).min(100);
        let h = usize::from(height);
        if w < 24 || h < 8 {
            return vec![clip("Q Quit | Resize window", w)]
                .into_iter()
                .take(h)
                .collect();
        }
        let mut lines = Vec::new();
        let mut body = Vec::new();
        let card = if self.collection {
            let found = self.matches(session);
            self.selected = self.selected.min(found.len().saturating_sub(1));
            let position = if found.is_empty() {
                0
            } else {
                self.selected + 1
            };
            lines.push(format!(
                "Collection   {position}/{}   {} kept",
                found.len(),
                session.saved.len()
            ));
            if self.editing || !self.query.is_empty() {
                let suffix = if self.editing { "_" } else { "" };
                let start = self.query.chars().count().saturating_sub(w - 9);
                lines.push(format!(
                    "Search  {}{suffix}",
                    self.query.chars().skip(start).collect::<String>()
                ));
            }
            found.get(self.selected).map(|&index| &session.saved[index])
        } else {
            lines.push(if self.read_only {
                "Pitch review   Read only".into()
            } else {
                format!("Discover   {} kept", session.saved.len())
            });
            Some(&session.current)
        };
        let mut debates = 0;
        if let Some(c) = card {
            let mark = if c.shiny { "[Shiny] " } else { "" };
            let preview = self.notes.is_none().then(|| session.preview(c)).flatten();
            let saved = self.notes.as_ref().or(preview.as_ref());
            let entries = crate::pitch::rounds(c, saved);
            debates = entries.len();
            let page = PAGES[self.page];
            let text = if page == "pitch" {
                let pitch = crate::pitch::Pitch::new(c, saved, self.angle)
                    .or_else(|_| crate::pitch::Pitch::new(c, None, self.angle));
                pitch.map(|p| p.render(false))
            } else if page == "rounds" && debates > 0 {
                self.revision = self.revision.min(debates - 1);
                Ok(crate::pitch::revision(entries[self.revision]))
            } else {
                crate::pitch::section(c, saved, page)
            };
            for line in format!("{mark}{}", text.unwrap_or_else(|e| e)).lines() {
                if line.is_empty() && h >= 20 {
                    body.push(String::new());
                } else {
                    wrap(&mut body, line, w);
                }
            }
        } else {
            wrap(
                &mut body,
                if session.saved.is_empty() {
                    "No kept ideas yet. Tab to Discover, then K to keep one."
                } else {
                    "No matches. Esc clears the search."
                },
                w,
            );
        }
        let help = if self.read_only {
            "PgUp/Dn  Q Quit"
        } else if self.editing {
            "Enter apply   Esc clear"
        } else if self.collection {
            "Arrows browse  / Search  X Delete  U Undo  Tab Discover  PgUp/Dn  Q Quit"
        } else {
            "K Keep  X Delete  U Undo  M More like this  Tab Collection  PgUp/Dn  Q Quit"
        };
        let mut footer = Vec::new();
        if debates > 0 && PAGES[self.page] == "rounds" {
            let keys = if w >= 34 { "[ Prev  ] Next " } else { "[ ]" };
            wrap(
                &mut footer,
                &format!("{keys} Revision {}/{debates}", self.revision + 1),
                w,
            );
        }
        wrap(&mut footer, help, w);
        if !self.editing {
            if debates > 0 {
                let tabs = if w >= 50 {
                    "1 Pitch  2 Details  3 Team  4 Questions  5 Rounds  6 Lab"
                } else {
                    "1-4 Views  5 Rounds  6 Lab"
                };
                wrap(&mut footer, tabs, w);
            } else if w >= 62 && h >= 13 {
                wrap(
                    &mut footer,
                    "1 Pitch  2 Details  3 Team  4 Questions  6 Lab  A Angle (raw)",
                    w,
                );
            } else if h >= 12 {
                wrap(&mut footer, "1-4 Views  6 Lab  A Angle", w);
            }
        }
        footer.truncate(h.saturating_sub(lines.len() + 2));
        let available = h - lines.len() - footer.len() - 1;
        self.scroll = self.scroll.min(body.len().saturating_sub(available));
        let end = (self.scroll + available).min(body.len());
        lines.extend_from_slice(&body[self.scroll..end]);
        lines.resize(h - footer.len() - 1, String::new());
        let mut status = self.status.clone();
        if body.len() > available {
            status = format!("{end}/{}  {status}", body.len());
        }
        lines.push(status);
        lines.extend(footer);
        lines.into_iter().map(|s| clip(&s, w)).collect()
    }
}

// Preserve terminal safety even for imported text. Reserve two cells for non-ASCII.
fn cells(c: char) -> usize {
    if c.is_ascii() { 1 } else { 2 }
}
fn clip(text: &str, width: usize) -> String {
    let mut used = 0;
    text.chars()
        .filter(|c| !c.is_control())
        .take_while(|&c| {
            used += cells(c);
            used <= width
        })
        .collect()
}

fn wrap(lines: &mut Vec<String>, text: &str, width: usize) {
    let mut line = String::new();
    let mut used = 0;
    for word in text.split_whitespace() {
        let size = word.chars().map(cells).sum::<usize>();
        if used > 0 {
            if used + 1 + size > width {
                lines.push(std::mem::take(&mut line));
                used = 0;
            } else {
                line.push(' ');
                used += 1;
            }
        }
        for c in word.chars().filter(|c| !c.is_control()) {
            if used + cells(c) > width {
                lines.push(std::mem::take(&mut line));
                used = 0;
            }
            line.push(c);
            used += cells(c);
        }
    }
    if !line.is_empty() {
        lines.push(line)
    }
}

fn paint(mut out: impl Write, lines: &[String]) -> io::Result<()> {
    queue!(out, Clear(ClearType::All))?;
    for (row, text) in lines.iter().enumerate() {
        queue!(out, MoveTo(0, row as u16))?;
        if row == 0 {
            queue!(out, SetAttribute(Attribute::Bold))?;
        }
        queue!(out, Print(text))?;
        if row == 0 {
            queue!(out, SetAttribute(Attribute::Reset))?;
        }
    }
    out.flush()
}

struct Restore;
impl Drop for Restore {
    fn drop(&mut self) {
        // A failed reset must not prevent the remaining restoration attempts.
        let _ = execute!(io::stdout(), SetAttribute(Attribute::Reset));
        let _ = execute!(io::stdout(), Show);
        let _ = execute!(io::stdout(), LeaveAlternateScreen);
        let _ = terminal::disable_raw_mode();
    }
}

pub fn run(session: Session) -> Result<(), String> {
    launch(session, View::default())
}

pub(crate) fn pitch(
    card: &Card,
    notes: Option<serde_json::Value>,
    view: &str,
) -> Result<String, String> {
    crate::pitch::Pitch::new(card, notes.as_ref(), 0)?;
    let view = if view.is_empty() { "pitch" } else { view };
    let page = PAGES
        .iter()
        .position(|&name| name == view)
        .ok_or("Choose pitch, details, team, questions, rounds or lab.")?;
    let mut session = Session::new(0, Default::default())?;
    session.current = card.clone();
    launch(
        session,
        View {
            read_only: true,
            notes,
            page,
            ..Default::default()
        },
    )?;
    Ok(String::new())
}

fn launch(session: Session, view: View) -> Result<(), String> {
    let mut out = io::stdout();
    if !io::stdin().is_terminal() || !out.is_terminal() {
        return Err("Review needs an interactive terminal. Use roll for piped output.".into());
    }
    terminal::enable_raw_mode().map_err(|e| e.to_string())?;
    let _restore = Restore;
    execute!(out, EnterAlternateScreen, Hide).map_err(|e| e.to_string())?;
    review(session, view, out, terminal::size, event::read).map_err(|e| e.to_string())
}

fn review(
    mut session: Session,
    mut view: View,
    mut out: impl Write,
    mut size: impl FnMut() -> io::Result<(u16, u16)>,
    mut read: impl FnMut() -> io::Result<Event>,
) -> io::Result<()> {
    loop {
        let (w, h) = size()?;
        paint(&mut out, &view.frame(&session, w, h))?;
        loop {
            match read()? {
                Event::Resize(..) => break,
                Event::Key(key) if key.is_press() => {
                    // Do not let a hidden card be deleted in a tiny window.
                    if w < 25 || h < 8 {
                        if matches!(key.code, KeyCode::Char('q' | 'Q'))
                            || (key.code == KeyCode::Char('c')
                                && key.modifiers.contains(KeyModifiers::CONTROL))
                        {
                            return Ok(());
                        }
                        continue;
                    }
                    if !view.key(&mut session, key) {
                        return Ok(());
                    }
                    break;
                }
                _ => {}
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use KeyCode::*;
    fn session() -> Session {
        Session::new(23, crate::Filter::default()).unwrap()
    }
    fn press(view: &mut View, s: &mut Session, code: KeyCode) -> bool {
        view.key(s, KeyEvent::new(code, KeyModifiers::NONE))
    }

    #[test]
    fn resize_blocks_hidden_actions_and_io_errors_propagate() {
        let key = |c| Event::Key(KeyEvent::new(Char(c), KeyModifiers::NONE));
        let mut events = [key('k'), Event::Resize(80, 24), key('k'), key('q')].into_iter();
        let mut sizes = [(8, 4), (80, 24), (80, 24)].into_iter();
        let mut bytes = Vec::new();
        review(
            session(),
            View::default(),
            &mut bytes,
            || Ok(sizes.next().unwrap()),
            || Ok(events.next().unwrap()),
        )
        .unwrap();
        let screen = String::from_utf8(bytes).unwrap();
        assert!(screen.contains("1 kept"));
        assert!(!screen.contains("2 kept"));
        review(
            session(),
            View::default(),
            io::sink(),
            || Ok((5, 5)),
            || Ok(key('q')),
        )
        .unwrap();
        assert!(
            review(
                session(),
                View::default(),
                io::sink(),
                || Ok((80, 24)),
                || Err(io::Error::other("disconnected"))
            )
            .is_err()
        );
    }

    #[test]
    fn keep_delete_undo_and_filter() {
        let mut s = session();
        let mut v = View::default();
        press(&mut v, &mut s, Char('k'));
        press(&mut v, &mut s, Enter);
        assert_eq!(s.saved.len(), 2);
        s.saved[1].title = "ZZZXYZ".into();
        for code in [
            Tab,
            Down,
            Up,
            Char('/'),
            Char('z'),
            Char('z'),
            Char('z'),
            Char('q'),
            Backspace,
            Enter,
        ] {
            assert!(press(&mut v, &mut s, code));
        }
        assert!(v.frame(&s, 80, 25).join("\n").contains("ZZZXYZ"));
        press(&mut v, &mut s, Delete);
        assert_eq!(s.saved.len(), 1);
        assert!(v.matches(&s).is_empty());
        assert!(v.frame(&s, 80, 25).join("\n").contains("No matches"));
        press(&mut v, &mut s, Delete);
        assert!(v.status.contains("No matching"));
        press(&mut v, &mut s, Char('u'));
        assert_eq!(s.saved.len(), 2);
        press(&mut v, &mut s, Esc);
        assert!(v.query.is_empty());
        press(&mut v, &mut s, Esc);
        assert!(!v.collection);
        for key in [Char('x'), Char('m'), Char('/'), Esc] {
            press(&mut v, &mut s, key);
        }
        assert!(!v.editing);
    }

    #[test]
    fn lab_view_keeps_the_raw_card() {
        let mut s = Session::new(
            123,
            crate::Filter {
                family: "grid".into(),
                kind: "game".into(),
                platform: "c64".into(),
                ..Default::default()
            },
        )
        .unwrap();
        let original = s.current.clone();
        let mut view = View {
            read_only: true,
            ..Default::default()
        };
        press(&mut view, &mut s, Char('6'));
        let screen = view.frame(&s, 100, 32).join(" ");
        assert!(
            screen.contains(&original.lab("auto").unwrap().directions[0].name),
            "{screen}"
        );
        press(&mut view, &mut s, Char('1'));
        assert_eq!(view.page, 0);
        assert_eq!(original, s.current);
    }

    #[test]
    fn read_only_pitch_uses_the_supplied_draft() {
        let mut s = session();
        let data = serde_json::json!({"parent":s.current.id,"notes":{"name":"Cabin","moment":"Wait for night","full":"Hide","example":"One light","hook":"Night","next":"Try","scene":"Moon","risk":"Glare"}});
        let mut v = View {
            read_only: true,
            notes: Some(data),
            ..Default::default()
        };
        assert!(v.frame(&s, 80, 24).join(" ").contains("Cabin"));
        for key in ['k', 'x', 'm', '4'] {
            press(&mut v, &mut s, Char(key));
        }
        assert!(s.saved.is_empty());
        let questions = v.frame(&s, 80, 24).join(" ");
        assert!(questions.contains("Glare"));
        assert!(!questions.contains("5 Rounds"));
    }

    #[test]
    fn review_one_revision_at_a_time_and_return_to_the_pitch() {
        let mut s = session();
        let mut v = View {
            read_only: true,
            notes: Some(serde_json::json!({
                "parent":s.current.id,
                "notes":crate::fidelity::Notes { name:"Cabin".into(), moment:"Look up.".into(), ..Default::default() },
                "workshop":{"verdict":{"rounds":[
                    {"round":1,"name":"Bea","title":"North","after":"Look north."},
                    {"round":1,"name":"Hem","title":"South","after":"Look south."},
                    {"round":6,"name":"Bea","title":"Stars","after":"Look up."}
                ]}}
            })),
            ..Default::default()
        };
        for w in [28, 80] {
            let pitch = v.frame(&s, w, 24).join("\n");
            assert!(pitch.contains("5 Rounds"));
            assert!(!pitch.contains("Look north."));
        }
        for (key, position, text) in [
            ('5', "1/3", "Look north."),
            ('[', "1/3", "Look north."),
            (']', "2/3", "Look south."),
            (']', "3/3", "Round 6"),
            (']', "3/3", "Round 6"),
            ('[', "2/3", "Look south."),
        ] {
            assert!(press(&mut v, &mut s, Char(key)));
            let frame = v.frame(&s, 80, 24).join("\n");
            assert!(frame.contains(&format!("Revision {position}")));
            assert!(frame.contains(text));
        }
        press(&mut v, &mut s, Char('1'));
        let pitch = v.frame(&s, 80, 24).join("\n");
        assert!(pitch.contains("Cabin") && !pitch.contains("Look south."));
    }

    #[test]
    fn views_and_angles_keep_the_receipt() {
        let mut s = session();
        let original = s.current.clone();
        let mut v = View::default();
        let first = v.frame(&s, 80, 24);
        press(&mut v, &mut s, Char('a'));
        assert_ne!(first, v.frame(&s, 80, 24));
        for key in ['2', '3', '4', '1'] {
            press(&mut v, &mut s, Char(key));
            assert_eq!(v.frame(&s, 80, 24).len(), 24);
        }
        assert_eq!(s.current, original);
    }

    #[test]
    fn adaptive_rendering_and_search() {
        let mut s = session();
        let mut v = View::default();
        s.current.title = "a".repeat(200);
        s.current.shiny = true;
        for width in 0..=120 {
            for height in [0, 1, 7, 8, 10, 24, 60] {
                let lines = v.frame(&s, width, height);
                assert!(lines.len() <= height as usize);
                assert!(
                    lines
                        .iter()
                        .all(|l| l.chars().map(cells).sum::<usize>() <= width as usize)
                );
            }
        }
        press(&mut v, &mut s, PageDown);
        let lines = v.frame(&s, 32, 9);
        assert!(v.scroll > 0);
        let mut output = Vec::new();
        paint(&mut output, &lines).unwrap();
        assert!(!output.is_empty());
        for key in [PageUp, Home, Tab, Char('/'), Char('x')] {
            press(&mut v, &mut s, key);
        }
        assert!(v.frame(&s, 25, 8).join("\n").contains("Search"));
        assert!(v.frame(&s, 80, 25).join("\n").contains("No kept"));
        assert_eq!(clip("a\u{1b}\r\nb", 2), "ab");
        assert_eq!(clip("a界", 2), "a");
    }

    #[test]
    fn ignore_releases_and_exit_cleanly() {
        let mut s = session();
        let mut v = View::default();
        let release =
            KeyEvent::new_with_kind(Char('k'), KeyModifiers::NONE, event::KeyEventKind::Release);
        assert!(v.key(&mut s, release));
        assert!(s.saved.is_empty());
        assert!(!press(&mut v, &mut s, Char('q')));
        assert!(!v.key(&mut s, KeyEvent::new(Char('c'), KeyModifiers::CONTROL)));
    }
}
