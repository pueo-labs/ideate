//! Immutable, resumable offline search. Each completed chunk contains original CLI cards.
use crate::{Card, Deck, Filter};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs::{self, File},
    io::{self, Read, Write},
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
};

const CHUNK: usize = 100;
const LIMIT: u64 = 4 * 1024 * 1024;
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Manifest {
    schema: u32,
    seed: u64,
    filter: Filter,
    count: usize,
    top: usize,
    catalog: String,
    engine: String,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Summary {
    attempts: usize,
    distinct: usize,
    requested: usize,
    selected: usize,
    shortfall: usize,
    finalists: Vec<String>,
    index: String,
}

fn err(e: impl std::fmt::Display) -> String {
    format!("Batch: {e}")
}
fn bounds(count: usize, top: usize) -> Result<(), String> {
    if !(1..=10000).contains(&count) || !(1..=100).contains(&top) {
        return Err("Batch count must be 1..10000 and top must be 1..100".into());
    }
    Ok(())
}
fn directory(path: &Path) -> Result<(), String> {
    if !path.symlink_metadata().map_err(err)?.is_dir() {
        return Err(format!("Expected a real directory at {}", path.display()));
    }
    Ok(())
}
fn read(path: &Path) -> Result<Vec<u8>, String> {
    if !path.symlink_metadata().map_err(err)?.is_file() {
        return Err(format!("Expected a regular file at {}", path.display()));
    }
    let mut buf = vec![];
    File::open(path)
        .map_err(err)?
        .take(LIMIT + 1)
        .read_to_end(&mut buf)
        .map_err(err)?;
    if buf.len() as u64 > LIMIT {
        return Err("Batch file too large".into());
    }
    Ok(buf)
}

// Link a flushed sibling into place without overwriting any destination.
// A crash leaves at most an unreferenced staging file, never half a chunk.
fn publish(path: &Path, bytes: &[u8]) -> Result<(), String> {
    if bytes.len() as u64 > LIMIT {
        return Err("Batch file too large".into());
    }
    if path.try_exists().map_err(err)? {
        if read(path)? == bytes {
            return Ok(());
        }
        return Err(format!(
            "Existing {} differs. Use a different directory.",
            path.display()
        ));
    }
    static SERIAL: AtomicU64 = AtomicU64::new(0);
    let (tmp, mut file) = loop {
        let tmp = path.with_file_name(format!(
            ".ideate-stage-{}-{}",
            std::process::id(),
            SERIAL.fetch_add(1, Ordering::Relaxed)
        ));
        match File::create_new(&tmp) {
            Ok(f) => break (tmp, f),
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(err(e)),
        }
    };
    let result = file.write_all(bytes).and_then(|_| file.sync_all());
    drop(file);
    let result = result.and_then(|_| fs::hard_link(&tmp, path));
    let _ = fs::remove_file(tmp);
    result.map_err(err)
}

fn manifest(dir: &Path) -> Result<Manifest, String> {
    directory(dir)?;
    let m: Manifest = serde_json::from_slice(&read(&dir.join("manifest.json"))?).map_err(err)?;
    bounds(m.count, m.top)?;
    if !matches!(m.schema, 1..=3) {
        return Err("Unsupported batch version".into());
    }
    Ok(m)
}
fn check(m: &Manifest, c: &Card) -> Result<(), String> {
    if c.catalog != m.catalog
        || c.engine != m.engine
        || c.filter != m.filter
        || c.seed != format!("{:016x}", m.seed)
        || c.index >= m.count as u64
    {
        return Err("Card does not belong to this batch".into());
    }
    Ok(())
}

fn chunk_file(dir: &Path, first: usize) -> Result<Option<PathBuf>, String> {
    let prefix = format!("{first:05}-");
    let mut found = None;
    for entry in fs::read_dir(dir).map_err(err)? {
        let entry = entry.map_err(err)?;
        if entry.file_name().to_string_lossy().starts_with(&prefix)
            && found.replace(entry.path()).is_some()
        {
            return Err("Ambiguous batch chunk".into());
        }
    }
    Ok(found)
}
fn chunk_name(first: usize, data: &[u8]) -> String {
    format!("{first:05}-{:x}.jsonl", Sha256::digest(data))
}
fn chunk(dir: &Path, m: &Manifest, first: usize, deck: Option<&Deck>) -> Result<Vec<Card>, String> {
    let end = (first + CHUNK).min(m.count);
    if let Some(path) = chunk_file(dir, first)? {
        let data = read(&path)?;
        if path != dir.join(chunk_name(first, &data)) {
            return Err("Damaged batch chunk".into());
        }
        let mut cards = Vec::new();
        for line in data.split_inclusive(|b| *b == b'\n') {
            let card: Card = serde_json::from_slice(line).map_err(err)?;
            check(m, &card)?;
            if card.index != (first + cards.len()) as u64 {
                return Err("Out-of-order batch".into());
            }
            cards.push(card);
        }
        if cards.len() != end - first {
            return Err("Incomplete batch chunk".into());
        }
        return Ok(cards);
    }
    let deck = deck.ok_or("Batch chunk is not ready")?;
    let mut data = vec![];
    let mut cards = vec![];
    for i in first..end {
        let card = deck.at(i as u64);
        serde_json::to_writer(&mut data, &card).map_err(err)?;
        data.push(b'\n');
        cards.push(card);
    }
    publish(&dir.join(chunk_name(first, &data)), &data)?;
    Ok(cards)
}

/// Replay a zero-based raw candidate from any completed chunk, even during a run.
pub fn batch_card(dir: &Path, index: usize) -> Result<Card, String> {
    let m = manifest(dir)?;
    if index >= m.count {
        return Err("Batch index out of range".into());
    }
    let raw = dir.join("raw");
    directory(&raw)?;
    let mut cards = chunk(&raw, &m, index / CHUNK * CHUNK, None)?;
    let card = cards.swap_remove(index % CHUNK);
    card.validate()?;
    Ok(card)
}

/// Read a completed shortlist in rank order. Never open arbitrary paths from JSON.
pub fn finalists(dir: &Path) -> Result<Vec<Card>, String> {
    let m = manifest(dir)?;
    let folder = dir.join("finalists");
    directory(&folder)?;
    let summary: Summary =
        serde_json::from_slice(&read(&dir.join("summary.json"))?).map_err(err)?;
    let selected = summary.distinct.min(m.top);
    if summary.attempts != m.count
        || summary.requested != m.top
        || !(1..=m.count).contains(&summary.distinct)
        || summary.selected != selected
        || summary.shortfall != m.top - selected
        || summary.index != "index.md"
        || summary.finalists.len() != selected
    {
        return Err("Invalid batch summary".into());
    }
    let mut seen = BTreeSet::new();
    let mut cards = vec![];
    for i in 1..=selected {
        if summary.finalists[i - 1] != format!("finalists/{i:03}.json") {
            return Err("Invalid finalist path".into());
        }
        let c: Card =
            serde_json::from_slice(&read(&folder.join(format!("{i:03}.json")))?).map_err(err)?;
        check(&m, &c)?;
        if !seen.insert(c.idea.clone()) {
            return Err("Duplicate finalist".into());
        }
        cards.push(c);
    }
    crate::engine::check_all(&cards).map_err(|(_, e)| e)?;
    Ok(cards)
}

// Rules can change the stakes while leaving the underlying experience identical.
// Seed cards have no product outline. Keep the activity proxy consistent
// with Card::activity. Older batches scored the optional twist instead.
fn dimensions(c: &Card, schema: u32) -> [&str; 7] {
    [
        &c.family,
        c.setting(),
        match c.blocks() {
            Some(parts) => parts.rule,
            None if c.is_seed() && schema >= 3 => c.idea.split('+').nth(1).unwrap_or_default(),
            None if c.is_seed() => c.idea.rsplit('+').next().unwrap_or_default(),
            None => &c.product,
        },
        &c.title,
        &c.tone,
        &c.platform,
        &c.route.id,
    ]
}
const LABELS: [&str; 7] = [
    "family",
    "setting",
    "experience",
    "title",
    "tone",
    "platform",
    "route",
];

/// Resume only with the original parameters and catalog. The output filesystem
/// must support hard links. A completed summary is published last.
pub fn batch(
    dir: &Path,
    seed: u64,
    filter: Filter,
    count: usize,
    top: usize,
) -> Result<String, String> {
    bounds(count, top)?;
    let path = dir.join("manifest.json");
    let (deck, schema) = if path.try_exists().map_err(err)? {
        let saved = manifest(dir)?;
        (
            Deck::for_catalog(filter.clone(), seed, &saved.catalog)?,
            saved.schema,
        )
    } else {
        (Deck::new(filter.clone(), seed)?, 3)
    };
    let first = deck.at(0);
    let m = Manifest {
        schema,
        seed,
        filter,
        count,
        top,
        catalog: first.catalog,
        engine: first.engine,
    };
    fs::create_dir_all(dir).map_err(err)?;
    directory(dir)?;
    if !path.try_exists().map_err(err)? {
        for entry in fs::read_dir(dir).map_err(err)? {
            if !entry
                .map_err(err)?
                .file_name()
                .to_string_lossy()
                .starts_with(".ideate-stage-")
            {
                return Err("Choose an empty directory or an existing matching batch".into());
            }
        }
    }
    publish(&path, &serde_json::to_vec_pretty(&m).map_err(err)?)?;
    let raw = dir.join("raw");
    let folder = dir.join("finalists");
    for d in [&raw, &folder] {
        fs::create_dir_all(d).map_err(err)?;
        directory(d)?;
    }
    let mut pool = BTreeMap::new();
    for start in (0..count).step_by(CHUNK) {
        for card in chunk(&raw, &m, start, Some(&deck))? {
            pool.entry(card.idea.clone()).or_insert(card);
        }
    }
    let distinct = pool.len();
    let selected = top.min(distinct);
    let shortfall = top - selected;
    let weights = if schema == 1 {
        [8, 0, 0, 0, 4, 2, 1]
    } else {
        [64, 32, 16, 8, 4, 2, 1]
    };
    let policy = if schema == 1 {
        "families (+8), tones (+4), platforms (+2) and routes (+1)"
    } else if schema >= 3 {
        "families (+64), first ingredients (+32), second ingredients (+16), titles (+8), tones (+4), platforms (+2) and routes (+1)"
    } else {
        "families (+64), settings (+32), experiences (+16), titles (+8), tones (+4), platforms (+2) and routes (+1)"
    };
    let tie = if schema >= 3 {
        "Ties favor the pair with more ingredients unused in either primary position, then the earlier draw."
    } else {
        "Earlier draws break ties."
    };
    let mut markdown = format!(
        "# Offline shortlist\n\n{count} attempts, {distinct} distinct ideas, {selected} of {top} requested. Shortfall {shortfall}.\n\nKeep the first occurrence of each idea. Each pick favors unseen {policy}. {tie} These points measure variety only.\n"
    );
    let mut seen: [BTreeSet<String>; 7] = Default::default();
    let mut paths = vec![];
    for rank in 1..=selected {
        let score = |c: &Card| {
            let fields = dimensions(c, schema);
            let points = fields
                .iter()
                .enumerate()
                .map(|(i, v)| if seen[i].contains(*v) { 0 } else { weights[i] })
                .sum::<usize>();
            let fresh = if schema >= 3 {
                fields[1..=2]
                    .iter()
                    .filter(|&&v| !seen[1].contains(v) && !seen[2].contains(v))
                    .count()
            } else {
                0
            };
            (points, fresh)
        };
        let choice = pool
            .values()
            .max_by_key(|c| (score(c), std::cmp::Reverse(c.index)))
            .ok_or("Empty batch")?;
        let (points, fresh) = score(choice);
        let card = pool
            .remove(&choice.idea.clone())
            .ok_or("Missing finalist")?;
        if deck.at(card.index) != card {
            return Err("Finalist failed replay".into());
        }
        let mut reasons = vec![];
        for (i, value) in dimensions(&card, schema).into_iter().enumerate() {
            if weights[i] > 0 && seen[i].insert(value.to_owned()) {
                let label = match (schema, i) {
                    (3, 1) => "first ingredient",
                    (3, 2) => "second ingredient",
                    _ => LABELS[i],
                };
                reasons.push(if matches!(i, 2 | 3) {
                    format!("new {label}")
                } else {
                    format!("new {label} {value}")
                });
            }
        }
        if schema >= 3 {
            reasons.push(format!(
                "{fresh} of 2 primary ingredients unused in either position"
            ));
        }
        if reasons.is_empty() {
            reasons.push("earliest remaining draw".into());
        }
        let path = format!("finalists/{rank:03}.json");
        publish(
            &dir.join(&path),
            &serde_json::to_vec_pretty(&card).map_err(err)?,
        )?;
        markdown.push_str(&format!("\n## {rank}. [{}]({path})\n\n{}\n\n{} on {} using {}. {}\n\nDraw {} scored {points} for {}.\n",card.title,card.premise,card.language,card.platform,card.route.id,card.slice,card.index,reasons.join(", ")));
        if schema >= 2 {
            markdown.push_str(&format!("\n{}\n", card.product));
        }
        paths.push(path);
    }
    let summary = serde_json::to_string(&Summary {
        attempts: count,
        distinct,
        requested: top,
        selected,
        shortfall,
        finalists: paths,
        index: "index.md".into(),
    })
    .map_err(err)?;
    publish(&dir.join("index.md"), markdown.as_bytes())?;
    publish(&dir.join("summary.json"), summary.as_bytes())?;
    Ok(summary)
}

#[cfg(test)]
mod tests {
    use super::*;
    struct Scratch(PathBuf);
    impl Scratch {
        fn new() -> Self {
            static ID: AtomicU64 = AtomicU64::new(0);
            let path = std::env::temp_dir().join(format!(
                "ideate-batch-{}-{}-{}",
                std::process::id(),
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap()
                    .as_nanos(),
                ID.fetch_add(1, Ordering::Relaxed)
            ));
            fs::create_dir(&path).unwrap();
            Self(path)
        }
    }
    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn versions_resume_with_the_original_policy() {
        let temp = Scratch::new();
        let dir = &temp.0;
        let c = Deck::new(Filter::default(), 13).unwrap().at(0);
        let old = Manifest {
            schema: 1,
            seed: 13,
            filter: c.filter,
            count: 30,
            top: 5,
            catalog: c.catalog,
            engine: c.engine,
        };
        fs::write(
            dir.join("manifest.json"),
            serde_json::to_vec_pretty(&old).unwrap(),
        )
        .unwrap();
        batch(dir, 13, Default::default(), 30, 5).unwrap();
        assert!(
            fs::read_to_string(dir.join("index.md"))
                .unwrap()
                .contains("families (+8)")
        );
        assert_eq!(finalists(dir).unwrap().len(), 5);
    }

    #[test]
    fn varied_finalists_in_a_long_run() {
        let temp = Scratch::new();
        let report = batch(&temp.0, 731, Default::default(), 1000, 50).unwrap();
        assert_eq!(
            serde_json::from_str::<serde_json::Value>(&report).unwrap()["distinct"],
            1000
        );
        let selected = finalists(&temp.0).unwrap();
        for n in [1, 2, 3] {
            assert_eq!(
                selected
                    .iter()
                    .map(|c| dimensions(c, 3)[n])
                    .collect::<BTreeSet<_>>()
                    .len(),
                50
            );
        }
    }

    #[test]
    fn a_twist_does_not_disguise_a_repeated_activity() {
        let filter = Filter {
            die: "d20".into(),
            ..Default::default()
        };
        let old = Scratch::new();
        fs::create_dir_all(&old.0).unwrap();
        let manifest = Manifest {
            schema: 2,
            seed: 2333,
            filter: filter.clone(),
            count: 1000,
            top: 50,
            catalog: "0c58e24dab5c2c9be0b0c1fe868b619b1c8fb428776e76ccae0a81912ff41d68".into(),
            engine: "0.1.5".into(),
        };
        fs::write(
            old.0.join("manifest.json"),
            serde_json::to_vec_pretty(&manifest).unwrap(),
        )
        .unwrap();
        batch(&old.0, 2333, filter.clone(), 1000, 50).unwrap();
        // Frozen on c8a063a, before changing the policy. Includes scores and reasons.
        assert_eq!(
            format!(
                "{:x}",
                Sha256::digest(fs::read(old.0.join("index.md")).unwrap())
            ),
            "e5824c69e35561cdfac2b71fd02a87f6a1c65c28a52d5e7bf29fdbacdbceb4dd"
        );
        let fresh = Scratch::new();
        batch(&fresh.0, 2333, filter, 1000, 50).unwrap();
        let count = |dir: &Path| {
            let picks = finalists(dir).unwrap();
            let mut concepts = BTreeSet::new();
            let mut activities = BTreeSet::new();
            for c in picks {
                concepts.insert(c.setting().to_owned());
                concepts.insert(c.activity());
                activities.insert(c.activity());
            }
            (concepts.len(), activities.len())
        };
        assert_eq!(count(&old.0), (96, 49));
        assert_eq!(count(&fresh.0), (100, 50));
    }

    #[test]
    fn restart_and_read() {
        let temp = Scratch::new();
        let dir = &temp.0;
        let run = || batch(dir, 42, Filter::default(), 103, 6);
        let report = run().unwrap();
        let cards = finalists(dir).unwrap();
        assert_eq!(cards.len(), 6);
        assert_eq!(cards[0], batch_card(dir, 0).unwrap());
        assert_eq!(batch_card(dir, 102).unwrap().index, 102);
        assert!(batch_card(dir, 103).is_err());
        assert_eq!(
            cards.iter().map(|c| &c.idea).collect::<BTreeSet<_>>().len(),
            6
        );
        let original = read(&dir.join("index.md")).unwrap();
        let last = chunk_file(&dir.join("raw"), 100).unwrap().unwrap();
        fs::remove_file(&last).unwrap();
        fs::remove_file(dir.join("finalists/002.json")).unwrap();
        fs::remove_file(dir.join("summary.json")).unwrap();
        assert!(batch_card(dir, 102).is_err());
        assert!(finalists(dir).is_err());
        assert_eq!(run().unwrap(), report);
        assert!(last.exists());
        assert_eq!(cards, finalists(dir).unwrap());
        assert_eq!(read(&dir.join("index.md")).unwrap(), original);
        assert_eq!(run().unwrap(), report);
    }

    #[test]
    fn bounds_shortfall_and_existing_data() {
        let temp = Scratch::new();
        let dir = &temp.0;
        for (count, top) in [(0, 1), (10001, 1), (1, 0), (1, 101)] {
            assert!(batch(dir, 1, Filter::default(), count, top).is_err());
        }
        assert!(fs::read_dir(dir).unwrap().next().is_none());
        let sentinel = dir.join("personal.txt");
        fs::write(&sentinel, "keep").unwrap();
        let run = || batch(dir, 1, Filter::default(), 1, 100);
        assert!(run().is_err());
        assert_eq!(read(&sentinel).unwrap(), b"keep");
        fs::remove_file(sentinel).unwrap();
        let report: serde_json::Value = serde_json::from_str(&run().unwrap()).unwrap();
        assert_eq!(report["shortfall"], 99);
        assert_eq!(report["selected"], 1);
        assert!(batch(dir, 2, Filter::default(), 1, 100).is_err());
        assert!(batch(dir, 1, Filter::default(), 2, 100).is_err());
        fs::write(dir.join("finalists/001.json"), "edited").unwrap();
        assert!(run().is_err());
        assert!(finalists(dir).is_err());
        assert_eq!(read(&dir.join("finalists/001.json")).unwrap(), b"edited");
    }

    #[test]
    fn damaged_and_ambiguous_chunks_are_rejected() {
        let temp = Scratch::new();
        let dir = &temp.0;
        let run = || batch(dir, 1, Filter::default(), 2, 1);
        run().unwrap();
        let raw = dir.join("raw");
        let path = chunk_file(&raw, 0).unwrap().unwrap();
        fs::write(&path, "damaged").unwrap();
        assert!(run().unwrap_err().contains("Damaged"));
        fs::write(raw.join("00000-copy.jsonl"), "other").unwrap();
        assert!(run().unwrap_err().contains("Ambiguous"));
        assert_eq!(read(&path).unwrap(), b"damaged");
        assert!(directory(&path).is_err());
        assert!(read(&raw).is_err());
    }
}
