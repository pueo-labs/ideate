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

#[derive(Default)]
struct View {
    collection: bool,
    editing: bool,
    query: String,
    selected: usize,
    scroll: usize,
    status: String,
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
        let result = match code {
            Char('q') => return false,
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
            lines.push(format!("Discover   {} kept", session.saved.len()));
            Some(&session.current)
        };
        if let Some(c) = card {
            let mark = if c.shiny { "[Shiny] " } else { "" };
            for (index, block) in [
                format!("{mark}{}  /  {}", c.title, c.tone),
                c.concept().0.to_owned(),
                if c.user.is_empty() {
                    String::new()
                } else {
                    format!("For   {}", c.user)
                },
                if c.why.is_empty() {
                    c.lens.clone()
                } else {
                    format!("Why   {}", c.why)
                },
                c.concept()
                    .1
                    .map(|twist| {
                        if c.is_seed() {
                            twist.to_owned()
                        } else {
                            format!("Twist   {twist}")
                        }
                    })
                    .unwrap_or_default(),
                format!("Try   {}", c.spark()),
                format!("Test  {}", c.test),
                format!(
                    "Build   {}  /  {}  /  {}",
                    c.language, c.platform, c.route.id
                ),
                c.start.clone(),
                if c.why.is_empty() {
                    String::new()
                } else {
                    c.lens.clone()
                },
                format!("Requires   {}", c.route.requires.join(" ")),
                format!("Limits   {}", c.route.limits.join(" ")),
                format!("Verify   {}", c.route.test),
                c.route.sources.join(" "),
            ]
            .into_iter()
            .enumerate()
            {
                if h >= 20 && matches!(index, 1 | 2 | 6 | 8) {
                    body.push(String::new());
                }
                wrap(&mut body, &block, w);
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
        let help = if self.editing {
            "Enter apply   Esc clear"
        } else if self.collection {
            "Arrows browse  / Search  X Delete  U Undo  Tab Discover  PgUp/Dn  Q Quit"
        } else {
            "K Keep  X Delete  U Undo  M More like this  Tab Collection  PgUp/Dn  Q Quit"
        };
        let mut footer = Vec::new();
        wrap(&mut footer, help, w);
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
    let mut out = io::stdout();
    if !io::stdin().is_terminal() || !out.is_terminal() {
        return Err("Review needs an interactive terminal. Use roll for piped output.".into());
    }
    terminal::enable_raw_mode().map_err(|e| e.to_string())?;
    let _restore = Restore;
    execute!(out, EnterAlternateScreen, Hide).map_err(|e| e.to_string())?;
    review(session, out, terminal::size, event::read).map_err(|e| e.to_string())
}

fn review(
    mut session: Session,
    mut out: impl Write,
    mut size: impl FnMut() -> io::Result<(u16, u16)>,
    mut read: impl FnMut() -> io::Result<Event>,
) -> io::Result<()> {
    let mut view = View::default();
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
            &mut bytes,
            || Ok(sizes.next().unwrap()),
            || Ok(events.next().unwrap()),
        )
        .unwrap();
        let screen = String::from_utf8(bytes).unwrap();
        assert!(screen.contains("1 kept"));
        assert!(!screen.contains("2 kept"));
        review(session(), io::sink(), || Ok((5, 5)), || Ok(key('q'))).unwrap();
        assert!(
            review(
                session(),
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
