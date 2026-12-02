use super::score_text;

/// The implementation `score_text` replaced, kept as the oracle.
fn reference(text: &str, query: &str, base: u8) -> (u8, usize) {
    let lowered = text.to_lowercase();
    match lowered.find(query) {
        Some(0) if lowered == query => (base + 2, 0),
        Some(0) => (base + 1, 0),
        Some(index) => (base, usize::MAX - index),
        None => (0, 0),
    }
}

#[test]
fn scores_match_the_lowercasing_reference() {
    let texts = [
        "",
        "a",
        "Alpha",
        "BETA",
        "café",
        "École",
        "İstanbul",
        "straße",
        "note",
    ];
    let queries = ["", "a", "be", "é", "cole", "i̇", "ss", "zzz", "İ"];
    for text in texts {
        for query in queries {
            let query = query.to_lowercase();
            for base in [1_u8, 4_u8] {
                assert_eq!(
                    score_text(text, &query, base),
                    reference(text, &query, base),
                    "text {text:?} query {query:?} base {base}"
                );
            }
        }
    }
}
