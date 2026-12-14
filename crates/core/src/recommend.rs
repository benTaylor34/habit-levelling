//! Suggests a primary and secondary stat for a habit from its name and
//! description, using a keyword table. Pure and offline: no AI, no network.
//!
//! Each keyword names the stat it mainly trains and, optionally, a stat it
//! trains on the side. Matches score points for both; words in the name count
//! double because a name is a stronger signal than a description. The two
//! highest-scoring stats become the recommendation.

use std::collections::BTreeMap;

use serde::Serialize;

use crate::stats::Stat::{self, *};

/// (keyword, main stat, side stat). Keywords are matched against the start of
/// each word ("run" matches "running"); keywords of 5+ letters also match
/// inside words ("lifting" matches "weightlifting"). "=word" matches only the
/// whole word or its plural (so "=abs" doesn't match "absolutely"), and
/// keywords with a space are phrases. See `keyword_hits` for how overlapping
/// matches are resolved.
const KEYWORDS: &[(&str, Stat, Option<Stat>)] = &[
    // Strength
    ("lift", Strength, Some(Constitution)),
    ("weight", Strength, Some(Constitution)),
    ("gym", Strength, Some(Constitution)),
    ("squat", Strength, Some(Constitution)),
    ("deadlift", Strength, Some(Constitution)),
    ("bench", Strength, Some(Constitution)),
    ("pushup", Strength, Some(Constitution)),
    ("push-up", Strength, Some(Constitution)),
    ("pullup", Strength, Some(Dexterity)),
    ("pull-up", Strength, Some(Dexterity)),
    ("chinup", Strength, Some(Dexterity)),
    ("strength", Strength, Some(Constitution)),
    ("muscle", Strength, Some(Constitution)),
    ("kettlebell", Strength, Some(Constitution)),
    ("crossfit", Strength, Some(Constitution)),
    ("calisthenic", Strength, Some(Dexterity)),
    ("plank", Strength, Some(Constitution)),
    ("climb", Strength, Some(Dexterity)),
    ("boulder", Strength, Some(Dexterity)),
    ("rowing", Strength, Some(Constitution)),
    ("workout", Strength, Some(Constitution)),
    ("exercise", Strength, Some(Constitution)),
    ("leg day", Strength, Some(Constitution)),
    ("resistance", Strength, Some(Constitution)),
    ("=abs", Strength, Some(Constitution)),
    ("situp", Strength, Some(Constitution)),
    ("sit-up", Strength, Some(Constitution)),
    ("crunch", Strength, Some(Constitution)),
    ("dumbbell", Strength, Some(Constitution)),
    ("barbell", Strength, Some(Constitution)),
    ("burpee", Strength, Some(Constitution)),
    ("dips", Strength, Some(Constitution)),
    ("lunge", Strength, Some(Dexterity)),
    ("powerlift", Strength, Some(Constitution)),
    ("bodyweight", Strength, Some(Dexterity)),
    // Dexterity
    ("run", Dexterity, Some(Constitution)),
    ("jog", Dexterity, Some(Constitution)),
    ("sprint", Dexterity, Some(Constitution)),
    ("yoga", Dexterity, Some(Wisdom)),
    ("stretch", Dexterity, Some(Constitution)),
    ("pilates", Dexterity, Some(Constitution)),
    ("dance", Dexterity, Some(Creativity)),
    ("juggl", Dexterity, Some(Wisdom)),
    ("skate", Dexterity, Some(Constitution)),
    ("surf", Dexterity, Some(Constitution)),
    ("martial", Dexterity, Some(Strength)),
    ("boxing", Dexterity, Some(Strength)),
    ("karate", Dexterity, Some(Strength)),
    ("judo", Dexterity, Some(Strength)),
    ("jiu", Dexterity, Some(Strength)),
    ("tennis", Dexterity, Some(Constitution)),
    ("football", Dexterity, Some(Constitution)),
    ("soccer", Dexterity, Some(Constitution)),
    ("basketball", Dexterity, Some(Constitution)),
    ("badminton", Dexterity, Some(Constitution)),
    ("sport", Dexterity, Some(Constitution)),
    ("typing", Dexterity, Some(Intelligence)),
    ("=ran", Dexterity, Some(Constitution)),
    ("mobility", Dexterity, Some(Constitution)),
    ("flexib", Dexterity, Some(Constitution)),
    ("balance", Dexterity, Some(Wisdom)),
    ("jump rope", Dexterity, Some(Constitution)),
    ("skipping rope", Dexterity, Some(Constitution)),
    ("skip rope", Dexterity, Some(Constitution)),
    ("gymnast", Dexterity, Some(Strength)),
    ("parkour", Dexterity, Some(Strength)),
    ("golf", Dexterity, Some(Wisdom)),
    ("ping pong", Dexterity, Some(Constitution)),
    ("fencing", Dexterity, Some(Constitution)),
    ("volleyball", Dexterity, Some(Constitution)),
    ("hockey", Dexterity, Some(Constitution)),
    ("rugby", Dexterity, Some(Strength)),
    ("cricket", Dexterity, Some(Constitution)),
    ("baseball", Dexterity, Some(Constitution)),
    ("frisbee", Dexterity, Some(Constitution)),
    ("archery", Dexterity, Some(Wisdom)),
    ("=ski", Dexterity, Some(Constitution)),
    ("skiing", Dexterity, Some(Constitution)),
    ("snowboard", Dexterity, Some(Constitution)),
    ("squash", Dexterity, Some(Constitution)),
    ("rubik", Dexterity, Some(Intelligence)),
    ("kickbox", Dexterity, Some(Strength)),
    ("taekwondo", Dexterity, Some(Strength)),
    ("muay thai", Dexterity, Some(Strength)),
    // Constitution
    ("swim", Constitution, Some(Dexterity)),
    ("cycl", Constitution, Some(Dexterity)),
    ("bike", Constitution, Some(Dexterity)),
    ("walk", Constitution, Some(Wisdom)),
    ("steps", Constitution, Some(Dexterity)),
    ("hike", Constitution, Some(Strength)),
    ("hiking", Constitution, Some(Strength)),
    ("cardio", Constitution, Some(Dexterity)),
    ("marathon", Constitution, Some(Dexterity)),
    ("sleep", Constitution, Some(Wisdom)),
    ("bed", Constitution, Some(Wisdom)),
    ("water", Constitution, Some(Wisdom)),
    ("hydrat", Constitution, Some(Wisdom)),
    ("diet", Constitution, Some(Wisdom)),
    ("eat", Constitution, Some(Wisdom)),
    ("nutrition", Constitution, Some(Intelligence)),
    ("vegetable", Constitution, Some(Wisdom)),
    ("veggie", Constitution, Some(Wisdom)),
    ("fruit", Constitution, Some(Wisdom)),
    ("protein", Constitution, Some(Strength)),
    ("fasting", Constitution, Some(Wisdom)),
    ("cold", Constitution, Some(Wisdom)),
    ("sauna", Constitution, Some(Wisdom)),
    ("vitamin", Constitution, Some(Wisdom)),
    ("supplement", Constitution, Some(Wisdom)),
    ("alcohol", Constitution, Some(Wisdom)),
    ("sober", Constitution, Some(Wisdom)),
    ("smok", Constitution, Some(Wisdom)),
    ("=vape", Constitution, Some(Wisdom)),
    ("vaping", Constitution, Some(Wisdom)),
    ("nicotine", Constitution, Some(Wisdom)),
    ("=beer", Constitution, Some(Wisdom)),
    ("=wine", Constitution, Some(Wisdom)),
    ("=booze", Constitution, Some(Wisdom)),
    ("drinking", Constitution, Some(Wisdom)),
    ("sugar", Constitution, Some(Wisdom)),
    ("health", Constitution, Some(Wisdom)),
    ("endurance", Constitution, Some(Strength)),
    ("=hiit", Constitution, Some(Strength)),
    ("elliptical", Constitution, Some(Dexterity)),
    ("treadmill", Constitution, Some(Dexterity)),
    ("spin class", Constitution, Some(Dexterity)),
    ("stairmaster", Constitution, Some(Strength)),
    ("meal prep", Constitution, Some(Wisdom)),
    ("junk food", Constitution, Some(Wisdom)),
    ("fast food", Constitution, Some(Wisdom)),
    ("takeaway", Constitution, Some(Wisdom)),
    ("salad", Constitution, Some(Wisdom)),
    ("cook", Constitution, Some(Creativity)),
    ("breakfast", Constitution, Some(Wisdom)),
    ("calorie", Constitution, Some(Wisdom)),
    ("caffeine", Constitution, Some(Wisdom)),
    ("coffee", Constitution, Some(Wisdom)),
    ("floss", Constitution, Some(Wisdom)),
    ("teeth", Constitution, Some(Wisdom)),
    ("dental", Constitution, Some(Wisdom)),
    ("medicat", Constitution, Some(Wisdom)),
    ("medicine", Constitution, Some(Wisdom)),
    ("=pills", Constitution, Some(Wisdom)),
    ("=nap", Constitution, Some(Wisdom)),
    ("wake up", Constitution, Some(Wisdom)),
    ("get up early", Constitution, Some(Wisdom)),
    ("sunlight", Constitution, Some(Wisdom)),
    ("posture", Constitution, Some(Dexterity)),
    ("physio", Constitution, Some(Dexterity)),
    // Intelligence
    ("study", Intelligence, Some(Wisdom)),
    ("studi", Intelligence, Some(Wisdom)),
    ("read", Intelligence, Some(Wisdom)),
    ("book", Intelligence, Some(Wisdom)),
    ("learn", Intelligence, Some(Wisdom)),
    ("code", Intelligence, Some(Wisdom)),
    ("coding", Intelligence, Some(Wisdom)),
    ("program", Intelligence, Some(Wisdom)),
    ("leetcode", Intelligence, Some(Wisdom)),
    ("rust", Intelligence, Some(Wisdom)),
    ("python", Intelligence, Some(Wisdom)),
    ("math", Intelligence, Some(Wisdom)),
    ("science", Intelligence, Some(Wisdom)),
    ("research", Intelligence, Some(Wisdom)),
    ("homework", Intelligence, Some(Wisdom)),
    ("revis", Intelligence, Some(Wisdom)),
    ("exam", Intelligence, Some(Wisdom)),
    ("lecture", Intelligence, Some(Wisdom)),
    ("course", Intelligence, Some(Wisdom)),
    ("flashcard", Intelligence, Some(Wisdom)),
    ("anki", Intelligence, Some(Wisdom)),
    ("chess", Intelligence, Some(Wisdom)),
    ("puzzle", Intelligence, Some(Wisdom)),
    ("sudoku", Intelligence, Some(Wisdom)),
    ("crossword", Intelligence, Some(Wisdom)),
    ("history", Intelligence, Some(Wisdom)),
    ("documentar", Intelligence, Some(Wisdom)),
    ("language", Intelligence, Some(Charisma)),
    ("duolingo", Intelligence, Some(Charisma)),
    ("vocab", Intelligence, Some(Charisma)),
    ("spanish", Intelligence, Some(Charisma)),
    ("french", Intelligence, Some(Charisma)),
    ("german", Intelligence, Some(Charisma)),
    ("japanese", Intelligence, Some(Charisma)),
    ("mandarin", Intelligence, Some(Charisma)),
    ("korean", Intelligence, Some(Charisma)),
    ("italian", Intelligence, Some(Charisma)),
    ("portuguese", Intelligence, Some(Charisma)),
    ("chinese", Intelligence, Some(Charisma)),
    ("arabic", Intelligence, Some(Charisma)),
    ("audiobook", Intelligence, Some(Wisdom)),
    ("textbook", Intelligence, Some(Wisdom)),
    ("kindle", Intelligence, Some(Wisdom)),
    ("=news", Intelligence, Some(Wisdom)),
    ("side project", Intelligence, Some(Creativity)),
    ("javascript", Intelligence, Some(Wisdom)),
    ("typescript", Intelligence, Some(Wisdom)),
    ("=java", Intelligence, Some(Wisdom)),
    ("=sql", Intelligence, Some(Wisdom)),
    ("algorithm", Intelligence, Some(Wisdom)),
    ("physics", Intelligence, Some(Wisdom)),
    ("chemistry", Intelligence, Some(Wisdom)),
    ("biology", Intelligence, Some(Wisdom)),
    ("economics", Intelligence, Some(Wisdom)),
    ("theory", Intelligence, Some(Wisdom)),
    ("tutorial", Intelligence, Some(Wisdom)),
    // Wisdom
    ("meditat", Wisdom, Some(Constitution)),
    ("mindful", Wisdom, Some(Constitution)),
    ("breath", Wisdom, Some(Constitution)),
    ("journal", Wisdom, Some(Intelligence)),
    ("diary", Wisdom, Some(Intelligence)),
    ("reflect", Wisdom, Some(Intelligence)),
    ("gratitude", Wisdom, Some(Charisma)),
    ("grateful", Wisdom, Some(Charisma)),
    ("pray", Wisdom, Some(Charisma)),
    ("spiritual", Wisdom, Some(Charisma)),
    ("bible", Wisdom, Some(Intelligence)),
    ("philosoph", Wisdom, Some(Intelligence)),
    ("stoic", Wisdom, Some(Intelligence)),
    ("therapy", Wisdom, Some(Charisma)),
    ("planning", Wisdom, Some(Intelligence)),
    ("planner", Wisdom, Some(Intelligence)),
    ("budget", Wisdom, Some(Intelligence)),
    ("finance", Wisdom, Some(Intelligence)),
    ("saving", Wisdom, Some(Intelligence)),
    ("invest", Wisdom, Some(Intelligence)),
    ("screen", Wisdom, Some(Constitution)),
    ("phone", Wisdom, Some(Constitution)),
    ("social media", Wisdom, Some(Constitution)),
    ("tidy", Wisdom, Some(Constitution)),
    ("clean", Wisdom, Some(Constitution)),
    ("declutter", Wisdom, Some(Constitution)),
    ("nature", Wisdom, Some(Constitution)),
    ("garden", Wisdom, Some(Constitution)),
    ("podcast", Wisdom, Some(Intelligence)),
    ("affirmation", Wisdom, Some(Charisma)),
    ("routine", Wisdom, Some(Constitution)),
    ("plan", Wisdom, Some(Intelligence)),
    ("review", Wisdom, Some(Intelligence)),
    ("make my bed", Wisdom, Some(Constitution)),
    ("make the bed", Wisdom, Some(Constitution)),
    ("make bed", Wisdom, Some(Constitution)),
    ("water the plant", Wisdom, Some(Constitution)),
    ("water plant", Wisdom, Some(Constitution)),
    ("plant", Wisdom, Some(Constitution)),
    ("dishes", Wisdom, Some(Constitution)),
    ("laundry", Wisdom, Some(Constitution)),
    ("chore", Wisdom, Some(Constitution)),
    ("vacuum", Wisdom, Some(Constitution)),
    ("hoover", Wisdom, Some(Constitution)),
    ("inbox", Wisdom, Some(Intelligence)),
    ("email", Wisdom, Some(Intelligence)),
    ("detox", Wisdom, Some(Constitution)),
    ("patien", Wisdom, Some(Charisma)),
    ("self-care", Wisdom, Some(Constitution)),
    ("scripture", Wisdom, Some(Intelligence)),
    ("church", Wisdom, Some(Charisma)),
    ("quran", Wisdom, Some(Intelligence)),
    ("=mosque", Wisdom, Some(Charisma)),
    // Charisma
    ("friend", Charisma, Some(Wisdom)),
    ("call", Charisma, Some(Wisdom)),
    ("social", Charisma, Some(Wisdom)),
    ("network", Charisma, Some(Intelligence)),
    ("speak", Charisma, Some(Intelligence)),
    ("speech", Charisma, Some(Intelligence)),
    ("public", Charisma, Some(Intelligence)),
    ("present", Charisma, Some(Intelligence)),
    ("talk", Charisma, Some(Wisdom)),
    ("conversation", Charisma, Some(Wisdom)),
    ("family", Charisma, Some(Wisdom)),
    ("parent", Charisma, Some(Wisdom)),
    ("compliment", Charisma, Some(Wisdom)),
    ("volunteer", Charisma, Some(Wisdom)),
    ("meet", Charisma, Some(Wisdom)),
    ("date", Charisma, Some(Wisdom)),
    ("acting", Charisma, Some(Creativity)),
    ("theat", Charisma, Some(Creativity)),
    ("improv", Charisma, Some(Creativity)),
    ("perform", Charisma, Some(Creativity)),
    ("content", Charisma, Some(Creativity)),
    ("stream", Charisma, Some(Creativity)),
    ("groom", Charisma, Some(Constitution)),
    ("skincare", Charisma, Some(Constitution)),
    ("style", Charisma, Some(Wisdom)),
    ("confiden", Charisma, Some(Wisdom)),
    ("toastmaster", Charisma, Some(Intelligence)),
    ("message", Charisma, Some(Wisdom)),
    ("=text", Charisma, Some(Wisdom)),
    ("=kids", Charisma, Some(Wisdom)),
    ("children", Charisma, Some(Wisdom)),
    ("=mum", Charisma, Some(Wisdom)),
    ("=mom", Charisma, Some(Wisdom)),
    ("=dad", Charisma, Some(Wisdom)),
    ("grandma", Charisma, Some(Wisdom)),
    ("grandpa", Charisma, Some(Wisdom)),
    ("grandparent", Charisma, Some(Wisdom)),
    ("sister", Charisma, Some(Wisdom)),
    ("brother", Charisma, Some(Wisdom)),
    ("partner", Charisma, Some(Wisdom)),
    ("girlfriend", Charisma, Some(Wisdom)),
    ("boyfriend", Charisma, Some(Wisdom)),
    ("=wife", Charisma, Some(Wisdom)),
    ("husband", Charisma, Some(Wisdom)),
    // Creativity: making things. Art and craft lean on Dexterity, music on
    // Dexterity (playing) or Charisma (singing), writing on Intelligence.
    ("draw", Creativity, Some(Dexterity)),
    ("sketch", Creativity, Some(Dexterity)),
    ("doodl", Creativity, Some(Dexterity)),
    ("paint", Creativity, Some(Dexterity)),
    ("watercolo", Creativity, Some(Dexterity)), // outweighs "water" inside it
    ("illustrat", Creativity, Some(Dexterity)),
    ("artwork", Creativity, Some(Dexterity)),
    ("calligraph", Creativity, Some(Dexterity)),
    ("pottery", Creativity, Some(Dexterity)),
    ("ceramic", Creativity, Some(Dexterity)),
    ("clay", Creativity, Some(Dexterity)),
    ("sculpt", Creativity, Some(Dexterity)),
    ("knit", Creativity, Some(Dexterity)),
    ("crochet", Creativity, Some(Dexterity)),
    ("embroider", Creativity, Some(Dexterity)),
    ("sew", Creativity, Some(Dexterity)),
    ("craft", Creativity, Some(Dexterity)),
    ("woodwork", Creativity, Some(Dexterity)),
    ("origami", Creativity, Some(Dexterity)),
    ("photo", Creativity, Some(Dexterity)),
    ("music", Creativity, Some(Dexterity)),
    ("guitar", Creativity, Some(Dexterity)),
    ("piano", Creativity, Some(Dexterity)),
    ("drum", Creativity, Some(Dexterity)),
    ("violin", Creativity, Some(Dexterity)),
    ("instrument", Creativity, Some(Dexterity)),
    // "compose"/"composing", not "compos", which would also match "compost".
    ("compose", Creativity, Some(Intelligence)),
    ("composing", Creativity, Some(Intelligence)),
    ("song", Creativity, Some(Charisma)),
    ("sing", Creativity, Some(Charisma)),
    ("write", Creativity, Some(Intelligence)),
    ("writing", Creativity, Some(Intelligence)),
    ("poem", Creativity, Some(Intelligence)),
    ("poetry", Creativity, Some(Intelligence)),
    ("novel", Creativity, Some(Intelligence)),
    // Not "story", which would match inside "history".
    ("storytell", Creativity, Some(Intelligence)),
    ("short stor", Creativity, Some(Intelligence)),
    ("blog", Creativity, Some(Intelligence)),
    ("essay", Creativity, Some(Intelligence)),
    ("design", Creativity, Some(Intelligence)),
    ("video", Creativity, Some(Intelligence)),
    ("film", Creativity, Some(Intelligence)),
    ("creative", Creativity, Some(Intelligence)),
    ("creativity", Creativity, Some(Intelligence)),
    ("=art", Creativity, Some(Dexterity)),
    ("digital art", Creativity, Some(Dexterity)),
    ("colour", Creativity, Some(Dexterity)),
    ("color", Creativity, Some(Dexterity)),
    ("comic", Creativity, Some(Dexterity)),
    ("manga", Creativity, Some(Dexterity)),
    ("animat", Creativity, Some(Intelligence)),
    ("3d model", Creativity, Some(Intelligence)),
    ("blender", Creativity, Some(Intelligence)),
    ("=lego", Creativity, Some(Dexterity)),
    ("bake", Creativity, Some(Constitution)),
    ("baking", Creativity, Some(Constitution)),
    // Music production; not "produc", which would also match "productive".
    ("produce music", Creativity, Some(Intelligence)),
    ("produce beat", Creativity, Some(Intelligence)),
    ("music production", Creativity, Some(Intelligence)),
    ("=beats", Creativity, Some(Intelligence)),
    ("=dj", Creativity, Some(Charisma)),
    ("ukulele", Creativity, Some(Dexterity)),
    ("=bass", Creativity, Some(Dexterity)),
    ("cello", Creativity, Some(Dexterity)),
    ("flute", Creativity, Some(Dexterity)),
    ("saxophone", Creativity, Some(Dexterity)),
    ("trumpet", Creativity, Some(Dexterity)),
    ("clarinet", Creativity, Some(Dexterity)),
    ("=harp", Creativity, Some(Dexterity)),
    ("beatbox", Creativity, Some(Charisma)),
    ("lyric", Creativity, Some(Intelligence)),
];

/// Phrases that look like keywords but don't say which stat a habit trains.
/// They're cut out before matching, so "video games" doesn't count as video.
const IGNORED_PHRASES: &[&str] = &["video game", "videogame"];

/// Generic words that suggest a stat only weakly, so a more specific word
/// wins: "Learn bass" is music, "Read the Bible" is Wisdom.
const WEAK_KEYWORDS: &[&str] = &["read", "learn", "book", "routine", "practi", "plan", "coffee"];

/// Points for a keyword match: [main stat, side stat], by where it matched.
const NAME_POINTS: [u32; 2] = [6, 2];
const DESCRIPTION_POINTS: [u32; 2] = [3, 1];

/// Suggested stats for a habit, plus the keywords that led to them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StatRecommendation {
    pub primary: Option<Stat>,
    pub secondary: Option<Stat>,
    /// Matched keywords, strongest first, for "suggested because…" text.
    pub matched: Vec<String>,
}

/// Lowercase words, keeping hyphens inside words ("push-ups").
fn words(text: &str) -> Vec<String> {
    text.to_lowercase()
        .split(|c: char| !(c.is_alphanumeric() || c == '-'))
        .filter(|w| !w.is_empty())
        .map(str::to_string)
        .collect()
}

/// A keyword as shown to the user: without the whole-word marker.
fn display(keyword: &str) -> &str {
    keyword.trim_start_matches('=')
}

/// Whether a single-word keyword matches one word:
/// - "=dj" matches only the whole word (or its plural): "dj", "djs".
/// - Otherwise it matches the start of the word ("run" → "running"), and
///   keywords of 5+ letters also match inside it ("lifting" → "weightlifting").
fn matches_word(keyword: &str, word: &str) -> bool {
    if let Some(exact) = keyword.strip_prefix('=') {
        return word == exact || word.strip_suffix('s') == Some(exact);
    }
    word.starts_with(keyword) || (keyword.len() >= 5 && word.contains(keyword))
}

/// The keywords in `text`, each with how many times it matched.
///
/// Phrases ("make my bed") are found first and cut out, so their words don't
/// also count on their own ("bed" is sleep). Within one word only the most
/// specific keyword counts: in "saxophone", "saxophone" beats "phone", and in
/// "calligraphy", "calligraph" beats "call".
fn keyword_hits(text: &str) -> Vec<(&'static str, Stat, Option<Stat>)> {
    let mut lower = text.to_lowercase();
    for phrase in IGNORED_PHRASES {
        lower = lower.replace(phrase, " ");
    }
    let mut hits = Vec::new();
    for &(keyword, main, side) in KEYWORDS.iter().filter(|(k, _, _)| k.contains(' ')) {
        if lower.contains(keyword) {
            lower = lower.replace(keyword, " ");
            hits.push((keyword, main, side));
        }
    }
    let singles: Vec<_> = KEYWORDS.iter().filter(|(k, _, _)| !k.contains(' ')).collect();
    for word in words(&lower) {
        let here: Vec<_> = singles.iter().filter(|(k, _, _)| matches_word(k, &word)).collect();
        for &&&(keyword, main, side) in &here {
            let shadowed = here.iter().any(|(other, _, _)| {
                display(other).len() > display(keyword).len() && display(other).contains(display(keyword))
            });
            if !shadowed {
                hits.push((keyword, main, side));
            }
        }
    }
    hits
}

pub fn recommend(name: &str, description: Option<&str>) -> StatRecommendation {
    let mut scores: BTreeMap<Stat, u32> = BTreeMap::new();
    let mut matched: Vec<(u32, &str)> = Vec::new();

    for (text, [main_pts, side_pts]) in [
        (name, NAME_POINTS),
        (description.unwrap_or(""), DESCRIPTION_POINTS),
    ] {
        let mut seen = Vec::new();
        for (keyword, main, side) in keyword_hits(text) {
            // Each keyword counts once per text, however often it appears.
            if seen.contains(&keyword) {
                continue;
            }
            seen.push(keyword);
            let weak = WEAK_KEYWORDS.contains(&keyword);
            let (main_pts, side_pts) = if weak { (main_pts / 2, side_pts / 2) } else { (main_pts, side_pts) };
            *scores.entry(main).or_default() += main_pts;
            if let Some(side) = side {
                *scores.entry(side).or_default() += side_pts;
            }
            let keyword = display(keyword);
            match matched.iter_mut().find(|(_, k)| *k == keyword) {
                Some((pts, _)) => *pts += main_pts,
                None => matched.push((main_pts, keyword)),
            }
        }
    }

    // Highest score first; ties go to the earlier stat in D&D order.
    let mut ranked: Vec<(Stat, u32)> = scores.into_iter().filter(|(_, s)| *s > 0).collect();
    ranked.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    matched.sort_by(|a, b| b.0.cmp(&a.0));

    StatRecommendation {
        primary: ranked.first().map(|r| r.0),
        secondary: ranked.get(1).map(|r| r.0),
        matched: matched.into_iter().map(|(_, k)| k.to_string()).collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rec(name: &str, description: Option<&str>) -> (Option<Stat>, Option<Stat>) {
        let r = recommend(name, description);
        (r.primary, r.secondary)
    }

    #[test]
    fn examples_from_the_brief() {
        assert_eq!(rec("Studying", None), (Some(Intelligence), Some(Wisdom)));
        assert_eq!(rec("Weightlifting", None), (Some(Strength), Some(Constitution)));
    }

    #[test]
    fn common_habits() {
        assert_eq!(rec("Morning run", None), (Some(Dexterity), Some(Constitution)));
        assert_eq!(rec("Meditate 10 minutes", None), (Some(Wisdom), Some(Constitution)));
        assert_eq!(rec("Read 20 pages", None), (Some(Intelligence), Some(Wisdom)));
        assert_eq!(rec("Call a friend", None), (Some(Charisma), Some(Wisdom)));
        assert_eq!(rec("Swim laps", None), (Some(Constitution), Some(Dexterity)));
        assert_eq!(rec("Practice guitar", None), (Some(Creativity), Some(Dexterity)));
        assert_eq!(rec("Journal before bed", None).0, Some(Wisdom));
        assert_eq!(rec("100 push-ups", None), (Some(Strength), Some(Constitution)));
    }

    #[test]
    fn creative_habits() {
        assert_eq!(rec("Draw for 20 minutes", None), (Some(Creativity), Some(Dexterity)));
        assert_eq!(rec("Pottery class", None), (Some(Creativity), Some(Dexterity)));
        assert_eq!(rec("Make music", None), (Some(Creativity), Some(Dexterity)));
        assert_eq!(rec("Write 500 words", None), (Some(Creativity), Some(Intelligence)));
        assert_eq!(rec("Singing lessons", None), (Some(Creativity), Some(Charisma)));
        assert_eq!(rec("Watercolour painting", None).0, Some(Creativity));
        assert_eq!(rec("Improv class", None), (Some(Charisma), Some(Creativity)));
        // Look-alikes that aren't creative.
        assert_eq!(rec("Read history", None).0, Some(Intelligence));
        assert_ne!(rec("Turn the compost", None).0, Some(Creativity));
    }

    #[test]
    fn the_most_specific_keyword_in_a_word_wins() {
        // A short keyword hiding inside a longer one doesn't count.
        assert_eq!(rec("Saxophone", None).0, Some(Creativity), "not 'phone'");
        assert_eq!(rec("Calligraphy", None).0, Some(Creativity), "not 'call'");
        assert_eq!(rec("Gymnastics", None).0, Some(Dexterity), "not 'gym'");
        assert_eq!(rec("Watercolour", None).0, Some(Creativity), "not 'water'");
        assert_eq!(rec("Do a plank", None).0, Some(Strength), "not 'plan'");
        assert_eq!(recommend("Saxophone", None).matched, ["saxophone"]);
    }

    #[test]
    fn phrases_take_their_words_with_them() {
        assert_eq!(rec("Make my bed", None).0, Some(Wisdom), "chores, not sleep");
        assert_eq!(rec("Go to bed by 11", None).0, Some(Constitution));
        assert_eq!(rec("Water the plants", None).0, Some(Wisdom));
        assert_eq!(rec("No social media", None), (Some(Wisdom), Some(Constitution)));
        assert_eq!(rec("Play video games", None), (None, None), "ignored, not video editing");
        assert_eq!(rec("Edit videos", None).0, Some(Creativity));
    }

    #[test]
    fn generic_words_give_way_to_specific_ones() {
        assert_eq!(rec("Learn bass", None).0, Some(Creativity));
        assert_eq!(rec("Learn to DJ", None).0, Some(Creativity));
        assert_eq!(rec("Read the Bible", None).0, Some(Wisdom));
        assert_eq!(rec("Skincare routine", None).0, Some(Charisma));
        assert_eq!(rec("Coffee with a friend", None).0, Some(Charisma));
        // ...but still count when they're all there is.
        assert_eq!(rec("Read 20 pages", None).0, Some(Intelligence));
        assert_eq!(rec("No coffee", None).0, Some(Constitution));
        let r = recommend("Learn Spanish", None);
        assert_eq!((r.primary, r.matched[0].as_str()), (Some(Intelligence), "spanish"));
    }

    #[test]
    fn whole_word_keywords_need_the_whole_word() {
        assert_eq!(rec("Abs", None).0, Some(Strength));
        assert_eq!(rec("Absolutely nothing", None), (None, None));
        assert_eq!(rec("Ran 5k", None).0, Some(Dexterity));
        assert_eq!(rec("Random acts", None), (None, None));
        assert_eq!(rec("Text my brother", None).0, Some(Charisma));
        assert_eq!(rec("Read a textbook", None).0, Some(Intelligence));
        assert_eq!(rec("Be productive", None), (None, None), "not music production");
    }

    #[test]
    fn more_everyday_habits_are_recognised() {
        for (name, stat) in [
            ("Leg day", Strength), ("Burpees", Strength), ("Jump rope", Dexterity), ("Golf", Dexterity),
            ("Floss", Constitution), ("Take medication", Constitution), ("Meal prep", Constitution),
            ("Stop vaping", Constitution), ("Listen to an audiobook", Intelligence), ("JavaScript", Intelligence),
            ("Do the dishes", Wisdom), ("Inbox zero", Wisdom), ("Toastmasters", Charisma), ("Call mum", Charisma),
            ("Ukulele", Creativity), ("Bake bread", Creativity), ("Lego", Creativity), ("3D modelling", Creativity),
        ] {
            assert_eq!(rec(name, None).0, Some(stat), "{name}");
        }
    }

    #[test]
    fn every_keyword_on_its_own_suggests_its_stat() {
        for &(keyword, main, _) in KEYWORDS {
            assert_eq!(rec(display(keyword), None).0, Some(main), "{keyword}");
        }
    }

    #[test]
    fn description_helps_when_the_name_is_vague() {
        assert_eq!(rec("Morning routine", None).0, Some(Wisdom));
        assert_eq!(
            rec("Daily practice", Some("Spanish vocabulary on Duolingo")),
            (Some(Intelligence), Some(Charisma))
        );
    }

    #[test]
    fn name_outweighs_description() {
        // Name says running; the description mentions a podcast while running.
        assert_eq!(
            rec("Run 5k", Some("listen to a podcast")).0,
            Some(Dexterity)
        );
    }

    #[test]
    fn unknown_habits_get_no_suggestion() {
        let r = recommend("Refill the water bottle", None);
        assert_eq!(r.primary, Some(Constitution), "'water' is still a keyword");
        let r = recommend("Xyzzy", None);
        assert_eq!((r.primary, r.secondary), (None, None));
        assert!(r.matched.is_empty());
        assert_eq!(rec("", None), (None, None));
    }

    #[test]
    fn short_keywords_only_match_word_starts() {
        // "read" must not match inside "already", nor "eat" inside "great".
        assert_eq!(rec("Already great", None), (None, None));
    }

    #[test]
    fn matched_keywords_are_reported() {
        let r = recommend("Study maths", Some("then read a book"));
        assert_eq!(r.matched[..2], ["study".to_string(), "math".to_string()]);
        assert!(r.matched.contains(&"book".to_string()));
    }

    #[test]
    fn primary_and_secondary_always_differ() {
        for (name, _, _) in KEYWORDS {
            let r = recommend(name, None);
            assert!(r.primary.is_some(), "{name} should recommend something");
            assert_ne!(r.primary, r.secondary, "{name}");
        }
    }
}
